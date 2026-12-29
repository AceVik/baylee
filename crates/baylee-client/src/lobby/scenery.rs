//! A clear view of the current painting. Fade the *same* playing frame over
//! the screen, so even custom materials, the logo and popovers dissolve at
//! the same rate. The actual controls keep their layout, focus and drafts.

use super::{
    LobbyState, Screen,
    destination::{Destination, LobbyShown},
    home::again::{self, Again, Parts},
    shell::LobbyScreen,
};
use crate::{
    journey::Journey,
    loading::Loading,
    prefs::Prefs,
    softkeys::SoftKeyboard,
    vista::{FrontScene, Settled, Vista, VistaClock, VistaMaterial},
};
use bevy::{
    ecs::system::SystemParam,
    input::{keyboard::KeyboardInput, mouse::MouseWheel},
    input_focus::InputFocusSystems,
    picking::{PickingSystems, pointer::PointerInput},
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_phase::ViewSortedRenderPhases,
        render_resource::PipelineCache,
    },
    ui::UiSystems,
    ui_render::TransparentUi,
    window::{CursorOptions, FileDragAndDrop, Ime, PrimaryWindow},
};

const FADE_SECONDS: f32 = 0.32;

/// The clear view's layer.
pub(super) const OVER_ALL: GlobalZIndex = GlobalZIndex(1_000_000);

#[derive(Resource, Clone, Default, PartialEq, ExtractResource)]
#[extract_app(RenderApp)]
pub(crate) struct Scenery {
    requested: bool,
    pub(crate) progress: f32,
    /// What the cover is drawn with, once it hides everything else.
    opaque: [Option<Entity>; 2],
    /// What of the season hangs in the cover (`lobby/season/snow.rs`).
    pub(super) season: Vec<Entity>,
    /// Whether more of the season lies over the cover than those: nothing is
    /// left out then.
    pub(super) crowded: bool,
}

impl Scenery {
    /// How much of the cover is there, 0 to 1.
    pub(super) fn shown(&self) -> f32 {
        let t = self.progress;
        t * t * (3.0 - 2.0 * t)
    }

    pub(super) fn active(&self) -> bool {
        self.requested || self.progress > 0.0
    }

    fn advance(&mut self, dt: f32, reduced: bool) -> f32 {
        // Resume from the current opacity even when the player reverses
        // direction during the fade. A client waking from idle can report
        // a whole idle interval on the first frame.
        let step = if reduced {
            1.0
        } else {
            dt.min(0.05) / FADE_SECONDS
        };
        let direction = if self.requested { 1.0 } else { -1.0 };
        let t = (self.progress + direction * step).clamp(0.0, 1.0);
        self.progress = t;
        self.shown()
    }
}

#[derive(Component)]
pub(super) struct Cover;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct SceneryInput;

/// When the clear view has been laid out for this frame, or taken away.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub(super) struct Painted;

pub(super) fn install(app: &mut App) {
    app.init_resource::<Scenery>()
        .add_systems(
            PreUpdate,
            input
                .in_set(SceneryInput)
                .after(bevy::input::InputSystems)
                .before(InputFocusSystems::Dispatch)
                .before(PickingSystems::ProcessInput)
                .before(UiSystems::Focus)
                .run_if(in_state(LobbyShown)),
        )
        .add_systems(
            PostUpdate,
            (
                paint
                    .in_set(Painted)
                    .before(UiSystems::Prepare)
                    .before(bevy::asset::AssetEventSystems),
                cursor.after(paint),
            ),
        );
    if app.get_sub_app(RenderApp).is_some() {
        app.add_plugins(ExtractResourcePlugin::<Scenery>::default());
        app.sub_app_mut(RenderApp).add_systems(
            Render,
            omit_covered_ui
                .after(RenderSystems::Queue)
                .before(RenderSystems::PhaseSort),
        );
    }
}

#[derive(SystemParam)]
struct Scene<'w> {
    shown: Option<Res<'w, State<LobbyShown>>>,
    destination: Res<'w, State<Destination>>,
    lobby: Res<'w, LobbyState>,
    front: Res<'w, FrontScene>,
    loading: Res<'w, Loading>,
    journey: Option<Res<'w, Journey>>,
}

