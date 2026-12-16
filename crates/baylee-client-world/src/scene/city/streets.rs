//! Brass direction lines meet in the market plaza. A second line of
//! buildings and turrets keeps the city in view beyond the walkable grid.

use super::{
    BRONZE, District, GOLD, INK, IRON, IVORY, Landmark, Painter, Patch, SAND, Scatter, TEAL,
    TIMBER, dungeon, radial,
};
use crate::scene::{garden, market};
use bevy::prelude::*;

fn compass(art: &mut Patch) {
    let at = Vec3::Y * 0.008;
    for (inner, outer, dye) in [
        (2.26, 2.38, BRONZE),
        (2.38, 2.44, GOLD),
        (2.44, 2.79, INK),
        (2.79, 2.94, TEAL),
        (2.94, 3.01, GOLD),
        (3.67, 3.73, BRONZE),
        (4.72, 4.76, GOLD),
        (5.19, 5.27, BRONZE),
        (5.27, 5.53, INK),
        (5.53, 5.6, GOLD),
    ] {
        art.band(at, inner, outer, 128, dye);
    }
    for i in 0..64 {
        let v = radial(i, 64);
        let side = v.cross(Vec3::Y);
        let rim = Vec3::Y * 0.013;
        art.band(
            rim + v * 5.4,
            0.,
            if i % 4 == 0 { 0.12 } else { 0.052 },
            4,
            if i % 4 == 0 { IVORY } else { GOLD },
        );
        if i % 2 == 0 {
            art.band(rim + v * 2.613, 0., 0.105, 4, 0x68_c7_bc);
        }
        if i % 4 != 0 {
            continue;
        }
        let length = if i % 8 == 0 { 5.14 } else { 4.21 };
        let tip = rim + v * length;
        let base = rim + v * 3.;
        let mid = rim + v * 3.37;
        let k = if i % 8 == 0 { 0.408 } else { 0.225 };
        for s in [-1., 1.] {
            let edge = mid + side * k * s;
            let inset = mid + side * (k - 0.065) * s + Vec3::Y * 0.003;
            art.tri(base, tip, edge, GOLD);
            art.tri(
                base + v * 0.07 + Vec3::Y * 0.003,
                tip - v * 0.185 + Vec3::Y * 0.003,
                inset,
                if s > 0. { TEAL } else { INK },
            );
        }
    }
}

fn route(art: &mut Patch, avenue: Vec3, anchor: f32, district: District) {
    let side = avenue.zyx();
    let width = if anchor.abs() < 1. { 1.53 } else { 1.815 };
    for i in -48..48 {
        let station = i as f32 * 0.5 + 0.25;
        let q = side * anchor + avenue * station;
        if (district == District::Docks && q.z > 3.9)
            || (district == District::Heights && q.length() < 5.55)
            || (station.abs() - 12.).abs() < 1.85
            || station.abs() < 1.6
        {
            continue;
        }
        for s in [-1., 1.] {
            let p = q + side * width * s + Vec3::Y * 0.004;
            let slab = |w: f32| (side * w + avenue * 0.486).xz();
            art.floor(p, slab(0.208), if i % 2 == 0 { INK } else { 0x3f_55_58 });
            art.floor(p + Vec3::Y * 0.003, slab(0.03), GOLD);
            if i % 4 == 0 {
                art.band(p + Vec3::Y * 0.005, 0., 0.1, 4, BRONZE);
            }
        }
    }
}

