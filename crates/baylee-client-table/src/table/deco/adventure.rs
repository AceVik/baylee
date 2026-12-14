//! Miniature landmarks carved into the rails. Six anchors surround the
//! original playing area regardless of party size. No light, camera, or
//! picking layers are needed. Both skyline and inlays use the same region.

use super::{
    DecoGlow, DuelStage, Finish, MeshBuilder, TABLE_Y, TableDeco, corner_rail_anchors,
    midfield_rail_anchors, sort_bias, to_world,
};
use crate::feltmat::Landscape;
use bevy::prelude::*;
use std::f32::consts::TAU;

const BRASS: [f32; 3] = [0.83, 0.57, 0.26];
const BRONZE: [f32; 3] = [0.43, 0.27, 0.16];
const SLATE: [f32; 3] = [0.18, 0.22, 0.30];
const METAL: Finish = Finish::Metal {
    spec_power: 28.,
    spec_gain: 0.36,
};

/// Place repeated features around a central axis with a half-step stagger.
fn wreath(count: u8, radius: f32, turn: f32) -> impl Iterator<Item = Vec2> {
    (0..count).map(move |i| Vec2::from_angle(TAU * f32::from(i) / f32::from(count) + turn) * radius)
}

fn lantern(b: &mut MeshBuilder) {
    // Amber panes under an overhanging slate roof, with mullions on the
    // corners of the hexagon, a chased brass lip and a turned finial.
    let at = Vec2::ZERO;
    b.add_frustum(at, 0.13, 0.31, 0.19, 0.29, 6, BRONZE, METAL, false);
    b.add_frustum(at, 0.30, 0.35, 0.30, 0.28, 6, BRASS, METAL, true);
    b.add_frustum(
        at,
        0.35,
        0.86,
        0.22,
        0.22,
        6,
        [1.12, 0.73, 0.34],
        Finish::Emissive,
        true,
    );
    b.add_frustum(at, 0.54, 0.57, 0.24, 0.24, 6, BRONZE, METAL, true);
    for foot in wreath(6, 0.235, 0.) {
        b.add_frustum(foot, 0.34, 0.87, 0.031, 0.027, 6, BRONZE, METAL, false);
    }
    b.add_frustum(at, 0.85, 0.91, 0.26, 0.37, 6, BRASS, METAL, false);
    for i in 0u8..3 {
        let t = f32::from(i);
        b.add_frustum(
            at,
            0.9 + t * 0.1,
            1.02 + t * 0.1,
            0.38 - t * 0.10,
            0.23 - t * 0.10,
            6,
            SLATE,
            METAL,
            false,
        );
    }
    b.add_bauble(Vec3::Y * 1.21, 0.07, BRASS, METAL);
}

fn grove(b: &mut MeshBuilder) {
    // Two staggered whorls of folded leaves. Adjacent triangular faces
    // pick up different highlights along the raised vein.
    for (r, h, phase, colour) in [
        (0.45, 0.49, 0., [0.09, 0.36, 0.29]),
        (0.31, 0.74, 0.39, [0.34, 0.59, 0.32]),
    ] {
        for d in wreath(8, 1., phase) {
            let axis = Vec3::new(d.x, 0., d.y);
            let side = Vec3::Y.cross(axis) * 0.102;
            let root = Vec3::Y * 0.15 + axis * 0.095;
            let rib = Vec3::Y * (h * 0.52) + axis * (r * 0.85);
            let tip = Vec3::Y * h + axis * r;
            let edge = rib - axis * 0.067;
            for (a, c) in [
                (root, edge + side),
                (edge + side, tip),
                (tip, edge - side),
                (edge - side, root),
            ] {
                b.push_tri(rib, a, c, colour, Finish::Foliage);
            }
            b.add_bauble(tip, 0.026, BRASS, METAL);
        }
    }
    b.add_frustum(Vec2::ZERO, 0.16, 0.48, 0.14, 0.12, 8, BRONZE, METAL, true);
    b.add_crystal(
        Vec3::Y * 0.82,
        0.19,
        0.36,
        0.34,
        8,
        0.,
        [0.28, 0.92, 0.78],
        Finish::Crystal,
    );
    for p in wreath(5, 0.14, 0.) {
        b.add_crystal(
            Vec3::new(p.x, 0.81, p.y),
            0.032,
            0.12,
            0.15,
            4,
            0.,
            [0.79, 1.10, 0.72],
            Finish::Emissive,
        );
    }
}

