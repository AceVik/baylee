//! Moonbloom. The same three tones run from the racemes high in the
//! branches through the pollen around the trunks to the water lilies.

use bevy::prelude::*;

use super::{
    Cover, Drift, Halo, Mount, Painter, Patch, Planting, Print, Scatter, garden, glow, radial,
    radiance, rgb, tint, wood,
};

const ORCHID: u32 = 0xc3_73_f1;
const PEARL: u32 = 0xff_e8_fb;
const VIOLET: u32 = 0x71_43_99;
const GAIN: Vec3 = Vec3::new(1.9, 1.65, 2.45);

/// The branch has a stiff horizontal section and a loose hanging raceme.
/// Each successive whorl inherits more of the wind field at its junction.
fn garland(plants: &mut Planting, v: Vec3, size: f32, rng: &mut Scatter) {
    let stem = tint(0x66_4b_63);
    let span = v * rng.range(1.02, 1.59);
    let start = (span * 0.37 + Vec3::Y * rng.range(2.45, 2.93)) * size;
    let top = (span + Vec3::Y * rng.range(2.18, 2.84)) * size;
    let tip = top - (Vec3::Y * rng.range(0.43, 1.33) + v * rng.range(-0.15, 0.21)) * size;
    plants.stem(start, top, size * 0.013, stem, [0.03, 0.06]);
    plants.stem(top, tip, size * 0.007, stem, [0.06, 0.205]);
    let shade = tint(rng.pick(&[VIOLET, 0x44_40_83, 0x82_38_78]));
    let light = tint(rng.pick(&[PEARL, 0xfc_af_e7, 0xd7_c5_ff]));
    for j in 0..5 {
        let t = j as f32 * 0.191;
        let reach = size * (0.271 - 0.123 * t);
        let side = radial(j * 2, 5);
        let base = top.lerp(tip, t);
        let flower = shade.lerp(light, 0.14 + t * 0.82);
        let sway = 0.06 + t * 0.145;
        plants.leaf(
            Print::Raceme,
            base,
            reach * (side * 0.64 - Vec3::Y * 1.36),
            reach * 0.47,
            [shade, flower, flower.lerp(light, 0.72) * 1.43],
            [sway, sway + 0.03],
        );
    }
}

/// Slender pairs of pointed wings catch the light amid the lower pollen.
fn moths(draw: &mut Painter, at: Vec3, width: f32, rng: &mut Scatter) -> Entity {
    let mut dust = Patch::default();
    for i in 0..46 {
        let v = radial(i, 46);
        let centre = v * width * rng.range(0.49, 1.) + Vec3::Y * rng.range(-0.41, 0.8);
        let side = v.cross(Vec3::Y);
        let size = rng.range(0.011, 0.037);
        if i % 6 == 0 {
            for sign in [-1., 1.] {
                let edge = centre + v * 0.081 + side * 0.079 * sign + Vec3::Y * 0.047;
                dust.tri_coloured(
                    centre - v * 0.024,
                    edge,
                    centre + side * 0.053 * sign,
                    [rgb(ORCHID), rgb(0xbe_ff_ff), rgb(PEARL)],
                );
            }
        } else {
            let up = Vec3::Y * size;
            dust.quad(
                centre - up,
                centre + side * size,
                centre + up,
                centre - side * size,
                PEARL,
            );
        }
    }
    let id = radiance(draw, dust, at, GAIN);
    draw.commands.entity(id).insert(Halo::Moths {
        phase: rng.range(0., 6.),
        centre: at,
    });
    id
}

/// A suspended crescent sweeps under the first tree's southern branches.
/// It shares the visibility of the crown when the hero passes behind it.
fn crescent(draw: &mut Painter, owner: Entity, at: Vec3) {
    let mut moon = Patch::default();
    let side = Vec3::new(0.92, 0., -0.39);
    let up = Vec3::new(-0.18, 0.86, -0.46);
    let point = |t: f32, inner: bool| {
        let x = 2. * t - 1.;
        let y = (1. - x * x).sqrt();
        x * side * 0.8 - up * y * if inner { 0.27 } else { 0.49 }
    };
    for i in 0..24 {
        let a = i as f32 / 24.;
        let b = (i + 1) as f32 / 24.;
        moon.quad(
            point(a, false),
            point(a, true),
            point(b, true),
            point(b, false),
            0xff_d9_93,
        );
    }
    moon.bud(up * 0.21, Vec3::new(0.142, 0.28, 0.142), 0xb8_fa_ff);
    for i in -3..=3 {
        let t = 0.5 + i as f32 * 0.115;
        let p = point(t, false);
        let end = p - Vec3::Y * (0.46 - 0.112 * (i as f32).abs());
        moon.stem(p, end, 0.008, 0.005, 3, ORCHID);
        moon.bud(end, Vec3::new(0.034, 0.072, 0.034), PEARL);
    }
    let id = radiance(draw, moon, at, GAIN);
    draw.commands.entity(id).insert((
        Mount(owner),
        Drift {
            origin: at,
            speed: 0.85,
            swing: Vec3::Y * 0.13,
            spin: 0.,
        },
    ));
    glow(draw, at, Color::srgb(0.89, 0.47, 1.));
}

