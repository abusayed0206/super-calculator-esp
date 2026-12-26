//! Puts the ROMs and skins behind the program for the board, as one file to install:
//! `pack [firmware.bin] [handheld.bin]`. Without arguments, both are next to this program.

use calc_core::MODELS;
use std::{env, fs, path::PathBuf};
use ui::flash;

fn main() -> Result<(), String> {
    let program = env::current_exe().map_err(|e| e.to_string())?;
    let home = program.parent().ok_or("no program folder")?;
    let named = |n: usize, name: &str| env::args_os().nth(n).map_or(home.join(name), PathBuf::from);
    let (from, to) = (named(1, "firmware.bin"), named(2, "handheld.bin"));
    env::set_var("SUPERCALC_ROMS", checks::find_roms(home));
    println!("ROMs from {}", checks::roms().display());

    let mut image = fs::read(&from).map_err(|e| format!("{}: {e}", from.display()))?;
    // The rest of the file is empty. Leaving it out keeps the saves on the board.
    let program = image.iter().rposition(|b| *b != 0xff).map_or(0, |i| i + 1);
    if program > flash::PACK as usize {
        return Err(format!(
            "the program has {program} bytes, which is too much"
        ));
    }
    image.resize(flash::PACK as usize, 0xff);
    image[program..].fill(0xff);
    let files: Result<Vec<_>, _> = MODELS.iter().map(checks::files).collect();
    image.extend(flash::pack(&files?)?);
    fs::write(&to, &image).map_err(|e| format!("{}: {e}", to.display()))?;
    println!(
        "{} calculators, {:.1} MB: {}",
        MODELS.len(),
        image.len() as f32 / 1e6,
        to.display()
    );
    Ok(())
}
