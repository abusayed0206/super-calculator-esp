//! Everything on the 720 x 1280 touchscreen. The firmware and the PC tests run this same code.

#![no_std]

extern crate alloc;

mod draw;
mod layout;
mod shell;

pub use draw::{Canvas, Skin};
pub use layout::{Layout, Rect, BAR, HEIGHT, WIDTH};
pub use shell::{Shell, Storage};