fn vault(b: &mut MeshBuilder) {
    // Four short, stepped buttresses frame the violet heart of the geode.
    let stone = [0.31, 0.32, 0.45];
    for foot in wreath(4, 0.30, std::f32::consts::FRAC_PI_4) {
        b.add_tapered_box(
            foot,
            0.11,
            0.72,
            Vec2::splat(0.112),
            0.74,
            0.,
            stone,
            Finish::Matte,
        );
        b.add_tapered_box(foot, 0.69, 0.76, Vec2::splat(0.102), 1.06, 0., BRASS, METAL);
        b.add_crystal(
            Vec3::new(foot.x, 0.76, foot.y),
            0.119,
            0.3,
            0.,
            4,
            0.,
            SLATE,
            METAL,
        );
    }
    b.add_frustum(
        Vec2::ZERO,
        0.16,
        0.49,
        0.25,
        0.14,
        8,
        SLATE,
        Finish::Matte,
        true,
    );
    b.add_frustum(Vec2::ZERO, 0.47, 0.52, 0.16, 0.20, 8, BRASS, METAL, true);
    b.add_crystal(
        Vec3::Y * 0.91,
        0.20,
        0.56,
        0.39,
        6,
        0.19,
        [0.56, 0.33, 1.1],
        Finish::Crystal,
    );
    b.add_frustum(Vec2::ZERO, 0.84, 0.88, 0.201, 0.217, 6, BRASS, METAL, false);
    for p in wreath(6, 0.191, 0.19) {
        b.add_crystal(
            Vec3::new(p.x, 0.91, p.y),
            0.034,
            0.22,
            0.15,
            4,
            0.,
            [0.70, 0.79, 1.1],
            Finish::Emissive,
        );
    }
}

fn landmark(place: Landscape) -> Mesh {
    let mut b = MeshBuilder::default();
    b.add_frustum(Vec2::ZERO, 0., 0.07, 0.427, 0.40, 12, BRONZE, METAL, true);
    b.add_frustum(Vec2::ZERO, 0.07, 0.105, 0.40, 0.365, 12, BRASS, METAL, true);
    b.add_frustum(
        Vec2::ZERO,
        0.105,
        0.166,
        0.365,
        0.30,
        12,
        SLATE,
        Finish::Matte,
        true,
    );
    match place {
        Landscape::Town => lantern(&mut b),
        Landscape::Forest => grove(&mut b),
        Landscape::Vault => vault(&mut b),
    }
    b.build()
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    glow: &Handle<Image>,
    span: Vec2,
    place: Landscape,
    roots: &mut Vec<Entity>,
) {
    let mesh = meshes.add(landmark(place));
    let material = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let quad = meshes.add(Rectangle::new(1., 1.));
    let (rgb, height) = match place {
        Landscape::Town => ([1., 0.54, 0.18], 0.63),
        Landscape::Forest => ([0.21, 0.96, 0.73], 0.82),
        Landscape::Vault => ([0.55, 0.42, 1.], 0.95),
    };
    let anchors = corner_rail_anchors(span)
        .into_iter()
        .chain(midfield_rail_anchors(span));
    for (phase, (anchor, yaw)) in (0u8..).zip(anchors) {
        let scale = if phase < 4 { 0.86 } else { 1.12 };
        let root = commands
            .spawn((
                DuelStage,
                TableDeco,
                Pickable::IGNORE,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(to_world(anchor, TABLE_Y))
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::splat(scale)),
            ))
            .id();
        roots.push(root);
        let halo = materials.add(StandardMaterial {
            base_color: Color::srgba(rgb[0], rgb[1], rgb[2], 0.32),
            base_color_texture: Some(glow.clone()),
            unlit: true,
            alpha_mode: AlphaMode::Add,
            depth_bias: sort_bias(0.04),
            ..default()
        });
        let size = Vec3::splat(1.48);
        let aura = commands
            .spawn((
                DuelStage,
                TableDeco,
                Pickable::IGNORE,
                Mesh3d(quad.clone()),
                MeshMaterial3d(halo),
                Transform::from_xyz(0., height, 0.)
                    .with_rotation(Quat::from_rotation_y(-yaw) * Quat::from_rotation_x(-1.0))
                    .with_scale(size),
                DecoGlow {
                    phase: f32::from(phase) * 2.1,
                    speed: 1.26,
                    min_alpha: 0.22,
                    max_alpha: 0.44,
                    rgb,
                    base_scale: size,
                },
            ))
            .id();
        commands.entity(root).add_child(aura);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn miniature_silhouettes_stay_clear_of_the_playing_area() {
        for place in [Landscape::Town, Landscape::Forest, Landscape::Vault] {
            let mesh = landmark(place);
            let positions = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(bevy::mesh::VertexAttributeValues::as_float3)
                .unwrap();
            assert!(positions.len() > 250);
            for &[x, y, z] in positions {
                assert!((0.0..1.5).contains(&y));
                assert!(x.hypot(z) * 1.12 < 0.54);
            }
        }
    }
}