pub(super) fn tree(draw: &mut Painter, at: Vec3, r: f32, prime: bool, rng: &mut Scatter) {
    let size = r * if prime { 0.94 } else { rng.range(0.79, 1.12) };
    let palette = if prime {
        [0x2d_15_55, 0x9b_47_bf, 0xff_be_fa]
    } else {
        rng.pick(&[
            [0x19_1e_43, 0x58_45_92, 0xe9_a6_f6],
            [0x10_28_3a, 0x2b_68_70, 0xa2_cc_c6],
            [0x27_18_39, 0x8c_42_88, 0xff_b3_db],
        ])
    };
    let mut plants = Planting::default();
    garden::tree(&mut plants, Vec3::ZERO, size, palette, rng);
    let count = if prime { 93 } else { 37 };
    for i in 0..count {
        let v = radial(i, count);
        if prime && v.z > 0.85 {
            continue;
        }
        garland(&mut plants, v, size, rng);
    }
    for i in 0..24 {
        let v = radial(i, 24);
        let root = v * rng.range(0.45, 0.79) * r;
        let tip = root + r * (v * 0.24 + Vec3::Y * rng.range(0.09, 0.26));
        plants.leaf(
            Print::Fern,
            root,
            tip - root,
            r * 0.11,
            [tint(0x13_36_41), tint(0x31_70_71), tint(0x80_d7_bc)],
            [0., 0.04],
        );
    }
    let owner = garden::bed(draw, plants, at);
    draw.commands.entity(owner).insert(Cover {
        radius: 1.85 * size,
        height: 4.38 * size,
        transparent: false,
    });
    if prime || rng.unit() < 0.52 {
        let id = moths(draw, at + Vec3::Y * 0.96, r * 1.33, rng);
        draw.commands.entity(id).insert(Mount(owner));
    }
    if prime {
        crescent(draw, owner, at + r * Vec3::new(0.2, 1.04, 0.65));
    }
}

/// Alternating whorls of folded petals above a broad blue-green pad.
fn lotus(patch: &mut Patch, lit: &mut Patch, p: Vec3, size: f32) {
    let base = rgb(0x6a_3a_82);
    let edge = rgb(0xf7_b5_ef);
    for i in 0..13 {
        let a = p + radial(i, 14) * size * 1.28;
        let b = p + radial(i + 1, 14) * size * 1.28;
        let rim = rgb(if i % 3 == 0 { 0x57_92_88 } else { 0x39_80_72 });
        patch.tri_coloured(p + Vec3::Y * 0.018, a, b, [rgb(0x14_48_54), rim, rim]);
    }
    for ring in 0..2 {
        let (reach, rise) = if ring == 0 { (1.0, 0.52) } else { (0.55, 0.89) };
        for i in 0..8 {
            let v = radial(2 * i + ring, 16);
            let side = v.cross(Vec3::Y) * size * 0.23;
            let tip = p + (v * reach + Vec3::Y * rise) * size;
            let centre = p.lerp(tip, 0.6) - Vec3::Y * size * 0.087;
            let ridge = centre + Vec3::Y * size * 0.092;
            for x in [-side, side] {
                patch.tri_coloured(p, centre + x, ridge, [base, edge, rgb(ORCHID)]);
                patch.tri_coloured(centre + x, tip, ridge, [edge, rgb(PEARL), rgb(ORCHID)]);
            }
        }
    }
    lit.bud(
        p + Vec3::Y * 0.61 * size,
        Vec3::splat(size * 0.24),
        0xff_de_a5,
    );
}

