//! The device: a menu of calculators, and one open calculator.

use crate::draw::{Canvas, Skin};
use crate::layout::{Layout, Rect, BAR, HEIGHT, WIDTH};
use alloc::{format, string::String, vec::Vec};
use calc_core::{rgb565, Calculator, Model, Picture, MODELS};

const NIGHT: u16 = rgb565([18, 20, 24]);
const STRIPE: u16 = rgb565([30, 34, 40]);
const LIGHT: u16 = rgb565([240, 240, 235]);
const ACCENT: u16 = rgb565([255, 196, 0]);
const ALARM: u16 = rgb565([255, 120, 100]);
const TOP: Rect = Rect {
    x: 0,
    y: 0,
    w: WIDTH as i32,
    h: BAR as i32,
};
/// The battery level, at the right end of the bar.
const LEVEL: Rect = Rect {
    x: WIDTH as i32 - 100,
    y: 0,
    w: 100,
    h: BAR as i32 - 18,
};
/// The display is drawn at most this often, about 30 times a second.
const REDRAW: u32 = 32_000;
/// A key stays down at least this long, because some calculators miss a quicker tap.
const HOLD: u32 = 100_000;
/// The power switch cuts the power at once, so a calculator is saved when no key was pressed for
/// this long.
const AUTOSAVE: u32 = 5_000_000;
const ROW: i32 = ((HEIGHT - BAR) / MODELS.len()) as i32;

/// How full a lithium battery with this voltage is, roughly. None when there is no battery.
pub fn battery_percent(millivolts: u32) -> Option<u8> {
    const LEVELS: [(u32, u32); 7] = [
        (3300, 0),
        (3500, 10),
        (3650, 25),
        (3750, 45),
        (3850, 60),
        (4000, 80),
        (4150, 100),
    ];
    if millivolts < 2500 {
        return None;
    }
    let above = LEVELS.iter().position(|(mv, _)| millivolts < *mv);
    let percent = match above {
        Some(0) => 0,
        Some(i) => {
            let [(low, from), (high, to)] = [LEVELS[i - 1], LEVELS[i]];
            from + (millivolts - low) * (to - from) / (high - low)
        }
        None => 100,
    };
    Some(percent as u8)
}

/// The board's flash memory, or a folder on the PC.
pub trait Storage {
    fn guest(&mut self, id: &str) -> Result<Vec<u8>, String>;
    fn skin(&mut self, id: &str) -> Result<Skin, String>;
    fn load(&mut self, id: &str) -> Option<Vec<u8>>;
    fn save(&mut self, id: &str, data: &[u8]) -> Result<(), String>;
}

struct Open {
    calculator: Calculator,
    layout: Layout,
    skin: Skin,
    shown: Picture,
    /// Stamp of `shown`, or none when it must be drawn again.
    stamp: Option<u32>,
    /// Microseconds until the display may be drawn again.
    rest: u32,
    /// Index of the key that is down.
    held: Option<usize>,
    /// Microseconds that it must still stay down.
    hold: u32,
    /// The finger has left it.
    lifted: bool,
    /// Keys that went up and must be drawn so.
    raised: Vec<usize>,
    /// Microseconds until it is saved, or none when no key was pressed since the last time.
    unsaved: Option<u32>,
}

impl Open {
    fn release(&mut self) -> Result<(), String> {
        let Some(index) = self.held.take() else {
            return Ok(());
        };
        self.raised.push(index);
        self.calculator.key(self.layout.keys[index].0.code, false)
    }
}

pub struct Shell<S> {
    pub storage: S,
    open: Option<Open>,
    message: String,
    touching: bool,
    /// The whole screen must be drawn again.
    stale: bool,
    /// How full the battery is, when known.
    battery: Option<u8>,
    /// The battery level must be drawn again.
    level_stale: bool,
}

impl<S: Storage> Shell<S> {
    pub fn new(storage: S) -> Self {
        Self {
            storage,
            open: None,
            message: String::new(),
            touching: false,
            stale: true,
            battery: None,
            level_stale: false,
        }
    }

    /// Shows how full the battery is. Small changes wait, so that it does not flicker.
    pub fn battery(&mut self, percent: Option<u8>) {
        let same = match (self.battery, percent) {
            (Some(old), Some(new)) => old.abs_diff(new) < 3,
            (old, new) => old == new,
        };
        if !same {
            self.battery = percent;
            self.level_stale = true;
        }
    }

