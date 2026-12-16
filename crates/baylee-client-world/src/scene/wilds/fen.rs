//! Schilfbruch. The shader fills the same four shore limits with water.
//! Foliage and dark pebbles soften the shoreline. Short broken fishing
//! stands end inside the banks, away from the dry routes through the fen.

use super::{GOLD, OAK, Painter, Patch, Scatter, TIMBER, garden, motes, radial, tint, wood};
use bevy::prelude::*;

pub(super) fn willow(draw: &mut Painter, at: Vec3, radius: f32, rng: &mut Scatter) {
    let size = (radius * 1.36).min(1.43);
    let mut canopy = garden::Planting::default();
    let palette = [0x14_31_2a, 0x31_70_58, 0xad_c9_73];
    garden::tree(&mut canopy, Vec3::ZERO, size, palette, rng);
    let [base, mid, light] = palette.map(tint);
    let windward = radial(rng.0 % 19, 19);
    for i in 0..79 {
        let v = radial(i, 79);
        let side = v.cross(Vec3::Y);
        let gap = (v.dot(windward).abs() - 0.63).max(0.) * 3.2;
        let top = size * (v * rng.range(0.74, 1.03) + Vec3::Y * rng.range(2.45, 3.15));
        let elbow = top + size * (v * rng.range(0.43, 0.96) - Vec3::Y * rng.range(0.0, 0.42));
        let end = size
            * (v * rng.range(1.39, 1.99) + Vec3::Y * (rng.range(0.39, 1.42) + gap)
                - windward * 0.36);
        let half = elbow.lerp(end, 0.48) + v * (0.12 * size);
        let summer = mid.lerp(light, rng.range(0.15, 0.61));
        for (root, tip, sway) in [
            (top, elbow, [0.026, 0.054]),
            (elbow, half, [0.054, 0.111]),
            (half, end, [0.111, 0.174]),
        ] {
            canopy.stem(root, tip, 0.009 * size, mid, sway);
            for sign in [-1., 1.] {
                canopy.leaf(
                    garden::Print::Copper,
                    root,
                    tip - root + sign * 0.09 * side * size,
                    size * rng.range(0.08, 0.15),
                    [base, summer, summer * 1.41],
                    sway,
                );
            }
        }
    }
    garden::canopy(draw, canopy, at, size * 1.92, size * 4.38);
}

fn reeds(plants: &mut garden::Planting, p: Vec3, rng: &mut Scatter) {
    let green = tint(rng.pick(&[0x4d_78_47, 0x7d_93_42, 0x73_92_67]));
    let scale = rng.range(0.41, 1.16);
    for i in 0..3 {
        let v = radial(i, 3);
        plants.leaf(
            garden::Print::Grass,
            p,
            (Vec3::Y + v * 0.37) * scale,
            0.19,
            [tint(0x16_30_21), green * 0.78, green * 1.4],
            [0., 0.14],
        );
    }
    if rng.unit() < 0.42 {
        let dir = Vec3::Y + 0.15 * radial(rng.0 % 21, 21);
        let tip = p + dir * (scale + 0.09);
        plants.stem(p, tip, 0.014, green, [0., 0.13]);
        plants.stem(tip, tip + dir * 0.23, 0.045, tint(0xa6_5c_2e), [0.13, 0.16]);
    }
}

/// A parted leaf with raised veins and an occasional two-tiered blossom.
fn lily(lotuses: &mut Patch, at: Vec3, rng: &mut Scatter) {
    let radius = rng.range(0.093, 0.251);
    let shade = rng.pick(&[0x32_70_52, 0x53_8c_5a, 0x85_9e_63]);
    let offset = rng.0 % 15;
    for i in 0..14 {
        let edge = |j| at + radial(j + offset, 15) * radius + Vec3::Y * 0.012;
        lotuses.tri(
            at,
            edge(i),
            edge(i + 1),
            if i % 2 == 0 { shade } else { 0x55_8b_4b },
        );
    }
    if rng.unit() < 0.33 {
        for j in 0..2 {
            let paint = if j == 0 { 0xf3_88_9c } else { 0xff_dc_b5 };
            for i in 0..7 {
                let v = radial(i * 2 + j, 14);
                let w = v.cross(Vec3::Y) * 0.033;
                let tip = at + v * (0.12 - 0.05 * j as f32) + Vec3::Y * (0.08 + 0.03 * j as f32);
                let middle = at.lerp(tip, 0.6) - Vec3::Y * 0.017;
                lotuses.quad(at, middle - w, tip, middle + w, paint);
            }
        }
        lotuses.bud(at + Vec3::Y * 0.073, Vec3::splat(0.035), GOLD);
    }
}

