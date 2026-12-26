//! Drawing into one RGB565 frame buffer.

use crate::layout::{Layout, Rect, HEIGHT, WIDTH};
use alloc::vec::Vec;
use calc_core::{ink, paper, Picture, Status};
use embedded_graphics::{
    mono_font::{
        iso_8859_1::{FONT_10X20, FONT_5X8, FONT_6X13_BOLD},
        MonoFont, MonoTextStyle,
    },
    pixelcolor::{raw::RawU16, Rgb565},
    prelude::*,
    primitives::{Circle, Line, PrimitiveStyle, Triangle},
    text::{Alignment, Baseline, Text, TextStyleBuilder},
};

/// A skin that already has its size and direction on the screen.
pub struct Skin {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u16>,
}

impl Skin {
    /// The file on the memory card: width, height and pixels, all as little-endian `u16`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let size = [self.w as u16, self.h as u16];
        let numbers = size.iter().chain(&self.px);
        numbers.flat_map(|n| n.to_le_bytes()).collect()
    }

    pub fn from_bytes(file: &[u8]) -> Option<Self> {
        let (numbers, rest) = file.as_chunks::<2>();
        let [w, h, px @ ..] = numbers else {
            return None;
        };
        let (w, h) = (u16::from_le_bytes(*w), u16::from_le_bytes(*h));
        let (w, h) = (usize::from(w), usize::from(h));
        let px: Vec<u16> = px.iter().map(|n| u16::from_le_bytes(*n)).collect();
        (rest.is_empty() && px.len() == w * h).then_some(Self { w, h, px })
    }
}

pub struct Canvas<'a> {
    /// `WIDTH` * `HEIGHT` pixels.
    pub px: &'a mut [u16],
}

/// A part of the canvas for text and symbols, drawn larger and turned with the skin.
struct Pen<'a, 'b> {
    canvas: &'a mut Canvas<'b>,
    rect: Rect,
    turned: bool,
    zoom: i32,
}

impl OriginDimensions for Pen<'_, '_> {
    fn size(&self) -> Size {
        let (w, h) = if self.turned {
            (self.rect.h, self.rect.w)
        } else {
            (self.rect.w, self.rect.h)
        };
        Size::new((w / self.zoom) as u32, (h / self.zoom) as u32)
    }
}

impl DrawTarget for Pen<'_, '_> {
    type Color = Rgb565;
    type Error = core::convert::Infallible;

    fn draw_iter<I: IntoIterator<Item = Pixel<Rgb565>>>(
        &mut self,
        pixels: I,
    ) -> Result<(), Self::Error> {
        for Pixel(at, color) in pixels {
            let color = RawU16::from(color).into_inner();
            for i in 0..self.zoom * self.zoom {
                let (x, y) = (
                    at.x * self.zoom + i % self.zoom,
                    at.y * self.zoom + i / self.zoom,
                );
                let (x, y) = if self.turned {
                    (self.rect.w - 1 - y, x)
                } else {
                    (x, y)
                };
                if (0..self.rect.w).contains(&x) && (0..self.rect.h).contains(&y) {
                    self.canvas.set(self.rect.x + x, self.rect.y + y, color);
                }
            }
        }
        Ok(())
    }
}

fn color(px: u16) -> Rgb565 {
    Rgb565::from(RawU16::new(px))
}

impl<'b> Canvas<'b> {
    fn set(&mut self, x: i32, y: i32, color: u16) {
        if (0..WIDTH as i32).contains(&x) && (0..HEIGHT as i32).contains(&y) {
            self.px[y as usize * WIDTH + x as usize] = color;
        }
    }

    pub fn fill(&mut self, r: Rect, color: u16) {
        let (x0, x1) = (
            r.x.clamp(0, WIDTH as i32),
            (r.x + r.w).clamp(0, WIDTH as i32),
        );
        for y in r.y.max(0)..(r.y + r.h).min(HEIGHT as i32) {
            let row = y as usize * WIDTH;
            self.px[row + x0 as usize..row + x1 as usize].fill(color);
        }
    }

    pub fn text(&mut self, r: Rect, text: &str, zoom: i32, color_: u16) {
        self.write(r, false, &FONT_10X20, zoom, Alignment::Left, text, color_);
    }

