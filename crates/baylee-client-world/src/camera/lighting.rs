//! A single soft shadow map for the long afternoon sun. Small, unshadowed
//! lights let the market lamps, windows and water tint the stone beside them.

use baylee_world_protocol::Zone;
use bevy::light::{CascadeShadowConfigBuilder, VolumetricLight};
use bevy::prelude::*;

use super::{View, field_camera};
use crate::scene::Landmark;

/// From the square towards the sun. The fog volumes share this axis.
pub(super) const SUN: Vec3 = Vec3::new(-11.0, 12.0, -6.5);

pub(super) fn install(commands: &mut Commands, parent: Entity, camera: Entity, view: View) {
    let portrait = view == View::Create;
    let woods = matches!(view, View::Explore(Zone::Forest, _));
    let (direction, color, illuminance) = if portrait {
        // Front light keeps the colour swatches in the creator reproducible.
        (
            Vec3::new(-11.0, 13.0, 10.0),
            Color::srgb(1.0, 0.924, 0.81),
            6_200.0,
        )
    } else if woods {
        (SUN, Color::srgb(1.0, 0.86, 0.67), 5_950.0)
    } else {
        (SUN, Color::srgb(1.0, 0.835, 0.625), 8_350.0)
    };
    // With an orthographic lens the pixel footprint is constant. One map
    // covers the ground, including the far edge at maximum zoom out.
    let mut sun = commands.spawn((
        Name::new("Adventure · sunlight"),
        ChildOf(parent),
        DirectionalLight {
            color,
            illuminance,
            shadow_maps_enabled: true,
            soft_shadow_size: Some(if portrait { 0.85 } else { 3.2 }),
            shadow_depth_bias: if portrait { 0.005 } else { 0.02 },
            shadow_normal_bias: 0.82,
            ..default()
        },
        Transform::from_translation(direction).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: if portrait { 14.0 } else { 9.0 },
            maximum_distance: if portrait { 22.0 } else { 46.0 },
            ..default()
        }
        .build(),
    ));
    if !portrait {
        sun.insert(VolumetricLight);
    }

    commands.spawn((
        ChildOf(parent),
        Name::new("Adventure · skylight"),
        DirectionalLight {
            color: Color::srgb(0.65, 0.815, 1.0),
            illuminance: if portrait { 2_750.0 } else { 1_140.0 },
            ..default()
        },
        if portrait {
            Transform::from_xyz(7.5, 6.0, -8.0)
        } else {
            Transform::from_xyz(7.5, 5.2, 14.0)
        }
        .looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.entity(camera).insert(AmbientLight {
        color: if portrait {
            Color::srgb(0.82, 0.89, 1.0)
        } else {
            Color::srgb(0.64, 0.79, 1.0)
        },
        brightness: if portrait {
            890.0
        } else if woods {
            330.0
        } else {
            445.0
        },
        ..default()
    });

    if let View::Explore(zone, exit) = view {
        traveller_fill(commands, camera);
        let teal = Color::srgb(0.27, 0.93, 1.0);
        glow(
            commands,
            parent,
            crate::ground(exit) + Vec3::Y * 1.45,
            teal,
            56_000.0,
            4.8,
        );
        if zone == Zone::Town {
            glow(commands, parent, Vec3::Y * 1.21, teal, 10_000.0, 2.3);
        }
    }
}

// Mount the fill in lens space. The damped camera already follows the
// traveller, so the pool of light crosses the paving smoothly.
fn traveller_fill(commands: &mut Commands, camera: Entity) {
    let pose = field_camera(Vec3::ZERO);
    let local = pose.rotation.inverse() * (Vec3::new(0.05, 2.45, 1.18) - pose.translation);
    glow(
        commands,
        camera,
        local,
        Color::srgb(1.0, 0.91, 0.76),
        29_000.0,
        3.6,
    );
}

fn glow(
    commands: &mut Commands,
    parent: Entity,
    at: Vec3,
    color: Color,
    intensity: f32,
    range: f32,
) {
    commands.spawn((
        ChildOf(parent),
        PointLight {
            color,
            intensity,
            range,
            radius: 0.19,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(at),
    ));
}

/// The flame inside the mesh cannot light the front of the glass itself.
/// Move the source slightly outside the globe to catch both glass and metal.
pub(crate) fn lantern(commands: &mut Commands, parent: Entity, at: Vec3) {
    glow(
        commands,
        parent,
        at + Vec3::new(0.15, 0.08, 0.355),
        Color::srgb(1.0, 0.635, 0.245),
        27_500.0,
        4.2,
    );
}

/// Light the front windows in the building's own frame, including its yaw.
pub(crate) fn window_glow(
    commands: &mut Commands,
    parent: Entity,
    pose: Transform,
    building: Landmark,
) {
    // Glazing centres on the local front facade. Both the bay and the
    // projecting upper floor sit farther forward than the doorway.
    let windows: &[(f32, f32, f32)] = match building {
        Landmark::House => &[(-2.03, 1.18, 2.74), (1.8, 1.24, 2.175)],
        Landmark::Tavern => &[(-1.8, 1.24, 2.175), (1.8, 1.24, 2.175)],
        Landmark::Townhouse => &[(-1.38, 1.25, 1.75), (1.38, 1.25, 1.75), (0.0, 3.44, 1.91)],
        Landmark::Clock => &[(-2.4, 1.4, 1.86), (2.4, 1.4, 1.86)],
        Landmark::Fountain | Landmark::Lamp | Landmark::Portal | Landmark::Ruin => return,
    };
    for &(x, y, z) in windows {
        glow(
            commands,
            parent,
            pose.transform_point(Vec3::new(x, y, z + 0.43)),
            Color::srgb(1.0, 0.64, 0.28),
            12_500.0,
            1.95,
        );
    }
}
