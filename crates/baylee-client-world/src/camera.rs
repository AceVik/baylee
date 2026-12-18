//! An oblique world camera and a separate, screen-space framed portrait.
//! Neither camera nor lights render while the lobby or table owns the screen.

mod atmosphere;
mod lighting;

use baylee_world_client_core::WorldClient;
use bevy::anti_alias::contrast_adaptive_sharpening::ContrastAdaptiveSharpening;
use bevy::camera::{Hdr, RenderTarget, ScalingMode};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::ecs::system::SystemParam;
use bevy::light::ShadowFilteringMethod;
use bevy::prelude::*;

use super::{
    Stage, View, WorldCamera,
    actors::{CORRECTION, Hero, follow_segment},
    avatar::Avatar,
};
pub(super) use atmosphere::breeze;
pub(super) use lighting::{PortraitRim, lantern, portal_glow, window_glow};

const VIEW_DIRECTION: Vec3 = Vec3::new(8.7, 19.5, 20.0);
pub(super) const DEFAULT_HEIGHT: f32 = 10.8;
pub(super) const NEAR: f32 = 7.0;
pub(super) const FAR: f32 = 36.0;

/// Bevy 0.20 removes `ViewCasPipeline` on the render entity one prepare pass
/// after `CasUniform` disappears. Leave the disabled camera alive for that
/// extraction, then reap it even when Adventure itself is no longer active.
#[derive(Component)]
pub(super) struct Retired;

pub(super) fn reap(mut commands: Commands, cameras: Query<Entity, With<Retired>>) {
    for id in &cameras {
        commands.entity(id).despawn();
    }
}

/// HUD input and layout precede the scene switch. A target left pointing
/// at the previous region would have a zero-sized viewport in `PostUpdate`.
#[derive(SystemParam)]
pub(super) struct Targets<'w, 's> {
    previous: Query<
        'w,
        's,
        (
            Entity,
            &'static mut Camera,
            &'static mut ContrastAdaptiveSharpening,
        ),
        With<WorldCamera>,
    >,
    roots: Query<'w, 's, (Entity, &'static mut UiTargetCamera)>,
}

impl Targets<'_, '_> {
    pub(super) fn retire(&mut self, commands: &mut Commands) {
        let Ok((id, mut camera, mut sharpening)) = self.previous.single_mut() else {
            return;
        };
        camera.is_active = false;
        sharpening.enabled = false;
        // Detach before the region is recursively despawned. The travelling
        // fill light leaves immediately. Bevy's implicit UI camera selection
        // also considers inactive window targets, so release the window.
        commands
            .entity(id)
            .remove::<(WorldCamera, ChildOf)>()
            .despawn_children()
            .insert((Retired, RenderTarget::None { size: UVec2::ONE }));
    }

