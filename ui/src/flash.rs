//! Calculators and saves in the board's own flash memory, so that it needs no memory card.
//!
//! | From | Contents |
//! |---|---|
//! | 0 | The program, which `tools/ci.sh` builds |
//! | `PACK` | ROMs and skins, compressed. The PC program `pack` adds them |
//! | `SAVES` | Two slots per calculator, compressed. Installing a new program keeps them |

use crate::{Skin, Storage};
use alloc::{format, string::String, vec, vec::Vec};
use calc_core::{saves, MODELS};
use miniz_oxide::{deflate::compress_to_vec_zlib, inflate::decompress_slice_iter_to_slice};

pub const PACK: u32 = 0x21_0000;
pub const SAVES: u32 = 0x89_0000;
/// The program is marked as made for 16 MB, and the start-up code goes by that.
pub const END: u32 = 0x100_0000;
/// Flash is erased in blocks of this size.
const SECTOR: u32 = 4096;
const MAGIC: &[u8; 8] = b"SCPACK1\n";
/// A name and six numbers: place, packed size and size of the ROM, then of the skin.
const ENTRY: usize = 32 + 6 * 4;
/// The largest file is the 4 MB image of the TI-89 Titanium.
const LARGEST: u32 = 8 << 20;

/// Flash memory. Every address and the length of every write is a multiple of 4.
pub trait Nor {
    fn read(&mut self, at: u32, data: &mut [u8]) -> Result<(), String>;
    /// Erases whole sectors.
    fn erase(&mut self, at: u32, length: u32) -> Result<(), String>;
    /// Writes to erased memory.
    fn write(&mut self, at: u32, data: &[u8]) -> Result<(), String>;
}

pub struct Flash<N>(pub N);

/// The contents of `PACK`, from the ID, ROM and skin file of each calculator.
pub fn pack(files: &[(&str, Vec<u8>, Vec<u8>)]) -> Result<Vec<u8>, String> {
    let mut head = MAGIC.to_vec();
    head.extend((files.len() as u32).to_le_bytes());
    let mut body = Vec::new();
    let start = PACK as usize + head.len() + files.len() * ENTRY;
    for (id, guest, skin) in files {
        let mut name = [0; 32];
        name[..id.len()].copy_from_slice(id.as_bytes());
        head.extend(name);
        for file in [guest, skin] {
            let packed = compress_to_vec_zlib(file, 9);
            for number in [start + body.len(), packed.len(), file.len()] {
                head.extend((number as u32).to_le_bytes());
            }
            body.extend(packed);
            body.resize(body.len().next_multiple_of(4), 0);
        }
    }
    head.extend(body);
    if head.len() > (SAVES - PACK) as usize {
        return Err(format!("{} bytes do not fit", head.len()));
    }
    Ok(head)
}

fn numbers<const N: usize>(bytes: &[u8]) -> [u32; N] {
    let (words, _) = bytes.as_chunks::<4>();
    core::array::from_fn(|i| u32::from_le_bytes(words[i]))
}

fn unpack(packed: &[u8], size: u32) -> Result<Vec<u8>, String> {
    if size > LARGEST {
        return Err("too large".into());
    }
    let mut out = vec![0; size as usize];
    match decompress_slice_iter_to_slice(&mut out, core::iter::once(packed), true, false) {
        Ok(n) if n == out.len() => Ok(out),
        _ => Err("damaged".into()),
    }
}

/// Bytes of one save slot. The graphing calculators keep programs in large memories.
fn room(id: &str) -> u32 {
    match id {
        "ti-89-titanium" => 1 << 20,
        "hp-49g" => 768 << 10,
        "ti-84-plus" => 512 << 10,
        "hp-48gx" => 256 << 10,
        _ => 64 << 10,
    }
}

/// Address of the first of the two slots.
fn slots(id: &str) -> u32 {
    let before = MODELS.iter().take_while(|m| m.id != id);
    SAVES + before.map(|m| 2 * room(m.id)).sum::<u32>()
}

impl<N: Nor> Flash<N> {
    fn file(&mut self, id: &str, which: usize) -> Result<Vec<u8>, String> {
        let mut head = [0; 12];
        self.0.read(PACK, &mut head)?;
        let count = numbers::<1>(&head[8..])[0];
        if !head.starts_with(MAGIC) || count > 100 {
            return Err("No calculators. Install them from the PC".into());
        }
        let mut list = vec![0; count as usize * ENTRY];
        self.0.read(PACK + 12, &mut list)?;
        let entry = list
            .chunks(ENTRY)
            .find(|e| e.split(|b| *b == 0).next() == Some(id.as_bytes()))
            .ok_or_else(|| format!("{id} is not installed"))?;
        let [at, packed, size] = numbers(&entry[32 + which * 12..]);
        if at < PACK || packed > SAVES - PACK || at > SAVES - packed {
            return Err(format!("{id}: damaged list"));
        }
        let mut data = vec![0; packed as usize];
        self.0.read(at, &mut data)?;
        unpack(&data, size).map_err(|e| format!("{id}: {e}"))
    }