pub(super) fn paving(draw: &mut Painter, district: District) {
    let mut tile = Patch::default();
    if district == District::Heights {
        compass(&mut tile);
    }
    for axis in [Vec3::X, Vec3::Z] {
        for road in [-12., 0., 12.] {
            route(&mut tile, axis, road, district);
        }
    }
    draw.inlay(tile, Vec3::ZERO);
    let mut garlands = Patch::default();
    let mut flowers = garden::Planting::default();
    let mut rng = Scatter(0x24_05_98_fb);
    for sign in [-1., 1.] {
        for z in [-12., 12.] {
            if district == District::Docks && z > 0. {
                continue;
            }
            let edge = Vec3::new(9.4 * sign, 0., z);
            for s in [-1., 1.] {
                let corner = edge + Vec3::Z * (s * 2.38);
                draw.landmark(Landmark::Lamp, corner, 0.);
                for i in 0..5 {
                    let p = corner - Vec3::X * (sign * (i as f32 * 0.51 + 0.57));
                    let size = rng.range(0.48, 0.78);
                    garden::flowering_bush(&mut flowers, p, size, &mut rng);
                }
            }
            market::bunting(
                &mut garlands,
                edge + Vec3::new(0., 2.74, -2.8),
                edge + Vec3::new(0., 2.74, 2.8),
            );
        }
    }
    garden::bed(draw, flowers, Vec3::ZERO);
    draw.detail(garlands, Vec3::ZERO);
}

fn turret() -> Mesh {
    let mut art = Patch::default();
    for (y, h, r, dye) in [
        (-0.3, 0.91, 1.58, IRON),
        (0.61, 4.75, 1.38, SAND),
        (5.36, 0.23, 1.58, BRONZE),
        (5.59, 0.92, 1.73, INK),
        (6.51, 0.16, 1.84, GOLD),
    ] {
        art.column(Vec3::Y * y, h, r, 12, dye);
    }
    for i in 0..12 {
        let d = radial(i, 12);
        art.column(d * 1.35 + Vec3::Y * 0.48, 4.91, 0.095, 5, BRONZE);
        art.column(d * 1.71 + Vec3::Y * 5.5, 1.04, 0.12, 6, SAND);
    }
    art.stem(Vec3::Y * 6.67, Vec3::Y * 9.36, 1.95, 0.23, 12, TEAL);
    art.bud(Vec3::Y * 9.45, Vec3::new(0.24, 0.44, 0.24), GOLD);
    art.mesh()
}

fn gallery() -> Mesh {
    let mut art = Patch::default();
    for (y, h, dye) in [(1.26, 2.72, SAND), (2.72, 0.27, TIMBER), (3.23, 0.62, TEAL)] {
        art.block(Vec3::Y * y, Vec3::new(5.41, h, 1.4), dye);
    }
    for i in -2..=2 {
        let at = Vec3::X * (i as f32 * 1.09);
        art.block(at + Vec3::Y * 1.23, Vec3::new(0.32, 2.65, 1.68), BRONZE);
        art.block(at + Vec3::Y * 3.64, Vec3::new(0.74, 0.67, 1.55), IVORY);
    }
    art.mesh()
}

pub(super) fn skyline(draw: &mut Painter, district: District) {
    let tower = draw.meshes.add(turret());
    let wall = draw.meshes.add(gallery());
    for direction in [Vec3::NEG_Z, Vec3::NEG_X, Vec3::X, Vec3::Z] {
        if district == District::Docks && direction.z > 0. {
            continue;
        }
        let along = Vec3::Y.cross(direction);
        // A 180° arc is ambiguous. Rotate around the vertical even on the
        // northern wall so its battlements stay above the gallery.
        let rotation = Quat::from_rotation_y(direction.x.atan2(direction.z));
        let opening = direction.x < 0. && district == District::Heights || direction.z != 0.;
        let centre = direction * 25.55;
        let extent = (along.abs() * 2.71 + direction.abs() * 0.85).xz();
        for index in -4_i32..=4 {
            let p = centre + along * (5.4 * index as f32);
            if district == District::Docks && p.z > 0. {
                continue;
            }
            if index != 0 || !opening {
                let pose = Transform::from_translation(p).with_rotation(rotation);
                let id = draw.building(wall.clone(), pose, 2.7, 4.);
                draw.commands.entity(id).insert(dungeon::Wall(extent));
            }
            if index.abs() == 1 || index.abs() == 4 {
                draw.building(tower.clone(), Transform::from_translation(p), 1.89, 9.98);
            }
            if index.abs() == 2 || index.abs() == 4 {
                draw.landmark(Landmark::Townhouse, p + direction * 4.85, 0.);
            }
        }
    }
}
