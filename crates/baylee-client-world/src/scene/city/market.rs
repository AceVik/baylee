//! Four counters facing the crossing. The goods in each tray are meant
//! to read from the camera even when the stall nameplate is hidden.
use super::{
    AQUA, BRONZE, COPPER, GOLD, INK, IRON, IVORY, Lot, MOSS, Painter, Patch, RUBY, SAND, TIMBER,
};
use bevy::prelude::*;

#[derive(Clone, Copy)]
enum Goods {
    Cards,
    Jewels,
    Tonics,
    Plate,
}

impl Goods {
    fn swatch(self) -> u32 {
        match self {
            Self::Cards => 0x49_51_84,
            Self::Jewels => RUBY,
            Self::Tonics => MOSS,
            Self::Plate => INK,
        }
    }

    fn stock(self, art: &mut Patch, at: Vec3, i: usize) {
        let dye = [RUBY, 0x68_8d_cf, GOLD, AQUA, MOSS][i];
        match self {
            Self::Cards => {
                let thickness = [0.11, 0.085, 0.17, 0.125, 0.09][i];
                art.block(
                    at + Vec3::Y * (0.5 * thickness),
                    Vec3::new(0.27, thickness, 0.366),
                    IVORY,
                );
                let top = at + Vec3::Y * (thickness + 0.003);
                art.floor(top, Vec2::new(0.253, 0.35), dye);
                art.band(top + Vec3::Y * 0.003, 0.042, 0.08, 4, GOLD);
            }
            Self::Jewels => {
                art.column(at, 0.066, 0.159, 12, GOLD);
                art.column(at + Vec3::Y * 0.066, 0.018, 0.126, 12, IRON);
                art.bud(at + Vec3::Y * 0.12, Vec3::new(0.086, 0.138, 0.086), dye);
            }
            Self::Tonics => {
                let neck = if i.is_multiple_of(2) { 0.36 } else { 0.24 };
                art.bud(
                    at + Vec3::Y * (neck * 0.45),
                    Vec3::new(0.134, neck * 0.54, 0.134),
                    dye,
                );
                art.column(at + Vec3::Y * (neck * 0.68), neck * 0.43, 0.063, 9, dye);
                art.column(at + Vec3::Y * (neck * 1.05), 0.032, 0.078, 9, GOLD);
                art.column(at + Vec3::Y * (neck * 1.05 + 0.03), 0.038, 0.05, 9, TIMBER);
            }
            Self::Plate => {
                let middle = at + Vec3::Y * 0.088;
                let metal = if i.is_multiple_of(2) {
                    0x8e_9d_ad
                } else {
                    0x52_59_6a
                };
                art.bud(middle, Vec3::new(0.183, 0.273, 0.19), metal);
                art.column(middle, 0.078, 0.185, 12, IRON);
                art.column(middle + Vec3::Y * 0.078, 0.029, 0.21, 12, COPPER);
                art.stem(
                    middle + Vec3::Y * 0.264,
                    middle + Vec3::Z * 0.2,
                    0.034,
                    0.028,
                    6,
                    GOLD,
                );
            }
        }
    }
}

fn silk(art: &mut Patch, goods: Goods) {
    for index in 0..9 {
        let x = (index as f32 - 4.) * 0.346;
        let tint = if index % 2 == 0 { goods.swatch() } else { SAND };
        let hem = |u: f32, t: f32| {
            let bow = 4. * t * (1. - t);
            let sag = 0.083 * (1. - u.abs());
            Vec3::new(
                x + u * 0.173,
                2.52 - 0.42 * t - 0.15 * bow - sag,
                -0.94 + t * 1.88,
            )
        };
        for u in [-1., 0.] {
            for j in 0..6 {
                let t = j as f32 / 6.;
                let next = (j + 1) as f32 / 6.;
                art.quad(
                    hem(u, t),
                    hem(u, next),
                    hem(u + 1., next),
                    hem(u + 1., t),
                    tint,
                );
            }
            let a = hem(u, 1.);
            let b = hem(u + 1., 1.);
            let drop = Vec3::Y * 0.205;
            art.quad(a, b, b - drop, a - drop, tint);
            art.quad(a - drop, b - drop, b - drop * 1.16, a - drop * 1.16, GOLD);
        }
    }
}

pub(super) fn stall(draw: &mut Painter, lot: Lot) {
    let north = lot.at.z < 0.;
    let goods = match (lot.at.x < 0., north) {
        (true, true) => Goods::Cards,
        (false, true) => Goods::Jewels,
        (true, false) => Goods::Tonics,
        (false, false) => Goods::Plate,
    };
    let mut art = Patch::default();
    for x in [-1.34, 1.34] {
        for z in [-0.71, 0.71] {
            let p = Vec3::new(x, 0., z);
            let rise = if z > 0. { 2.1 } else { 2.52 };
            art.column(p, rise, 0.065, 8, TIMBER);
            art.column(p, 0.21, 0.096, 8, BRONZE);
            art.bud(p + Vec3::Y * rise, Vec3::new(0.08, 0.19, 0.08), GOLD);
        }
        art.stem(
            Vec3::new(x, 2.1, 0.88),
            Vec3::new(x, 2.1, -0.91),
            0.04,
            0.05,
            8,
            TIMBER,
        );
    }
    art.block(Vec3::Y * 0.45, Vec3::new(2.46, 0.9, 1.26), TIMBER);
    art.block(Vec3::Y * 0.46, Vec3::new(1.97, 0.69, 1.28), goods.swatch());
    for y in [0.1, 0.87] {
        art.block(Vec3::Y * y, Vec3::new(2.56, 0.069, 1.35), COPPER);
    }
    art.block(Vec3::Y * 0.96, Vec3::new(2.62, 0.10, 1.44), BRONZE);
    art.floor(Vec3::Y * 1.011, Vec2::new(2.46, 1.35), goods.swatch());
    for i in 0..5 {
        for j in 0..2 {
            let at = Vec3::new((i as f32 - 2.) * 0.476, 1.011, 0.28 - j as f32 * 0.507);
            goods.stock(&mut art, at, if j == 0 { i } else { 4 - i });
        }
    }
    silk(&mut art, goods);
    let id = lot.mount(draw, art, 2.76);
    let scale = Vec3::new(lot.size.x / 2.8, 1., lot.size.y / 1.6);
    let pose = Transform::from_translation(lot.at)
        .with_rotation(if north {
            Quat::IDENTITY
        } else {
            Quat::from_rotation_y(std::f32::consts::PI)
        })
        .with_scale(scale);
    draw.commands.entity(id).insert(pose);
    crate::camera::lantern(
        draw.commands,
        draw.parent,
        pose.transform_point(Vec3::new(-1., 1.77, 0.68)),
    );
}