    #[allow(clippy::too_many_arguments)]
    fn write(
        &mut self,
        rect: Rect,
        turned: bool,
        font: &MonoFont,
        zoom: i32,
        alignment: Alignment,
        text: &str,
        ink: u16,
    ) {
        let mut pen = Pen {
            canvas: self,
            rect,
            turned,
            zoom,
        };
        let size = pen.size();
        let x = match alignment {
            Alignment::Left => 0,
            _ => size.width as i32 / 2,
        };
        let style = TextStyleBuilder::new()
            .alignment(alignment)
            .baseline(Baseline::Middle)
            .build();
        let at = Point::new(x, size.height as i32 / 2);
        let look = MonoTextStyle::new(font, color(ink));
        let _ = Text::with_text_style(text, at, look, style).draw(&mut pen);
    }

    /// Copies a part of the skin to its place.
    pub fn skin(&mut self, layout: &Layout, skin: &Skin, part: Rect) {
        let s = layout.skin;
        for y in part.y.max(s.y)..(part.y + part.h).min(s.y + s.h) {
            let x0 = part.x.max(s.x);
            let x1 = (part.x + part.w).min(s.x + s.w).max(x0);
            let from = (y - s.y) as usize * skin.w + (x0 - s.x) as usize;
            let to = y as usize * WIDTH + x0 as usize;
            let n = (x1 - x0) as usize;
            self.px[to..to + n].copy_from_slice(&skin.px[from..from + n]);
        }
    }

    /// Marks a held key by brightening it.
    pub fn press(&mut self, r: Rect) {
        for y in r.y.max(0)..(r.y + r.h).min(HEIGHT as i32) {
            for x in r.x.max(0)..(r.x + r.w).min(WIDTH as i32) {
                let px = &mut self.px[y as usize * WIDTH + x as usize];
                // Half way to white, on all three colors at once.
                *px = ((*px >> 1) & 0x7bef) + 0x7bef;
            }
        }
    }

    /// Draws the display. Rows that look as in `old` keep their pixels.
    pub fn picture(&mut self, layout: &Layout, picture: &Picture, old: &Picture) {
        let lcd = layout.lcd;
        let mut dots = lcd;
        let mut first_row = 0;
        if picture.status == Status::Inside {
            // The symbols get a ninth of the display; the other 31 dot rows fill the rest.
            first_row = 1;
            let strip = lcd.h * 11 / 100;
            (dots.y, dots.h) = (lcd.y + strip, lcd.h - strip);
            let bar = Rect { h: strip, ..lcd };
            self.fill(bar, paper());
            for &(column, mark) in &picture.marks {
                let center = lcd.x + lcd.w * column as i32 / picture.w as i32;
                self.mark(
                    Rect {
                        x: center - 24,
                        w: 48,
                        ..bar
                    },
                    mark,
                    true,
                );
            }
        }
        self.dots(dots, layout.turned, picture, old, first_row);
        if picture.status == Status::Above {
            let h = lcd.w * 45 / 1000;
            let bar = Rect {
                y: lcd.y - h,
                h,
                ..lcd
            };
            self.fill(bar, paper());
            let mut x = bar.x + h / 4;
            for &(place, mark) in &picture.marks {
                if place >= 16 {
                    x = bar.x + bar.w - h * (23 - place as i32);
                }
                x += self.mark(Rect { x, w: 48, ..bar }, mark, false) + h * 2 / 5;
            }
        }
    }

    /// Scales the display. Each screen pixel mixes nine samples, so that all dots look alike
    /// although they do not cover a whole number of pixels.
    fn dots(&mut self, r: Rect, turned: bool, picture: &Picture, old: &Picture, first_row: usize) {
        let (across, down) = if turned { (r.h, r.w) } else { (r.w, r.h) };
        let rows = picture.h - first_row;
        let sample =
            |at: i32, length: i32, dots: usize| (at as usize * dots) / (length as usize * 3);
        let columns: Vec<usize> = (0..across * 3)
            .map(|i| sample(i, across, picture.w))
            .collect();
        let row = |y: usize| &picture.px[y * picture.w..][..picture.w];
        // The first of the equal rows above each row, itself included, and whether it is new.
        let known = old.px.len() == picture.px.len();
        let mut like: Vec<usize> = Vec::with_capacity(picture.h);
        for y in 0..picture.h {
            let same = y > 0 && row(y) == row(y - 1);
            like.push(if same { like[y - 1] } else { y });
        }
        let new: Vec<bool> = (0..picture.h)
            .map(|y| !known || old.px[y * picture.w..][..picture.w] != *row(y))
            .collect();
        let mut drawn = [usize::MAX; 3];
        let mut line = alloc::vec![0u16; across as usize];
        for dy in 0..down {
            let from: [usize; 3] =
                core::array::from_fn(|i| first_row + sample(dy * 3 + i as i32, down, rows));
            if !from.iter().any(|&y| new[y]) {
                continue;
            }
            let lines = from.map(|y| like[y]);
            if lines != drawn {
                drawn = lines;
                mix(&mut line, &columns, lines.map(row));
            }
            if turned {
                for (dx, px) in line.iter().enumerate() {
                    self.set(r.x + r.w - 1 - dy, r.y + dx as i32, *px);
                }
            } else {
                let at = (r.y + dy) as usize * WIDTH + r.x as usize;
                self.px[at..at + line.len()].copy_from_slice(&line);
            }
        }
    }

