//! Sonnenhain. The shops open onto an inlaid stone plaza; the north road
//! crosses a canal under the crystal gate.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::{
    BRONZE, Drift, GOLD, INK, Landmark, Painter, Patch, Scatter, TEAL, garden, market, radial,
};

const HOUSES: [(f32, f32); 6] = [
    (-9.0, -4.0),
    (9.0, -4.0),
    (-9.0, 6.0),
    (9.0, 6.0),
    (-9.0, -18.0),
    (9.0, -18.0),
];

fn compass(p: &mut Patch) {
    // Concentric rings inlaid in the pavers, with split-colour enamel petals.
    let origin = Vec3::Y * 0.006;
    for (inner, outer, paint) in [
        (1.56, 1.77, INK),
        (1.77, 1.83, GOLD),
        (1.83, 2.04, 0x36_73_75),
        (2.04, 2.285, 0xcd_b0_79),
        (2.285, 2.36, TEAL),
        (3.04, 3.09, GOLD),
        (3.09, 3.13, BRONZE),
        (5.16, 5.29, BRONZE),
        (5.29, 5.34, 0xc3_9b_5c),
    ] {
        p.band(origin, inner, outer, 96, paint);
    }
    for i in 0..24 {
        let v = radial(i, 24);
        let side = v.cross(Vec3::Y);
        let tip = origin + v * if i % 3 == 0 { 3.04 } else { 2.74 };
        let base = origin + v * 2.36;
        let heart = origin + v * 2.49;
        p.tri(base, tip, heart + side * 0.15, TEAL);
        p.tri(tip, base, heart - side * 0.15, 0x4c_8c_8c);
        let marker = origin * 1.5 + radial(2 * i + 1, 48) * 2.18;
        p.band(marker, 0.0, 0.05, 6, GOLD);
    }
    for i in 0..96 {
        let a = radial(i, 96);
        let b = radial((i + 1) % 96, 96);
        let shade = if i % 2 == 0 { 0x28_52_52 } else { 0x3e_65_60 };
        p.quad(
            origin + a * 4.93,
            origin + a * 5.16,
            origin + b * 5.16,
            origin + b * 4.93,
            shade,
        );
        let mid = origin * 1.5 + (a + b) * 2.522;
        p.band(mid, 0.0, if i % 4 == 0 { 0.094 } else { 0.046 }, 4, GOLD);
    }
}

fn roads(draw: &mut Painter, rng: &mut Scatter) {
    let mut decor = Patch::default();
    // Thin brass-set curbs with intermittent missing stones.
    for sign in [-1.0, 1.0] {
        for i in -48..21 {
            let z = i as f32 * 0.5;
            if (-13.24..-8.75).contains(&z) || rng.unit() < 0.04 {
                continue;
            }
            let at = Vec3::new(5.72 * sign, 0.005, z);
            let slate = rng.pick(&[0x4a_51_4c, 0x52_5b_58, 0x69_63_58]);
            decor.floor(at, Vec2::new(0.217, 0.49), slate);
            decor.floor(
                at - Vec3::X * 0.127 * sign,
                Vec2::new(0.03, 0.49),
                0xba_86_45,
            );
            if i % 4 == 0 {
                decor.band(at + Vec3::Y * 0.006, 0.0, 0.069, 4, 0xba_92_60);
            }
        }
    }
    compass(&mut decor);
    draw.inlay(decor, Vec3::ZERO);
}

fn quayside(
    canal: &mut Patch,
    plants: &mut garden::Planting,
    side: f32,
    z: f32,
    sign: f32,
    rng: &mut Scatter,
) {
    let start = Vec3::new(side * 2.52, 0.0, z + sign * 0.035);
    let along = Vec3::X * side;
    let dark = 0x2d_35_33;
    let bronze = 0x83_5d_39;
    let finish = 0xc3_95_54;
    canal.block(
        start + along * 32.0 - Vec3::Y * 0.33,
        Vec3::new(64.0, 0.93, 0.32),
        dark,
    );
    // Three courses of ashlar. The submerged joints darken at the waterline.
    for i in 0..60 {
        let p = start + along * (0.32 + i as f32 * 0.64);
        for j in 0..3 {
            let q = p + Vec3::Y * (0.012 - j as f32 * 0.236) + along * (j % 2) as f32 * 0.32;
            let tint = if j == 2 {
                rng.pick(&[0x33_44_3e, 0x2e_3d_39, 0x37_45_44])
            } else {
                rng.pick(&[0x65_68_60, 0x74_69_59, 0x65_63_5b, 0x58_58_55])
            };
            canal.block(q, Vec3::new(0.623, 0.221, rng.range(0.356, 0.402)), tint);
        }
        let cap = rng.pick(&[0x97_85_6d, 0x9a_8d_75, 0x88_7f_6d]);
        canal.block(p + Vec3::Y * 0.20, Vec3::new(0.634, 0.135, 0.49), cap);
        if i % 3 == 0 {
            let stem = p + Vec3::Y * 0.24;
            canal.column(stem, 0.53, 0.093, 8, dark);
            for h in [0.03, 0.42] {
                canal.column(stem + Vec3::Y * h, 0.063, 0.115, 8, bronze);
            }
            canal.bud(
                stem + Vec3::Y * 0.54,
                Vec3::new(0.077, 0.124, 0.077),
                finish,
            );
            let point = |j| {
                let t = j as f32 / 5.0;
                stem + along * (t * 1.92) + Vec3::Y * (0.40 - 0.86 * t * (1.0 - t))
            };
            for j in 0..5 {
                canal.stem(point(j), point(j + 1), 0.032, 0.032, 5, 0x49_37_29);
            }
        }
        if rng.unit() < 0.27 {
            let root = p - Vec3::Z * sign * 0.15 + Vec3::Y * 0.063;
            garden::shrub(plants, root, rng.range(0.39, 0.68), rng);
        }
    }
}

