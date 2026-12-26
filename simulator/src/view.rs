//! Fits the device screen into the window and finds the pixel under the mouse.

use ui::{HEIGHT, WIDTH};

/// Dark gray around the screen when the window has another shape.
const AROUND: u32 = 0x303030;

#[derive(Default)]
pub struct View {
    pub size: (usize, usize),
    pub out: Vec<u32>,
}

/// For each of `to` pixels, the pixels of `from` that it covers and how much of each.
fn shares(from: usize, to: usize) -> Vec<Vec<(usize, u32)>> {
    (0..to)
        .map(|i| {
            let (start, end) = (i * from, (i + 1) * from);
            (start / to..end.div_ceil(to))
                .map(|j| (j, (end.min((j + 1) * to) - start.max(j * to)) as u32))
                .collect()
        })
        .collect()
}

impl View {
    /// Left, top, width and height of the device screen in the window.
    fn place(&self) -> [usize; 4] {
        let (w, h) = self.size;
        let width = w.min(h * WIDTH / HEIGHT).max(1);
        let height = h.min(w * HEIGHT / WIDTH).max(1);
        [(w - width) / 2, (h - height) / 2, width, height]
    }

    /// The device pixel under a point of the window.
    pub fn point(&self, (x, y): (f32, f32)) -> Option<(i32, i32)> {
        if self.size.0 == 0 {
            return None;
        }
        let [left, top, w, h] = self.place();
        let (x, y) = (x as usize, y as usize);
        let x = x.checked_sub(left).filter(|&x| x < w)?;
        let y = y.checked_sub(top).filter(|&y| y < h)?;
        Some(((x * WIDTH / w) as i32, (y * HEIGHT / h) as i32))
    }

    pub fn show(&mut self, px: &[u16], size: (usize, usize), changed: bool) {
        if !changed && size == self.size {
            return;
        }
        self.size = size;
        self.out.clear();
        self.out.resize(size.0 * size.1, AROUND);
        let [left, top, w, h] = self.place();
        let columns = shares(WIDTH, w);
        for (y, rows) in shares(HEIGHT, h).iter().enumerate() {
            let line = &mut self.out[(top + y) * size.0 + left..][..w];
            for (out, columns) in line.iter_mut().zip(&columns) {
                let mut sum = [0; 3];
                for &(row, tall) in rows {
                    for &(column, wide) in columns {
                        let p = u32::from(px[row * WIDTH + column]);
                        for (s, v) in sum.iter_mut().zip([p >> 11, p >> 5 & 63, p & 31]) {
                            *s += v * tall * wide;
                        }
                    }
                }
                // The shares of one pixel add up to the size of the device screen.
                let all = (WIDTH * HEIGHT) as u64;
                let [r, g, b] = [(sum[0], 31), (sum[1], 63), (sum[2], 31)]
                    .map(|(s, top)| (u64::from(s) * 255 / (all * top)) as u32);
                *out = r << 16 | g << 8 | b;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_and_picture_agree_at_every_size() {
        // One white block; its middle in the window must lead back into it.
        let mut px = vec![0; WIDTH * HEIGHT];
        for y in 1000..1060 {
            px[y * WIDTH + 600..][..60].fill(0xffff);
        }
        for size in [
            (522, 928),
            (720, 1280),
            (900, 700),
            (300, 1000),
            (1440, 2560),
        ] {
            let mut view = View::default();
            view.show(&px, size, true);
            let white: Vec<_> = (0..size.0 * size.1)
                .filter(|&i| view.out[i] == 0xffffff)
                .map(|i| (i % size.0, i / size.0))
                .collect();
            let [first, last] = [white[0], white[white.len() - 1]];
            for (x, y) in [first, last] {
                let (x, y) = view.point((x as f32, y as f32)).unwrap();
                assert!(
                    (600..660).contains(&x) && (1000..1060).contains(&y),
                    "{size:?}"
                );
            }
            assert_eq!(view.out.len(), size.0 * size.1);
        }
        let mut tiny = View::default();
        tiny.show(&px, (1, 1), true);
        tiny.show(&px, (400, 100), true);
        assert_eq!(tiny.point((0., 50.)), None);
    }
}