    fn draw_battery(&self, canvas: &mut Canvas) {
        canvas.fill(LEVEL, NIGHT);
        let Some(percent) = self.battery else {
            return;
        };
        let color = if percent <= 15 { ALARM } else { LIGHT };
        let text = format!("{percent:>3}%");
        canvas.text(LEVEL, &text, 1, color);
        let case = Rect {
            x: LEVEL.x + 48,
            y: BAR as i32 / 2 - 9,
            w: 36,
            h: 18,
        };
        canvas.fill(case, color);
        let tip = Rect {
            x: case.x + case.w,
            y: case.y + 5,
            w: 4,
            h: 8,
        };
        canvas.fill(tip, color);
        let inside = Rect {
            x: case.x + 2,
            y: case.y + 2,
            w: case.w - 4,
            h: case.h - 4,
        };
        canvas.fill(inside, NIGHT);
        let full = Rect {
            x: inside.x + 1,
            y: inside.y + 1,
            w: (inside.w - 2) * i32::from(percent) / 100,
            h: inside.h - 2,
        };
        canvas.fill(full, color);
    }

    pub fn calculator(&mut self) -> Option<&mut Calculator> {
        self.open.as_mut().map(|o| &mut o.calculator)
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    /// Where the menu shows a calculator.
    pub fn row(index: usize) -> Rect {
        Rect {
            x: 0,
            y: BAR as i32 + index as i32 * ROW,
            w: WIDTH as i32,
            h: ROW,
        }
    }

    pub fn open(&mut self, model: &'static Model) -> Result<(), String> {
        self.close();
        let guest = self.storage.guest(model.id)?;
        let skin = self.storage.skin(model.id)?;
        let layout = Layout::new(model);
        if (skin.w as i32, skin.h as i32) != (layout.skin.w, layout.skin.h)
            || skin.px.len() != skin.w * skin.h
        {
            return Err(format!("{}: the skin has the wrong size", model.name));
        }
        let mut calculator = Calculator::open(model.id, &guest)?;
        if let Some(saved) = self.storage.load(model.id) {
            if let Err(e) = calculator.load(&saved) {
                // A save of an older version must not keep the calculator from starting.
                self.message = format!("Memory not restored: {e}");
                calculator = Calculator::open(model.id, &guest)?;
            }
        }
        self.open = Some(Open {
            calculator,
            layout,
            skin,
            shown: Picture::default(),
            stamp: None,
            rest: 0,
            held: None,
            hold: 0,
            lifted: false,
            raised: Vec::new(),
            unsaved: None,
        });
        self.stale = true;
        Ok(())
    }

    /// Saves the open calculator and returns to the menu.
    pub fn close(&mut self) {
        self.message.clear();
        if let Some(mut open) = self.open.take() {
            // A key that is still down would be saved as down.
            let released = open.release();
            if let Err(e) = released {
                self.stop_on(Err(e));
                return;
            }
            self.write(&mut open);
            self.stale = true;
        }
    }

    /// Saves the open calculator and keeps it open.
    pub fn save(&mut self) {
        if let Some(mut open) = self.open.take() {
            self.write(&mut open);
            self.open = Some(open);
        }
    }

    fn write(&mut self, open: &mut Open) {
        open.unsaved = None;
        let data = open.calculator.save();
        if let Err(e) = self.storage.save(open.calculator.model.id, &data) {
            self.message = format!("Not saved: {e}");
            self.stale = true;
        }
    }

    /// Takes the finger position, or `None` while nothing touches the screen. Returns whether
    /// it changed something.
    pub fn touch(&mut self, at: Option<(i32, i32)>, canvas: &mut Canvas) -> bool {
        let changed = at.is_some() != self.touching;
        let began = at.is_some() && !self.touching;
        self.touching = at.is_some();
        if let Some(open) = &mut self.open {
            let result = match at {
                Some((_, y)) if began && y < BAR as i32 => {
                    self.close();
                    return changed;
                }
                Some((x, y)) if began => match open.layout.hit(x, y) {
                    Some(index) => open.release().and_then(|()| {
                        (open.held, open.hold, open.lifted) = (Some(index), HOLD, false);
                        open.unsaved = Some(AUTOSAVE);
                        let (key, rect) = &open.layout.keys[index];
                        canvas.press(*rect);
                        open.calculator.key(key.code, true)
                    }),
                    None => Ok(()),
                },
                Some(_) => Ok(()),
                None => {
                    open.lifted = true;
                    Ok(())
                }
            };
            self.stop_on(result);
        } else if let Some((_, y)) = at.filter(|_| began) {
            let index = (y - BAR as i32).div_euclid(ROW);
            if let Some(model) = usize::try_from(index).ok().and_then(|i| MODELS.get(i)) {
                let result = self.open(model);
                self.stop_on(result);
            }
        }
        changed
    }

    /// Runs the open calculator for this long, without drawing.
    pub fn run(&mut self, micros: u32) {
        if let Some(open) = &mut self.open {
            let mut result = open.calculator.run(micros);
            open.hold = open.hold.saturating_sub(micros);
            if open.lifted && open.hold == 0 && result.is_ok() {
                result = open.release();
            }
            let mut due = false;
            if let (Some(left), None, true) = (&mut open.unsaved, open.held, result.is_ok()) {
                *left = left.saturating_sub(micros);
                due = *left == 0;
            }
            self.stop_on(result);
            if due {
                self.save();
            }
        }
    }

    /// Runs the open calculator for this long, then draws what changed. Returns
    /// whether it drew something.
    pub fn tick(&mut self, micros: u32, canvas: &mut Canvas) -> bool {
        let mut drew = self.stale;
        self.run(micros);
        if core::mem::take(&mut self.stale) {
            drew = true;
            self.redraw(canvas);
            self.level_stale = true;
        }
        if core::mem::take(&mut self.level_stale) {
            drew = true;
            self.draw_battery(canvas);
        }
        if let Some(open) = &mut self.open {
            for index in core::mem::take(&mut open.raised) {
                if open.held != Some(index) {
                    canvas.skin(&open.layout, &open.skin, open.layout.keys[index].1);
                    // A key can touch the display.
                    (open.shown, open.stamp) = (Picture::default(), None);
                    drew = true;
                }
            }
            open.rest = open.rest.saturating_sub(micros);
            let due = open.rest == 0 || open.stamp.is_none();
            let stamp = due.then(|| open.calculator.stamp());
            if due && stamp != open.stamp {
                open.rest = REDRAW;
                let picture = open.calculator.picture();
                canvas.picture(&open.layout, &picture, &open.shown);
                open.stamp = stamp;
                open.shown = picture;
                drew = true;
            }
        }
        drew
    }

    fn stop_on(&mut self, result: Result<(), String>) {
        if let Err(e) = result {
            // A stopped calculator must not overwrite its last good save.
            self.open = None;
            self.message = e;
            self.stale = true;
        }
    }

    fn redraw(&mut self, canvas: &mut Canvas) {
        canvas.px.fill(NIGHT);
        let title = Rect { x: 20, ..TOP };
        let warning = Rect {
            x: 20,
            y: BAR as i32 - 18,
            h: 18,
            ..TOP
        };
        if let Some(open) = &mut self.open {
            canvas.text(title, "< Menu", 2, ACCENT);
            let name = open.calculator.model.name;
            let x = LEVEL.x - 10 - 10 * name.chars().count() as i32;
            canvas.text(Rect { x, ..TOP }, name, 1, LIGHT);
            canvas.skin(&open.layout, &open.skin, open.layout.skin);
            (open.shown, open.stamp) = (Picture::default(), None);
            if !self.message.is_empty() {
                canvas.text(warning, &self.message, 1, ALARM);
            }
            return;
        }
        if self.message.is_empty() {
            canvas.text(title, "Super Calculator", 2, ACCENT);
        } else {
            canvas.text(title, &self.message, 1, ALARM);
        }
        for (i, model) in MODELS.iter().enumerate() {
            let row = Self::row(i);
            if i % 2 == 0 {
                canvas.fill(row, STRIPE);
            }
            canvas.text(Rect { x: 20, ..row }, model.name, 2, LIGHT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::battery_percent;

    #[test]
    fn battery_levels() {
        for (mv, percent) in [(4200, 100), (4150, 100), (3700, 35), (3500, 10), (3200, 0)] {
            assert_eq!(battery_percent(mv), Some(percent), "{mv} mV");
        }
        assert_eq!(battery_percent(300), None);
        let all = (2500..4300).map(|mv| battery_percent(mv).unwrap());
        assert!(all.is_sorted());
    }
}