fn bridge(draw: &mut Painter, rng: &mut Scatter) {
    let mut canal = Patch::default();
    let mut plants = garden::Planting::default();
    let iron = 0x26_37_37;
    let brass = 0xbf_8b_4c;
    for x in [-1.0, 1.0] {
        for (z, sign) in [(-9.0, 1.0), (-13.0, -1.0)] {
            let post = Vec3::new(x * 2.63, 0.275, z);
            draw.landmark(Landmark::Lamp, post, 0.0);
            quayside(&mut canal, &mut plants, x, z, sign, rng);
        }
        let edge = Vec3::new(x * 2.65, 0.0, -11.0);
        canal.block(
            edge - Vec3::Y * 0.61,
            Vec3::new(0.38, 1.52, 4.0),
            0x58_54_4b,
        );
        for i in 0..8 {
            let p = edge + Vec3::Z * (i as f32 - 3.5) * 0.50;
            let tint = rng.pick(&[0x89_7a_64u32, 0x99_89_73, 0x8e_82_6f]);
            canal.block(p + Vec3::Y * 0.205, Vec3::new(0.44, 0.12, 0.49), tint);
            canal.column(p, 0.825, 0.054, 8, iron);
            canal.column(p + Vec3::Y * 0.29, 0.056, 0.078, 8, brass);
            canal.column(p + Vec3::Y * 0.72, 0.046, 0.072, 8, brass);
            if i < 7 {
                let diamond = p + Vec3::Z * 0.25 + Vec3::Y * 0.577;
                for y in [-1.0, 1.0] {
                    for z in [-1.0, 1.0] {
                        canal.stem(
                            diamond + Vec3::Y * y * 0.182,
                            diamond + Vec3::Z * z * 0.20,
                            0.02,
                            0.02,
                            5,
                            iron,
                        );
                    }
                }
                canal.bud(diamond, Vec3::splat(0.052), brass);
            }
        }
        for y in [0.38, 0.8] {
            canal.block(edge + Vec3::Y * y, Vec3::new(0.098, 0.08, 4.0), iron);
        }
        canal.block(edge + Vec3::Y * 0.846, Vec3::new(0.124, 0.027, 3.98), brass);
    }
    draw.detail(canal, Vec3::ZERO);
    garden::bed(draw, plants, Vec3::ZERO);
    let mut spray = Patch::default();
    for i in 0..8 {
        for _ in 0..7 {
            let drop = radial(i, 8) * rng.range(1.05, 1.29)
                + Vec3::Y * rng.range(0.45, 0.58)
                + Vec3::X * rng.range(-0.09, 0.09);
            spray.bud(drop, Vec3::splat(rng.range(0.008, 0.027)), 0xca_ff_fc);
        }
    }
    draw.sparkle(
        spray,
        Drift {
            speed: 4.4,
            swing: Vec3::Y * 0.046,
            spin: 0.0,
            origin: Vec3::ZERO,
        },
    );
}

