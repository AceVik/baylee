//! The sea begins half a metre below the old wall. Put the ironwork and
//! piling outside the walkable face so heroes can approach the water.
use super::{
    BRONZE, COPPER, Drift, GOLD, INK, IRON, IVORY, Landmark, Painter, Patch, SAND, Scatter, TEAL,
    TIMBER, fire, matte, radial,
};
use bevy::{light::NotShadowCaster, prelude::*};

pub(super) const BERTHS: [f32; 3] = [-12., 0., 12.];

fn bollard(art: &mut Patch, at: Vec3) {
    art.stem(
        at - Vec3::Y * 0.85,
        at + Vec3::Y * 0.44,
        0.139,
        0.112,
        9,
        TIMBER,
    );
    for y in [-0.31, 0.12, 0.37] {
        art.column(at + Vec3::Y * y, 0.064, 0.129, 9, IRON);
    }
    art.column(at + Vec3::Y * 0.45, 0.029, 0.132, 9, COPPER);
    for y in [0.19, 0.24, 0.29] {
        art.column(at + Vec3::Y * y, 0.046, 0.14, 9, SAND);
    }
}

fn wharf(rng: &mut Scatter) -> Patch {
    let mut deck = Patch::default();
    for x in [-1.85, 0., 1.85] {
        deck.block(
            Vec3::new(x, -0.26, 10.),
            Vec3::new(0.23, 0.32, 12.07),
            TIMBER,
        );
    }
    for i in 0..48 {
        let centre = Vec3::new(0., -0.058, 4.125 + i as f32 * 0.25);
        let dye = rng.pick(&[
            0x87_54_35,
            0x93_65_45,
            0x80_51_32u32,
            0x79_4d_32u32,
            0xa4_6f_4c,
        ]);
        deck.block(centre, Vec3::new(rng.range(3.96, 4.), 0.129, 0.237), dye);
        // Long, intermittent splits parallel to the grain.
        let top = centre + Vec3::Y * 0.065;
        for _ in 0..4 {
            let at = top + Vec3::new(rng.range(-1.6, 1.18), 0., rng.range(-0.094, 0.094));
            let end = at + Vec3::X * rng.range(0.17, 0.66);
            deck.tri(at - Vec3::Z * 0.012, at + Vec3::Z * 0.012, end, TIMBER);
        }
        for x in [-1.84, 1.84] {
            deck.band(top + Vec3::X * x, 0., 0.031, 6, IRON);
        }
    }
    for sign in [-1., 1.] {
        for j in 0..=6 {
            let at = Vec3::new(2.02 * sign, 0., 4.14 + j as f32 * 1.95);
            bollard(&mut deck, at);
            if j < 6 {
                deck.stem(
                    at - Vec3::Y * 0.69,
                    at + Vec3::Z * 1.95 - Vec3::Y * 0.16,
                    0.061,
                    0.064,
                    5,
                    BRONZE,
                );
            }
        }
        deck.block(
            Vec3::new(1.95 * sign, 0.055, 10.),
            Vec3::new(0.103, 0.08, 11.85),
            TIMBER,
        );
    }
    deck
}

fn foundation(art: &mut Patch) {
    art.stem(Vec3::NEG_Y * 0.1, Vec3::Y * 0.43, 2.36, 2.14, 24, IRON);
    art.stem(Vec3::Y * 0.43, Vec3::Y * 0.63, 2.14, 1.94, 24, COPPER);
    for (lo, hi, dye) in [
        (0.63, 1.56, IVORY),
        (1.56, 2.32, TEAL),
        (2.32, 3.04, IVORY),
        (3.04, 3.76, TEAL),
        (3.76, 4.57, IVORY),
    ] {
        let radius = |y| 1.99 - y * 0.203;
        art.stem(Vec3::Y * lo, Vec3::Y * hi, radius(lo), radius(hi), 24, dye);
    }
    for i in 0..8 {
        let d = radial(i, 8);
        let anchor = d * 1.776 + Vec3::Y * 0.61;
        art.stem(anchor, d * 1.06 + Vec3::Y * 4.6, 0.108, 0.055, 6, BRONZE);
        let trim = d * 1.042 + Vec3::Y * 3.94;
        art.stem(trim, d * 1.526 + Vec3::Y * 4.66, 0.083, 0.095, 6, BRONZE);
        art.column(d * 1.377 + Vec3::Y * 4.78, 1.476, 0.058, 6, INK);
    }
    for (y, r, h, dye) in [
        (4.56, 1.48, 0.16, IRON),
        (4.72, 1.6, 0.105, GOLD),
        (4.825, 1.128, 0.18, INK),
        (6.11, 1.53, 0.085, COPPER),
    ] {
        art.column(Vec3::Y * y, h, r, 24, dye);
    }
    art.stem(Vec3::Y * 6.195, Vec3::Y * 7.31, 1.48, 0.21, 16, TEAL);
    art.bud(Vec3::Y * 7.35, Vec3::new(0.19, 0.36, 0.19), GOLD);
    for i in 0..24 {
        let p = radial(i, 24) * 1.551 + Vec3::Y * 4.815;
        let q = radial(i + 1, 24) * 1.551 + Vec3::Y * 4.815;
        art.column(p, 0.54, 0.024, 6, BRONZE);
        for y in [0.18, 0.51] {
            art.stem(p + Vec3::Y * y, q + Vec3::Y * y, 0.027, 0.027, 6, GOLD);
        }
    }
}

