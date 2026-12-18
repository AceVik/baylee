//! Frosthain. Powder caught on spruce boughs, tilted hexagonal ice
//! prisms and cracked pools with a blue centre and opaque white shores.

use super::{Painter, Patch, Scatter, garden, matte, motes, outcrop, radial, rgb, tint};
use bevy::prelude::*;

const HOAR: u32 = 0xe9_fa_ff;
const SHADOW: u32 = 0x7d_a3_bf;
const GLASS: u32 = 0x6a_d6_ed;

pub(super) fn fir(draw: &mut Painter, at: Vec3, radius: f32, rng: &mut Scatter) {
    let size = (radius * rng.range(0.83, 1.23)).min(1.43);
    let mut tree = garden::Planting::default();
    garden::pine(&mut tree, Vec3::ZERO, size, rng);
    let phase = rng.0 % 97;
    let white = tint(HOAR);
    // Fresh snow sits on curved spruce boughs. Bare, upturned tips and
    // shadow below the branch retain depth against the white ground.
    let windward = radial(phase, 97);
    let load = rng.range(0.49, 0.94);
    let spread = rng.range(0.82, 1.18);
    for j in 0..73 {
        let t = j as f32 / 73.;
        let v = radial((j * 37 + phase) % 97, 97);
        let base = Vec3::Y * size * (1.23 + t * 4.42);
        let reach = (1.79 - t * t * 1.47) * rng.range(0.74, 1.15) * spread;
        let droop = rng.range(0.42, 0.77) - t * 0.72;
        let tip = base + ((v * reach - Vec3::Y * droop) * size).clamp_length_max(2.85);
        let elbow = base.lerp(tip, 0.61) + Vec3::Y * size * 0.11;
        let width = (0.39 - 0.24 * t) * size;
        let green = tint(0x24_55_4a);
        let needles = if j % 3 == 0 {
            garden::Print::Pine
        } else {
            garden::Print::Needles
        };
        garden::spray(
            &mut tree,
            needles,
            base,
            tip - base,
            width,
            [green * 0.42, green, green * 1.82],
            rng,
        );
        if rng.unit() < load + v.dot(windward) * 0.23 {
            let mid = white * rng.range(0.67, 1.08);
            let snow = [tint(SHADOW), mid, white * 1.14];
            // Same travel as the spray carrying this snow.
            let bend = (base.y - 0.5).max(0.) * 0.014;
            let flutter = 0.041 + 0.058 * tip.distance(base);
            tree.leaf(
                needles,
                base + Vec3::Y * 0.063,
                elbow - base,
                width * 0.84,
                snow,
                [bend, bend + flutter * 0.61],
            );
            tree.leaf(
                needles,
                elbow + Vec3::Y * 0.063,
                tip - elbow,
                width * 0.68,
                snow,
                [bend + flutter * 0.61, bend + flutter],
            );
        }
    }
    for i in 0..14 {
        let foot = radial(i, 14) * rng.range(0.31, 0.85) * size;
        tree.nearby(|tree| heather(tree, foot, size * rng.range(0.63, 1.32), rng));
    }
    garden::canopy(draw, tree, at, size * 2.19, size * 6.3);
}

pub(super) fn drift(patch: &mut Patch, at: Vec3, size: f32, rng: &mut Scatter) {
    let span = Vec3::new(
        rng.range(0.39, 0.79),
        rng.range(0.08, 0.26),
        rng.range(0.26, 0.53),
    ) * size;
    let dark = rgb(SHADOW);
    for i in 0..7 {
        let rim = |j| at + radial(j, 7) * span;
        let top = at + Vec3::Y * span.y + Vec3::X * span.x * 0.33;
        let a = rim(i);
        let b = rim(i + 1);
        let cap = a.lerp(top, 0.51) + Vec3::Y * span.y * 0.19;
        let lid = b.lerp(top, 0.51) + Vec3::Y * span.y * 0.19;
        let light = rgb(HOAR);
        // Snowbanks transition into the bed without the hard facets
        // of the exposed prisms. The stations share the same normals.
        let slope = |i| (Vec3::Y + radial(i, 7) * 0.63).normalize();
        let left = slope(i);
        let right = slope(i + 1);
        let outer = left.lerp(Vec3::Y, 0.53).normalize();
        let inner = right.lerp(Vec3::Y, 0.53).normalize();
        patch.tri_smooth([a, b, cap], [left, right, outer], [dark, dark, light]);
        patch.tri_smooth([cap, b, lid], [outer, right, inner], [light, dark, light]);
        patch.tri_smooth([cap, lid, top], [outer, inner, Vec3::Y], [light; 3]);
    }
}

pub(super) fn heather(plants: &mut garden::Planting, at: Vec3, size: f32, rng: &mut Scatter) {
    let phase = rng.0 % 29;
    let purple = tint(rng.pick(&[0x91_7c_b8, 0xba_81_8f, 0x4f_8b_a1]));
    for i in 0..6 {
        let dir = radial(phase + i * 6, 29);
        let span = (dir * rng.range(0.17, 0.41) + Vec3::Y * rng.range(0.13, 0.39)) * size;
        plants.leaf(
            garden::Print::Fern,
            at,
            span,
            0.16 * size,
            [tint(0x24_40_4e), purple, tint(HOAR)],
            [0., 0.063 * size],
        );
    }
}

