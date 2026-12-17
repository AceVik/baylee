//! Broken curtain walls rise to a ring of lightning conductors. The same
//! fork and lozenge reappear in the spires, escutcheons and quartz veins.

use bevy::prelude::*;

use super::{
    Halo, Mount, Painter, Patch, Scatter, Wall, glow, outcrop, radial, radiance, rgb, wood,
};
use crate::scene::dungeon;

const IRON: u32 = 0x20_30_40;
const SLATE: u32 = 0x43_52_64u32;
const BRASS: u32 = 0xc3_8e_4d;
const PATINA: u32 = 0x36_7a_7c;
const FOAM: u32 = 0xbe_ff_ff;
const CHARGE: Vec3 = Vec3::new(1.34, 3.42, 3.8);

/// Six facets with an offset shoulder. The reflection falls off into the
/// dark base, so even the glowing crystals appear rooted in the stone.
fn shard(patch: &mut Patch, foot: Vec3, tip: Vec3, radius: f32) {
    let shoulder = foot.lerp(tip, 0.63);
    for i in 0..6 {
        let left = radial(i, 6) * radius;
        let right = radial(i + 1, 6) * radius;
        let p = shoulder + left;
        let q = shoulder + right;
        let base = rgb(0x10_31_45);
        let tint = rgb([0x4d_ce_c2, 0x46_7e_ae, 0x64_a7_ac][i as usize % 3]);
        patch.tri_coloured(foot + left, foot + right, p, [base, base, tint]);
        patch.tri_coloured(p, foot + right, q, [tint, base, tint]);
        patch.tri_coloured(p, q, tip, [tint, tint, rgb(FOAM)]);
    }
}

pub(super) fn crag(draw: &mut Painter, at: Vec3, r: f32, rng: &mut Scatter) {
    let mut stone = Patch::default();
    let mut veins = Patch::default();
    let slope = radial(rng.0 % 17, 17) * 0.24;
    let height = rng.range(1.35, 2.31) * r;
    stone.stem(
        Vec3::NEG_Y * 0.05,
        Vec3::Y * height * 0.77 + slope * r,
        0.63 * r,
        0.39 * r,
        7,
        IRON,
    );
    for i in 0..11 {
        let v = radial(i, 11);
        let p = v * 0.69 * r;
        let h = rng.range(0.13, 0.58) * height;
        let peak = p + slope * h + Vec3::Y * h;
        stone.stem(
            p - Vec3::Y * h * 0.26,
            peak,
            0.32 * r,
            0.21 * r,
            5,
            rng.pick(&[SLATE, 0x36_42_53, 0x52_59_60]),
        );
        let base = p.lerp(peak, 0.55);
        let end = peak + (Vec3::Y + v * 0.38) * rng.range(0.09, 0.45) * r;
        shard(&mut veins, base, end, r * 0.094);
        let pebble = r * rng.range(0.12, 0.22);
        wood::slate(&mut stone, v * r * 0.89, Vec3::splat(pebble), rng);
    }
    shard(
        &mut veins,
        Vec3::Y * height * 0.55,
        Vec3::Y * height + slope * r,
        r * 0.25,
    );
    let id = outcrop(draw, stone, Transform::from_translation(at), r, height);
    let glow = radiance(draw, veins, at, CHARGE);
    draw.commands.entity(glow).insert(Mount(id));
}

/// Pointed slits inset between two braces. Oriented radially on the
/// towers and flat against the two outward faces of every breastwork.
fn lancet(art: &mut Patch, centre: Vec3, normal: Vec3, height: f32) {
    let half = Vec3::Y * height * 0.5;
    let side = normal.cross(Vec3::Y) * height * 0.185;
    let rim = centre + normal * 0.014;
    art.quad(
        centre - half,
        centre + side,
        centre + half,
        centre - side,
        BRASS,
    );
    art.quad(
        rim - half * 0.83,
        rim + side * 0.78,
        rim + half * 0.83,
        rim - side * 0.78,
        IRON,
    );
    let glass = rim + normal * 0.012;
    art.tri(
        glass + half * 0.67,
        glass + side * 0.51,
        glass - side * 0.51,
        PATINA,
    );
    art.tri(
        glass - half * 0.67,
        glass + side * 0.51,
        glass - side * 0.51,
        0x92_d9_ce,
    );
}

