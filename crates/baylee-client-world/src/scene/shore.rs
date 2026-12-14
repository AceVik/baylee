//! The ashlar quay is on a 64 cm module. Spouts fall between the rail
//! posts and the lilies grow in quieter water between the outfalls.
use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{BRONZE, Drift, GOLD, Patch, Scatter, geometry::rgb, radial};

pub(super) const LEVEL: f32 = -0.52;
pub(super) const POOL: f32 = 0.422;
pub(super) const BOAT: Drift = Drift {
    origin: Vec3::new(10.47, LEVEL, -10.65),
    speed: 0.72,
    swing: Vec3::new(0.45, 0.019, 0.09),
    spin: 0.0,
};
// Water shader uses this same spacing to find the nearest point of impact.
pub(super) const FIRST: f32 = 5.72;
pub(super) const SPACING: f32 = 11.52;

struct Spout {
    centre: Vec3,
    out: Vec3,
}

fn spouts() -> impl Iterator<Item = Spout> {
    [-1., 1.].into_iter().flat_map(|sign| {
        [FIRST, FIRST + SPACING, FIRST + 2. * SPACING]
            .into_iter()
            .flat_map(move |x| {
                [-1., 1.].map(|side| Spout {
                    centre: Vec3::new(sign * x, 0., -11.),
                    out: Vec3::Z * side,
                })
            })
    })
}

impl Spout {
    /// Accelerate downward, preserving constant horizontal velocity.
    fn stream(&self, t: f32) -> Vec3 {
        self.centre - self.out * (1.56 - 0.34 * t) + Vec3::Y * (0.024 + (LEVEL - 0.024) * t * t)
    }

    fn lip(&self, art: &mut Patch) {
        let at = self.centre - self.out * 1.82;
        let right = Vec3::Y.cross(self.out);
        let axis = |h| at + Vec3::Y * h;
        // A scalloped brass surround set into the darker wet masonry.
        for (z, r, paint) in [
            (0.08, 0.293, 0x30_40_39),
            (0.105, 0.253, BRONZE),
            (0.128, 0.199, 0x17_28_2c),
        ] {
            art.stem(axis(-0.044), axis(-0.044) + self.out * z, r, r, 12, paint);
        }
        for i in 0..12 {
            let dir = radial(i, 12);
            let ray = right * dir.x + Vec3::Y * dir.z;
            let spot = axis(-0.044) + ray * 0.226 + self.out * 0.11;
            art.bud(spot, Vec3::splat(0.028), GOLD);
        }
        art.block(
            axis(-0.024) + self.out * 0.19,
            Vec3::new(0.376, 0.07, 0.22),
            BRONZE,
        );
        for side in [-1., 1.] {
            let rail = axis(0.014) + right * 0.165 * side;
            art.stem(rail, rail + self.out * 0.308, 0.04, 0.025, 6, GOLD);
        }
    }
}

pub(super) fn impacts() -> impl Iterator<Item = Vec3> {
    // The jets bisect successive eighths. The visible ends of the baked
    // streams sit just under the surface, on a circle 2.32 metres across.
    let pool = (0..8).map(|i| radial(2 * i + 1, 16) * 1.16 + Vec3::Y * POOL);
    pool.chain(spouts().map(|s| s.stream(1.)))
}

/// Blue zero distinguishes sheets from horizontal water. Red and green
/// follow a thread from one side of the lip to its landing downstream.
pub(super) fn streams(art: &mut Patch) {
    for spout in spouts() {
        let point = |row: u32, side: f32| {
            let t = row as f32 / 10.;
            let across = Vec3::Y.cross(spout.out) * (0.142 - 0.057 * t);
            let pos = spout.stream(t) + across * (2. * side - 1.);
            (pos, [side, t, 0., 1.])
        };
        for row in 0..10 {
            let (a, ca) = point(row, 0.);
            let (b, cb) = point(row + 1, 0.);
            let (c, cc) = point(row + 1, 1.);
            let (d, cd) = point(row, 1.);
            art.tri_coloured(a, b, c, [ca, cb, cc]);
            art.tri_coloured(c, d, a, [cc, cd, ca]);
        }
    }
}

