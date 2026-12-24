//! The lantern's flame, which leans away from a hand that goes by.

use super::motion::{Pull, Spring};
use super::places::LANTERN;

/// Swings back past its place twice.
const SWAYS: Pull = Pull::of(9.0, 0.35);
/// How far it leans for a hand that crosses one per cent of the picture in a
/// second, and at most, in radians.
const YIELDS: f32 = 0.012;
const MOST: f32 = 0.35;
/// How near a hand must pass to be felt in full, and how much of one is felt
/// at the far end of the table.
const NEAR: f32 = 26.0;
const FAR: f32 = 0.35;

/// How the flame stands.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Flame {
    lean: Spring,
    hand: Option<(f32, f32)>,
}

impl Flame {
    /// Lets a frame pass with the hand here over the table, in per cent of
    /// the picture.
    pub fn pass(&mut self, hand: Option<(f32, f32)>, still: bool, seconds: f32) {
        let was = std::mem::replace(&mut self.hand, hand);
        if still {
            self.lean = Spring::default();
            return;
        }
        if seconds <= 0.0 {
            return;
        }
        let wind = hand.zip(was).map_or(0.0, |((x, _), (from, _))| {
            let off = (x - LANTERN.x) / NEAR;
            (x - from) / seconds * (FAR + (1.0 - FAR) * (-off * off).exp())
        });
        self.lean.send((-YIELDS * wind).clamp(-MOST, MOST));
        self.lean.pass(seconds, SWAYS);
    }

    /// How far its tip stands to the right of its foot, in its own heights.
    #[must_use]
    pub fn lean(&self) -> f32 {
        self.lean.now().clamp(-MOST * 1.2, MOST * 1.2).tan()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    /// A hand going right past the lantern bends the flame to the left; it
    /// swings back past its place and comes to rest upright.
    #[test]
    fn the_flame_leans_away_from_a_hand_and_stands_up_again() {
        let mut flame = Flame::default();
        for i in 0..20_u8 {
            flame.pass(Some((45.0 + f32::from(i) * 1.5, 80.0)), false, FRAME);
        }
        assert!(flame.lean() < -0.2, "{}", flame.lean());
        let mut past = 0.0_f32;
        for _ in 0..240 {
            flame.pass(Some((73.5, 80.0)), false, FRAME);
            past = past.max(flame.lean());
        }
        assert!(past > 0.02, "it swings back: {past}");
        assert!(flame.lean().abs() < 0.001, "{}", flame.lean());
    }

    /// A hand that comes onto the table anywhere is no gust, and with reduced
    /// motion there is none at all.
    #[test]
    fn a_hand_that_appears_is_no_gust() {
        let mut flame = Flame::default();
        flame.pass(None, false, FRAME);
        flame.pass(Some((90.0, 80.0)), false, FRAME);
        assert!(flame.lean().abs() < f32::EPSILON);
        flame.pass(Some((50.0, 80.0)), true, FRAME);
        assert!(flame.lean().abs() < f32::EPSILON);
    }
}
