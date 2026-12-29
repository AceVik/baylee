//! The motes that fall into the astrolabe before a table opens
//! (`loading.wesl`): where each of them is at a moment.
//!
//! Every mote's place is the same for the whole picture, and the shader used
//! to work all twenty-eight out again for every pixel of it, which made this
//! screen the dearest picture of the client. So they are worked out here, once
//! a frame, and a pixel only asks which of them is near.

use crate::feltveins::hash_cell;

/// How many there are.
pub const MOTES: usize = 28;

fn smoothstep(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The motes at second `t` of the dial's clock, `flight` of the way through
/// it: where each is from its middle, in heights of the picture, how bright
/// it is, and how much it has of the second of the two colours.
///
/// Each falls from the outer darkness into the aperture and comes back
/// faintly at the edge; it turns faster the further in it is.
#[must_use]
pub fn motes(t: f32, flight: f32) -> [[f32; 4]; MOTES] {
    std::array::from_fn(|n| {
        let chance = |of: i32| hash_cell(n as i32, of);
        let life = (chance(0) + t * (0.04 + chance(1) * 0.025) + flight * 0.68).rem_euclid(1.0);
        let radius = 0.018 + (1.0 - life) * (1.0 - life) * (0.36 + chance(2) * 0.5);
        let (sin, cos) = (n as f32 * 2.399_963 + life * 1.25).sin_cos();
        let light = smoothstep(0.0, 0.12, life) * (1.0 - smoothstep(0.83, 1.0, life));
        [cos * radius, sin * radius, light * 0.9, chance(3)]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// They fall inwards and never through the middle, whose direction the
    /// shader draws their tails along; and at any moment most of them shine.
    #[test]
    fn they_fall_inwards_and_most_of_them_shine() {
        for step in 0..200 {
            let t = step as f32 * 0.37;
            let (now, soon) = (motes(t, 0.0), motes(t + 0.01, 0.0));
            let mut bright = 0;
            for (a, b) in now.iter().zip(soon) {
                let (r, next) = (a[0].hypot(a[1]), b[0].hypot(b[1]));
                assert!((0.017..=0.88).contains(&r), "{r}");
                assert!(next <= r + 1e-4 || next > 0.3, "{r} to {next}");
                assert!((0.0..=0.9).contains(&a[2]) && (0.0..1.0).contains(&a[3]));
                bright += usize::from(a[2] > 0.5);
            }
            assert!(bright > MOTES / 2, "{bright} at {t}");
        }
    }
}