/// Moss and water irises break up the four corners that would otherwise
/// give away the rectangular collision footprint. Keep roots in the shallows.
fn shoals(bank: &mut Patch, sedge: &mut Planting, lit: &mut Patch, half: Vec3, at: Vec3) {
    let mut rng = Scatter(at.x.to_bits().rotate_left(11) ^ at.z.to_bits());
    for i in [1, 3, 5, 7] {
        let corner = radial(i, 8).signum();
        let span = rng.range(0.8, 1.64).min(half.x.min(half.z) * 0.62);
        for j in 0..12 {
            let tangent = radial(j, 48);
            let d = tangent * span * rng.range(0.43, 1.08) + Vec3::new(0.14, 0., 0.14);
            let base = corner * (half - d);
            if j % 3 == 0 {
                wood::slate(bank, base, Vec3::new(0.41, 0.25, 0.38), &mut rng);
            }
            let green = [0x1b_3d_45, 0x3c_76_6a, 0xb9_cf_8a].map(tint);
            for k in 0..4 {
                let v = radial(k + j, 4);
                sedge.leaf(
                    Print::Fern,
                    base,
                    (v + Vec3::Y * rng.range(0.56, 1.06)) * 0.43,
                    0.176,
                    green,
                    [0., 0.077],
                );
            }
            if j % 2 == 0 {
                let tip = base + Vec3::Y * rng.range(0.34, 0.73);
                sedge.stem(base, tip, 0.014, green[1], [0., 0.046]);
                for k in 0..5 {
                    let v = radial(k, 5);
                    sedge.leaf(
                        Print::Petal,
                        tip,
                        v * 0.126 + Vec3::Y * 0.087,
                        0.066,
                        [tint(ORCHID), tint(PEARL), tint(PEARL) * 1.8],
                        [0.046, 0.061],
                    );
                }
                lit.bud(tip + Vec3::Y * 0.052, Vec3::splat(0.042), 0xff_cc_82);
            }
        }
    }
}

pub(super) fn pool(draw: &mut Painter, rect: Rect, rng: &mut Scatter) {
    let mid = rect.center();
    let at = Vec3::new(mid.x, 0.04, mid.y);
    let half = Vec3::new(rect.width(), 0., rect.height()) * 0.5;
    let mut bank = Patch::default();
    let mut lit = Patch::default();
    let mut sedge = Planting::default();
    for out in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let across = out.cross(Vec3::Y);
        let reach = across.abs().dot(half);
        let depth = out.abs().dot(half);
        let steps = ((reach * 4.9).ceil() as u32).clamp(4, 56);
        for i in 0..steps {
            let t = 2. * i as f32 / steps as f32 - 1.;
            let shore = out * depth + across * t * reach;
            let bay = 0.13 * (1.7 * t * reach + mid.x).sin();
            let inset = (0.24 + bay + 1.3 * t.powi(6)).min(depth * 0.42);
            for j in 0..=u32::from(inset > 0.64) {
                let p = shore - out * (inset / (j + 1) as f32);
                if i % 3 != 1 || j > 0 {
                    let scale = Vec3::new(0.45, rng.range(0.14, 0.45), 0.49);
                    wood::slate(&mut bank, p, scale, rng);
                }
                let length = rng.range(0.31, 0.99);
                for k in 0..4 {
                    let v = radial(k, 4);
                    let tip = (Vec3::Y + v * 0.38) * length;
                    sedge.leaf(
                        Print::Grass,
                        p - v * 0.056 - Vec3::Y * 0.06,
                        tip,
                        0.16,
                        [tint(0x13_34_45), tint(0x36_7d_79), tint(0xa6_d9_a5)],
                        [0., 0.123],
                    );
                }
            }
            if rng.unit() < 0.19 {
                let p = shore - out * (inset + rng.range(0.49, 1.56)).min(depth);
                lotus(
                    &mut bank,
                    &mut lit,
                    p + Vec3::Y * 0.021,
                    rng.range(0.18, 0.33),
                );
            }
        }
    }
    shoals(&mut bank, &mut sedge, &mut lit, half, at);
    lotus(&mut bank, &mut lit, Vec3::Y * 0.028, 0.76);
    garden::bed(draw, sedge, at);
    draw.detail(bank, at);
    radiance(draw, lit, at, GAIN);
    moths(
        draw,
        at + Vec3::Y * 0.73,
        rect.size().min_element() * 0.34,
        rng,
    );
    glow(draw, at + Vec3::Y * 0.88, Color::srgb(0.69, 0.47, 1.));
}
