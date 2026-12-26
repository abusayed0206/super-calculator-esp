//! The flash memory of the board, for `ui::Flash`.

use alloc::{boxed::Box, format, string::String};
use esp_hal::{
    flash::{Error, Flash},
    Blocking,
};
use ui::flash::Nor;

const WORDS: usize = 1024;

pub struct Chip {
    pub flash: Flash<'static, Blocking>,
    /// The flash driver only takes internal memory, not PSRAM.
    pub words: Box<[u32; WORDS]>,
}

fn at(address: u32) -> impl Fn(Error) -> String {
    move |e| format!("Flash memory at {address:#x}: {e:?}")
}

impl Nor for Chip {
    fn read(&mut self, mut address: u32, data: &mut [u8]) -> Result<(), String> {
        for part in data.chunks_mut(WORDS * 4) {
            let words = &mut self.words[..part.len().div_ceil(4)];
            self.flash.read(address, words).map_err(at(address))?;
            for (bytes, word) in part.chunks_mut(4).zip(words) {
                bytes.copy_from_slice(&word.to_le_bytes()[..bytes.len()]);
            }
            address += WORDS as u32 * 4;
        }
        Ok(())
    }

    fn erase(&mut self, address: u32, length: u32) -> Result<(), String> {
        // SAFETY: `ui::flash` only writes behind the program and its data.
        unsafe { self.flash.erase(address, address + length) }.map_err(at(address))
    }

    fn write(&mut self, mut address: u32, data: &[u8]) -> Result<(), String> {
        for part in data.chunks(WORDS * 4) {
            let (bytes, _) = part.as_chunks::<4>();
            for (word, bytes) in self.words.iter_mut().zip(bytes) {
                *word = u32::from_le_bytes(*bytes);
            }
            // SAFETY: as above.
            unsafe { self.flash.write(address, &self.words[..bytes.len()]) }
                .map_err(at(address))?;
            address += WORDS as u32 * 4;
        }
        Ok(())
    }
}