fn parapet(art: &mut Patch, width: f32, depth: f32, rng: &mut Scatter) -> f32 {
    let n = (width / 0.63).ceil() as u32;
    let step = width / n as f32;
    let mut top = 1.96_f32;
    let breach = rng.range(0., n as f32);
    for i in 0..n {
        let x = step * (i as f32 + 0.5) - width * 0.5;
        let layers = ((i as f32 - breach).abs() * 1.39).min(4.) as u32;
        let height = 1.93 + 0.266 * layers as f32;
        let centre = Vec3::X * x + Vec3::Y * height;
        for row in 0..layers {
            let at = centre - Vec3::Y * (row as f32 * 0.266 + 0.135);
            art.block(
                at,
                Vec3::new(step * 0.986, 0.254, depth * 0.82),
                rng.pick(&[SLATE, 0x58_69_76, 0x37_4d_58]),
            );
        }
        if layers == 0 || rng.unit() < 0.37 {
            wood::slate(art, centre, Vec3::new(step * 0.53, 0.21, 0.41), rng);
            top = top.max(height + 0.21);
        } else {
            art.block(
                centre + Vec3::Y * 0.071,
                Vec3::new(step * 0.99, 0.14, depth * 0.91),
                IRON,
            );
            art.block(
                centre + Vec3::Y * 0.146,
                Vec3::new(step * 0.98, 0.024, depth * 0.89),
                PATINA,
            );
            top = top.max(height + 0.16);
        }
    }
    for out in [Vec3::Z, Vec3::NEG_Z] {
        let foot = out * (depth * 0.5 - 0.058);
        art.block(foot + Vec3::Y * 1.04, Vec3::new(0.63, 2.08, 0.36), IRON);
        for sign in [-1., 1.] {
            let start = foot + Vec3::X * sign * 0.28 + out * 0.12;
            art.stem(start, start + Vec3::Y * 2.18, 0.127, 0.061, 6, SLATE);
        }
        lancet(art, foot + out * 0.19 + Vec3::Y * 1.13, out, 1.04);
        let cap = foot + Vec3::Y * 2.05;
        art.block(cap, Vec3::new(0.86, 0.08, 0.43), BRASS);
        art.block(cap + Vec3::Y * 0.09, Vec3::new(0.88, 0.11, 0.45), SLATE);
    }
    top.max(2.2)
}

/// Short runs can fade independently. An editor sliver still matches its
/// authoritative dimensions without forcing a buttress across the path.
pub(super) fn wall(draw: &mut Painter, rect: Rect, ornate: bool, rng: &mut Scatter) {
    let mid = rect.center();
    let centre = Vec3::new(mid.x, 0., mid.y);
    let length = rect.size().max_element();
    let depth = rect.size().min_element();
    let along_x = rect.width() >= rect.height();
    let (axis, yaw) = if along_x {
        (Vec3::X, 0.)
    } else {
        (Vec3::Z, std::f32::consts::FRAC_PI_2)
    };
    let count = if ornate {
        ((length / 5.).ceil() as u32).clamp(1, 6)
    } else {
        1
    };
    let width = length / count as f32;
    let extent = if along_x {
        Vec2::new(width, depth)
    } else {
        Vec2::new(depth, width)
    };
    for i in 0..count {
        let mid = centre + axis * (width * (i as f32 + 0.5) - length * 0.5);
        let pose = Transform::from_translation(mid).with_rotation(Quat::from_rotation_y(yaw));
        let (art, height) = if ornate && (1.1..=6.).contains(&width) {
            let mut course = dungeon::wall(width, depth, rng);
            let height = parapet(&mut course, width, depth, rng);
            (course, height)
        } else {
            let mut slab = Patch::default();
            slab.block(Vec3::Y * 0.74, Vec3::new(width, 1.48, depth), SLATE);
            (slab, 1.48)
        };
        let id = outcrop(draw, art, pose, width * 0.5, height);
        draw.commands.entity(id).insert(Wall(extent * 0.5));
    }
}