impl Scene<'_> {
    fn available(&self) -> bool {
        self.shown.is_some()
            && *self.destination.get() == Destination::Lobby
            && matches!(
                self.lobby.lobby.screen(),
                Screen::SignIn { .. } | Screen::Table
            )
            && (self.lobby.lobby.awaiting().is_none() || self.lobby.room_away)
            && self.lobby.settings.capturing().is_none()
            && !self.front.entering
            && self.loading.what().is_none()
            && !self.journey.as_deref().is_some_and(Journey::active)
    }
}

fn shortcut(keys: &ButtonInput<KeyCode>) -> bool {
    keys.just_pressed(KeyCode::KeyH)
        && keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight])
        && keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
        && !keys.any_pressed([
            KeyCode::AltLeft,
            KeyCode::AltRight,
            KeyCode::SuperLeft,
            KeyCode::SuperRight,
        ])
}

#[derive(SystemParam)]
struct Inputs<'w> {
    keys: ResMut<'w, ButtonInput<KeyCode>>,
    typing: ResMut<'w, Messages<KeyboardInput>>,
    ime: Option<ResMut<'w, Messages<Ime>>>,
    soft: ResMut<'w, SoftKeyboard>,
    mouse: Option<ResMut<'w, ButtonInput<MouseButton>>>,
    wheel: Option<ResMut<'w, Messages<MouseWheel>>>,
    pointer: ResMut<'w, Messages<PointerInput>>,
    files: ResMut<'w, Messages<FileDragAndDrop>>,
}

fn input(scene: Scene, mut view: ResMut<Scenery>, mut events: Inputs) {
    if shortcut(&events.keys) && scene.available() {
        view.requested = !view.requested;
    } else if !view.active() {
        return;
    } else if events.keys.just_pressed(KeyCode::Escape) {
        view.requested = false;
    }
    // Consume both channels before focus dispatch and lobby text entry,
    // including the frame that dismisses the view. Keep physical key-down
    // state, so auto-repeat cannot retrigger H or lose held modifiers.
    events.keys.clear();
    events.typing.clear();
    events.soft.discard();
    events.files.clear();
    events.pointer.clear();
    if let Some(mut ime) = events.ime {
        ime.clear();
    }
    if let Some(mut mouse) = events.mouse {
        mouse.reset_all();
    }
    if let Some(mut wheel) = events.wheel {
        wheel.clear();
    }
}

fn cursor(
    view: Res<Scenery>,
    mut prior: Local<Option<bool>>,
    mut windows: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    let Ok(mut options) = windows.single_mut() else {
        return;
    };
    if view.active() && prior.is_none() {
        *prior = Some(options.visible);
        options.visible = false;
    } else if !view.active()
        && let Some(visible) = prior.take()
    {
        options.visible = visible;
    }
}

/// The painted home over everything, this much of it, or gone. Returns the
/// two nodes it is made of, once they stand.
fn lay_the_table(
    commands: &mut Commands,
    tables: &mut Query<(Entity, &mut Again, Option<&Parts>), With<Cover>>,
    shown: Option<f32>,
) -> Option<[Option<Entity>; 2]> {
    let Some(alpha) = shown else {
        for (entity, ..) in &*tables {
            commands.entity(entity).try_despawn();
        }
        return None;
    };
    if tables.is_empty() {
        commands.spawn((
            Cover,
            LobbyScreen,
            Again::of(alpha),
            again::full(),
            OVER_ALL,
            Pickable::default(),
        ));
    }
    let mut laid = None;
    for (_, mut again, parts) in tables {
        again.set_if_neq(Again::of(alpha));
        laid = parts.map(|Parts(parts)| parts.map(Some));
    }
    laid
}

type Surface<'a> = (&'a Vista, &'a ComputedNode, &'a MaterialNode<VistaMaterial>);

