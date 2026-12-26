//! The 19 handheld calculators behind one interface.
//!
//! Nothing above this crate needs to know which emulator runs a calculator. Time is passed in,
//! so the same code runs on the ESP32-P4, on a PC and in the tests.

#![no_std]

extern crate alloc;

mod models;
pub mod saves;

use alloc::{boxed::Box, string::String, vec::Vec};
use core::time::Duration;
pub use ex_panel::Key;
pub use models::{Family, Model, MODELS};
use state::{Fresh, State};

/// Processor steps of the ClassWiz models per millisecond, as in the desktop app.
const WIZ_STEPS: u64 = 1250;
/// The ES PLUS models wake this often while they wait for a key.
const PLUS_WAIT: u64 = 540_000;
const PAPER: [u8; 3] = [198, 214, 190];
const INK: [u8; 3] = [24, 28, 24];

pub const fn rgb565([r, g, b]: [u8; 3]) -> u16 {
    (r as u16 >> 3) << 11 | (g as u16 >> 2) << 5 | b as u16 >> 3
}

/// Where the status symbols go.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum Status {
    #[default]
    None,
    /// In a strip above the display, one after another. Places from 16 on count from the right.
    Above,
    /// In the first dot row of the display, centered on their column.
    Inside,
}

/// What a calculator shows: the display, and status symbols that the skin draws above it.
#[derive(Clone, PartialEq, Default)]
pub struct Picture {
    pub w: usize,
    pub h: usize,
    /// RGB565, row by row.
    pub px: Vec<u16>,
    /// Symbols by their place in the status row.
    pub marks: Vec<(usize, &'static str)>,
    pub status: Status,
}

enum Machine {
    Wiz(Box<ex_machine::Machine>),
    Plus(Box<plus_machine::Machine>),
    Vintage(Box<vintage_machine::Machine>),
    Z80(Box<ti_z80_machine::Machine>),
    M68k(Box<ti_68k_machine::Machine>),
    Saturn(Box<saturn_machine::Machine>),
}

impl State for Machine {
    fn sync(&mut self, s: &mut state::Stream) {
        match self {
            Self::Wiz(m) => m.sync(s),
            Self::Plus(m) => m.sync(s),
            Self::Vintage(m) => m.sync(s),
            Self::Z80(m) => m.sync(s),
            Self::M68k(m) => m.sync(s),
            Self::Saturn(m) => m.sync(s),
        }
    }
}

pub struct Calculator {
    pub model: &'static Model,
    machine: Machine,
    fresh: Fresh,
    /// Microseconds since it was opened.
    now: u64,
    plus_wake: u64,
}

impl Calculator {
    /// Opens a calculator from its ROM image. The image is checked against its known hash.
    pub fn open(id: &str, guest: &[u8]) -> Result<Self, String> {
        let model = Model::find(id).ok_or("Unknown calculator")?;
        let mut machine = match model.family {
            Family::Wiz(kind) => {
                Machine::Wiz(Box::new(ex_machine::Machine::for_guest(kind, guest)?))
            }
            Family::Plus => Machine::Plus(Box::new(plus_machine::Machine::new(id, guest)?)),
            Family::Vintage => {
                Machine::Vintage(Box::new(vintage_machine::Machine::new(id, guest)?))
            }
            Family::Z80 => Machine::Z80(Box::new(ti_z80_machine::Machine::new(id, guest)?)),
            Family::M68k => Machine::M68k(Box::new(ti_68k_machine::Machine::new(id, guest)?)),
            Family::Saturn => Machine::Saturn(Box::new(saturn_machine::Machine::new(id, guest)?)),
        };
        let fresh = Fresh::of(&mut machine, guest);
        Ok(Self {
            model,
            machine,
            fresh,
            now: 0,
            plus_wake: PLUS_WAIT,
        })
    }

    pub fn key(&mut self, code: u16, down: bool) -> Result<(), String> {
        match &mut self.machine {
            Machine::Wiz(m) => m.key(code, down),
            // shortcut: a key runs until the ROM waits again, so a long calculation blocks;
            // run it in slices when the screen must stay alive meanwhile.
            Machine::Plus(m) if down => {
                self.plus_wake = self.now + PLUS_WAIT;
                let (a, b) = ex_panel::split(code);
                m.press(a, b)?;
            }
            Machine::Plus(_) => {}
            Machine::Vintage(m) => m.key(code, down),
            Machine::Z80(m) => m.key(code, down),
            Machine::M68k(m) => m.key(code, down),
            Machine::Saturn(m) => m.key(code, down),
        }
        Ok(())
    }

    /// Runs for this much calculator time.
    pub fn run(&mut self, micros: u32) -> Result<(), String> {
        let before = self.now;
        self.now += u64::from(micros);
        match &mut self.machine {
            Machine::Wiz(m) => {
                // Counted from the start, so that short runs lose no steps.
                let steps = self.now * WIZ_STEPS / 1000 - before * WIZ_STEPS / 1000;
                m.run_at(steps as usize, Duration::from_micros(self.now))?;
            }
            Machine::Plus(m) => {
                if self.now >= self.plus_wake {
                    self.plus_wake = self.now + PLUS_WAIT;
                    m.idle()?;
                }
            }
            Machine::Vintage(m) => m.run_micros(micros),
            Machine::Z80(m) => m.run_micros(micros),
            Machine::M68k(m) => m.run_micros(micros),
            Machine::Saturn(m) => m.run_micros(micros),
        }
        Ok(())
    }