/// A pair of forked arcs swings round the vertical conductor. The two
/// ends of each arc lie on the axis so the motion cannot pull them loose.
fn vortex(draw: &mut Painter, owner: Entity, at: Vec3, r: f32, rng: &mut Scatter) {
    let mut arcs = Patch::default();
    for sign in [-1., 1.] {
        let mut last = Vec3::ZERO;
        for i in 1..=14 {
            let t = i as f32 / 14.;
            let bend = radial(i + 4, 17) * rng.range(0.26, 0.56) * sign;
            let reach = 4. * t * (1. - t);
            let next = r * (Vec3::Y * t * 1.26 + reach * bend);
            arcs.stem(last, next, 0.017 * r, 0.009 * r, 3, FOAM);
            if i % 4 == 2 && i < 13 {
                let fork = next + (bend * 0.45 + Vec3::Y * 0.064) * r;
                arcs.stem(next, fork, 0.01 * r, 0.004 * r, 3, 0x80_f5_e8);
                arcs.stem(
                    fork,
                    fork + (bend * 0.22 - Vec3::Y * 0.14) * r,
                    0.006 * r,
                    0.001 * r,
                    3,
                    FOAM,
                );
            }
            last = next;
        }
    }
    let id = radiance(draw, arcs, at, CHARGE);
    draw.commands.entity(id).insert((
        Mount(owner),
        Halo::Lightning {
            phase: rng.range(0., 6.),
        },
    ));
    glow(draw, at + Vec3::Y * r * 0.42, Color::srgb(0.27, 0.93, 1.));
}

pub(super) enum Crown {
    High,
    Charged,
    Dormant,
}

pub(super) fn tower(draw: &mut Painter, at: Vec3, r: f32, crown: Crown, rng: &mut Scatter) {
    let prime = matches!(crown, Crown::High);
    let mut art = Patch::default();
    let mut plasma = Patch::default();
    let height = if prime {
        r * 1.99
    } else {
        r * rng.range(1.07, 1.71)
    };
    let top = Vec3::Y * height;
    art.stem(Vec3::NEG_Y * 0.06, top, r * 0.82, r * 0.73, 16, SLATE);
    for (y, width, h, color) in [
        (0., 1., 0.2, IRON),
        (0.2, 0.94, 0.04, BRASS),
        (0.24, 0.91, 0.14, SLATE),
        (height - 0.33, 0.82, 0.16, IRON),
        (height - 0.17, 0.85, 0.05, BRASS),
        (height - 0.12, 0.89, 0.14, PATINA),
    ] {
        art.column(Vec3::Y * y, h, width * r, 24, color);
    }
    for i in 0..8 {
        let ray = radial(i, 8);
        let base = ray * r * 0.81;
        let cap = ray * r * 0.73 + top;
        let mid = base.lerp(cap, 0.54);
        art.stem(base, cap, r * 0.158, r * 0.092, 7, IRON);
        art.stem(
            base + ray * 0.104 * r,
            cap + ray * 0.064 * r,
            0.066,
            0.043,
            5,
            BRASS,
        );
        lancet(&mut art, mid + ray * r * 0.141, ray, height * 0.52);
        let length = if prime && i % 2 == 0 {
            r * 1.18
        } else {
            r * rng.range(0.09, 0.77)
        };
        let elbow = cap + (Vec3::Y * 0.7 + ray * 0.11) * length;
        let tip = cap + Vec3::Y * length - ray * length * 0.133;
        art.stem(cap, elbow, r * 0.138, r * 0.087, 6, SLATE);
        art.stem(elbow, tip, r * 0.069, r * 0.006, 6, BRASS);
        shard(&mut plasma, elbow, tip + Vec3::Y * 0.13, r * 0.056);
    }
    let base = top + Vec3::Y * 0.12;
    art.column(top, 0.13, r * 0.63, 24, IRON);
    plasma.band(base + Vec3::Y * 0.019, 0.49 * r, 0.516 * r, 48, 0x5d_c7_d6);
    let peak = base + Vec3::Y * r * 1.26;
    let radius = r * if prime { 0.245 } else { 0.131 };
    let bulb = Vec3::new(radius, radius * 1.83, radius);
    let awake = !matches!(crown, Crown::Dormant);
    if awake {
        plasma.bud(peak, bulb, FOAM);
    }
    let owner = outcrop(
        draw,
        art,
        Transform::from_translation(at),
        r,
        if awake { peak.y + bulb.y } else { height + r },
    );
    let light = radiance(draw, plasma, at, CHARGE);
    draw.commands.entity(light).insert(Mount(owner));
    if awake {
        vortex(draw, owner, at + base, r, rng);
    }
}
