//! An oblique world camera and a separate, screen-space framed portrait.
//! Neither camera nor lights exist while the lobby or table owns the screen.

use baylee_world_client_core::WorldClient;
use baylee_world_protocol::Zone;
use bevy::camera::{Hdr, ScalingMode};
use bevy::light::CascadeShadowConfigBuilder;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::{Stage, View, WorldCamera, actors::Hero};

const VIEW_DIRECTION: Vec3 = Vec3::new(8.7, 19.5, 20.0);
pub(super) const DEFAULT_HEIGHT: f32 = 12.8;
pub(super) const NEAR: f32 = 7.0;
pub(super) const FAR: f32 = 21.0;

pub(super) fn spawn(commands: &mut Commands, stage: &Stage, parent: Entity) {
    let woods = matches!(stage.view, View::Explore(Zone::Forest, _));
    let editor = stage.view == View::Create;
    let illumination = if woods { 4_580.0 } else { 6_200.0 };
    commands.spawn((
        Name::new("Adventure · sunlight"),
        ChildOf(parent),
        DirectionalLight {
            color: Color::srgb(1.0, 0.905, 0.76),
            illuminance: illumination,
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.018,
            shadow_normal_bias: 0.62,
            ..default()
        },
        Transform::from_xyz(-11.0, 17.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: if editor { 14.0 } else { 6.0 },
            maximum_distance: if editor { 22.0 } else { 52.0 },
            ..default()
        }
        .build(),
    ));
    // A soft sky bounce keeps faces legible even in the shade of the market.
    commands.spawn((
        ChildOf(parent),
        Name::new("Adventure · sky bounce"),
        DirectionalLight {
            color: Color::srgb(0.83, 0.93, 1.0),
            illuminance: if editor { 1_350.0 } else { 790.0 },
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(7.5, 3.8, 14.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let clear = if woods {
        Color::srgb_u8(19, 43, 50)
    } else {
        Color::srgb_u8(49, 92, 102)
    };
    let brightness = if editor {
        940.0
    } else if woods {
        715.0
    } else {
        955.0
    };
    let transform = field_camera(stage.focus);
    commands.spawn((
        WorldCamera,
        ChildOf(parent),
        Name::new("Adventure · camera"),
        Camera3d::default(),
        Camera {
            order: 1,
            clear_color: ClearColorConfig::Custom(clear),
            ..default()
        },
        Hdr,
        AmbientLight {
            color: Color::srgb(0.74, 0.86, 1.0),
            brightness,
            ..default()
        },
        transform,
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 1.0,
            },
            scale: stage.zoom,
            near: 0.05,
            far: 94.0,
            ..OrthographicProjection::default_3d()
        }),
    ));
}

fn field_camera(focus: Vec3) -> Transform {
    let target = focus + Vec3::new(-0.15, 0.91, -0.5);
    Transform::from_translation(target + VIEW_DIRECTION).looking_at(target, Vec3::Y)
}

fn portrait_camera(size: Vec2, zoom: f32) -> (Transform, f32) {
    let zoom = if zoom > 0.0 {
        zoom.clamp(0.83, 2.5)
    } else {
        1.0
    };
    let height = 3.04 / zoom;
    let aspect = size.x / size.y.max(1.0);
    let offset = if size.x < 900.0 { 0.22 } else { 0.15 };
    let target = Vec3::new(
        -height * aspect * offset,
        0.93 + (1.0 - 1.0 / zoom) * 0.91,
        0.0,
    );
    let pose =
        Transform::from_translation(target + Vec3::new(0.0, 3.1, 18.0)).looking_at(target, Vec3::Y);
    (pose, height)
}

pub(super) fn follow(
    time: Res<Time>,
    mut stage: ResMut<Stage>,
    client: Option<Res<WorldClient>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    player: Query<&Transform, (With<Hero>, Without<WorldCamera>)>,
    mut cameras: Query<(&mut Projection, &mut Transform), With<WorldCamera>>,
) {
    let (Some(client), Ok((mut projection, mut pose))) = (client, cameras.single_mut()) else {
        return;
    };
    let (transform, height) = match stage.view {
        View::Create => {
            let Ok(window) = windows.single() else { return };
            portrait_camera(
                Vec2::new(window.width(), window.height()),
                client.preview_zoom,
            )
        }
        View::Explore(..) => {
            let Ok(player) = player.single() else { return };
            let blend = if client.reduce_motion {
                1.0
            } else {
                1.0 - (-time.delta_secs() * 12.0).exp()
            };
            let target = player.translation;
            let position = stage.focus.lerp(target, blend);
            let scale = stage.zoom + (stage.requested_zoom - stage.zoom) * blend;
            stage.focus = if position.distance_squared(target) < 0.000_001 {
                target
            } else {
                position
            };
            stage.zoom = if (stage.requested_zoom - scale).abs() < 0.001 {
                stage.requested_zoom
            } else {
                scale
            };
            (field_camera(stage.focus), stage.zoom)
        }
        View::Away => return,
    };
    pose.set_if_neq(transform);
    if let Projection::Orthographic(ortho) = projection.bypass_change_detection()
        && (ortho.scale - height).abs() > f32::EPSILON
    {
        ortho.scale = height;
        projection.set_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn creator_frames_head_above_shoulders_and_keeps_feet_in_frame() {
        for size in [
            Vec2::new(1280.0, 720.0),
            Vec2::new(800.0, 600.0),
            Vec2::new(3440.0, 1440.0),
        ] {
            let (camera, h) = portrait_camera(size, 0.0);
            let screen = |point: Vec3| {
                let p = camera.rotation.inverse() * (point - camera.translation);
                Vec2::new(0.5 + p.x / h * size.y / size.x, 0.5 - p.y / h)
            };
            let head = screen(Vec3::Y * 1.95);
            let feet = screen(Vec3::ZERO);
            assert!((0.63..0.74).contains(&head.x) && (0.12..0.22).contains(&head.y));
            assert!((0.76..0.85).contains(&feet.y));
            assert!((head.x - feet.x).abs() < 0.001);
        }
    }
}