/// A pair of amber lenses turns around the lamp. The lamp itself is fixed
/// and the guard rails darken its silhouette against open water.
fn beacon(draw: &mut Painter) {
    let at = Vec3::X * 19.;
    let mut tower = Patch::default();
    foundation(&mut tower);
    let mesh = draw.meshes.add(tower.mesh());
    let owner = draw.building(mesh, Transform::from_translation(at), 2.37, 7.71);
    let origin = at + Vec3::Y * 5.56;
    let mut panes = Patch::default();
    panes.bud(Vec3::ZERO, Vec3::new(0.47, 0.57, 0.47), IVORY);
    for sign in [-1., 1.] {
        let axis = Vec3::X * sign;
        for i in -3..=3 {
            let y = i as f32 * 0.13;
            let v = axis * (1.07 - y * y) + Vec3::Y * y;
            panes.block(v, Vec3::new(0.137, 0.109, 0.92 - 2. * y * y), GOLD);
        }
    }
    let glow = draw.materials.add(StandardMaterial {
        unlit: true,
        base_color: Color::linear_rgb(4.5, 2.6, 1.6),
        ..matte()
    });
    let mesh = draw.meshes.add(panes.mesh());
    let lens = draw.prop(mesh, glow, Transform::from_translation(origin));
    draw.commands.entity(lens).insert((
        NotShadowCaster,
        fire::Mount(owner),
        Drift {
            origin,
            speed: 0.76,
            swing: Vec3::ZERO,
            spin: 1.,
        },
    ));
    crate::camera::lantern(draw.commands, draw.parent, origin);
}

/// The derrick stands over the west breakwater on an inaccessible timber raft.
fn derrick(draw: &mut Painter) {
    let mut crane = Patch::default();
    for x in [-1.14, 1.14] {
        for z in [-1.12, 1.12] {
            bollard(&mut crane, Vec3::new(x, 0., z));
        }
    }
    crane.block(Vec3::NEG_Y * 0.17, Vec3::new(2.49, 0.33, 2.49), TIMBER);
    crane.column(Vec3::ZERO, 0.25, 1.063, 12, IRON);
    crane.column(Vec3::Y * 0.22, 0.16, 0.97, 12, BRONZE);
    crane.column(Vec3::Y * 0.34, 4.92, 0.196, 8, TIMBER);
    let tip = Vec3::new(2.52, 4.15, 0.96);
    for z in [-0.59, 0.59] {
        let anchor = Vec3::new(0., 0.42, z);
        crane.stem(anchor, tip, 0.152, 0.11, 6, BRONZE);
        crane.stem(anchor, Vec3::Y * 3.69, 0.11, 0.091, 6, TIMBER);
    }
    crane.stem(tip, Vec3::Y * 4.15, 0.1, 0.1, 8, TIMBER);
    crane.stem(tip, Vec3::Y * 5.26, 0.029, 0.029, 5, IRON);
    crane.stem(tip, tip - Vec3::Y * 2.35, 0.031, 0.031, 5, IRON);
    let axle = Vec3::Z * 0.27;
    crane.stem(tip - axle, tip + axle, 0.194, 0.194, 12, COPPER);
    let centre = tip - Vec3::Y * (314. / 100.);
    crane.block(centre, Vec3::splat(1.), BRONZE);
    for x in [-0.326, 0.326] {
        let knot = centre + Vec3::X * x;
        crane.block(knot, Vec3::new(0.096, 1.047, 1.047), IRON);
        crane.stem(
            knot + Vec3::Y * 0.514,
            tip - Vec3::Y * 2.29,
            0.036,
            0.036,
            5,
            SAND,
        );
    }
    let mesh = draw.meshes.add(crane.mesh());
    draw.building(mesh, Transform::from_xyz(-19., 0., 5.53), 2.04, 5.26);
}

pub(super) fn quay(draw: &mut Painter) {
    let mut rng = Scatter(0x61_76_3e_09);
    let mut wall = Patch::default();
    wall.block(Vec3::new(0., -0.45, 3.84), Vec3::new(68., 0.85, 0.36), IRON);
    for i in -40..40 {
        let x = (i as f32 + 0.5) * 0.8;
        let stone = rng.pick(&[0x69_69_62, 0x78_72_63, 0x89_7c_6c]);
        let at = Vec3::new(x, -0.18, 4.);
        wall.block(at, Vec3::new(0.787, 0.34, 0.21), stone);
        if BERTHS.iter().any(|pier| (x - pier).abs() < 2.3) {
            continue;
        }
        wall.block(at + Vec3::Y * 0.22, Vec3::new(0.79, 0.16, 0.28), SAND);
        if i % 2 == 0 {
            bollard(&mut wall, at + Vec3::Y * 0.26);
        }
    }
    draw.detail(wall, Vec3::ZERO);
    let boards = draw.meshes.add(wharf(&mut rng).mesh());
    for x in BERTHS {
        draw.prop(
            boards.clone(),
            draw.matte.clone(),
            Transform::from_xyz(x, 0., 0.),
        );
        draw.landmark(Landmark::Lamp, Vec3::new(x - 1.98, 0., 4.14), 0.);
    }
    beacon(draw);
    derrick(draw);
}
