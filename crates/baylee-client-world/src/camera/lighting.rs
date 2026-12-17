//! A single soft shadow map for the afternoon sun or the cold light coming
//! through the vault. Local lights pick out warm stone, windows and water.

use baylee_world_protocol::Zone;
use bevy::light::{CascadeShadowConfigBuilder, VolumetricLight};
use bevy::prelude::*;

use super::{View, field_camera};
use crate::scene::Landmark;

/// Only the light on the outline takes its colour from the selected homeland.
#[derive(Component)]
pub(crate) struct PortraitRim;

/// Direction towards the light. The fog volumes share this axis.
pub(super) fn shaft_axis(zone: Zone) -> Vec3 {
    match zone {
        Zone::Town | Zone::Forest | Zone::Meadow => Vec3::new(-11.0, 12.0, -6.5),
        Zone::Fen => Vec3::new(8.7, 12.6, -16.),
        Zone::Ridge => Vec3::new(-9.0, 8.5, -4.4),
        Zone::Capital => Vec3::new(-7.0, 15.5, -12.),
        Zone::Harbor => Vec3::new(-11.0, 9.0, -7.0),
        Zone::Frost => Vec3::new(7., 9., -14.),
        Zone::Gorge => Vec3::new(-10., 15., -7.),
        Zone::Bloom => Vec3::new(-6., 11., -7.),
        Zone::Summit => Vec3::new(8., 13., -16.),
        Zone::Dungeon => Vec3::new(-7.0, 14.0, -6.5),
    }
}

pub(super) fn install(commands: &mut Commands, parent: Entity, camera: Entity, view: View) {
    let portrait = view == View::Create;
    let underground = matches!(view, View::Explore(Zone::Dungeon, _));
    let (color, illuminance, ambient) = match view {
        View::Explore(Zone::Town, _) => (Color::srgb(1.0, 0.845, 0.65), 8_450.0, 462.0),
        View::Explore(Zone::Forest, _) => (Color::srgb(1.0, 0.86, 0.67), 6_440.0, 375.0),
        View::Explore(Zone::Dungeon, _) => (Color::srgb(0.52, 0.745, 1.0), 2_720.0, 295.0),
        View::Explore(Zone::Meadow, _) => (Color::srgb(1.0, 0.87, 0.62), 9_200., 480.),
        View::Explore(Zone::Fen, _) => (Color::srgb(0.70, 0.96, 1.0), 5_300., 425.),
        View::Explore(Zone::Ridge, _) => (Color::srgb(1., 0.67, 0.46), 6_800., 365.),
        View::Explore(Zone::Capital, _) => (Color::srgb(1., 0.89, 0.73), 8_350., 530.),
        View::Explore(Zone::Harbor, _) => (Color::srgb(1., 0.73, 0.55), 7_550., 545.),
        View::Explore(Zone::Frost, _) => (Color::srgb(0.92, 0.96, 1.), 7_100., 610.),
        View::Explore(Zone::Gorge, _) => (Color::srgb(1., 0.82, 0.59), 10_400., 510.),
        View::Explore(Zone::Bloom, _) => (Color::srgb(0.75, 0.67, 1.), 4_520., 433.),
        View::Explore(Zone::Summit, _) => (Color::srgb(0.59, 0.85, 1.), 5_770., 407.),
        View::Create => (Color::srgb(1.0, 0.924, 0.81), 6_200.0, 890.0),
        View::Away => return,
    };
    let direction = if let View::Explore(zone, _) = view {
        shaft_axis(zone)
    } else {
        // Front light keeps the colour swatches in the creator reproducible.
        Vec3::new(-8.0, 9.0, 13.0)
    };
    // With an orthographic lens the pixel footprint is constant. One map
    // covers the ground, including the far edge at maximum zoom out.
    let mut sun = commands.spawn((
        Name::new(if underground {
            "Adventure · vault skylight"
        } else {
            "Adventure · sunlight"
        }),
        ChildOf(parent),
        crate::WorldSun,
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
            maximum_distance: if portrait { 22.0 } else { 54.0 },
            ..default()
        }
        .build(),
    ));
    if !portrait {
        sun.insert(VolumetricLight);
    }

    let mut rim = commands.spawn((
        ChildOf(parent),
        Name::new("Adventure · reflected light"),
        DirectionalLight {
            color: Color::srgb(0.65, 0.815, 1.0),
            illuminance: if portrait {
                2_750.0
            } else if underground {
                520.0
            } else {
                1_140.0
            },
            ..default()
        },
        if portrait {
            Transform::from_xyz(7.5, 6.0, -8.0)
        } else {
            Transform::from_xyz(7.5, 5.2, 14.0)
        }
        .looking_at(Vec3::ZERO, Vec3::Y),
    ));
    if portrait {
        rim.insert(PortraitRim);
    }
    commands.entity(camera).insert(AmbientLight {
        color: if portrait {
            Color::srgb(0.82, 0.89, 1.0)
        } else if underground {
            Color::srgb(0.57, 0.65, 0.99)
        } else {
            Color::srgb(0.64, 0.79, 1.0)
        },
        brightness: ambient,
        ..default()
    });

    if let View::Explore(zone, _) = view {
        traveller_fill(commands, camera);
        if zone == Zone::Town {
            glow(
                commands,
                parent,
                Vec3::Y * 1.21,
                Color::srgb(0.27, 0.93, 1.0),
                10_000.0,
                2.3,
            );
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

/// The opening owns one pool of light, including during a private return.
pub(crate) fn portal_glow(commands: &mut Commands, parent: Entity, gold: bool) {
    let color = if gold {
        Color::srgb(1., 0.64, 0.23)
    } else {
        Color::srgb(0.32, 1.0, 0.94)
    };
    glow(commands, parent, Vec3::Y * 1.01, color, 34_000.0, 3.6);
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
        Landmark::Fountain | Landmark::Lamp | Landmark::Ruin => return,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vault_skylight_is_cool_and_leaves_warm_light_on_the_traveller() {
        let mut world = World::new();
        let root = world.spawn_empty().id();
        let camera = world.spawn(ChildOf(root)).id();
        install(
            &mut world.commands(),
            root,
            camera,
            View::Explore(Zone::Dungeon, default()),
        );
        world.flush();
        let moon = world
            .query_filtered::<&DirectionalLight, With<VolumetricLight>>()
            .single(&world)
            .unwrap();
        assert!(moon.shadow_maps_enabled);
        assert!(moon.color.to_linear().blue > 2.0 * moon.color.to_linear().red);
        assert!(moon.illuminance < 3_000.0);
        let fill = world
            .query::<(&ChildOf, &PointLight)>()
            .iter(&world)
            .find_map(|(owner, light)| (owner.parent() == camera).then_some(light))
            .unwrap();
        assert!(fill.color.to_linear().red > fill.color.to_linear().blue);
        assert!(!fill.shadow_maps_enabled);
    }
}
