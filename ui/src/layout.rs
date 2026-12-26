//! Where a skin, its display and its keys are on the screen.

use alloc::vec::Vec;
use calc_core::{Key, Model};

pub const WIDTH: usize = 720;
pub const HEIGHT: usize = 1280;
/// Height of the bar with the Back button, 7 mm on the real screen.
pub const BAR: usize = 56;
/// A finger may miss a key by this many pixels, 2.4 mm. The nearest key wins.
const REACH: i32 = 20;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    /// Squared distance of a point from the rectangle, 0 inside.
    fn distance(&self, x: i32, y: i32) -> i32 {
        let dx = (self.x - x).max(x - (self.x + self.w - 1)).max(0);
        let dy = (self.y - y).max(y - (self.y + self.h - 1)).max(0);
        dx * dx + dy * dy
    }

    pub fn center(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }
}

pub struct Layout {
    /// Wide calculators are turned a quarter clockwise, so the device is held sideways.
    pub turned: bool,
    pub skin: Rect,
    pub lcd: Rect,
    pub keys: Vec<(Key, Rect)>,
}

impl Layout {
    pub fn new(model: &Model) -> Self {
        let lcd = model.face().1;
        let [bx, by, w, h] = model.body();
        let turned = w > h;
        let (across, down) = if turned { (h, w) } else { (w, h) };
        let scale = (WIDTH as f32 / across).min((HEIGHT - BAR) as f32 / down);
        let left = (WIDTH as f32 - across * scale) / 2.0;
        let top = BAR as f32 + ((HEIGHT - BAR) as f32 - down * scale) / 2.0;
        let place = |[x, y, rw, rh]: [f32; 4]| {
            let (x, y) = (x - bx, y - by);
            let [x, y, rw, rh] = if turned {
                [h - y - rh, x, rh, rw]
            } else {
                [x, y, rw, rh]
            };
            let round = |v: f32| (v + 0.5) as i32;
            let (x0, y0) = (round(left + x * scale), round(top + y * scale));
            Rect {
                x: x0,
                y: y0,
                w: round(left + (x + rw) * scale) - x0,
                h: round(top + (y + rh) * scale) - y0,
            }
        };
        Self {
            turned,
            skin: place([bx, by, w, h]),
            lcd: place(lcd),
            keys: model
                .keys()
                .into_iter()
                .map(|k| {
                    let r = place(k.rect);
                    (k, r)
                })
                .collect(),
        }
    }

    /// The key under a finger, or the nearest one within reach.
    pub fn hit(&self, x: i32, y: i32) -> Option<usize> {
        let order = |r: &Rect| {
            let (cx, cy) = r.center();
            // Between equally near keys, the one with the nearer middle.
            (r.distance(x, y), (cx - x).pow(2) + (cy - y).pow(2))
        };
        let keys = self.keys.iter().enumerate();
        let (index, (_, rect)) = keys.min_by_key(|(_, (_, r))| order(r))?;
        (rect.distance(x, y) <= REACH * REACH).then_some(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use calc_core::MODELS;

    #[test]
    fn fingers_find_their_keys() {
        for model in &MODELS {
            let layout = Layout::new(model);
            let inside = |r: &Rect| {
                r.x >= 0
                    && r.y >= BAR as i32
                    && r.x + r.w <= WIDTH as i32
                    && r.y + r.h <= HEIGHT as i32
            };
            assert!(inside(&layout.skin) && inside(&layout.lcd), "{}", model.id);
            assert!(!layout.keys.is_empty(), "{}", model.id);
            for (i, (key, r)) in layout.keys.iter().enumerate() {
                let s = layout.skin;
                let on_skin =
                    r.x >= s.x && r.y >= s.y && r.x + r.w <= s.x + s.w && r.y + r.h <= s.y + s.h;
                assert!(inside(r) && on_skin, "{} {}", model.id, key.label);
                let (x, y) = r.center();
                let (dx, dy) = (r.w * 3 / 10, r.h * 3 / 10);
                for (x, y) in [
                    (x, y),
                    (x - dx, y - dy),
                    (x + dx, y - dy),
                    (x - dx, y + dy),
                    (x + dx, y + dy),
                ] {
                    let hit = layout.hit(x, y).map(|k| layout.keys[k].0.label);
                    assert_eq!(
                        layout.hit(x, y),
                        Some(i),
                        "{} {} {hit:?}",
                        model.id,
                        key.label
                    );
                }
            }
        }
    }

    /// Lists the keys that are narrower than the 7 mm that the guide asks for.
    #[test]
    fn narrow_keys() {
        for model in &MODELS {
            let layout = Layout::new(model);
            let width = |r: &Rect| if layout.turned { r.h } else { r.w };
            let all = layout.keys.len();
            let narrow: Vec<_> = layout.keys.iter().filter(|(_, r)| width(r) < 58).collect();
            let least = layout.keys.iter().map(|(_, r)| width(r)).min().unwrap();
            std::println!(
                "narrow {}: {} of {all}, narrowest {:.1} mm",
                model.id,
                narrow.len(),
                least as f32 / 8.2
            );
        }
    }
}
