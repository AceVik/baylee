//! Small, high-contrast shapes readable both on the dungeon floor and in sun.
use super::{GOLD, IVORY, Item, Patch, Prize, Slot, radial};
use bevy::prelude::*;

const INK: u32 = 0x21_18_30;
const HIDE: u32 = 0x81_45_2b;

pub(super) fn miniature(prize: Prize, color: u32) -> Mesh {
    let mut patch = Patch::default();
    match prize {
        Prize::Card(_) => card(&mut patch, color),
        Prize::Gear(item) => match item.slot() {
            Slot::Head if item.model() == Some(Item::Hood) => hood(&mut patch, color),
            Slot::Head => crown(&mut patch, color),
            Slot::Feet => boots(&mut patch, color),
            Slot::Neck | Slot::Ring => jewel(&mut patch, color, item.slot() == Slot::Neck),
            Slot::Shoulders => shoulders(&mut patch, color),
            Slot::Cargo => crystals(&mut patch, color),
        },
    }
    patch.mesh()
}

fn card(p: &mut Patch, color: u32) {
    p.block(Vec3::ZERO, vec3(0.39, 0.56, 0.042), INK);
    p.block(Vec3::Z * 0.018, vec3(0.354, 0.524, 0.021), GOLD);
    p.block(Vec3::Z * 0.025, vec3(0.321, 0.489, 0.021), 0x20_34_54);
    for i in 0..8 {
        let ray = radial(i, 8).xzy();
        let side = radial(i + 2, 8).xzy();
        let center = Vec3::Z * 0.038;
        let len = if i % 2 == 0 { 0.15 } else { 0.099 };
        p.tri(
            center - side * 0.039,
            center + side * 0.039,
            center + ray * len,
            color,
        );
    }
    for y in [-0.19, 0.19] {
        p.block(vec3(0., y, 0.04), vec3(0.21, 0.014, 0.011), IVORY);
    }
    p.bud(Vec3::Z * 0.045, Vec3::splat(0.05), IVORY);
}

fn crown(p: &mut Patch, color: u32) {
    p.column(Vec3::Y * -0.17, 0.13, 0.24, 16, GOLD);
    p.column(Vec3::Y * -0.14, 0.052, 0.246, 16, INK);
    for i in 0..8 {
        let axis = radial(i, 8);
        let center = axis * 0.217 - Vec3::Y * 0.05;
        let tip = axis * 0.28 + Vec3::Y * if i % 2 == 0 { 0.17 } else { 0.106 };
        p.stem(center, tip, 0.089, 0.016, 5, GOLD);
        p.bud(tip, Vec3::splat(0.048), IVORY);
        p.bud(
            center - Vec3::Y * 0.066 + axis * 0.033,
            Vec3::splat(0.06),
            color,
        );
    }
}

fn hood(p: &mut Patch, color: u32) {
    p.bud(Vec3::Y * 0.045, vec3(0.256, 0.312, 0.204), color);
    p.bud(vec3(0., -0.016, 0.097), vec3(0.183, 0.23, 0.133), INK);
    p.stem(Vec3::Y * -0.20, Vec3::Y * -0.11, 0.292, 0.193, 12, HIDE);
    p.bud(vec3(0., -0.15, 0.254), Vec3::splat(0.063), GOLD);
}

fn boots(p: &mut Patch, color: u32) {
    for x in [-0.129, 0.129] {
        let heel = vec3(x, -0.19, -0.07);
        p.block(heel + Vec3::Z * 0.106, vec3(0.196, 0.065, 0.37), INK);
        p.block(
            heel + vec3(0., 0.082, 0.106),
            vec3(0.178, 0.112, 0.36),
            HIDE,
        );
        p.stem(heel, heel + Vec3::Y * 0.355, 0.082, 0.113, 9, HIDE);
        p.column(heel + Vec3::Y * 0.312, 0.078, 0.126, 9, color);
        p.block(
            heel + vec3(0., 0.197, 0.093),
            vec3(0.113, 0.05, 0.024),
            GOLD,
        );
    }
}

fn jewel(p: &mut Patch, color: u32, necklace: bool) {
    for i in 0..16 {
        let spoke = |n| radial(n, 16).xzy() * 0.214;
        let size = if necklace { 0.022 } else { 0.049 };
        p.stem(
            spoke(i),
            spoke(i + 1),
            size,
            size,
            6,
            if i < 7 { GOLD } else { IVORY },
        );
    }
    let gem = Vec3::Y * if necklace { -0.18 } else { 0.17 };
    p.bud(gem, vec3(0.144, 0.149, 0.10), INK);
    p.bud(gem + Vec3::Z * 0.054, vec3(0.115, 0.117, 0.086), color);
    p.bud(gem + vec3(-0.02, 0.031, 0.13), Vec3::splat(0.022), IVORY);
}

fn shoulders(p: &mut Patch, color: u32) {
    for side in [-1., 1.] {
        let center = Vec3::X * (side * 0.169);
        for (height, dye) in [(-0.123, INK), (-0.058, GOLD), (0.008, color)] {
            p.bud(center + Vec3::Y * height, vec3(0.191, 0.187, 0.223), dye);
        }
        p.bud(center + Vec3::Z * 0.182, Vec3::splat(0.048), GOLD);
    }
}

fn crystals(p: &mut Patch, color: u32) {
    for (x, height) in [(-0.146, 0.086), (0., 0.236), (0.146, 0.132)] {
        let foot = vec3(x, -0.164, 0.);
        let end = vec3(x * 1.36, height, 0.);
        p.stem(foot, end, 0.051, 0.087, 5, color);
        p.stem(end, end + Vec3::Y * 0.109, 0.087, 0., 5, IVORY);
    }
    p.bud(Vec3::Y * -0.184, vec3(0.292, 0.099, 0.21), GOLD);
}
