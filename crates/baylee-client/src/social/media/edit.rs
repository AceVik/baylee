//! What is kept of a picture. The encoder takes it in the source's own
//! pixels. The stage shows and changes it as the picture is seen, after its
//! quarter turns.
use bevy::math::{IVec2, Rect, Vec2};
use image::{RgbaImage, imageops};

/// A step the buttons and the keys take.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::social) enum Change {
    Turn,
    /// Sides held to these proportions, or let go.
    Ratio(Option<(u8, u8)>),
    /// Across or down, by a fortieth of the picture.
    Move(i32, i32),
    /// A little more of the picture, or a little less.
    Grow(bool),
    Reset,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) struct Edit {
    pub turns: u8,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    /// Width to height as the picture is seen.
    pub ratio: Option<(u8, u8)>,
}

/// A count of pixels as the layout counts.
#[allow(clippy::cast_precision_loss)] // A side is at most 2048.
pub(super) fn count(n: u32) -> f32 {
    n.min(1 << 16) as f32
}

/// Back from the layout to a whole pixel.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Clamped first.
fn whole(n: f32, most: u32) -> u32 {
    n.round().clamp(0., count(most)) as u32
}

/// Where `r` of a picture of `size` lies after quarter turns to the right.
fn turned(r: Rect, size: Vec2, turns: u8) -> Rect {
    let (a, b) = (r.min, r.max);
    match turns % 4 {
        1 => Rect::new(size.y - b.y, a.x, size.y - a.y, b.x),
        2 => Rect::new(size.x - b.x, size.y - b.y, size.x - a.x, size.y - a.y),
        3 => Rect::new(a.y, size.x - b.x, b.y, size.x - a.x),
        _ => r,
    }
}

/// `start` after its edge or corner `grip` went `by`, inside `room`. A grip
/// of zero carries the whole frame.
pub(super) fn pulled(
    start: Rect,
    grip: IVec2,
    by: Vec2,
    room: Vec2,
    ratio: Option<(u8, u8)>,
) -> Rect {
    let least = (room.max_element() * 0.06).max(1.).min(room.min_element());
    if grip == IVec2::ZERO {
        let at = (start.min + by).clamp(Vec2::ZERO, (room - start.size()).max(Vec2::ZERO));
        return Rect::from_corners(at, at + start.size());
    }
    let grip = grip.as_vec2();
    // The side the grip moves, and how far it is from the one that stays.
    let side = |low: f32, high: f32, grip: f32, by: f32, room: f32| {
        if grip < 0. {
            high - (low + by).clamp(0., (high - least).max(0.))
        } else if grip > 0. {
            (high + by).clamp((low + least).min(room), room) - low
        } else {
            high - low
        }
    };
    let mut size = Vec2::new(
        side(start.min.x, start.max.x, grip.x, by.x, room.x),
        side(start.min.y, start.max.y, grip.y, by.y, room.y),
    );
    // What stays: the far side, or the middle where neither side is pulled.
    let held = Vec2::new(
        if grip.x < 0. {
            start.max.x
        } else if grip.x > 0. {
            start.min.x
        } else {
            start.center().x
        },
        if grip.y < 0. {
            start.max.y
        } else if grip.y > 0. {
            start.min.y
        } else {
            start.center().y
        },
    );
    if let Some((a, b)) = ratio {
        let k = f32::from(a) / f32::from(b);
        let space = |held: f32, grip: f32, room: f32| {
            if grip < 0. {
                held
            } else if grip > 0. {
                room - held
            } else {
                held.min(room - held) * 2.
            }
        };
        let most = space(held.x, grip.x, room.x).min(space(held.y, grip.y, room.y) * k);
        let want = if grip.y == 0. {
            size.x
        } else if grip.x == 0. {
            size.y * k
        } else {
            size.x.max(size.y * k)
        };
        let width = want.max(least.max(least * k)).min(most);
        size = Vec2::new(width, width / k);
    }
    let low = held - size * (Vec2::ONE - grip) / 2.;
    Rect::from_corners(low, low + size)
}

