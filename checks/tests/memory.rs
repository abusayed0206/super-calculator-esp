//! The device has 32 MB, less the screen. Opening every calculator again and again must fit.
//! In a file of its own, because the limit counts the whole program.

use calc_core::{Model, MODELS};
use cap::Cap;
use std::{alloc::System, collections::HashMap};
use ui::{Canvas, Shell, Skin, Storage, HEIGHT, WIDTH};

#[global_allocator]
static MEMORY: Cap<System> = Cap::new(System, usize::MAX);

const LIMIT: usize = 26 << 20;

/// Files as the card holds them, so that reading them costs what it costs on the device.
struct Card {
    files: HashMap<&'static str, (Vec<u8>, Vec<u8>)>,
    saves: HashMap<&'static str, Vec<u8>>,
}

impl Storage for Card {
    fn guest(&mut self, id: &str) -> Result<Vec<u8>, String> {
        Ok(self.files[id].0.clone())
    }
    fn skin(&mut self, id: &str) -> Result<Skin, String> {
        Skin::from_bytes(&self.files[id].1).ok_or_else(|| "damaged".into())
    }
    fn load(&mut self, id: &str) -> Option<Vec<u8>> {
        self.saves.get(id).cloned()
    }
    fn save(&mut self, id: &str, data: &[u8]) -> Result<(), String> {
        let id = Model::find(id).ok_or("unknown model")?.id;
        self.saves.insert(id, data.to_vec());
        Ok(())
    }
}

#[test]
#[ignore = "needs the ROM folder"]
fn opening_all_100_times_fits_in_memory() {
    let file = |m: &'static Model| {
        let guest = std::fs::read(checks::roms().join(m.id).join("guest.bin")).unwrap();
        (m.id, (guest, checks::skin(m).unwrap().to_bytes()))
    };
    let mut shell = Shell::new(Card {
        files: MODELS.iter().map(file).collect(),
        saves: HashMap::new(),
    });
    let mut px = vec![0; WIDTH * HEIGHT];
    let mut canvas = Canvas { px: &mut px };
    // The files stand for the card, so they do not count. Passing the limit ends the program.
    MEMORY.set_limit(MEMORY.allocated() + LIMIT).unwrap();
    let mut after = [0; 100];
    for used in &mut after {
        for model in &MODELS {
            shell.open(model).unwrap();
            for _ in 0..5 {
                shell.tick(20_000, &mut canvas);
            }
            assert!(shell.calculator().is_some(), "{}", shell.message());
        }
        shell.close();
        assert_eq!(shell.message(), "");
        // Saves are on the card. They grow while a calculator still fills its memory.
        *used = MEMORY.allocated() - shell.storage.saves.values().map(Vec::len).sum::<usize>();
    }
    // Later rounds must not keep more than the early ones.
    assert!(after[99] <= after[9], "{} to {}", after[9], after[99]);
}