#[allow(clippy::too_many_arguments)] // Bevy system: one screen, its two backgrounds and the cover.
fn paint(
    mut commands: Commands,
    scene: Scene,
    mut view: ResMut<Scenery>,
    time: Res<Time>,
    prefs: Res<Prefs>,
    clock: Res<VistaClock>,
    originals: Query<Surface, With<Settled>>,
    covers: Query<(Entity, &Vista, &MaterialNode<VistaMaterial>), With<Cover>>,
    home: Option<Res<super::home::Home>>,
    mut tables: Query<(Entity, &mut Again, Option<&Parts>), With<Cover>>,
    materials: Option<ResMut<Assets<VistaMaterial>>>,
) {
    if !view.active() && covers.is_empty() && tables.is_empty() {
        return;
    }
    let kind = if scene.front.shown {
        Vista::Front
    } else {
        Vista::Interior
    };
    let mut next = view.clone();
    let alpha = next.advance(time.delta_secs(), prefs.all().reduce_motion);
    // The home's painting is more than its film: the table stands before it.
    let table = home.is_some_and(|home| home.fit.is_some()) && kind == Vista::Interior;
    let shows = next.active() && scene.available();
    let laid = lay_the_table(
        &mut commands,
        &mut tables,
        (table && shows).then_some(alpha),
    );
    if table {
        next.opaque = laid.filter(|_| next.progress >= 1.0).unwrap_or_default();
        view.set_if_neq(if shows { next } else { Scenery::default() });
        for (entity, ..) in &covers {
            commands.entity(entity).try_despawn();
        }
        return;
    }
    let source = originals.iter().find(|(vista, ..)| **vista == kind);
    let mut existing = None;
    for (entity, vista, handle) in &covers {
        if next.active() && *vista == kind && scene.available() && source.is_some() {
            existing = Some((entity, handle));
        } else {
            commands.entity(entity).try_despawn();
        }
    }
    let (Some((_, node, base)), Some(mut materials)) = (source, materials) else {
        view.set_if_neq(Scenery::default());
        return;
    };
    if !next.active() || !scene.available() {
        view.set_if_neq(Scenery::default());
        return;
    }
    let Some(source) = materials.get(&base.0) else {
        view.set_if_neq(Scenery::default());
        return;
    };
    let mut params = source.params;
    // Drop the login shadow and aperture, even on a dimmed backdrop.
    // Keep the original camera's zoom so the two images align throughout
    // the dissolve, right out to the corners of a 4K screen.
    params.gate_b.w = 1.0;
    params.portal = Vec4::ZERO;
    params.air.z = alpha;
    params.view.w = f32::from(clock.energy);
    if node.size().y > 0.0 {
        params.view.z = node.size().x / node.size().y;
    }
    let entity = if let Some((entity, handle)) = existing {
        if materials.get(&handle.0).is_some_and(|m| m.params != params)
            && let Some(mut material) = materials.get_mut(&handle.0)
        {
            material.params = params;
        }
        entity
    } else {
        // Only handles are cloned. The same loop supplies its textures and
        // clock. Omitting Settled keeps vista::paint off the cover's alpha.
        let material = VistaMaterial {
            params,
            ..source.clone()
        };
        commands
            .spawn((
                Cover,
                LobbyScreen,
                kind,
                MaterialNode(materials.add(material)),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                OVER_ALL,
                Pickable::default(),
            ))
            .id()
    };
    next.opaque = [(next.progress >= 1.0).then_some(entity), None];
    view.set_if_neq(next);
}

// Once the cover is fully opaque, skip shading the original 4K movie and
// every control behind it. Only trim this view's transient draw list when
// the cover itself has been queued and the pipeline is ready.
fn omit_covered_ui(
    view: Res<Scenery>,
    pipelines: Res<PipelineCache>,
    mut phases: ResMut<ViewSortedRenderPhases<TransparentUi>>,
) {
    let cover = || view.opaque.iter().flatten();
    if view.crowded || cover().next().is_none() {
        return;
    }
    for phase in phases.values_mut() {
        if phase.items.len() == phase.transient_items.len()
            && cover().all(|part| {
                phase.items.values().any(|ui| {
                    ui.entity.1.id() == *part
                        && pipelines.get_render_pipeline(ui.pipeline).is_some()
                })
            })
        {
            phase.items.retain(|_, ui| {
                cover()
                    .chain(&view.season)
                    .any(|part| ui.entity.1.id() == *part)
            });
        }
    }
}
