//! The desktop Adventure camera, garden city, woodlands, and animated inhabitants.
//!
//! Each world transition owns one finite hierarchy. Network decisions and
//! progression stay outside this renderer.

#![forbid(unsafe_code)]
#![allow(clippy::cast_precision_loss, clippy::needless_pass_by_value)]

use baylee_world_client_core::{Phase, WorldClient, WorldUiSet};
use baylee_world_protocol::{Point, Zone};
use bevy::prelude::*;

mod actors;
mod avatar;
mod camera;
mod input;
mod item_art;
mod scene;
#[cfg(test)]
mod tests;

pub use actors::{WorldPositions, ground};
pub use avatar::{CLOTH, EYES, FOX_FUR, FUR, HAIR, RIVER_SKIN, SKIN, STONE_SKIN, VAMPIRE_SKIN};
pub use avatar::{CharacterPortrait, SpeakerPortrait, complexion_rgba, npc_mesh};
pub use input::EnemyHover;
pub use input::follow::can_follow;
pub use item_art::item_png;
pub use scene::fire::sconces;
pub use scene::map_roads;

/// Injected presses target a passive harness window even without OS focus.
#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
#[derive(Resource)]
pub struct PassiveInput;

/// Camera of an active Adventure view, including the character editor.
#[derive(Component)]
pub struct WorldCamera;

/// The one Adventure light that owns the region's shadow map.
#[derive(Component)]
pub struct WorldSun;

/// Draws an Adventure scene inside an existing Baylee application.
pub struct WorldScenePlugin;

#[derive(Resource, Default)]
struct MotionSettings {
    reduced: bool,
}

#[derive(Component, Default)]
struct ActorMotion {
    speed: f32,
    phase: f32,
}

impl Plugin for WorldScenePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MotionSettings>()
            .init_resource::<Stage>()
            .init_resource::<baylee_world_client_core::GroundHover>()
            .init_resource::<EnemyHover>()
            .init_resource::<actors::Cast>()
            .init_resource::<scene::arena::Battlefields>()
            .add_plugins((
                avatar::AvatarPlugin,
                scene::arena::SealPlugin,
                scene::TerrainPlugin,
                scene::GardenPlugin,
            ))
            .add_systems(First, camera::reap)
            // Camera::world_to_viewport needs this frame's zoom and viewport.
            // The camera plugin computes both after Update, before UI layout.
            .add_systems(
                PostUpdate,
                actors::labels
                    .after(bevy::camera::CameraUpdateSystems)
                    .before(bevy::ui::UiSystems::Prepare)
                    .run_if(active),
            )
            .add_systems(
                Update,
                (
                    mount,
                    actors::reconcile,
                    actors::ground_marks,
                    scene::arena::sync,
                    actors::glide,
                    scene::drops::sync,
                    input::navigate,
                    input::follow::walk,
                    input::inspect,
                    camera::follow,
                    (
                        scene::occlusion,
                        scene::animate,
                        scene::arena::animate,
                        scene::lod::select,
                        scene::frame_portrait,
                        scene::fire::animate,
                        scene::wilds::blades,
                        scene::highlands::animate,
                    ),
                )
                    .chain()
                    .after(WorldUiSet)
                    .run_if(active),
            );
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum View {
    #[default]
    Away,
    Create,
    Explore(Zone, Point),
}

impl View {
    fn of(client: &WorldClient) -> Self {
        if client.deck_builder {
            return Self::Away;
        }
        match client.phase {
            Phase::Editor | Phase::Connecting | Phase::Failed => Self::Create,
            Phase::Exploring => client
                .view
                .as_ref()
                .map_or(Self::Create, |v| Self::Explore(v.me.zone, v.exit)),
            Phase::Off | Phase::Duel => Self::Away,
        }
    }
}

#[derive(Resource, Default)]
struct Stage {
    view: View,
    root: Option<Entity>,
    focus: Vec3,
    last_hero: Vec3,
    zoom: f32,
    requested_zoom: f32,
}

fn active(stage: Res<Stage>, client: Option<Res<WorldClient>>) -> bool {
    stage.root.is_some() || client.is_some_and(|c| View::of(&c) != View::Away)
}

#[allow(clippy::too_many_arguments)] // The active scene borrows the host's asset stores.
fn mount(
    mut commands: Commands,
    client: Option<Res<WorldClient>>,
    mut stage: ResMut<Stage>,
    mut cast: ResMut<actors::Cast>,
    mut settings: ResMut<MotionSettings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut terrain: scene::TerrainAssets,
    mut targets: camera::Targets,
) {
    let view = client.as_deref().map_or(View::Away, View::of);
    let reduced = client.as_ref().is_some_and(|c| c.reduce_motion);
    if settings.reduced != reduced {
        settings.reduced = reduced;
    }
    if view == stage.view {
        return;
    }
    if let Some(root) = stage.root.take() {
        targets.retire(&mut commands);
        commands.entity(root).try_despawn();
        cast.clear(&mut commands);
    }
    stage.view = view;
    if view == View::Away {
        targets.replace(&mut commands, None);
        terrain.clear();
        return;
    }
    stage.focus = client
        .as_deref()
        .and_then(|c| c.view.as_ref().map(|world| ground(world.me.at)))
        .unwrap_or_default();
    stage.last_hero = stage.focus;
    stage.zoom = camera::DEFAULT_HEIGHT;
    stage.requested_zoom = stage.zoom;
    let root = commands
        .spawn((
            Name::new("Adventure · active region"),
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    stage.root = Some(root);
    let camera = camera::spawn(
        &mut commands,
        &stage,
        root,
        &mut terrain.images,
        &mut meshes,
        &mut materials,
    );
    targets.replace(&mut commands, Some(camera));
    scene::paint(
        view,
        client.as_deref().and_then(|c| c.view.as_deref()),
        root,
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut terrain,
    );
    input::marker(&mut commands, root, &mut meshes, &mut materials);
}
