//! A pair of packet ships at their moorings. The hull, frames, shrouds
//! and billowed sails move together with the tide as a single mesh.

use super::{
    BRONZE, COPPER, Cover, Drift, GOLD, INK, IRON, IVORY, Painter, Patch, RUBY, SAND, TEAL, TIMBER,
    matte, shore,
};
use bevy::prelude::*;

fn hull(art: &mut Patch, colour: u32) {
    // Beam and sheer along the keel, from transom to stem.
    let stations = [
        (-3.7, 0.83, 1.08),
        (-3.1, 1.09, 0.92),
        (-1.6, 1.27, 0.8),
        (0., 1.30, 0.77),
        (1.7, 1.16, 0.82),
        (3., 0.77, 0.94),
        (3.86, 0.08, 1.36),
    ];
    let plank = |(z, w, h): (f32, f32, f32), side: f32, t: f32| {
        let beam = (1.0 - (1. - t).powi(2) * 0.63) * w;
        Vec3::new(side * beam, -0.5 + (h + 0.5) * t, z * (0.89 + 0.11 * t))
    };
    for ends in stations.windows(2) {
        let a = ends[0];
        let b = ends[1];
        for sign in [-1., 1.] {
            for (lo, hi, dye) in [
                (0., 0.33, IRON),
                (0.33, 0.54, TIMBER),
                (0.54, 0.62, BRONZE),
                (0.62, 0.746, colour),
                (0.746, 0.79, GOLD),
                (0.79, 0.93, INK),
                (0.93, 1., BRONZE),
            ] {
                art.quad(
                    plank(a, sign, lo),
                    plank(b, sign, lo),
                    plank(b, sign, hi),
                    plank(a, sign, hi),
                    dye,
                );
            }
            art.stem(
                plank(a, sign, 1.),
                plank(b, sign, 1.),
                0.07,
                0.07,
                7,
                COPPER,
            );
            for t in [0.25, 0.75] {
                let p = plank(a, sign, 0.86).lerp(plank(b, sign, 0.86), t);
                art.bud(p, Vec3::splat(0.055), GOLD);
            }
        }
        art.quad(
            plank(a, -1., 1.),
            plank(a, 1., 1.),
            plank(b, 1., 1.),
            plank(b, -1., 1.),
            0x99_62_39,
        );
    }
    for end in [stations[0], stations[6]] {
        art.quad(
            plank(end, -1., 0.),
            plank(end, 1., 0.),
            plank(end, 1., 1.),
            plank(end, -1., 1.),
            INK,
        );
    }
    let stem = Vec3::new(0., 1.36, 3.86);
    art.stem(
        stem - Vec3::Z * 1.52 - Vec3::Y * 0.56,
        stem + Vec3::new(0., 0.56, 1.23),
        0.103,
        0.057,
        8,
        TIMBER,
    );
    art.bud(stem + Vec3::Y * 0.16, Vec3::new(0.12, 0.23, 0.24), GOLD);
    for side in [-1., 1.] {
        for i in 0..3 {
            let at = Vec3::new(0.566 * side, 0.81, -1.19 - i as f32 * 0.581);
            art.column(at, 0.53, 0.264, 12, TIMBER);
            for y in [0.095, 0.412] {
                art.column(at + Vec3::Y * y, 0.043, 0.278, 12, IRON);
            }
        }
    }
}

