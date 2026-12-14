//! A single draw for the destination. The ink outlines keep the gold line
//! readable against pale paving and shaded woodland alike.

use std::f32::consts::TAU;

use super::{HOLD_DELAY, Route, ground};
use baylee_world_protocol::Point;
use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};

pub(super) fn place(
    route: &Route,
    here: Point,
    time: &Time,
    click: bool,
    reduced: bool,
    mut visible: Mut<'_, Visibility>,
    mut pose: Mut<'_, Transform>,
) {
    let now = time.elapsed_secs_f64();
    let Some(at) = route
        .pending
        .or(route.last)
        .filter(|at| now < route.marker_until && here.distance_squared(*at) > 5)
    else {
        visible.set_if_neq(Visibility::Hidden);
        return;
    };
    let target = ground(at) + Vec3::Y * 0.053;
    let next = if click
        || reduced
        || *visible == Visibility::Hidden
        || pose.translation.distance_squared(target) < 0.000_001
    {
        target
    } else {
        pose.translation
            .lerp(target, 1.0 - (-38.0 * time.delta_secs()).exp())
    };
    if next != pose.translation {
        pose.translation = next;
    }
    let pulse = if reduced {
        0.0
    } else {
        ((route.turn_until - now) / HOLD_DELAY).clamp(0.0, 1.0) as f32
    };
    let scale = Vec3::splat(1.0 + 0.44 * pulse * pulse);
    if pose.scale != scale {
        pose.scale = scale;
    }
    visible.set_if_neq(Visibility::Visible);
}

pub(super) fn mesh() -> Mesh {
    let gold = Color::srgb_u8(255, 215, 121);
    let ink = Color::srgba(0.06, 0.046, 0.025, 0.8);
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut quad = |[a, b, c, d]: [Vec3; 4], hue: Color| {
        let color = LinearRgba::from(hue).to_f32_array();
        for p in [a, b, c, c, d, a] {
            positions.push(p.to_array());
            colors.push(color);
        }
    };
    let spoke = |i: u32| {
        let (z, x) = (TAU * i as f32 / 64.0).sin_cos();
        Vec3::new(x, 0.0, z)
    };
    for i in 0..64 {
        let a = spoke(i);
        let b = spoke(i + 1);
        for (r, s, color) in [
            (0.229, 0.245, ink),
            (0.245, 0.279, gold),
            (0.279, 0.295, ink),
        ] {
            quad([a * r, b * r, b * s, a * s], color);
        }
    }
    for i in [0, 16, 32, 48] {
        let a = spoke(i);
        let side = spoke(i + 16) * 0.046;
        let mid = a * 0.374;
        quad([a * 0.303, mid + side, a * 0.48, mid - side], gold);
    }
    let normals = vec![Vec3::Y.to_array(); positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}