impl Edit {
    pub fn all((w, h): (u32, u32)) -> Self {
        Self {
            w,
            h,
            ..Self::default()
        }
    }

    /// The whole picture's size as it is seen.
    pub fn room(&self, (w, h): (u32, u32)) -> Vec2 {
        if self.turns.is_multiple_of(2) {
            Vec2::new(count(w), count(h))
        } else {
            Vec2::new(count(h), count(w))
        }
    }

    /// What is kept, as it is seen.
    pub fn seen(&self, size: (u32, u32)) -> Rect {
        let whole = Vec2::new(count(size.0), count(size.1));
        turned(self.source(), whole, self.turns)
    }

    /// What is kept, in the source's own pixels.
    pub fn source(&self) -> Rect {
        Rect::new(
            count(self.x),
            count(self.y),
            count(self.x + self.w),
            count(self.y + self.h),
        )
    }

    /// Keep `seen` of the picture instead.
    pub fn keep(&mut self, size: (u32, u32), seen: Rect) {
        let r = turned(seen, self.room(size), (4 - self.turns % 4) % 4);
        self.x = whole(r.min.x, size.0.saturating_sub(1));
        self.y = whole(r.min.y, size.1.saturating_sub(1));
        self.w = whole(r.max.x, size.0).saturating_sub(self.x).max(1);
        self.h = whole(r.max.y, size.1).saturating_sub(self.y).max(1);
    }

