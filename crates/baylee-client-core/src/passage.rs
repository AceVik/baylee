//! The motes that fall into the astrolabe before a table opens
//! (`loading.wesl`): where each of them is at a moment.
//!
//! Every mote's place is the same for the whole picture, and the shader used
//! to work all twenty-eight out again for every pixel of it, which made this
//! screen the dearest picture of the client. So they are worked out here, once
//! a frame, together with which of them each strip of the picture can show: a
//! pixel looks up its column and its row and draws what is in both, which
//! until the dial opens is nothing nearly everywhere.

use crate::feltveins::hash_cell;

/// How many there are: at most as many as a `u32` has bits.
pub const MOTES: usize = 28;
/// Into how many columns, and how many rows, the picture is parted.
pub const LANES: usize = 32;
/// Where the picture's middle, the aperture, is on the screen.
const MIDDLE: [f32; 2] = [0.5, 0.44];
/// A mote's light falls by a factor of e over this far beside its tail, and
/// past this many such steps there is nothing left of it to see.
const BESIDE: f32 = 0.0009;
const STEPS: f32 = 9.0;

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

/// A frame of them, as `loading.wesl` takes it.
pub struct Fall {
    /// What [`motes`] says of each.
    pub motes: [[f32; 4]; MOTES],
    /// Bit `n` of `[k][0]` is set where mote `n` may be seen in column `k` of
    /// the screen, bit `n` of `[k][1]` where it may be in row `k`.
    pub lanes: [[u32; 4]; LANES],
}

/// The motes at second `clock`, `flight` of the way through the dial on a
/// screen `aspect` as wide as high; `still` is 1 where nothing may move. The
/// same clock, zoom and tail as the shader's.
#[must_use]
pub fn fall(aspect: f32, clock: f32, flight: f32, still: f32) -> Fall {
    let motes = motes(clock + flight * flight * 12.0 * (1.0 - still), flight);
    let zoom = 1.0 + flight.max(0.0).powf(2.7) * 13.0 * (1.0 - still);
    let scale = [zoom / aspect.max(0.1), zoom];
    let along = 0.002 + flight * 0.027;
    let mut lanes = [[0; 4]; LANES];
    for (n, [x, y, light, _]) in motes.into_iter().enumerate() {
        if light <= 0.0 {
            continue;
        }
        // The light is a rhombus, long towards the middle and thin across it.
        let r = x.hypot(y);
        let towards = [x / r, y / r];
        for (axis, at) in [x, y].into_iter().enumerate() {
            let reach = (along * towards[axis].abs()).max(BESIDE * towards[1 - axis].abs());
            let lane = |edge: f32| {
                ((at + edge * STEPS * reach) * scale[axis] + MIDDLE[axis]) * LANES as f32
            };
            let (first, last) = (lane(-1.0).floor().max(0.0), lane(1.0).floor());
            for lane in lanes
                .iter_mut()
                .take((last + 1.0).max(0.0) as usize)
                .skip(first as usize)
            {
                lane[axis] |= 1 << n;
            }
        }
    }
    Fall { motes, lanes }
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

    /// Wherever a mote can be seen, the lanes of that place know it. Until the
    /// dial opens they spare nearly every place the asking; then the tails grow
    /// as long as the picture is high, and they still spare it more than half.
    #[test]
    fn the_lanes_know_every_mote_that_can_be_seen() {
        for (aspect, flight, most) in [
            (16.0 / 9.0, 0.0, 1),
            (0.46, 0.0, 1),
            (2.2, 0.3, 1),
            (16.0 / 9.0, 0.7, MOTES as u32 / 2),
        ] {
            let fall = fall(aspect, 37.0, flight, 0.0);
            let zoom = 1.0 + flight.powf(2.7) * 13.0;
            let along = 0.002 + flight * 0.027;
            let (mut asked, mut places) = (0, 0);
            for (column, row) in (0..640).flat_map(|x| (0..360).map(move |y| (x, y))) {
                let uv = [(column as f32 + 0.5) / 640.0, (row as f32 + 0.5) / 360.0];
                let q = [(uv[0] - 0.5) * aspect / zoom, (uv[1] - 0.44) / zoom];
                let near =
                    fall.lanes[(uv[0] * 32.0) as usize][0] & fall.lanes[(uv[1] * 32.0) as usize][1];
                for (n, [x, y, light, _]) in fall.motes.iter().enumerate() {
                    let r = x.hypot(*y);
                    let (dx, dy) = (q[0] - x, q[1] - y);
                    let tail = ((dx * x + dy * y) / r).abs() / along
                        + ((dy * x - dx * y) / r).abs() / BESIDE;
                    assert!(
                        tail > STEPS || *light <= 0.0 || near & (1 << n) != 0,
                        "mote {n} at {uv:?}, flight {flight}"
                    );
                }
                asked += near.count_ones();
                places += 1;
            }
            assert!(
                asked < places * most,
                "{asked} asked at {places} places, flight {flight}"
            );
        }
    }
}