    /// The display as text, on the models with digits instead of dots.
    pub fn text(&self) -> Option<String> {
        match &self.machine {
            Machine::Vintage(m) => Some(m.text()),
            _ => None,
        }
    }

    /// A number that changes whenever the picture does, much cheaper than the picture.
    pub fn stamp(&self) -> u32 {
        let hash = |h: u32, b: u8| (h ^ u32::from(b)).wrapping_mul(16_777_619);
        match &self.machine {
            Machine::Wiz(m) => {
                let marks = m.indicators().fold(0, |h, (place, _)| hash(h, place as u8));
                m.lcd().iter().fold(marks, |h, b| hash(h, *b))
            }
            Machine::Plus(m) => m.lcd().iter().fold(0, |h, b| hash(h, *b)),
            Machine::Vintage(m) => m.stamp(),
            Machine::Z80(m) => m.stamp(),
            Machine::M68k(m) => m.stamp(),
            Machine::Saturn(m) => m.stamp(),
        }
    }

    pub fn picture(&self) -> Picture {
        match &self.machine {
            Machine::Wiz(m) => {
                let lcd = m.lcd();
                if lcd.len() == 96 * 32 {
                    return segments(lcd, true);
                }
                Picture {
                    w: 192,
                    h: 64,
                    px: lcd.iter().map(|&v| shade(v)).collect(),
                    marks: m.indicators().collect(),
                    status: Status::Above,
                }
            }
            Machine::Plus(m) => {
                let packed = m.lcd();
                let dots: Vec<u8> = (0..96 * 32)
                    .map(|i| {
                        if packed[i / 8] & 0x80 >> (i % 8) != 0 {
                            255
                        } else {
                            0
                        }
                    })
                    .collect();
                segments(&dots, false)
            }
            // shortcut: these draw RGBA first; draw RGB565 directly if redraws are too slow.
            Machine::Vintage(m) => rgba(m.size(), &m.frame()),
            Machine::Z80(m) => {
                let colors = [[164, 176, 144], [28, 34, 40]];
                dots(m.size(), colors, |x, y| m.dot(x, y))
            }
            Machine::M68k(m) => {
                let colors = [[180, 196, 168], [28, 36, 28]];
                dots(m.lcd(), colors, |x, y| m.pixel(x, y))
            }
            Machine::Saturn(m) => rgba(m.size(), &m.frame()),
        }
    }

    pub fn save(&mut self) -> Vec<u8> {
        self.fresh.save(&mut self.machine)
    }

    /// Restores a save into a calculator that was just opened. Open it again after an error.
    pub fn load(&mut self, saved: &[u8]) -> Result<(), String> {
        self.fresh.load(&mut self.machine, saved)
    }
}

/// Color of an unlit dot on the Casio displays, which the status strip continues.
pub const fn paper() -> u16 {
    rgb565(PAPER)
}

pub const fn ink() -> u16 {
    rgb565(INK)
}

fn shade(level: u8) -> u16 {
    let mix = |i: usize| {
        let (paper, ink) = (u32::from(PAPER[i]), u32::from(INK[i]));
        ((paper * (255 - u32::from(level)) + ink * u32::from(level)) / 255) as u8
    };
    rgb565([mix(0), mix(1), mix(2)])
}

/// The 96 by 32 displays. Their first row holds the status symbols instead of dots.
fn segments(dots: &[u8], programmable: bool) -> Picture {
    let modes: &[(usize, &str)] = if programmable {
        &[
            (25, "SD"),
            (32, "REG"),
            (41, "FMLA"),
            (43, "PRGM"),
            (46, "ENG"),
        ]
    } else {
        &[(25, "STAT"), (32, "CMPLX"), (41, "MAT"), (47, "VCT")]
    };
    let marks = [(3, "S"), (5, "A"), (11, "M"), (14, "STO"), (17, "RCL")]
        .into_iter()
        .chain(modes.iter().copied())
        .chain([
            (58, "D"),
            (62, "R"),
            (67, "G"),
            (71, "FIX"),
            (74, "SCI"),
            (81, "Math"),
            (84, "↓"),
            (88, "↑"),
            (91, "Disp"),
        ])
        .filter(|&(bit, _)| dots[bit] != 0)
        .collect();
    let mut px: Vec<u16> = dots.iter().map(|&v| shade(v)).collect();
    px[..96].fill(shade(0));
    Picture {
        w: 96,
        h: 32,
        px,
        marks,
        status: Status::Inside,
    }
}

fn dots([w, h]: [usize; 2], colors: [[u8; 3]; 2], dark: impl Fn(usize, usize) -> bool) -> Picture {
    let colors = colors.map(rgb565);
    let places = (0..h).flat_map(|y| (0..w).map(move |x| (x, y)));
    Picture {
        w,
        h,
        px: places
            .map(|(x, y)| colors[usize::from(dark(x, y))])
            .collect(),
        ..Picture::default()
    }
}

fn rgba([w, h]: [usize; 2], frame: &[u8]) -> Picture {
    let px = frame
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&[r, g, b, _]| rgb565([r, g, b]))
        .collect();
    Picture {
        w,
        h,
        px,
        ..Picture::default()
    }
}
