//! Inventory portrait, drawn into a transparent UI image. This actor uses
//! the hero's cached costume with its own idle pose on a private render layer.
//! The actor owns its camera and lights. All three leave with the inventory.

use baylee_world_client_core::{Phase, WorldClient};
use bevy::{
    camera::{Hdr, RenderTarget, ScalingMode, visibility::RenderLayers},
    core_pipeline::tonemapping::Tonemapping,
    prelude::*,
    render::render_resource::TextureFormat,
};

use super::Avatar;
use crate::ActorMotion;

/// Render target for the open character sheet. Appears on the first frame
/// of the panel and stays the same image across equipment changes.
#[derive(Resource)]
pub struct CharacterPortrait(pub Handle<Image>);

#[derive(Component)]
pub(super) struct Doll;

pub(super) fn layer() -> RenderLayers {
    RenderLayers::layer(7)
}

pub(super) fn update(
    mut commands: Commands,
    client: Option<Res<WorldClient>>,
    mut images: ResMut<Assets<Image>>,
    mut dolls: Query<(Entity, &mut Avatar), With<Doll>>,
) {
    let owner = client
        .as_deref()
        .filter(|client| client.bag_open && client.phase == Phase::Exploring)
        .and_then(|client| client.view.as_deref())
        .map(|world| &world.me);
    let Some(owner) = owner else {
        for (root, _) in &mut dolls {
            commands.entity(root).try_despawn();
            commands.remove_resource::<CharacterPortrait>();
        }
        return;
    };
    let avatar = Avatar::player(owner.appearance).equipped(&owner.equipped);
    if let Ok((_, mut current)) = dolls.single_mut() {
        current.set_if_neq(avatar);
        return;
    }

    let image = images.add(Image::new_target_texture(
        360,
        620,
        TextureFormat::Rgba8Unorm,
        Some(TextureFormat::Rgba8UnormSrgb),
    ));
    let root = commands
        .spawn((
            Name::new("Adventure · equipped traveller"),
            Doll,
            avatar,
            ActorMotion::default(),
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    studio(&mut commands, root, image.clone());
    commands.insert_resource(CharacterPortrait(image));
}

fn studio(commands: &mut Commands, root: Entity, image: Handle<Image>) {
    let target = Vec3::Y * 0.96;
    commands.spawn((
        ChildOf(root),
        layer(),
        Camera3d::default(),
        Camera {
            order: -2,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
        RenderTarget::Image(image.into()),
        Hdr,
        Tonemapping::TonyMcMapface,
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 2.19,
            },
            near: 0.05,
            far: 20.,
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(1.38, 2.32, 9.5).looking_at(target, Vec3::Y),
        AmbientLight {
            color: Color::srgb(0.82, 0.89, 1.),
            brightness: 890.,
            ..default()
        },
    ));
    for (direction, color, illuminance) in [
        (vec3(-11., 13., 10.), Color::srgb(1., 0.924, 0.81), 6200.),
        (vec3(7.5, 6., -8.), Color::srgb(0.65, 0.815, 1.), 2750.),
    ] {
        commands.spawn((
            ChildOf(root),
            layer(),
            DirectionalLight {
                color,
                illuminance,
                ..default()
            },
            Transform::from_translation(direction).looking_at(Vec3::ZERO, Vec3::Y),
        ));
    }
}