    pub fn change(&mut self, size: (u32, u32), change: Change) {
        let (room, seen) = (self.room(size), self.seen(size));
        match change {
            Change::Turn => {
                self.turns = (self.turns + 1) % 4;
                self.ratio = self.ratio.map(|(a, b)| (b, a));
            }
            Change::Ratio(None) => self.ratio = None,
            Change::Ratio(Some((a, b))) => {
                // Pressed again, the same proportions lie the other way.
                let (a, b) = match self.ratio {
                    Some(now) if now == (a, b) || now == (b, a) => (now.1, now.0),
                    _ if room.y > room.x => (a.min(b), a.max(b)),
                    _ => (a, b),
                };
                self.ratio = Some((a, b));
                let k = f32::from(a) / f32::from(b);
                let width = room.x.min(room.y * k);
                let frame = Vec2::new(width, width / k);
                let at = (seen.center() - frame / 2.).clamp(Vec2::ZERO, room - frame);
                self.keep(size, Rect::from_corners(at, at + frame));
            }
            Change::Move(x, y) => {
                let by = IVec2::new(x, y).as_vec2() * (room / 40.).max(Vec2::ONE);
                self.keep(size, pulled(seen, IVec2::ZERO, by, room, None));
            }
            Change::Grow(more) => {
                let frame = seen.size() * if more { 1.1 } else { 1. / 1.1 };
                let least = (room.max_element() * 0.06).min(room.min_element());
                // Free, each side grows until it meets the edge of the picture.
                let frame = if self.ratio.is_none() {
                    frame.min(room)
                } else {
                    frame * (room / frame).min_element().min(1.)
                };
                if frame.min_element() >= least.min(seen.size().min_element()) {
                    let at = (seen.center() - frame / 2.).clamp(Vec2::ZERO, room - frame);
                    self.keep(size, Rect::from_corners(at, at + frame));
                }
            }
            Change::Reset => *self = Self::all(size),
        }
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

    const SIZE: (u32, u32) = (120, 80);

    /// Whether anything of the picture is left out.
    fn cuts(edit: &Edit) -> bool {
        (edit.x, edit.y, edit.w, edit.h) != (0, 0, SIZE.0, SIZE.1)
    }

    #[test]
    fn what_is_seen_after_a_turn_is_what_the_encoder_keeps() {
        // One lit pixel, in the source's upper left.
        let mut image = RgbaImage::new(SIZE.0, SIZE.1);
        image.put_pixel(10, 20, image::Rgba([255; 4]));
        let mut edit = Edit::all(SIZE);
        for turns in 0..4u8 {
            assert_eq!(edit.turns, turns);
            let whole = Edit { ..Edit::all(SIZE) };
            let turned = Edit { turns, ..whole }.apply(&image);
            let (x, y, _) = turned
                .enumerate_pixels()
                .find(|(_, _, p)| p[3] == 255)
                .unwrap();
            // A frame of five pixels around the lit one, as it is seen.
            let at = Vec2::new(count(x), count(y));
            let mut frame = edit;
            frame.keep(SIZE, Rect::from_corners(at - 2., at + 3.));
            let kept = frame.apply(&image);
            assert_eq!(kept.dimensions(), (5, 5), "{turns}");
            assert_eq!(kept.get_pixel(2, 2)[3], 255, "{turns}");
            assert_eq!(frame.seen(SIZE), Rect::from_corners(at - 2., at + 3.));
            edit.change(SIZE, Change::Turn);
        }
        assert_eq!(edit, Edit::all(SIZE));
    }

    #[test]
    fn a_grip_stops_at_the_rim_and_leaves_the_other_side() {
        let room = Vec2::new(120., 80.);
        let start = Rect::new(20., 20., 100., 60.);
        let corner = pulled(start, IVec2::new(-1, -1), Vec2::new(-50., 5.), room, None);
        assert_eq!(corner, Rect::new(0., 25., 100., 60.));
        let edge = pulled(start, IVec2::new(1, 0), Vec2::new(500., 500.), room, None);
        assert_eq!(edge, Rect::new(20., 20., 120., 60.));
        let whole = pulled(start, IVec2::ZERO, Vec2::new(-500., 7.), room, None);
        assert_eq!(whole, Rect::new(0., 27., 80., 67.));
        let small = pulled(start, IVec2::new(1, 1), Vec2::splat(-500.), room, None);
        assert!(small.size().min_element() >= 7. && small.min == start.min);
    }

    #[test]
    fn held_proportions_stay_whatever_is_pulled() {
        let room = Vec2::new(120., 80.);
        let start = Rect::new(40., 20., 80., 60.);
        for x in -1..=1 {
            for y in -1..=1 {
                for by in [-300., -9., 9., 300.] {
                    for ratio in [(1, 1), (4, 3), (9, 16)] {
                        let r = pulled(start, IVec2::new(x, y), Vec2::splat(by), room, Some(ratio));
                        let whole = Rect::from_corners(Vec2::ZERO, room).inflate(0.01);
                        assert!(whole.contains(r.min) && whole.contains(r.max), "{r:?}");
                        if (x, y) != (0, 0) {
                            let k = f32::from(ratio.0) / f32::from(ratio.1);
                            assert!((r.width() / r.height() - k).abs() < 0.01, "{r:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_same_proportions_again_lie_the_other_way() {
        let mut edit = Edit::all(SIZE);
        edit.change(SIZE, Change::Ratio(Some((4, 3))));
        assert_eq!((edit.w, edit.h), (106, 80));
        edit.change(SIZE, Change::Ratio(Some((4, 3))));
        assert_eq!((edit.w, edit.h), (60, 80));
        edit.change(SIZE, Change::Turn);
        assert_eq!(edit.ratio, Some((4, 3)));
        edit.change(SIZE, Change::Reset);
        assert!(!cuts(&edit));
        for _ in 0..90 {
            edit.change(SIZE, Change::Grow(false));
            edit.change(SIZE, Change::Move(1, 1));
        }
        assert!(cuts(&edit) && edit.w > 0 && edit.h > 0);
        for _ in 0..90 {
            edit.change(SIZE, Change::Grow(true));
        }
        assert!(!cuts(&edit));
    }
}