fn shard(patch: &mut Patch, foot: Vec3, axis: Vec3, radius: f32) {
    let apex = foot + axis;
    let rim = |i| radial(i, 6) * radius;
    let root = rgb(0x2e_5b_9d);
    let snow = rgb(HOAR);
    for i in 0..6 {
        let a = foot + rim(i);
        let b = foot + rim(i + 1);
        let upper = foot + axis * 0.78;
        let c = upper + rim(i) * 0.84;
        let d = upper + rim(i + 1) * 0.84;
        let gleam = rgb(if i % 2 == 0 { GLASS } else { 0x97_b0_e1 });
        patch.tri_coloured(a, b, c, [root, root, gleam]);
        patch.tri_coloured(c, b, d, [gleam, root, gleam]);
        patch.tri_coloured(c, d, apex, [gleam, gleam, snow]);
        let line = rim(i).normalize() * (0.012 * radius);
        patch.tri(a + line, b.lerp(a, 0.92) + line, c + line, 0x8c_f4_fa);
    }
}

pub(super) fn spire(draw: &mut Painter, at: Vec3, radius: f32, rng: &mut Scatter) {
    let mut patch = Patch::default();
    let height = rng.range(2.2, 3.05);
    shard(
        &mut patch,
        Vec3::ZERO,
        Vec3::Y * height + Vec3::X * 0.22,
        0.44,
    );
    for j in 0..17 {
        let v = radial(j, 17);
        let p = v * rng.range(0.33, 0.81);
        let axis = v * rng.range(0.14, 0.58) + Vec3::Y * rng.range(0.38, 1.92);
        shard(&mut patch, p, axis, rng.range(0.14, 0.32));
        drift(&mut patch, v * 0.68, 0.57, rng);
    }
    let scale = Vec3::new(radius, radius.min(2.2), radius);
    let pose = Transform::from_translation(at).with_scale(scale);
    outcrop(draw, patch, pose, radius, height * scale.y);
}

/// A local radial fracture with thin forks and a bright pressure ridge
/// on one side. Each branch stays in the central area of the ice.
fn cracks(patch: &mut Patch, size: Vec2, rng: &mut Scatter) {
    let half = size * 0.5;
    let limit = |v: Vec3| Vec3::new(v.x.clamp(-half.x, half.x), v.y, v.z.clamp(-half.y, half.y));
    for _ in 0..4 {
        let centre = Vec3::new(
            rng.range(-0.67, 0.67) * half.x,
            0.008,
            rng.range(-0.67, 0.67) * half.y,
        );
        let phase = rng.0 % 43;
        for i in 0..6 {
            let v = radial(phase + i * 7, 43);
            let across = v.cross(Vec3::Y);
            let mut start = centre;
            for k in 0..6 {
                let step = v * rng.range(0.24, 0.69) + across * rng.range(-0.22, 0.22);
                let end = limit(start + step);
                let side = across * (0.035 - 0.005 * k as f32);
                patch.tri(start - side, start, end, 0x32_57_84);
                patch.tri(start, start + side, end, HOAR);
                if k % 2 == 0 {
                    let twig = limit(start + step * 0.45 - across * rng.range(0.08, 0.37));
                    patch.tri(start - side * 0.6, start, twig, 0xa9_e1_f1);
                }
                start = end;
            }
        }
    }
}

pub(super) fn ice(draw: &mut Painter, pond: Rect, rich: bool, rng: &mut Scatter) {
    let mid = pond.center();
    let origin = Vec3::new(mid.x, 0.04, mid.y);
    let half = Vec3::new(pond.width(), 0., pond.height()) * 0.5;
    let mut floe = Patch::default();
    let mut bank = Patch::default();
    let deep = rgb(0x38_83_ae);
    for edge in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let along = edge.cross(Vec3::Y);
        let reach = along.abs().dot(half);
        let count = if rich {
            ((reach * 4.).ceil() as u32).clamp(4, 36)
        } else {
            2
        };
        let foot = edge * half;
        let point = |i| foot + along * (reach * (2. * i as f32 / count as f32 - 1.));
        for j in 0..count {
            let p = point(j);
            let q = point(j + 1);
            let shell = rgb(0xb4_e2_f0);
            floe.tri_coloured(Vec3::ZERO, q, p, [deep, shell, shell]);
            if rich {
                let distance = (2. * j as f32 / count as f32 - 1.).abs();
                let width = rng.range(0.15, 0.66) + distance.powi(6) * 1.12;
                let tip = p - edge * width;
                drift(&mut bank, p, 1.3, rng);
                drift(&mut bank, tip, 1.62, rng);
                if rng.unit() < 0.32 {
                    let dir = edge * rng.range(0.1, 0.38) + Vec3::Y * rng.range(0.44, 1.77);
                    shard(&mut bank, tip, dir, rng.range(0.19, 0.36));
                }
            }
        }
    }
    if rich {
        cracks(&mut floe, pond.size(), rng);
        draw.detail(bank, origin);
        motes(draw, pond, Vec3::new(1.65, 3.17, 4.27), rng);
    }
    let material = draw.materials.add(StandardMaterial {
        perceptual_roughness: 0.21,
        reflectance: 0.77,
        metallic: 0.19,
        ..matte()
    });
    let mesh = draw.meshes.add(floe.mesh());
    draw.prop(mesh, material, Transform::from_translation(origin));
}
