//! Runs the handheld on a PC: its flash memory is in RAM and its screen goes to PNG files.

pub mod cases;
pub mod screen;

use calc_core::{rgb565, Model};
use image::{imageops, RgbImage, Rgba, RgbaImage};
use std::{
    fs,
    path::{Path, PathBuf},
};
use ui::{
    flash::{self, Nor},
    Flash, Layout, Skin, HEIGHT, WIDTH,
};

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

/// The ROM folder nearest to a program: `SUPERCALC_ROMS`, or `roms` or `super-calculator/roms`
/// next to or above it.
pub fn find_roms(home: &Path) -> PathBuf {
    std::env::var_os("SUPERCALC_ROMS")
        .map(PathBuf::from)
        .or_else(|| {
            home.ancestors()
                .flat_map(|d| [d.join("roms"), d.join("super-calculator/roms")])
                .find(|d| d.is_dir())
        })
        .unwrap_or_else(|| home.join("roms"))
}

/// ID, ROM and skin of a calculator, as `flash::pack` takes them.
pub fn files(model: &'static Model) -> Result<(&'static str, Vec<u8>, Vec<u8>), String> {
    let path = roms().join(model.id).join("guest.bin");
    let guest = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((model.id, guest, skin(model)?.to_bytes()))
}

/// The flash memory of the board, in the memory of the PC.
#[derive(Clone)]
pub struct Ram {
    pub bytes: Vec<u8>,
    /// Bytes that can still be written before the power fails.
    pub power: usize,
}

impl Ram {
    pub fn with(models: &'static [Model]) -> Result<Flash<Self>, String> {
        let files: Result<Vec<_>, _> = models.iter().map(files).collect();
        let mut bytes = vec![0xff; flash::END as usize];
        let pack = flash::pack(&files?)?;
        bytes[flash::PACK as usize..][..pack.len()].copy_from_slice(&pack);
        Ok(Flash(Self {
            bytes,
            power: usize::MAX,
        }))
    }
}

impl Nor for Ram {
    fn read(&mut self, at: u32, data: &mut [u8]) -> Result<(), String> {
        data.copy_from_slice(&self.bytes[at as usize..][..data.len()]);
        Ok(())
    }

    fn erase(&mut self, at: u32, length: u32) -> Result<(), String> {
        self.bytes[at as usize..][..length as usize].fill(0xff);
        Ok(())
    }

    fn write(&mut self, at: u32, data: &[u8]) -> Result<(), String> {
        let n = data.len().min(self.power);
        self.power -= n;
        self.bytes[at as usize..][..n].copy_from_slice(&data[..n]);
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
