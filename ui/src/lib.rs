//! Everything on the 720 x 1280 touchscreen. The firmware and the PC tests run this same code.

#![no_std]

extern crate alloc;

mod draw;
pub mod flash;
mod layout;
mod shell;

pub use draw::{Canvas, Skin};
pub use flash::Flash;
pub use layout::{Layout, Rect, BAR, HEIGHT, WIDTH};
pub use shell::{battery_percent, Shell, Storage};
