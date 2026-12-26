//! Pictures of a calculator display, reduced to ink and paper.

use calc_core::Picture;

#[derive(Clone, PartialEq)]
pub struct Screen {
    w: usize,
    h: usize,
    ink: Vec<bool>,
}

impl Screen {
    pub fn new(picture: &Picture) -> Self {
        // The most common color is the paper.
        let mut counts = std::collections::HashMap::new();
        for px in &picture.px {
            *counts.entry(px).or_insert(0) += 1;
        }
        let paper = counts.into_iter().max_by_key(|c| c.1).map(|c| c.0);
        Self {
            w: picture.w,
            h: picture.h,
            ink: picture.px.iter().map(|px| Some(px) != paper).collect(),
        }
    }

    /// Number of dark dots.
    pub fn ink(&self) -> usize {
        self.ink.iter().filter(|&&dot| dot).count()
    }

    fn at(&self, x: usize, y: usize) -> bool {
        self.ink.get(y * self.w + x).copied().unwrap_or(false)
    }

    fn crop(&self, [x0, y0, x1, y1]: [usize; 4]) -> Self {
        Self {
            w: x1 - x0,
            h: y1 - y0,
            ink: (y0..y1)
                .flat_map(|y| (x0..x1).map(move |x| self.at(x, y)))
                .collect(),
        }
    }

    fn window(&self, part: [f32; 4]) -> Self {
        let side = |size: usize, f: f32| (size as f32 * f).round() as usize;
        self.crop([
            side(self.w, part[0]),
            side(self.h, part[1]),
            side(self.w, part[2]),
            side(self.h, part[3]),
        ])
    }

    /// The lowest right-aligned group of dots, which is where every model puts its answer.
    pub fn answer(&self, window: [f32; 4]) -> Option<Self> {
        let s = self.window(window);
        let row = |y: usize| (s.w * 17 / 20..s.w).any(|x| s.at(x, y));
        let bottom = (0..s.h).rev().find(|&y| row(y))?;
        // A fraction bar has a blank row on each side.
        let gap = (s.h / 60).max(2);
        let mut top = bottom;
        while let Some(y) = (top.saturating_sub(gap)..top).find(|&y| row(y)) {
            top = y;
        }
        let column = |x: usize| (top..=bottom).any(|y| s.at(x, y));
        let right = (0..s.w).rev().find(|&x| column(x))?;
        let mut left = right;
        while let Some(x) = (left.saturating_sub(s.w / 10)..left).find(|&x| column(x)) {
            left = x;
        }
        Some(s.crop([left, top, right + 1, bottom + 1]))
    }

    /// Whether the dots away from the axes mirror each other left to right.
    pub fn is_mirrored(&self, window: [f32; 4]) -> Result<(), String> {
        let s = self.window(window);
        let column = |x: usize| (0..s.h).filter(|&y| s.at(x, y)).count();
        let row = |y: usize| (0..s.w).filter(|&x| s.at(x, y)).count();
        let axis = (0..s.w).max_by_key(|&x| column(x)).unwrap();
        let ground = (0..s.h).max_by_key(|&y| row(y)).unwrap();
        if column(axis) < s.h / 2 || row(ground) < s.w / 2 {
            return Err("no axes on the plot".into());
        }
        let margin = s.h / 16;
        let (mut dots, mut pairs) = (0, 0);
        for y in 0..ground.saturating_sub(margin) {
            for x in (0..s.w).filter(|x| x.abs_diff(axis) > margin && s.at(*x, y)) {
                dots += 1;
                let mirror = (2 * axis).wrapping_sub(x);
                pairs += usize::from((0..7).any(|d| s.at((mirror + d).wrapping_sub(3), y)));
            }
        }
        if dots < s.h / 2 || pairs * 10 < dots * 8 {
            return Err(format!("{pairs} of {dots} dots mirrored"));
        }
        Ok(())
    }
}
