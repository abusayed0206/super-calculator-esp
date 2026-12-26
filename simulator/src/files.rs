//! ROMs and skins from the ROM folder, and saves next to the program.

use calc_core::{saves, Model};
use std::{fs, path::PathBuf};
use ui::{Skin, Storage};

const SLOTS: [&str; 2] = ["a.sav", "b.sav"];

pub struct Files(pub PathBuf);

impl Files {
    fn slots(&self, id: &str) -> [Option<Vec<u8>>; 2] {
        SLOTS.map(|name| fs::read(self.0.join(id).join(name)).ok())
    }
}

impl Storage for Files {
    fn guest(&mut self, id: &str) -> Result<Vec<u8>, String> {
        let path = checks::roms().join(id).join("guest.bin");
        fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn skin(&mut self, id: &str) -> Result<Skin, String> {
        checks::skin(Model::find(id).ok_or("unknown model")?)
    }

    fn load(&mut self, id: &str) -> Option<Vec<u8>> {
        let slots = self.slots(id);
        let (newest, ..) = saves::plan([slots[0].as_deref(), slots[1].as_deref()]);
        Some(saves::unpack(slots[newest?].as_deref()?)?.1.to_vec())
    }

    fn save(&mut self, id: &str, data: &[u8]) -> Result<(), String> {
        let slots = self.slots(id);
        let (_, next, sequence) = saves::plan([slots[0].as_deref(), slots[1].as_deref()]);
        let folder = self.0.join(id);
        fs::create_dir_all(&folder)
            .and_then(|()| fs::write(folder.join(SLOTS[next]), saves::pack(sequence, data)))
            .map_err(|e| format!("{}: {e}", folder.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_save_falls_back_to_the_one_before() {
        let folder = std::env::temp_dir().join(format!("simulator-{}", std::process::id()));
        let mut files = Files(folder.clone());
        assert_eq!(files.load("x"), None);
        for data in [b"one", b"two", b"six"] {
            files.save("x", data).unwrap();
            assert_eq!(files.load("x").unwrap(), data);
        }
        // The third save went back to the first slot.
        fs::write(folder.join("x/a.sav"), b"cut").unwrap();
        assert_eq!(files.load("x").unwrap(), b"two");
        fs::remove_dir_all(folder).unwrap();
    }
}
