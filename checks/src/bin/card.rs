//! Prepares the files for the memory card: `cargo run --release -p checks --bin card -- <folder>`

use calc_core::MODELS;
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), String> {
    let folder = PathBuf::from(env::args().nth(1).ok_or("Name the folder to write")?);
    for model in &MODELS {
        let to = folder.join(model.id);
        fs::create_dir_all(&to).map_err(|e| e.to_string())?;
        let guest = checks::roms().join(model.id).join("guest.bin");
        fs::copy(&guest, to.join("guest.bin")).map_err(|e| format!("{}: {e}", guest.display()))?;
        fs::write(to.join("skin.bin"), checks::skin(model)?.to_bytes())
            .map_err(|e| e.to_string())?;
        println!("{}", model.name);
    }
    Ok(())
}