    pub(super) fn replace(&mut self, commands: &mut Commands, next: Option<Entity>) {
        let Ok((previous, ..)) = self.previous.single() else {
            return;
        };
        for (root, mut target) in &mut self.roots {
            if target.0 != previous {
                continue;
            }
            if let Some(camera) = next {
                target.0 = camera;
            } else {
                commands.entity(root).try_remove::<UiTargetCamera>();
            }
        }
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    stage: &Stage,
    parent: Entity,
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Entity {
    let camera = commands
        .spawn((
            WorldCamera,
            ChildOf(parent),
            Name::new("Adventure · camera"),
            Camera3d::default(),
            Camera {
                order: 1,
                clear_color: ClearColorConfig::Custom(Color::srgb_u8(27, 46, 61)),
                ..default()
            },
            Hdr,
            Tonemapping::TonyMcMapface,
            ContrastAdaptiveSharpening {
                sharpening_strength: 0.26,
                ..default()
            },
            ShadowFilteringMethod::Gaussian,
            field_camera(stage.focus),
            Projection::from(OrthographicProjection {
                scaling_mode: ScalingMode::FixedVertical {
                    viewport_height: 1.0,
                },
                scale: stage.zoom,
                near: 0.05,
                far: 144.0,
                ..OrthographicProjection::default_3d()
            }),
        ))
        .id();
    lighting::install(commands, parent, camera, stage.view);
    atmosphere::install(
        commands, parent, camera, stage.view, images, meshes, materials,
    );
    camera
}

fn field_camera(focus: Vec3) -> Transform {
    let target = focus + Vec3::new(-0.15, 0.91, -0.5);
    // Keep an identical orientation at every position. Subtracting two
    // translated points can otherwise rotate the map by a few ULPs.
    Transform::from_translation(VIEW_DIRECTION)
        .looking_at(Vec3::ZERO, Vec3::Y)
        .with_translation(target + VIEW_DIRECTION)
}

fn track(stage: &mut Stage, target: Vec3, dt: f32, still: bool) {
    let start = stage.last_hero;
    stage.last_hero = target;
    let jump = start.distance_squared(target) > CORRECTION * CORRECTION;
    let focus = follow_segment(stage.focus, start, target, dt, 0.07);
    stage.focus = if still || jump || focus.distance_squared(target) < 0.000_001 {
        target
    } else {
        focus
    };
    let remaining = (stage.requested_zoom - stage.zoom) * (-dt * 12.).exp();
    stage.zoom = if still || remaining.abs() < 0.001 {
        stage.requested_zoom
    } else {
        stage.requested_zoom - remaining
    };
}

fn portrait_camera(zoom: f32, avatar: Avatar) -> (Transform, f32) {
    let stature = avatar.stature();
    // Both the roster and creator reserve the middle for the drag surface.
    // Leave the bottom quarter for the name and actions. Short heroes retain
    // some contrast in scale, while a taller silhouette never clips the top.
    let (centre, height) = if zoom > 3. {
        // Leave room for ears and tall hairstyles in the face editor.
        let height = 0.88 * stature;
        (avatar.head_centre() - 0.065 * height, height)
    } else {
        let zoom = if zoom > 0.0 {
            zoom.clamp(0.83, 2.5)
        } else {
            1.0
        };
        let close = (zoom - 1.).clamp(0., 1.);
        let fit = (1. + 0.5 * (stature - 1.)).max(stature);
        let height = 3.10 * (fit + (stature - fit) * close) / zoom;
        let bust = 1.96 * stature - 0.38 * height;
        ((0.26 * height).max(bust), height)
    };
    let target = Vec3::Y * centre;
    let pose =
        Transform::from_translation(target + Vec3::new(0.0, 3.1, 18.0)).looking_at(target, Vec3::Y);
    (pose, height)
}

pub(super) fn follow(
    time: Res<Time>,
    mut stage: ResMut<Stage>,
    client: Option<Res<WorldClient>>,
    player: Query<&Transform, (With<Hero>, Without<WorldCamera>)>,
    mut cameras: Query<(&mut Projection, &mut Transform), With<WorldCamera>>,
) {
    let (Some(client), Ok((mut projection, mut pose))) = (client, cameras.single_mut()) else {
        return;
    };
    let (transform, height) = match stage.view {
        View::Create => portrait_camera(client.preview_zoom, Avatar::player(client.appearance)),
        View::Explore(..) => {
            let Ok(player) = player.single() else { return };
            if stage.focus != player.translation
                || stage.last_hero != player.translation
                || (stage.requested_zoom - stage.zoom).abs() > f32::EPSILON
            {
                track(
                    &mut stage,
                    player.translation,
                    time.delta_secs(),
                    client.reduce_motion,
                );
            }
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
    use baylee_world_protocol::Zone;
    use bevy::light::{CascadeShadowConfig, FogVolume, VolumetricFog, VolumetricLight};

    #[test]
    fn camera_tracks_distance_and_zoom_independently_of_display_cadence() {
        let end = Vec3::new(1.2, 0., 1.6);
        let advance = |frames: u16| {
            let mut stage = Stage {
                zoom: DEFAULT_HEIGHT,
                requested_zoom: NEAR,
                ..default()
            };
            for i in 1..=frames {
                let t = f32::from(i) / f32::from(frames);
                track(&mut stage, end * t, 0.4 / f32::from(frames), false);
            }
            stage
        };
        let slow = advance(12);
        let mut fast = advance(58);
        assert!(slow.focus.distance(fast.focus) < 0.0001);
        assert!((slow.zoom - fast.zoom).abs() < 0.0001);
        assert!(fast.focus.distance(end) < 0.36);
        track(&mut fast, end, 0.01, true);
        assert_eq!(fast.focus, end);
        assert!((fast.zoom - NEAR).abs() < f32::EPSILON);
        let checkpoint = Vec3::X * 16.;
        track(&mut fast, checkpoint, 0.01, false);
        assert_eq!(fast.focus, checkpoint);
        assert_eq!(
            field_camera(end).rotation,
            field_camera(checkpoint).rotation
        );
    }

    #[test]
    fn fill_follows_the_traveller_and_stays_below_sunlight_at_face_height() {
        let mut world = World::new();
        let stage = Stage {
            view: View::Explore(Zone::Town, default()),
            focus: Vec3::new(1.0, 0.0, -12.0),
            zoom: DEFAULT_HEIGHT,
            ..default()
        };
        let root = world.spawn_empty().id();
        spawn(
            &mut world.commands(),
            &stage,
            root,
            &mut Assets::<Image>::default(),
            &mut Assets::<Mesh>::default(),
            &mut Assets::<StandardMaterial>::default(),
        );
        world.flush();
        let (camera, lens) = world
            .query_filtered::<(Entity, &Transform), With<WorldCamera>>()
            .single(&world)
            .unwrap();
        let lens = *lens;
        let mut lights = world.query::<(&ChildOf, &Transform, &PointLight)>();
        let (_, pose, fill) = lights
            .iter(&world)
            .find(|(owner, ..)| owner.parent() == camera)
            .expect("the camera carries a fill light");
        let light = lens.transform_point(pose.translation);
        let face = stage.focus + 1.6 * Vec3::Y;
        let distance = face.distance(light);
        assert!(distance < fill.range && light.y > face.y && light.z > face.z);
        let lux = fill.intensity / (4.0 * std::f32::consts::PI * distance * distance);
        assert!((450.0..1_350.0).contains(&lux));
    }

    #[test]
    fn shafts_follow_the_shadow_casting_sun_and_leave_with_the_region() {
        let mut world = World::new();
        for zone in Zone::ALL {
            let stage = Stage {
                view: View::Explore(zone, default()),
                zoom: FAR,
                ..default()
            };
            let root = world.spawn_empty().id();
            let mut images = Assets::<Image>::default();
            let mut meshes = Assets::<Mesh>::default();
            let mut materials = Assets::<StandardMaterial>::default();
            spawn(
                &mut world.commands(),
                &stage,
                root,
                &mut images,
                &mut meshes,
                &mut materials,
            );
            world.flush();
            let lens = *world
                .query_filtered::<&Transform, (With<WorldCamera>, With<VolumetricFog>)>()
                .single(&world)
                .unwrap();
            let mut shadows = world.query_filtered::<
                (&Transform, &DirectionalLight, &CascadeShadowConfig),
                With<VolumetricLight>,
            >();
            let (sun, light, map) = shadows.single(&world).unwrap();
            assert!(light.shadow_maps_enabled && light.soft_shadow_size.is_some_and(|s| s > 0.0));
            let direction = sun.back().as_vec3();
            for offset in [-FAR / 2.0, FAR / 2.0] {
                let origin = lens.translation + lens.up().as_vec3() * offset;
                let ground_depth = -origin.y / lens.forward().y;
                assert!((map.minimum_distance..map.bounds[0]).contains(&ground_depth));
            }
            assert_eq!(images.len(), 1);
            let mut volumes = world.query::<(&Transform, &FogVolume, &Mesh3d)>();
            assert!(volumes.iter(&world).next().is_some());
            for (pose, volume, beam) in volumes.iter(&world) {
                assert!(pose.up().dot(direction) > 0.999);
                assert!(pose.back().dot(lens.back().as_vec3()) > 0.98);
                assert!(images.contains(volume.density_texture.as_ref().unwrap().id()));
                assert!(meshes.contains(beam.0.id()));
            }
            world.despawn(root);
            assert!(volumes.iter(&world).next().is_none());
            assert!(world.query::<&PointLight>().iter(&world).next().is_none());
            assert!(
                world
                    .query::<&VolumetricLight>()
                    .iter(&world)
                    .next()
                    .is_none()
            );
        }
    }

    #[test]
    fn creator_tracks_every_face_through_the_height_and_zoom_ranges() {
        use baylee_world_protocol::{Appearance, People};
        for people in People::PLAYABLE {
            for height in [-Appearance::MAX_HEIGHT, 0, Appearance::MAX_HEIGHT] {
                let avatar = Avatar::player(Appearance {
                    people,
                    height,
                    ..default()
                });
                let project = |zoom: f32, y: f32| {
                    let (camera, h) = portrait_camera(zoom, avatar);
                    0.5 - (camera.rotation.inverse() * (Vec3::Y * y - camera.translation)).y / h
                };
                assert!(project(1., 2.08 * avatar.stature()) > 0.09 && project(1., 0.) < 0.78);
                assert!((0.18..0.73).contains(&project(2., avatar.head_centre())));
                assert!((0.42..0.45).contains(&project(4., avatar.head_centre())));
            }
        }
    }

    #[test]
    fn creator_frames_head_above_shoulders_and_keeps_feet_in_frame() {
        for size in [
            Vec2::new(1280.0, 720.0),
            Vec2::new(800.0, 600.0),
            Vec2::new(3440.0, 1440.0),
        ] {
            let avatar = Avatar::player(default());
            let (camera, h) = portrait_camera(0.0, avatar);
            let screen = |point: Vec3| {
                let p = camera.rotation.inverse() * (point - camera.translation);
                Vec2::new(0.5 + p.x / h * size.y / size.x, 0.5 - p.y / h)
            };
            let head = screen(Vec3::Y * (1.95 * avatar.stature()));
            let feet = screen(Vec3::ZERO);
            assert!((head.x - 0.5).abs() < 0.001 && (0.12..0.22).contains(&head.y));
            assert!((0.74..0.78).contains(&feet.y));
            assert!((head.x - feet.x).abs() < 0.001);
        }
    }
}