fn rig(art: &mut Patch, colour: u32) {
    let mast = Vec3::new(0., 0.74, 0.46);
    let boom = mast + Vec3::Y * 3.99;
    let axis = Vec3::new(1.59, 0., 0.83);
    art.stem(mast, mast + Vec3::Y * 4.86, 0.112, 0.066, 9, TIMBER);
    art.stem(boom - axis, boom + axis, 0.064, 0.064, 8, BRONZE);
    art.column(boom, 0.22, 0.226, 10, INK);
    art.column(boom + Vec3::Y * 0.20, 0.044, 0.24, 10, COPPER);
    let peak = mast + Vec3::Y * 4.81;
    let tip = peak + Vec3::new(0.83, -0.096, 0.346);
    art.tri(peak, peak - Vec3::Y * 0.383, tip, colour);
    art.tri(peak - Vec3::Y * 0.42, peak - Vec3::Y * 0.383, tip, GOLD);
    let canvas = |x: f32, t: f32| {
        let belly = t * (1. - t) * 4.;
        boom + axis * x * (1. - 0.16 * t) - Vec3::Y * (t * (2.84 - x * x * 0.25))
            + Vec3::new(-0.25, 0., 0.52) * belly * (1. - x * x * 0.62)
    };
    for i in 0..10 {
        let x = i as f32 * 0.2 - 1.;
        for j in 0..10 {
            let t = j as f32 * 0.1;
            let dye = if j == 9 || i == 0 || i == 9 {
                colour
            } else if (4..=5).contains(&j) || (4..=5).contains(&i) {
                COPPER
            } else if i % 2 == 0 {
                IVORY
            } else {
                SAND
            };
            art.quad(
                canvas(x, t),
                canvas(x + 0.2, t),
                canvas(x + 0.2, t + 0.1),
                canvas(x, t + 0.1),
                dye,
            );
        }
    }
    for s in [-1., 1.] {
        let anchor = Vec3::new(1.21 * s, 0.81, -0.68);
        art.stem(peak, anchor, 0.017, 0.024, 5, IRON);
        art.stem(boom + axis * s, anchor, 0.019, 0.019, 5, SAND);
        art.stem(
            canvas(s, 1.),
            Vec3::new(1.02 * s, 0.858, 1.99),
            0.018,
            0.018,
            5,
            SAND,
        );
    }
    art.stem(peak, Vec3::new(0., 1.92, 5.09), 0.02, 0.02, 6, SAND);
    art.stem(peak, Vec3::new(0., 1.08, -3.69), 0.021, 0.021, 6, IRON);
}

fn vessel(draw: &mut Painter, colour: u32) -> Handle<Mesh> {
    let mut art = Patch::default();
    hull(&mut art, colour);
    rig(&mut art, colour);
    draw.meshes.add(art.mesh())
}

fn gulls(draw: &mut Painter) {
    let mut birds = Patch::default();
    for (x, y, z) in [
        (7., 4.7, 0.),
        (7.46, 4.35, -1.),
        (6.6, 4.56, -1.77),
        (7.7, 4.4, -2.14),
    ] {
        let at = Vec3::new(x, y, z);
        birds.bud(at, Vec3::new(0.068, 0.071, 0.187), IVORY);
        for side in [-1., 1.] {
            let wrist = at + Vec3::new(side * 0.28, 0.101, 0.);
            let tip = at + Vec3::new(side * 0.51, 0.037, 0.188);
            birds.tri(at - Vec3::Z * 0.09, at + Vec3::Z * 0.094, wrist, IVORY);
            birds.tri(at + Vec3::Z * 0.094, wrist, wrist + Vec3::Z * 0.118, IVORY);
            birds.tri(wrist, tip, wrist + Vec3::Z * 0.118, IRON);
        }
    }
    let origin = Vec3::new(1., 0., 14.1);
    let id = draw.detail(birds, origin);
    draw.commands.entity(id).insert(Drift {
        origin,
        speed: 0.33,
        spin: 1.,
        swing: Vec3::Y * 0.38,
    });
}

pub(super) fn moor(draw: &mut Painter) {
    let ships = [vessel(draw, TEAL), vessel(draw, RUBY)];
    for (mesh, x, z, heading, scale) in [
        (0, -6.25, 10., -0.085, 0.86),
        (1, 6.43, 11.3, 0.063, 1.),
        (1, -24., 21., 0.74, 1.15),
        (0, 17., 28., -1.42, 1.4),
        (0, -12., 38., -0.95, 1.27),
        (1, 33., 10., 0.69, 1.15),
    ] {
        let pose = Transform::from_xyz(x, shore::LEVEL, z)
            .with_rotation(Quat::from_rotation_y(heading))
            .with_scale(Vec3::splat(scale));
        // Occlude a stationary parent to avoid invalidating the world's
        // visibility pass on every wave. The hull uses its private finish.
        let finish = draw.materials.add(matte());
        let anchor = draw
            .commands
            .spawn((
                ChildOf(draw.parent),
                pose,
                Visibility::Inherited,
                MeshMaterial3d(finish.clone()),
                Cover {
                    radius: 2.9 * scale,
                    height: 5.7 * scale,
                    transparent: false,
                },
            ))
            .id();
        draw.commands.spawn((
            ChildOf(anchor),
            Mesh3d(ships[mesh].clone()),
            MeshMaterial3d(finish),
            Pickable::IGNORE,
            Transform::IDENTITY,
            Drift {
                origin: Vec3::ZERO,
                speed: 1.04 * scale,
                swing: Vec3::new(0.036, 0.059, 0.093),
                spin: 0.,
            },
        ));
    }
    gulls(draw);
}