    /// Draws a status symbol and returns its width.
    fn mark(&mut self, r: Rect, mark: &str, centered: bool) -> i32 {
        let side = r.h * 7 / 10;
        let left = if centered { (r.w - side) / 2 } else { 0 };
        let top = (r.h - side) / 2;
        let (right, bottom) = (left + side, top + side);
        let (cx, cy) = (left + side / 2, top + side / 2);
        let mut pen = Pen {
            canvas: self,
            rect: r,
            turned: false,
            zoom: 1,
        };
        let solid = PrimitiveStyle::with_fill(color(ink()));
        let thin = PrimitiveStyle::with_stroke(color(ink()), 2);
        let p = Point::new;
        let mut triangle = |a, b, c| {
            let _ = Triangle::new(a, b, c).into_styled(solid).draw(&mut pen);
        };
        match mark {
            "▲" => triangle(p(left, bottom), p(cx, top), p(right, bottom)),
            "▼" => triangle(p(left, top), p(right, top), p(cx, bottom)),
            "◀" => triangle(p(right, top), p(right, bottom), p(left, cy)),
            "▶" => triangle(p(left, top), p(right, cy), p(left, bottom)),
            "↑" | "↓" | "∠" | "Ⅱ" => {
                let wing = side * 2 / 5;
                let lines: &[(Point, Point)] = &match mark {
                    "↑" => [
                        (p(cx, bottom), p(cx, top)),
                        (p(cx, top), p(cx - wing, top + wing)),
                        (p(cx, top), p(cx + wing, top + wing)),
                    ],
                    "↓" => [
                        (p(cx, top), p(cx, bottom)),
                        (p(cx, bottom), p(cx - wing, bottom - wing)),
                        (p(cx, bottom), p(cx + wing, bottom - wing)),
                    ],
                    "∠" => [
                        (p(right, top), p(left, bottom)),
                        (p(left, bottom), p(right, bottom)),
                        (p(left, bottom), p(right, bottom)),
                    ],
                    _ => [
                        (
                            p(left + side * 3 / 10, top),
                            p(left + side * 3 / 10, bottom),
                        ),
                        (
                            p(left + side * 7 / 10, top),
                            p(left + side * 7 / 10, bottom),
                        ),
                        (
                            p(left + side * 7 / 10, top),
                            p(left + side * 7 / 10, bottom),
                        ),
                    ],
                };
                for &(a, b) in lines {
                    let _ = Line::new(a, b).into_styled(thin).draw(&mut pen);
                }
            }
            "☀" => {
                let sun = Circle::with_center(p(cx, cy), (side * 7 / 10) as u32);
                let _ = sun.into_styled(solid).draw(&mut pen);
            }
            text => {
                let font = if r.h >= 13 {
                    &FONT_6X13_BOLD
                } else {
                    &FONT_5X8
                };
                let align = if centered {
                    Alignment::Center
                } else {
                    Alignment::Left
                };
                self.write(r, false, font, 1, align, text, ink());
                return text.chars().count() as i32 * font.character_size.width as i32;
            }
        }
        side
    }
}

/// One screen line from the three display rows it covers.
fn mix(line: &mut [u16], columns: &[usize], rows: [&[u16]; 3]) {
    let one_row = core::ptr::eq(rows[0], rows[2]);
    for (px, column) in line.iter_mut().zip(columns.as_chunks::<3>().0) {
        let first = rows[0][column[0]];
        if one_row && column[0] == column[2] {
            *px = first;
            continue;
        }
        let (mut red, mut green, mut blue) = (0u32, 0u32, 0u32);
        for row in rows {
            for &c in column {
                let px = u32::from(row[c]);
                red += px >> 11;
                green += (px >> 5) & 63;
                blue += px & 31;
            }
        }
        *px = (((red / 9) << 11) | ((green / 9) << 5) | (blue / 9)) as u16;
    }
}