/// Nela's folded score bobs just off the towpath she patrols.
fn paper_boat(draw: &mut Painter) {
    let mut hull = Patch::default();
    let parchment = 0xff_e8_ba;
    let fold = 0xc3_9d_70;
    let ink = 0x4e_33_27;
    let crest = Vec3::new(-0.09, 0.58, 0.0);
    for sign in [-1.0, 1.0] {
        let prow = Vec3::new(0.54 * sign, 0.234, 0.0);
        let seam = Vec3::new(0.0, 0.143, sign * 0.195);
        for side in [-1.0, 1.0] {
            let keel = Vec3::new(side * 0.29, -0.047, sign * 0.111);
            let tip = Vec3::new(0.54 * side, 0.234, 0.0);
            let tint = if side * sign > 0.0 { fold } else { parchment };
            hull.tri(seam, keel, tip, tint);
            hull.tri(
                crest,
                seam,
                tip,
                if side > 0.0 { parchment } else { 0xe7_c7_92 },
            );
        }
        hull.tri(
            prow,
            Vec3::new(sign * 0.29, -0.047, 0.111),
            Vec3::new(sign * 0.29, -0.047, -0.111),
            fold,
        );
        hull.tri(
            seam,
            Vec3::new(-0.29, -0.047, sign * 0.111),
            Vec3::new(0.29, -0.047, sign * 0.111),
            0x92_65_51,
        );
    }
    // Staff and inked notes follow the sloping paper, above the fold.
    let score = |x: f32, y: f32| {
        let tip = Vec3::new(0.54, 0.234, 0.0);
        let edge = Vec3::new(0.0, 0.143, 0.195);
        edge + (tip - edge) * x + (crest - edge) * y + Vec3::Z * 0.006
    };
    for i in 0..5 {
        let y = 0.17 + i as f32 * 0.055;
        hull.stem(score(0.08, y), score(0.55, y), 0.0026, 0.0026, 4, ink);
    }
    for (x, y) in [(0.16, 0.17), (0.29, 0.28), (0.43, 0.225)] {
        hull.bud(score(x, y), Vec3::splat(0.017), ink);
        hull.stem(
            score(x + 0.019, y),
            score(x + 0.019, y + 0.16),
            0.0045,
            0.0045,
            4,
            ink,
        );
    }
    let origin = Vec3::new(10.47, -0.52, -10.65);
    let boat = draw.detail(hull, origin);
    draw.commands.entity(boat).insert(Drift {
        origin,
        speed: 0.72,
        swing: Vec3::new(0.45, 0.019, 0.09),
        spin: 0.0,
    });
}

fn houses(draw: &mut Painter, rng: &mut Scatter) {
    for ((x, z), landmark) in HOUSES.into_iter().zip([
        Landmark::Tavern,
        Landmark::House,
        Landmark::House,
        Landmark::Townhouse,
        Landmark::Townhouse,
        Landmark::Clock,
    ]) {
        draw.landmark(landmark, Vec3::new(x, 0.0, z), -0.13 * x.signum());
    }
    let mut pennants = Patch::default();
    for s in [-1.0, 1.0] {
        for z in [-1.58, 3.52] {
            draw.landmark(Landmark::Lamp, Vec3::new(s * 5.91, 0.0, z), 0.0);
        }
        market::bunting(
            &mut pennants,
            Vec3::new(s * 6.18, 3.87, -2.11),
            Vec3::new(s * 6.18, 3.87, 4.1),
        );
        for z in [-27.0, -17.7, -4.0, 5.6, 14.2, 23.3, 31.7] {
            draw.landmark(
                Landmark::Townhouse,
                Vec3::new(s * 28.0, 0.0, z),
                -s * FRAC_PI_2,
            );
        }
        for (x, house) in [
            (4.1, Landmark::House),
            (12.3, Landmark::Tavern),
            (20.5, Landmark::Townhouse),
            (28.7, Landmark::House),
        ] {
            draw.landmark(house, Vec3::new(s * x, 0.0, -29.0), 0.0);
        }
        for x in [9.5, 17.0, 24.5] {
            for z in [-20.3, -6.5, 5.9, 15.4, 21.0] {
                let mut park = garden::Planting::default();
                let r = rng.range(0.95, 1.57);
                garden::tree(
                    &mut park,
                    Vec3::ZERO,
                    r,
                    [0x19_32_2c, 0x38_62_47, 0x98_a7_55],
                    rng,
                );
                garden::canopy(
                    draw,
                    park,
                    Vec3::new(s * (x + 4.15), 0.0, z),
                    1.86 * r,
                    4.3 * r,
                );
            }
        }
    }
    draw.detail(pennants, Vec3::ZERO);
}

pub(super) fn paint(draw: &mut Painter) {
    let mut rng = Scatter(0x530a_e942);
    roads(draw, &mut rng);
    draw.landmark(Landmark::Fountain, Vec3::ZERO, 0.0);
    market::stalls(draw, &mut rng);
    garden::planters(draw, &mut rng);
    houses(draw, &mut rng);
    bridge(draw, &mut rng);
    paper_boat(draw);
    garden::lawns(draw, &mut rng);
}
