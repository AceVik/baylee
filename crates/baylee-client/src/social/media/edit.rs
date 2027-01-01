//! Source pixel coordinates for both the sheet preview and the encoder.
use image::{RgbaImage, imageops};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::social) enum Change {
    Turn,
    Square,
    Free,
    Wider,
    Taller,
    ZoomIn,
    ZoomOut,
    Move(i32, i32),
    Reset,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Edit {
    pub turns: u8,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Edit {
    pub fn all((w, h): (u32, u32)) -> Self {
        Self {
            w,
            h,
            ..Self::default()
        }
    }

    pub fn change(&mut self, size: (u32, u32), change: Change) {
        let (width, height) = size;
        let (mut w, mut h) = (self.w, self.h);
        let smaller = |a: u32| (a * 4 / 5).max(1);
        let larger = |a: u32| a * 5 / 4 + 1;
        match change {
            Change::Turn => self.turns = (self.turns + 1) % 4,
            Change::Square => {
                w = w.min(h);
                h = w;
            }
            Change::Free | Change::ZoomIn => {
                w = smaller(w);
                h = smaller(h);
            }
            Change::Wider => {
                if self.turns.is_multiple_of(2) {
                    w = smaller(w);
                } else {
                    h = smaller(h);
                }
            }
            Change::Taller => {
                if self.turns.is_multiple_of(2) {
                    h = smaller(h);
                } else {
                    w = smaller(w);
                }
            }
            Change::ZoomOut => {
                w = larger(w).min(width);
                h = larger(h).min(height);
            }
            Change::Move(mut x, mut y) => {
                for _ in 0..self.turns {
                    (x, y) = (y, -x);
                }
                self.x = self
                    .x
                    .saturating_add_signed(x * i32::try_from(w / 8 + 1).unwrap_or(1))
                    .min(width - w);
                self.y = self
                    .y
                    .saturating_add_signed(y * i32::try_from(h / 8 + 1).unwrap_or(1))
                    .min(height - h);
                return;
            }
            Change::Reset => {
                *self = Self::all(size);
                return;
            }
        }
        self.x = (self.x + self.w / 2).saturating_sub(w / 2).min(width - w);
        self.y = (self.y + self.h / 2).saturating_sub(h / 2).min(height - h);
        self.w = w;
        self.h = h;
    }

    pub fn apply(self, image: &RgbaImage) -> RgbaImage {
        let area = imageops::crop_imm(image, self.x, self.y, self.w, self.h).to_image();
        match self.turns {
            1 => imageops::rotate90(&area),
            2 => imageops::rotate180(&area),
            3 => imageops::rotate270(&area),
            _ => area,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crop_and_pan_stay_inside_after_turning() {
        let image = RgbaImage::new(120, 80);
        let mut edit = Edit::all(image.dimensions());
        for step in [
            Change::Square,
            Change::Turn,
            Change::Move(0, 1),
            Change::Wider,
        ] {
            edit.change(image.dimensions(), step);
        }
        assert_eq!(edit.apply(&image).dimensions(), (64, 80));
        for _ in 0..40 {
            edit.change(image.dimensions(), Change::ZoomIn);
            edit.change(image.dimensions(), Change::Move(1, 1));
        }
        assert_eq!(edit.apply(&image).dimensions(), (1, 1));
    }
}