fn fishing_stand(patch: &mut Patch, start: Vec3, along: Vec3, rng: &mut Scatter) {
    let side = along.cross(Vec3::Y);
    for x in [-0.45, 0.45] {
        let root = start + x * side;
        patch.stem(root, root + 2.43 * along, 0.085, 0.085, 6, TIMBER);
        for z in [0.2, 1.94] {
            let p = start + side * x * 1.47 + along * z;
            patch.column(p - Vec3::Y * 0.23, 0.81, 0.081, 7, TIMBER);
            for i in 0..3 {
                patch.column(p + Vec3::Y * (0.4 + i as f32 * 0.043), 0.036, 0.093, 7, OAK);
            }
        }
    }
    for i in 0..11 {
        let p = start + Vec3::Y * 0.094 + along * (0.215 * i as f32);
        let extent = if i == 9 { 0.38 } else { rng.range(0.59, 0.64) };
        let size = Vec3::Y * 0.082 + side.abs() * (extent * 2.) + along.abs() * 0.201;
        patch.block(p, size, rng.pick(&[0x69_49_35, 0x8c_62_43, 0x89_6b_4a]));
    }
    let basket = start + 1.46 * along + Vec3::Y * 0.14;
    patch.stem(basket, basket + Vec3::Y * 0.37, 0.21, 0.28, 12, OAK);
    for i in 0..7 {
        patch.column(
            basket + Vec3::Y * (i as f32 * 0.057),
            0.023,
            0.23 + i as f32 * 0.01,
            12,
            TIMBER,
        );
    }
    let tip = basket + 1.35 * along + Vec3::Y * 1.29;
    patch.stem(basket, tip, 0.03, 0.008, 6, OAK);
    let bob = basket + 1.35 * along - Vec3::Y * 0.14;
    patch.stem(tip, bob, 0.006, 0.006, 3, 0xae_bf_a3);
    patch.bud(bob, Vec3::splat(0.072), 0xec_57_35);
}

pub(super) fn shore(draw: &mut Painter, pond: Rect, rich: bool, rng: &mut Scatter) {
    let mid = pond.center();
    let origin = Vec3::new(mid.x, 0.04, mid.y);
    let mut marsh = Patch::default();
    let mut plants = garden::Planting::default();
    let half = Vec3::new(pond.width(), 0., pond.height()) * 0.5;
    let outward = if mid.x.abs() > mid.y.abs() {
        Vec3::X * mid.x.signum()
    } else {
        Vec3::Z * mid.y.signum()
    };
    for edge in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let along = edge.cross(Vec3::Y);
        let reach = along.abs().dot(half);
        let bank = edge * half;
        let pier = rich && edge == -outward;
        if pier {
            fishing_stand(&mut marsh, bank + Vec3::Y * 0.07, outward, rng);
        }
        let max = if rich { 69 } else { 7 };
        let n = ((reach * 8.).ceil() as u32).clamp(2, max);
        for i in 0..n {
            let shift = reach * (2. * i as f32 / n as f32 - 1.);
            if pier && shift.abs() < 0.87 {
                continue;
            }
            let p = bank + along * shift - edge * rng.range(0.02, 0.31);
            if i == 0 || rng.unit() < 0.48 {
                let rock = Vec3::new(0.44, rng.range(0.11, 0.39), 0.42);
                wood::slate(&mut marsh, p, rock, rng);
            }
            reeds(&mut plants, p - 0.05 * Vec3::Y, rng);
            if rich {
                // Rounded, silty corners taper into little reed islands.
                // Keep the outside bank on the server collision boundary.
                let corner = (shift.abs() / reach).powi(5);
                let shoal = (shift * 1.7 + mid.x).sin().max(0.) * 0.64 + corner * 1.21;
                let tongue = p - edge * (0.21 + shoal);
                reeds(&mut plants, tongue, rng);
                if shoal > 0.24 {
                    let rock = Vec3::new(0.46, rng.range(0.11, 0.33), 0.49);
                    wood::slate(&mut marsh, p.lerp(tongue, 0.54), rock, rng);
                    reeds(&mut plants, p.lerp(tongue, 0.43), rng);
                }
                if rng.unit() < 0.52 {
                    let pad =
                        tongue - edge * rng.range(0.25, 1.24) + Vec3::Y * rng.range(0.014, 0.029);
                    lily(&mut marsh, pad, rng);
                }
            }
        }
    }
    garden::bed(draw, plants, origin);
    if rich {
        motes(draw, pond, Vec3::new(1.1, 4.6, 2.8), rng);
    }
    draw.detail(marsh, origin);
}
