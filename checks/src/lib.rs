//! Runs the handheld on a PC: its files come from a folder and its screen goes to PNG files.

pub mod cases;
pub mod screen;

use calc_core::{rgb565, saves, Model};
use image::{imageops, RgbImage, Rgba, RgbaImage};
use std::{fs, path::PathBuf};
use ui::{Layout, Skin, Storage, HEIGHT, WIDTH};

/// The folder with `<id>/guest.bin` and `<id>/face.png`: `SUPERCALC_ROMS`, or `roms` here.
pub fn roms() -> PathBuf {
    std::env::var_os("SUPERCALC_ROMS")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../roms")))
}

/// Paints the plain gray that surrounds some calculators in the color of the device.
fn clear_margin(face: &mut RgbaImage) {
    let gray = |p: &Rgba<u8>| p.0[..3].iter().all(|c| c.abs_diff(171) < 4);
    let (w, h) = face.dimensions();
    let mut open = vec![(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)];
    while let Some((x, y)) = open.pop() {
        if x < w && y < h && gray(face.get_pixel(x, y)) {
            face.put_pixel(x, y, Rgba([18, 20, 24, 255]));
            open.extend([
                (x + 1, y),
                (x.wrapping_sub(1), y),
                (x, y + 1),
                (x, y.wrapping_sub(1)),
            ]);
        }
    }
}

/// Scales and turns a skin picture to its place on the screen.
pub fn skin(model: &Model) -> Result<Skin, String> {
    let path = roms().join(model.id).join("face.png");
    let face = image::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    // Transparent corners show the dark background of the device.
    let mut face = face.into_rgba8();
    for px in face.pixels_mut() {
        let [r, g, b, a] = px.0.map(u32::from);
        let mix = |c: u32, back: u32| ((c * a + back * (255 - a)) / 255) as u8;
        px.0 = [mix(r, 18), mix(g, 20), mix(b, 24), 255];
    }
    clear_margin(&mut face);
    // Skin coordinates are pixels of the picture.
    let [x, y, w, h] = model.body().map(|v| v as u32);
    let mut face = imageops::crop_imm(&face, x, y, w, h).to_image();
    let layout = Layout::new(model);
    if layout.turned {
        face = imageops::rotate90(&face);
    }
    let (w, h) = (layout.skin.w as u32, layout.skin.h as u32);
    let face = imageops::resize(&face, w, h, imageops::FilterType::Triangle);
    Ok(Skin {
        w: w as usize,
        h: h as usize,
        px: face.pixels().map(|p| rgb565([p[0], p[1], p[2]])).collect(),
    })
}

/// Saves are kept in memory, in the two slots that the device writes in turn.
#[derive(Default)]
pub struct Folder {
    pub slots: [Option<Vec<u8>>; 2],
}

impl Folder {
    fn plan(&self) -> (Option<usize>, usize, u32) {
        saves::plan([self.slots[0].as_deref(), self.slots[1].as_deref()])
    }
}

impl Storage for Folder {
    fn guest(&mut self, id: &str) -> Result<Vec<u8>, String> {
        let path = roms().join(id).join("guest.bin");
        fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn skin(&mut self, id: &str) -> Result<Skin, String> {
        skin(Model::find(id).ok_or("unknown model")?)
    }

    fn load(&mut self, _: &str) -> Option<Vec<u8>> {
        let file = self.slots[self.plan().0?].as_deref()?;
        Some(saves::unpack(file)?.1.to_vec())
    }

    fn save(&mut self, _: &str, data: &[u8]) -> Result<(), String> {
        let (_, slot, sequence) = self.plan();
        self.slots[slot] = Some(saves::pack(sequence, data));
        Ok(())
    }
}

/// Writes the device screen to `target/screens`.
pub fn snapshot(name: &str, px: &[u16]) {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../target/screens");
    fs::create_dir_all(folder).unwrap();
    let wide = |v: u16, bits: u32| (u32::from(v) * 255 / ((1 << bits) - 1)) as u8;
    let bytes = px
        .iter()
        .flat_map(|&p| [wide(p >> 11, 5), wide(p >> 5 & 63, 6), wide(p & 31, 5)])
        .collect();
    RgbImage::from_raw(WIDTH as u32, HEIGHT as u32, bytes)
        .unwrap()
        .save(format!("{folder}/{name}.png"))
        .unwrap();
}