fn ivy(art: &mut Patch, at: Vec3, out: Vec3, rng: &mut Scatter) {
    let mut start = at;
    for row in 0..rng.pick(&[4, 5, 6, 8]) {
        let tip = start + Vec3::new(rng.range(-0.07, 0.07), -0.1, 0.);
        let side = if row % 2 == 0 { 1. } else { -1. };
        let stem = tip + Vec3::X * side * rng.range(0.04, 0.09) + out * 0.036;
        art.tri(start, tip, tip + Vec3::X * side * 0.02, 0x4a_58_2d);
        let end = stem - Vec3::Y * rng.range(0.07, 0.166) + out * 0.025;
        let broad = start.lerp(end, 0.49);
        for edge in [-1., 1.] {
            let wing = broad + Vec3::X * edge * 0.093 + out * rng.range(0., 0.034);
            let leaf = rng.pick(&[0x5c_86_48, 0x33_64_46, 0x97_a5_4d, 0x59_73_36]);
            art.tri_coloured(
                start,
                wing,
                end,
                [rgb(0x24_4a_38), rgb(leaf), rgb(0x6c_92_4f)],
            );
        }
        start = tip;
    }
}

fn pad(art: &mut Patch, p: Vec3, radius: f32, rng: &mut Scatter) {
    let yaw = Quat::from_rotation_y(rng.range(0., TAU));
    let rim = |i| p + (yaw * radial(i, 14) + Vec3::Y * 0.068) * radius;
    let tone = rng.pick(&[0x34_70_58, 0x4b_82_55, 0x82_96_40]);
    // Leave the notch open between the veins.
    for i in 0..13 {
        art.tri_coloured(
            p,
            rim(i),
            rim(i + 1),
            [rgb(0x24_47_39), rgb(tone), rgb(0x93_ae_5b)],
        );
    }
    if radius > 0.166 {
        let bud = p + Vec3::Y * 0.046;
        for i in 0..9 {
            let dir = radial(i, 9);
            let edge = Vec3::Y.cross(dir) * 0.046;
            let axis = bud + dir * 0.049;
            let tip = bud + dir * 0.115 + Vec3::Y * rng.range(0.051, 0.118);
            let petal = [rgb(0xb9_53_63), rgb(0xff_b4_b7), rgb(0xff_f4_e7)];
            for side in [-1., 1.] {
                art.tri_coloured(p, axis + side * edge, tip, petal);
            }
        }
        art.bud(bud, Vec3::splat(0.044), 0xff_b7_49);
    }
}

pub(super) fn dress(canal: &mut Patch) {
    let mut rng = Scatter(0x7819_c9ae);
    for spout in spouts() {
        spout.lip(canal);
        let right = Vec3::X * spout.centre.x.signum();
        for offset in [-1.77, -1.43, 0.76, 1.12, 3.21, 6.48, 6.67, 7.03] {
            let base = spout.centre + right * offset - spout.out * 1.74;
            ivy(canal, base + Vec3::Y * 0.27, spout.out, &mut rng);
        }
        for offset in [-1.59, 1.21, 6.56] {
            let base = spout.centre + right * offset + Vec3::Y * (LEVEL + 0.013);
            for i in 0..7 {
                let delta = rng.range(-0.14, 0.14) + (i as f32 - 3.) * 0.177;
                let edge = rng.range(1.12, 1.58);
                let at = base + right * delta - spout.out * edge + Vec3::Y * i as f32 * 0.002;
                pad(
                    canal,
                    at,
                    if i == 3 {
                        0.187
                    } else {
                        rng.range(0.068, 0.145)
                    },
                    &mut rng,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues::Float32x3;

    #[test]
    fn spray_starts_at_the_eight_streams_in_the_baked_fountain() {
        let fountain =
            Patch::from_blender(super::super::MODELS[super::super::Landmark::Fountain as usize])
                .unwrap()
                .mesh();
        let Some(Float32x3(positions)) = fountain.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("fountain vertices");
        };
        for impact in impacts().take(8) {
            assert!(
                positions
                    .iter()
                    .any(|&v| Vec3::from(v).distance(impact) < 0.024)
            );
        }
    }

    #[test]
    fn every_falling_sheet_ends_on_a_splash_in_the_canal() {
        let mut sheets = Patch::default();
        streams(&mut sheets);
        let mesh = sheets.mesh();
        let count = spouts().count();
        assert_eq!(mesh.count_vertices(), count * 10 * 6);
        let splashes: Vec<_> = impacts().collect();
        assert_eq!(splashes.len(), 8 + count);
        for spout in spouts() {
            let at = spout.stream(1.);
            assert!(splashes.contains(&at));
            assert!((at.y - LEVEL).abs() < 0.0001);
            assert!(((at.z + 11.).abs() - 1.22).abs() < 0.0001);
            assert!(at.x.abs() > 2.84);
        }
    }
}