    /// The contents of a slot, unless it is empty.
    fn slot(&mut self, id: &str, n: u32) -> Option<Vec<u8>> {
        let at = slots(id) + n * room(id);
        let mut length = [0; 4];
        self.0.read(at, &mut length).ok()?;
        let [length] = numbers(&length);
        if length > room(id) - 4 {
            return None;
        }
        let mut data = vec![0; length as usize];
        self.0.read(at + 4, &mut data).ok()?;
        Some(data)
    }
}

impl<N: Nor> Storage for Flash<N> {
    fn guest(&mut self, id: &str) -> Result<Vec<u8>, String> {
        self.file(id, 0)
    }

    fn skin(&mut self, id: &str) -> Result<Skin, String> {
        let file = self.file(id, 1)?;
        Skin::from_bytes(&file).ok_or_else(|| format!("{id}: damaged skin"))
    }

    fn load(&mut self, id: &str) -> Option<Vec<u8>> {
        let slots = [self.slot(id, 0), self.slot(id, 1)];
        let (newest, ..) = saves::plan([slots[0].as_deref(), slots[1].as_deref()]);
        let (_, data) = saves::unpack(slots[newest?].as_deref()?)?;
        let (size, packed) = data.split_first_chunk::<4>()?;
        unpack(packed, u32::from_le_bytes(*size)).ok()
    }

    fn save(&mut self, id: &str, data: &[u8]) -> Result<(), String> {
        let (_, next, sequence) = {
            let old = [self.slot(id, 0), self.slot(id, 1)];
            saves::plan([old[0].as_deref(), old[1].as_deref()])
        };
        let mut body = (data.len() as u32).to_le_bytes().to_vec();
        body.extend(compress_to_vec_zlib(data, 1));
        let packed = saves::pack(sequence, &body);
        let mut file = (packed.len() as u32).to_le_bytes().to_vec();
        file.extend(packed);
        file.resize(file.len().next_multiple_of(4), 0xff);
        let length = file.len() as u32;
        if length > room(id) {
            return Err(format!("{} KB is too much", length >> 10));
        }
        let at = slots(id) + next as u32 * room(id);
        self.0.erase(at, length.next_multiple_of(SECTOR))?;
        self.0.write(at, &file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Memory that behaves like flash: writing only clears bits.
    struct Ram(Vec<u8>);
    impl Nor for Ram {
        fn read(&mut self, at: u32, data: &mut [u8]) -> Result<(), String> {
            assert!(at.is_multiple_of(4));
            data.copy_from_slice(&self.0[at as usize..][..data.len()]);
            Ok(())
        }
        fn erase(&mut self, at: u32, length: u32) -> Result<(), String> {
            assert!(at.is_multiple_of(SECTOR) && length.is_multiple_of(SECTOR));
            self.0[at as usize..][..length as usize].fill(0xff);
            Ok(())
        }
        fn write(&mut self, at: u32, data: &[u8]) -> Result<(), String> {
            assert!(at.is_multiple_of(4) && data.len().is_multiple_of(4));
            for (old, new) in self.0[at as usize..].iter_mut().zip(data) {
                *old &= new;
            }
            Ok(())
        }
    }

    #[test]
    fn slots_fit_and_do_not_touch() {
        let mut end = SAVES;
        for model in &MODELS {
            assert_eq!(slots(model.id), end);
            assert!(model.id.len() < 32 && room(model.id).is_multiple_of(SECTOR));
            end += 2 * room(model.id);
        }
        assert!(end <= END, "{end:x}");
    }

    #[test]
    fn files_and_saves_come_back() {
        let mut flash = Flash(Ram(vec![0xff; END as usize]));
        let [a, b] = [MODELS[0].id, MODELS[18].id];
        assert!(flash.guest(a).unwrap_err().starts_with("No calculators"));
        let skin = Skin {
            w: 2,
            h: 1,
            px: vec![5, 6],
        };
        let files = [
            (a, vec![1; 9999], skin.to_bytes()),
            (b, vec![2, 3], skin.to_bytes()),
        ];
        flash.0.write(PACK, &pack(&files).unwrap()).unwrap();
        assert_eq!(flash.guest(a).unwrap(), [1; 9999]);
        assert_eq!(flash.guest(b).unwrap(), [2, 3]);
        assert_eq!(flash.skin(b).unwrap().px, [5, 6]);
        assert!(flash.guest(MODELS[1].id).is_err());

        assert_eq!(flash.load(a), None);
        for data in [&b"one"[..], b"two", b"", b"four"] {
            flash.save(a, data).unwrap();
            assert_eq!(flash.load(a).unwrap(), data);
        }
        assert_eq!(flash.load(b), None);
        // The fourth save is in the second slot. Losing power while writing it leaves the third.
        flash.0 .0[(slots(a) + room(a) + 20) as usize] = 0;
        assert_eq!(flash.load(a).unwrap(), b"");
        // Random bytes do not get smaller.
        let mut x = 1u32;
        let noise: Vec<u8> = (0..80_000)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                x as u8
            })
            .collect();
        assert!(flash.save(a, &noise).is_err());
        assert_eq!(flash.load(a).unwrap(), b"");
    }
}
