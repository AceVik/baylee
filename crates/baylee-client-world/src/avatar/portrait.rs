//! Character sheets and conversations share one private studio. The model
//! shares the actor's cached costume and has its own idle pose. Closing a
//! panel releases the model, camera, lights and transparent render target.

use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::NpcSpecies;
use bevy::{
    camera::{Hdr, RenderTarget, ScalingMode, visibility::RenderLayers},
    core_pipeline::tonemapping::Tonemapping,
    prelude::*,
    render::render_resource::TextureFormat,
};

use super::{Avatar, Joint, Pose};
use crate::ActorMotion;

/// Render target for the open character sheet. Appears on the first frame
/// of the panel and stays the same image across equipment changes.
#[derive(Resource)]
pub struct CharacterPortrait(pub Handle<Image>);

/// A square head-and-shoulders render, tied to the current speaker.
#[derive(Resource)]
pub struct SpeakerPortrait {
    /// Do not show a stale portrait on the first frame of another dialogue.
    pub id: u16,
    /// Animated portrait on a transparent ground.
    pub image: Handle<Image>,
}

#[derive(Component)]
pub(super) struct Doll(pub(super) Option<u16>);

fn subject(client: &WorldClient) -> Option<(Option<u16>, Avatar)> {
    let view = client.view.as_deref()?;
    if client.phase != Phase::Exploring
        || client.deck_builder
        || view.battling
        || view.paused
        || view.committed()
    {
        return None;
    }
    if let Some(id) = client.dialogue {
        let npc = view.npcs.iter().find(|npc| npc.id == id)?;
        return Some((Some(id), Avatar::resident(npc)));
    }
    client.bag_open.then(|| {
        (
            None,
            Avatar::player(view.me.appearance).equipped(&view.me.equipped),
        )
    })
}

pub(super) fn layer() -> RenderLayers {
    RenderLayers::layer(7)
}

pub(super) fn update(
    mut commands: Commands,
    client: Option<Res<WorldClient>>,
    mut images: ResMut<Assets<Image>>,
    mut dolls: Query<(Entity, &Doll, &mut Avatar)>,
) {
    let requested = client.as_deref().and_then(subject);
    if let Some((id, avatar)) = requested
        && let Ok((_, doll, mut current)) = dolls.single_mut()
        && doll.0 == id
        && current.appearance == avatar.appearance
        && (id.is_none() || *current == avatar)
    {
        current.set_if_neq(avatar);
        return;
    }
    for (root, _, _) in &mut dolls {
        commands.entity(root).try_despawn();
        commands.remove_resource::<CharacterPortrait>();
        commands.remove_resource::<SpeakerPortrait>();
    }
    let Some((speaker, avatar)) = requested else {
        return;
    };

    let image = images.add(Image::new_target_texture(
        360,
        if speaker.is_some() { 360 } else { 620 },
        TextureFormat::Rgba8Unorm,
        Some(TextureFormat::Rgba8UnormSrgb),
    ));
    let root = commands
        .spawn((
            Name::new("Adventure · portrait"),
            Doll(speaker),
            avatar,
            ActorMotion::default(),
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    let stature = avatar.stature();
    if let Some(id) = speaker {
        let head = Pose::sample(avatar, &ActorMotion::default(), 0., true).at(Joint::Head);
        let height = (head.scale.y * 1.48).clamp(0.66 * stature, 1.08 * stature);
        // Leave headroom for antlers, ears and the suspended halo.
        let drop = match avatar.costume.species {
            NpcSpecies::Stag
            | NpcSpecies::Dryad
            | NpcSpecies::Angel
            | NpcSpecies::Demon
            | NpcSpecies::Hare => 0.045,
            _ => 0.125,
        };
        studio(
            &mut commands,
            root,
            image.clone(),
            head.translation.y - height * drop,
            height,
        );
        commands.insert_resource(SpeakerPortrait { id, image });
    } else {
        // Keep room for gauntlets on the widest builds. The orthographic
        // image is 360 by 620 and the idle animation shifts the elbows.
        let width = super::motion::Build::for_avatar(avatar).torso.x;
        let height = (1.56 * width).max(2.19);
        studio(
            &mut commands,
            root,
            image.clone(),
            0.96 * stature,
            height * stature,
        );
        commands.insert_resource(CharacterPortrait(image));
    }
}

fn studio(commands: &mut Commands, root: Entity, image: Handle<Image>, center: f32, height: f32) {
    let target = Vec3::Y * center;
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
                viewport_height: height,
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
