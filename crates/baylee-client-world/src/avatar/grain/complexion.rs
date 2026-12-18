//! Pigment shared by the client and the NPC turntable. Frequencies are
//! measured across the whole head, not in screen pixels. Every pore gets
//! the same neighbours at every zoom, including while the face is moving.

#![allow(
    clippy::many_single_char_names,
    reason = "the avatar's geometry and colour math names its terms as its formulas do"
)]

const SIDE: usize = 512;
pub(super) const MID: f32 = 221.;

fn hash(x: u32, y: u32) -> u32 {
    let n = x.wrapping_mul(0x9e37_79b9) ^ y.wrapping_mul(0x85eb_ca6b);
    let n = (n ^ (n >> 15)).wrapping_mul(0x7feb_352d);
    n ^ (n >> 16)
}

fn noise(x: f32, y: f32, frequency: f32) -> f32 {
    let (u, v) = (x * frequency, y * frequency);
    let (i, j) = (u as u32, v as u32);
    let sample = |a, b| ((hash(a, b) >> 16) as f32 / 32768.) - 1.;
    let ease = |t: f32| t * t * (3. - 2. * t);
    let across = ease(u.fract());
    let row = |r| sample(i, r) * (1. - across) + sample(i + 1, r) * across;
    let down = ease(v.fract());
    row(j) * (1. - down) + row(j + 1) * down
}

/// A scattered spot with a soft edge. Leave room inside each cell for
/// the whole falloff to avoid seams, including when a centre is offset.
fn spot(x: f32, y: f32, frequency: f32, radius: f32) -> f32 {
    let (u, v) = (x * frequency, y * frequency);
    let seed = hash(u as u32, v as u32);
    let [a, b, size, strength] = seed.to_le_bytes().map(|n| f32::from(n) / 255.);
    let r = radius * (0.62 + 0.38 * size);
    let dx = u.fract() - r - a * (1. - 2. * r);
    let dy = v.fract() - r - b * (1. - 2. * r);
    (1. - (dx * dx + dy * dy) / (r * r)).max(0.) * strength
}

/// 512 × 512 linear RGBA8. RGB modulates the skin paint around 221/255.
/// Alpha is perceptual roughness. It does not represent transparency.
pub fn complexion_rgba() -> Vec<u8> {
    let mut pixels = Vec::with_capacity(SIDE * SIDE * 4);
    for row in 0..SIDE {
        let v = (row as f32 + 0.5) / SIDE as f32;
        for col in 0..SIDE {
            let u = (col as f32 + 0.5) / SIDE as f32;
            let warmth = noise(u, v, 11.);
            let pigment = noise(u, v, 31.);
            let fine = noise(u, v, 83.);
            let micro = noise(u, v, 193.);
            let grain = noise(u, v, 401.);
            let cheek =
                (1. - ((u - 0.5).abs() - 0.14).powi(2) * 42. - (v - 0.635).powi(2) * 66.).max(0.);
            let bridge = (1. - (u - 0.5).powi(2) * 190. - (v - 0.63).powi(2) * 46.).max(0.);
            let pore = spot(u, v, 174., 0.36);
            let freckle = spot(u, v, 35., 0.17) * (0.20 + 0.8 * cheek);
            let red = 6. * warmth + 8. * pigment + 3. * fine;
            let value = MID + 2. + 6. * pigment + 12. * fine + 14. * micro + 10. * grain
                - (34. + 26. * cheek + 18. * bridge) * pore
                - 63. * freckle;
            let roughness = 190. + 10. * fine + 15. * micro + 44. * pore - 39. * bridge;
            pixels.extend([
                (value + red * 0.59) as u8,
                (value - red * 0.51 - 10. * freckle) as u8,
                (value - red * 0.34 - 16. * freckle) as u8,
                roughness as u8,
            ]);
        }
    }
    pixels
}
