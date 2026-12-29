//! Readiness belongs to the scene, not to receipt of its first packet.
//! Keep an opaque screen across camera handoff, prepare the real scene below,
//! then acknowledge actual render preparation before scheduling its reveal.

use crate::ui_button::UiButton;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
};
use std::time::Duration;

use baylee_client_core::{
    i18n::{Lang, Phrase},
    lobby::gateway_info::Probe,
    passage,
};
use bevy::{
    asset::embedded_asset,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        mesh::RenderMesh,
        render_asset::RenderAssets,
        render_resource::{
            AsBindGroup, CachedPipelineState, PipelineCache, PipelineDescriptor, ShaderType,
        },
        texture::GpuImage,
    },
    shader::ShaderRef,
    window::PrimaryWindow,
};
use web_time::Instant;

use crate::{Duel, DuelCommand, DuelPhase, InstalledHost, hud::UiFonts};

pub(crate) mod lineup;
mod login;
pub(crate) mod return_trip;

const INK: Color = Color::srgb(0.84, 0.79, 0.68);
const GOLD_PILL: Color = Color::srgb(0.91, 0.74, 0.44);
/// Uniform aspect-corrected screen inset of the outer gold border hairline in
/// `shaders/loading.wesl` (expressed as a fraction of viewport height).
pub(super) const OUTER_FRAME_INSET_RATIO: f32 = 0.022;

/// Balanced outer-frame breathing padding for `Cover` inside the gold double
/// hairline drawn by `loading.wesl`, guaranteeing clean symmetry across
/// 1280×720, 1440×900, and 1920×1080.
pub(super) fn cover_padding(canvas: Vec2) -> (f32, f32) {
    let frame_px = canvas.y * OUTER_FRAME_INSET_RATIO;
    let inner_y = (canvas.y * 0.024).clamp(16.0, 26.0);
    let inner_x = (canvas.x * 0.022).clamp(22.0, 44.0);
    ((frame_px + inner_x).round(), (frame_px + inner_y).round())
}

pub(crate) use crate::journey::{Destination, Journey};

#[cfg(feature = "dev-control")]
mod preview;
#[cfg(feature = "dev-control")]
pub(crate) use preview::{DevPreview, DevPreviewMode};

/// A generation-tagged request prevents a render acknowledgement from a
/// previous scene from releasing a newly opened table. Shared atomics only
/// carry feedback; no main-world resources are touched by the render thread.
#[derive(Resource, Clone, ExtractResource, Default)]
#[extract_app(RenderApp)]
struct Prepared {
    generation: u64,
    scene_revision: u64,
    // Pin the submitted snapshot until the cover goes away: a speculative
    // preload evicted during extraction must not strand an acknowledgement.
    images: Vec<Handle<Image>>,
    meshes: Vec<Handle<Mesh>>,
    requested: bool,
    acknowledged: Arc<AtomicU64>,
    failed: Arc<AtomicBool>,
}

impl Prepared {
    fn reset(&mut self) {
        self.generation = self.generation.wrapping_add(1).max(1);
        self.requested = false;
        self.images.clear();
        self.meshes.clear();
        self.failed.store(false, Ordering::Relaxed);
    }

    fn ready(&self) -> bool {
        self.requested && self.acknowledged.load(Ordering::Acquire) == self.generation
    }

    /// Whether the snapshot waits on an image the main world has taken out
    /// of its store. A strong handle pins an image against being dropped,
    /// never against `Assets::remove`, and the render world then takes its
    /// `GpuImage` away too: the acknowledgement waited for it for ever (a
    /// felt recut under the cover on a phone, `table::mats`).
    fn waits_on_the_gone(&self, images: &Assets<Image>) -> bool {
        self.images.iter().any(|image| !images.contains(image.id()))
    }

    /// Stops waiting on what is no longer there: nothing will draw it.
    fn forget_the_gone(&mut self, images: &Assets<Image>) {
        self.images.retain(|image| images.contains(image.id()));
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(crate) struct PassageMaterial {
    #[uniform(0)]
    params: PassageParams,
}

#[derive(ShaderType, Clone, Copy, Default, PartialEq)]
struct PassageParams {
    // aspect, time, flight, reduced motion
    scene: Vec4,
    // Milestone, table/login. The last pair is either the ranked flag and
    // league tier at the table, or the moving login emblem centre in UVs.
    state: Vec4,
    // Login emblem height, progress rail width, error, orbit radius (height units).
    // At the table x is layer opacity, y is the initial light-up.
    login: Vec4,
    // At the table, where each mote is and which of them each column and row
    // of the picture may show ([`Self::with_motes`]).
    motes: [Vec4; passage::MOTES],
    lanes: [UVec4; passage::LANES],
}

impl PassageParams {
    /// With the motes where the dial's clock and the flight have them, which
    /// is the same for every pixel of the picture.
    fn with_motes(mut self) -> Self {
        let [aspect, clock, flight, still] = self.scene.to_array();
        let fall = passage::fall(aspect, clock, flight, still);
        self.motes = fall.motes.map(Vec4::from_array);
        self.lanes = fall.lanes.map(UVec4::from_array);
        self
    }
}

impl UiMaterial for PassageMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/shaders/loading.wesl".into()
    }
}

#[derive(Component)]
struct Cover;
#[derive(Component)]
struct LineupVeil;
#[derive(Component)]
struct Words(u8);
#[derive(Component)]
struct ModePill;
#[derive(Component)]
struct ModePillText;
/// The word between the two wings of the line-up, and how far the line-up's
/// whole stage is drawn smaller than the canvas.
#[derive(Component)]
struct Crest(f32);
#[derive(Component)]
struct Exit;

/// Startup belongs to the standalone shell. An embedded duel must not cover
/// its host application's screen before anyone asks to open a table.
pub(crate) fn start_login(app: &mut App) {
    if let Some(mut journey) = app.world_mut().get_resource_mut::<Journey>() {
        journey.destination = Destination::Login;
    }
}

/// Installs the arrival's cover, once; nothing without a renderer.
pub(crate) fn install(app: &mut App) {
    if app.world().contains_resource::<Journey>()
        || !app.world().contains_resource::<AssetServer>()
        || app.get_sub_app(RenderApp).is_none()
    {
        return;
    }
    embedded_asset!(app, "shaders/loading.wesl");
    return_trip::install(app);
    app.init_resource::<Journey>()
        .init_resource::<Prepared>()
        .add_plugins((
            UiMaterialPlugin::<PassageMaterial>::default(),
            ExtractResourcePlugin::<Prepared>::default(),
        ))
        .add_systems(Startup, spawn)
        .add_systems(OnEnter(DuelPhase::Opening), begin_table)
        .add_systems(OnEnter(DuelPhase::Closed), close_table)
        .add_systems(Update, cancel);
    #[cfg(feature = "dev-control")]
    app.init_resource::<DevPreview>();
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(
        PostUpdate,
        (
            cover_requests,
            lineup::sync,
            login::update,
            paint,
            fit_a_phone,
            lineup::motion::animate,
        )
            .chain()
            .before(crate::rank_art::Dress)
            .before(bevy::ui::UiSystems::Prepare),
    );
    #[cfg(target_arch = "wasm32")]
    app.add_systems(
        PostUpdate,
        (
            cover_requests,
            lineup::sync,
            login::update,
            paint,
            fit_a_phone,
            lineup::motion::animate,
        )
            .chain()
            .before(bevy::ui::UiSystems::Prepare),
    );
    // After all presentation systems and deferred spawns. The scene is
    // rendered while covered, so specialization is warmed for real.
    app.add_systems(PostUpdate, prepare.after(bevy::ui::UiSystems::Layout));
    app.sub_app_mut(RenderApp)
        .add_systems(Render, acknowledge.after(RenderSystems::Render));
}

// Read the lobby after its complete update. Even the frame that grants a
// seat is covered, before NextState switches cameras on the following frame.
fn cover_requests(
    lobby: Option<Res<crate::lobby::LobbyState>>,
    phase: Res<State<DuelPhase>>,
    mut journey: ResMut<Journey>,
    mut prepared: ResMut<Prepared>,
    #[cfg(feature = "dev-control")] dev_preview: Option<Res<DevPreview>>,
) {
    #[cfg(feature = "dev-control")]
    if dev_preview.as_deref().is_some_and(|p| p.mode.is_some()) {
        return;
    }
    if *phase.get() != DuelPhase::Closed {
        return;
    }
    let seated = lobby.is_some_and(|l| {
        matches!(
            l.lobby.screen(),
            baylee_client_core::lobby::Screen::Seated(_)
        )
    });
    if seated && journey.destination != Destination::Table {
        *journey = Journey {
            destination: Destination::Table,
            ..default()
        };
        prepared.reset();
    } else if !seated && journey.destination == Destination::Table {
        journey.destination = Destination::Hidden;
        prepared.reset();
    }
}

fn begin_table(mut journey: ResMut<Journey>, mut prepared: ResMut<Prepared>) {
    // Preserve an already-active `Destination::Table` started on `Screen::Seated`
    // so transitioning into `DuelPhase::Opening` never double-resets the cover
    // or causes a 1-frame milestone/readiness flicker.
    if journey.destination == Destination::Table && journey.error.is_none() {
        journey.departure = None;
        prepared.reset();
        return;
    }
    *journey = Journey {
        destination: Destination::Table,
        ..default()
    };
    prepared.reset();
}

fn close_table(
    mut commands: Commands,
    mut journey: ResMut<Journey>,
    mut prepared: ResMut<Prepared>,
) {
    commands.remove_resource::<crate::hud::hint::seat::TableTeams>();
    #[cfg(not(target_arch = "wasm32"))]
    commands.remove_resource::<crate::lobby::ranked_profile::RoomDecks>();
    if journey.destination == Destination::Table {
        journey.destination = Destination::Hidden;
        prepared.reset();
    }
}

/// How long the cover waits for drawing pipelines that make no headway.
const PATIENCE: Duration = Duration::from_secs(15);

/// The pipelines still waiting once everything else of the scene is there. The
/// renderer leaves out what has no pipeline, so a table without one ornament is
/// better than a cover for ever.
#[derive(Default)]
struct Stalled {
    waiting: usize,
    since: Option<Instant>,
}

impl Stalled {
    /// Whether as many as ever have waited for all of [`PATIENCE`].
    fn past(&mut self, waiting: usize, now: Instant) -> bool {
        if waiting != self.waiting {
            *self = Self::default();
            self.waiting = waiting;
        }
        let since = *self.since.get_or_insert(now);
        waiting > 0 && now.duration_since(since) >= PATIENCE
    }
}

fn acknowledge(
    request: Res<Prepared>,
    images: Res<RenderAssets<GpuImage>>,
    meshes: Res<RenderAssets<RenderMesh>>,
    pipelines: Res<PipelineCache>,
    mut stable: Local<(u64, u8)>,
    mut stalled: Local<Stalled>,
) {
    if !request.requested {
        *stable = (0, 0);
        *stalled = Stalled::default();
        return;
    }
    let failed = pipelines
        .pipelines()
        .any(|p| matches!(&p.state, CachedPipelineState::Err(error) if !matches!(error, bevy::shader::ShaderCacheError::ShaderNotLoaded(_) | bevy::shader::ShaderCacheError::ShaderImportNotYetAvailable)));
    request.failed.store(failed, Ordering::Relaxed);
    let scene = request
        .images
        .iter()
        .all(|id| images.get(id.id()).is_some())
        && request
            .meshes
            .iter()
            .all(|id| meshes.get(id.id()).is_some());
    let waiting = pipelines.waiting_pipelines().count();
    let given_up = stalled.past(if scene { waiting } else { 0 }, Instant::now());
    let ready = !failed && scene && (waiting == 0 || given_up);
    if stable.0 != request.generation || !ready {
        *stable = (request.generation, 0);
    }
    if ready {
        stable.1 = stable.1.saturating_add(1);
        // Covers extraction, texture upload, specialization, layout and a
        // submitted frame. This counts prepared frames, not elapsed time.
        if given_up && stable.1 == 3 {
            warn!("arrival: opened without {}", unfinished(&pipelines));
        }
        if stable.1 >= 3 {
            request
                .acknowledged
                .store(request.generation, Ordering::Release);
        }
    }
}

/// The shaders of the pipelines that are not done, for the log.
fn unfinished(pipelines: &PipelineCache) -> String {
    let names: Vec<_> = pipelines
        .pipelines()
        .filter(|p| !matches!(p.state, CachedPipelineState::Ok(_)))
        .map(|p| match &p.descriptor {
            PipelineDescriptor::RenderPipelineDescriptor(d) => {
                let shader = d.fragment.as_ref().and_then(|f| f.shader.path());
                format!("{:?} {shader:?}", d.label)
            }
            PipelineDescriptor::ComputePipelineDescriptor(d) => format!("{:?}", d.label),
            PipelineDescriptor::MeshPipelineDescriptor(d) => format!("{:?}", d.label),
        })
        .collect();
    names.join(", ")
}

pub(super) fn fonts_ready(
    fonts: &UiFonts,
    assets: &AssetServer,
) -> Result<bool, crate::vista::LoadFailed> {
    let mut ready = true;
    for font in [
        &fonts.text,
        &fonts.medium,
        &fonts.bold,
        &fonts.italic,
        &fonts.medium_italic,
        &fonts.serif,
        &fonts.serif_italic,
        &fonts.icons,
        &fonts.mana,
    ] {
        if matches!(
            assets.get_load_state(font.id()),
            Some(bevy::asset::LoadState::Failed(_))
        ) {
            return Err(crate::vista::LoadFailed);
        }
        ready &= assets.is_loaded_with_dependencies(font.id());
    }
    Ok(ready)
}

/// A game can end while its table is still arriving. Completing that visual
/// passage must not reopen play and tear down the result that already won the
/// state race. A replay seek back clears `ending`, so it still opens normally.
fn play_after_table_arrival(duel: &Duel, next: &mut NextState<DuelPhase>) {
    if duel.ending().is_none() {
        next.set(DuelPhase::Playing);
    }
}

/// Optional scenery loads concurrently with the normal scene. Give only the
/// initial login reveal a bounded wait, measured from the start of loading.
/// A pending download can never stop a table or interrupt an ongoing flight.
fn wait_for_scenery(journey: &Journey, elapsed: f64, ready: bool) -> bool {
    journey.destination == Destination::Login
        && journey.departure.is_none()
        && !ready
        && elapsed < 12.0
}

#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_lines)] // startup readiness includes fonts, login art and destination assets
fn prepare(
    mut journey: ResMut<Journey>,
    mut prepared: ResMut<Prepared>,
    fonts: Res<UiFonts>,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    vista_art: Option<Res<crate::vista::VistaArt>>,
    loops: Option<Res<crate::vista::Loops>>,
    meshes: Query<&Mesh3d>,
    textures: Res<crate::textures::CardTextures>,
    lobby: Option<Res<crate::lobby::LobbyState>>,
    mut duel: ResMut<Duel>,
    host: Option<ResMut<InstalledHost>>,
    mut next: ResMut<NextState<DuelPhase>>,
    phase: Res<State<DuelPhase>>,
    (time, first_paint): (
        Res<Time<Real>>,
        Option<Res<crate::standalone::opening::FirstPaint>>,
    ),
    #[cfg(feature = "dev-control")] dev_preview: Option<Res<DevPreview>>,
) {
    #[cfg(feature = "dev-control")]
    if dev_preview.as_deref().is_some_and(|p| p.mode.is_some()) {
        return;
    }
    if !journey.active()
        || journey.error.is_some()
        || (journey.destination == Destination::Table && *phase.get() == DuelPhase::Closed)
    {
        return;
    }
    if prepared.scene_revision != journey.revision {
        prepared.reset();
        prepared.scene_revision = journey.revision;
    }
    let now = time.elapsed_secs_f64();
    let since = *journey.since.get_or_insert(now);
    if now - since > 125.0 && journey.departure.is_none() {
        journey.fail_local(Phrase::ArrivalTimeout);
        return;
    }
    let art_ready = if journey.destination == Destination::Login {
        vista_art
            .as_ref()
            .map_or(Ok(true), |art| art.ready(&assets))
    } else {
        Ok(true)
    };
    let Ok(fonts_ok) =
        fonts_ready(&fonts, &assets).and_then(|fonts| art_ready.map(|art| fonts && art))
    else {
        journey.fail_local(Phrase::ArrivalAssetsFailed);
        return;
    };
    let data_ok = match journey.destination {
        Destination::Login => lobby.as_ref().is_none_or(|lobby| {
            lobby.probes.values().all(|p| !matches!(p, Probe::Asking))
                && lobby.auth_probes.load(Ordering::Relaxed) == 0
        }),
        Destination::Table => {
            duel.statics.is_some() && duel.view.as_ref().is_some_and(|v| textures.table_ready(v))
        }
        Destination::Hidden => return,
    };
    let milestone = if !fonts_ok {
        0
    } else if !data_ok {
        1
    } else {
        2
    };
    if journey.milestone != milestone {
        journey.milestone = milestone;
    }
    if !fonts_ok || !data_ok {
        // A changed view during a reconnect must earn a new acknowledgement.
        if prepared.requested {
            prepared.reset();
        }
        return;
    }
    if !prepared.requested {
        prepared.reset();
        let resident: Vec<_> = images
            .iter()
            .filter(|(_, image)| {
                image
                    .asset_usage
                    .contains(bevy::asset::RenderAssetUsages::RENDER_WORLD)
            })
            .map(|(id, _)| id)
            .collect();
        prepared.images = resident
            .into_iter()
            .filter_map(|id| images.get_strong_handle(id))
            .collect();
        prepared.meshes = meshes.iter().map(|mesh| mesh.0.clone()).collect();
        prepared.requested = true;
        return;
    }
    // Asked through `Deref` first: a write marks the request changed and
    // extracts it again, so it is written only when something went.
    if prepared.waits_on_the_gone(&images) {
        prepared.forget_the_gone(&images);
    }
    if prepared.failed.load(Ordering::Relaxed) {
        journey.fail_local(Phrase::ArrivalGraphicsFailed);
        return;
    }
    if !prepared.ready() {
        return;
    }
    // Keep rendering and acknowledging the scene under the loading screen.
    // This leaves the window reveal and the initial music fade independent.
    if wait_for_scenery(
        &journey,
        now - since,
        loops
            .as_deref()
            .is_none_or(crate::vista::Loops::arrival_ready),
    ) {
        return;
    }
    if journey.milestone != 3 {
        journey.milestone = 3;
    }
    if journey.destination == Destination::Login {
        // The scene can finish before the native cover is dismissed. Keep
        // preparing underneath it, but spend the animation on visible frames.
        // FirstPaint already owns a watchdog for an occluded drawable.
        if first_paint.is_some() {
            return;
        }
        journey.departure.get_or_insert(now);
    } else {
        if !duel.ready_sent
            && (duel.curtain_up || journey.can_signal_ready(now))
            && let Some(mut host) = host
        {
            if !duel.curtain_up {
                host.0.ready();
            } else if journey.departure.is_none()
                && !duel.watching
                && host.0.link() == crate::host::LinkState::Up
                && duel
                    .statics
                    .as_ref()
                    .zip(duel.view.as_ref())
                    .is_some_and(|(game, view)| {
                        view.clocks.iter().any(|clock| clock.seat == game.your_seat)
                    })
            {
                // A fresh table cannot be playing before our first ready.
                // Never spend a returning player's live clock on a second intro.
                journey.resuming = true;
            }
            duel.ready_sent = true;
        }
        // In-process games and late reconnects already have their curtain.
        // Network starts are timed by Preparing instead, before Curtain.
        if duel.curtain_up {
            journey.departure.get_or_insert(now);
        }
    }
    if journey.progress(now) >= 1.0
        && (journey.destination == Destination::Login || duel.curtain_up)
    {
        if journey.destination == Destination::Table {
            play_after_table_arrival(&duel, &mut next);
        }
        journey.destination = Destination::Hidden;
        prepared.reset();
    }
}

#[allow(clippy::too_many_lines)]
fn spawn(
    mut commands: Commands,
    mut materials: ResMut<Assets<PassageMaterial>>,
    assets: Res<AssetServer>,
    images: Option<Res<Assets<Image>>>,
) {
    commands
        .spawn((
            Cover,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::axes(Val::Px(44.0), Val::Px(33.0)),
                ..default()
            },
            GlobalZIndex(500),
            Visibility::Hidden,
            BackgroundColor(login::INK),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                MaterialNode(materials.add(PassageMaterial { params: default() })),
                Pickable::IGNORE,
            ));
            if images.is_some() {
                login::mount(root, assets.load("brand/baylee-logo.png"));
            }
            lineup::mount(root);
            // Same material and coordinates as the backdrop. Only draw this
            // second layer during the short roster fades, below all controls.
            root.spawn((
                LineupVeil,
                Node {
                    display: Display::None,
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                MaterialNode(materials.add(PassageMaterial { params: default() })),
                Pickable::IGNORE,
            ));
            // Top header: brand mark + optional Ranked/Format prestige badge.
            root.spawn((
                login::Layer::Table,
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(6.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|top| {
                top.spawn((
                    Words(4),
                    Text::new("B A Y L E E"),
                    TextFont {
                        font_size: word_size(4).into(),
                        ..default()
                    },
                    TextColor(INK),
                    Visibility::Hidden,
                    Pickable::IGNORE,
                ));
                top.spawn((
                    ModePill,
                    Node {
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(4.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(999.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.11, 0.09, 0.06, 0.78)),
                    BorderColor::all(GOLD_PILL.with_alpha(0.55)),
                    Visibility::Hidden,
                    Pickable::IGNORE,
                ))
                .with_children(|pill| {
                    pill.spawn((
                        ModePillText,
                        Text::new(""),
                        TextFont {
                            font_size: PILL_SIZE.into(),
                            ..default()
                        },
                        TextColor(GOLD_PILL),
                        TextLayout::no_wrap(),
                        Pickable::IGNORE,
                    ));
                });
            });
            // Bottom footer stack: status title, subtitle, step indicator, and
            // Cancel button anchored cleanly below the astrolabe and lineup
            // across 1280x720, 1440x900, and 1920x1080 with zero overlap.
            root.spawn((
                login::Layer::Table,
                Node {
                    width: Val::Percent(92.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(8.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|footer| {
                footer
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(6.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|words| {
                        for index in [0, 1, 2] {
                            words.spawn((
                                Words(index),
                                Text::new(""),
                                TextFont {
                                    font_size: word_size(index).into(),
                                    ..default()
                                },
                                TextColor(INK),
                                TextLayout::justify(Justify::Center),
                                Visibility::Hidden,
                                Pickable::IGNORE,
                            ));
                        }
                    });
                footer
                    .spawn((
                        Exit,
                        UiButton,
                        Node {
                            margin: UiRect::top(Val::Px(4.0)),
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(9.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BorderColor::all(Color::srgba(0.65, 0.52, 0.35, 0.38)),
                        BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.72)),
                        Visibility::Hidden,
                    ))
                    .with_children(|button| {
                        button.spawn((
                            Words(3),
                            Text::new(""),
                            TextFont {
                                font_size: word_size(3).into(),
                                ..default()
                            },
                            TextColor(INK),
                            Visibility::Hidden,
                            Pickable::IGNORE,
                        ));
                    });
            });
        });
}

fn word_font(word: u8, fonts: &UiFonts) -> &Handle<Font> {
    if word == 0 { &fonts.serif } else { &fonts.text }
}

/// Returns the loaded font handle for an arrival cover word, or `None` while
/// its own font is still loading so the word stays hidden instead of rendering
/// in Bevy's ASCII-only fallback font.
fn ready_word_font(
    word: u8,
    fonts: Option<&UiFonts>,
    is_loaded: impl Fn(bevy::asset::AssetId<Font>) -> bool,
) -> Option<Handle<Font>> {
    let handle = word_font(word, fonts?);
    is_loaded(handle.id()).then(|| handle.clone())
}

#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::type_complexity
)]
fn paint(
    journey: Res<Journey>,
    time: Res<Time<Real>>,
    (prefs, settings, fonts, assets, lobby, theme, scale): (
        Option<Res<crate::prefs::Prefs>>,
        Option<Res<crate::settings::ClientSettings>>,
        Option<Res<UiFonts>>,
        Res<AssetServer>,
        Option<Res<crate::lobby::LobbyState>>,
        Option<Res<crate::feltmat::ActiveTableTheme>>,
        Option<Res<UiScale>>,
    ),
    windows: Query<&Window, With<PrimaryWindow>>,
    #[cfg(not(target_arch = "wasm32"))] socket: Option<
        Res<crate::lobby::ranked::native::RankedSocket>,
    >,
    #[cfg(feature = "dev-control")] dev_preview: Option<Res<DevPreview>>,
    orbit: Query<&login::Origin>,
    mut root: Query<(&mut Visibility, &mut BackgroundColor, &mut Node), With<Cover>>,
    mut surface: Query<
        (
            &ComputedNode,
            &MaterialNode<PassageMaterial>,
            Has<LineupVeil>,
            &mut Node,
        ),
        Without<Cover>,
    >,
    mut materials: ResMut<Assets<PassageMaterial>>,
    (mut words, mut mode_pills, mut mode_texts, mut exit): (
        Query<
            (
                &Words,
                &mut Text,
                &mut TextFont,
                &mut TextColor,
                &mut Visibility,
            ),
            (
                Without<Cover>,
                Without<Exit>,
                Without<ModePill>,
                Without<ModePillText>,
            ),
        >,
        Query<
            (&mut Visibility, &mut BorderColor, &mut BackgroundColor),
            (
                With<ModePill>,
                Without<Cover>,
                Without<Exit>,
                Without<Words>,
            ),
        >,
        Query<(&mut Text, &mut TextFont, &mut TextColor), (With<ModePillText>, Without<Words>)>,
        Query<
            (&mut Visibility, &mut BorderColor, &mut BackgroundColor),
            (
                With<Exit>,
                Without<Cover>,
                Without<Words>,
                Without<ModePill>,
            ),
        >,
    ),
) {
    let Ok((mut visible, mut backdrop, mut cover_node)) = root.single_mut() else {
        return;
    };
    visible.set_if_neq(if journey.active() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if !journey.active() {
        return;
    }
    let now = time.elapsed_secs_f64();
    let progress = journey.progress(now);
    let still = journey.resuming || prefs.is_some_and(|p| p.all().reduce_motion);
    let table = journey.destination == Destination::Table;
    let lang = settings.map_or(Lang::En, |s| Lang::of(&s.lang));
    let canvas = windows.single().map_or(Vec2::new(1280.0, 720.0), |w| {
        crate::hud::scale::space(w, scale.as_deref())
    });
    let window_aspect = canvas.x / canvas.y.max(1.0);
    let (pad_x, pad_y) = cover_padding(canvas);
    let wanted_padding = UiRect::axes(Val::Px(pad_x), Val::Px(pad_y));
    if cover_node.padding != wanted_padding {
        cover_node.padding = wanted_padding;
    }

    let (ranked_backdrop, ranked_tier, pill_label) = {
        #[cfg(not(target_arch = "wasm32"))]
        {
            #[cfg(feature = "dev-control")]
            let dev_mode = dev_preview.as_deref().and_then(|p| p.mode);
            #[cfg(not(feature = "dev-control"))]
            let dev_mode: Option<()> = None;

            if let Some(socket) = socket.as_deref() {
                let tier = match theme.as_deref().map(|t| t.0) {
                    Some(crate::feltmat::TableTheme::Ranked { tier }) => tier,
                    _ => 11,
                };
                let label = format!(
                    "{}  ·  {}",
                    Phrase::RankedTitle.text(lang).to_uppercase(),
                    crate::lobby::ranked::format_name(socket.format, lang).to_uppercase()
                );
                (true, tier, Some(label))
            } else {
                #[cfg(feature = "dev-control")]
                match dev_mode {
                    Some(DevPreviewMode::Ranked1v1) => {
                        let label = format!(
                            "{}  ·  {}",
                            Phrase::RankedTitle.text(lang).to_uppercase(),
                            crate::lobby::ranked::format_name(
                                baylee_account::ranked::Format::Standard,
                                lang
                            )
                            .to_uppercase()
                        );
                        (true, 7u8, Some(label))
                    }
                    Some(DevPreviewMode::Seats { count, .. }) => (
                        false,
                        11u8,
                        Some(
                            Phrase::RoomRulesPlayers.fill(lang, &["Commander", &count.to_string()]),
                        ),
                    ),
                    Some(DevPreviewMode::Login { .. }) | None => (false, 11u8, None),
                }
                #[cfg(not(feature = "dev-control"))]
                {
                    let _ = (theme, dev_mode);
                    (false, 11u8, None)
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = theme;
            (false, 11u8, None::<String>)
        }
    };

    let veil = lineup::motion::veil(now, journey.lineup_since, progress, still);
    let light = if still || journey.error.is_some() {
        1.
    } else {
        journey.since.map_or(0., |start| {
            let t = ((now - start) / 0.26).clamp(0., 1.) as f32;
            t * t * (3. - 2. * t)
        })
    };
    let detail = if table {
        Vec2::new(f32::from(ranked_backdrop), f32::from(ranked_tier))
    } else {
        orbit.single().map_or(Vec2::splat(0.5), |origin| origin.0)
    };
    for (size, handle, over, mut node) in &mut surface {
        if over {
            let draw = table
                && journey.lineup_since.is_some()
                && progress < lineup::motion::EXIT
                && veil > 0.;
            let display = if draw { Display::Flex } else { Display::None };
            if node.display != display {
                node.display = display;
            }
            if !draw {
                continue;
            }
        }
        // Use the primary window aspect ratio until `ComputedNode` finishes its
        // first layout pass so frame 1 never squashes the astrolabe to 0.1.
        let aspect = if size.size().x >= 1.0 && size.size().y >= 1.0 {
            size.size().x / size.size().y
        } else {
            window_aspect
        };
        let mut next_params = PassageParams {
            scene: Vec4::new(
                aspect,
                if still { 0.0 } else { now as f32 },
                progress,
                f32::from(still),
            ),
            state: Vec4::new(
                f32::from(journey.milestone),
                f32::from(table),
                detail.x,
                detail.y,
            ),
            login: if table {
                Vec4::new(if over { veil } else { 1. }, light, 0., 0.)
            } else {
                login::geometry(canvas, journey.error.is_some())
            },
            ..default()
        };
        if table {
            next_params = next_params.with_motes();
        }
        if materials
            .get(&handle.0)
            .is_some_and(|m| m.params != next_params)
            && let Some(mut material) = materials.get_mut(&handle.0)
        {
            material.params = next_params;
        }
    }
    // Opaque even before the shader has compiled. Reveal only after readiness.
    let ink = if table {
        Color::srgb(0.009, 0.013, 0.029)
    } else {
        login::INK
    };
    backdrop.set_if_neq(BackgroundColor(ink.with_alpha(if progress > 0.0 {
        0.0
    } else {
        1.0
    })));
    if !table {
        return;
    }
    let title = if journey.error.is_some() {
        Phrase::ArrivalHeld
    } else {
        Phrase::ArrivalTable
    };
    let status = status(&journey, now, lang);
    // The title and controls arrive with the dial, including when a slow
    // connection still holds back the seats. Everything leaves together.
    let fade = light * (1. - lineup::motion::departure(progress));
    for (word, mut text, mut font, mut color, mut word_vis) in &mut words {
        let value = match word.0 {
            0 => title.text(lang),
            1 => status.as_str(),
            2 => Phrase::ArrivalTableSteps.text(lang),
            4 => "B A Y L E E",
            _ => if lobby.is_some() {
                Phrase::ArrivalLeave
            } else {
                Phrase::ArrivalLeaveTable
            }
            .text(lang),
        };
        if text.0 != value {
            value.clone_into(&mut text.0);
        }
        if let Some(handle) = ready_word_font(word.0, fonts.as_deref(), |id| {
            assets.is_loaded_with_dependencies(id)
        }) {
            let wanted = handle.into();
            if font.font != wanted {
                font.font = wanted;
            }
            word_vis.set_if_neq(Visibility::Inherited);
        } else {
            word_vis.set_if_neq(Visibility::Hidden);
        }
        color.set_if_neq(TextColor(
            INK.with_alpha(fade * if word.0 == 2 { 0.55 } else { 1.0 }),
        ));
    }

    let bold_ready = fonts
        .as_deref()
        .filter(|f| assets.is_loaded_with_dependencies(f.bold.id()));
    let show_pill = fade > 0. && pill_label.is_some() && bold_ready.is_some();
    let pill_accent = if ranked_backdrop {
        #[cfg(not(target_arch = "wasm32"))]
        {
            crate::rank_art::RankArt::tier_metal(ranked_tier)
        }
        #[cfg(target_arch = "wasm32")]
        {
            GOLD_PILL
        }
    } else {
        GOLD_PILL
    };
    for (mut pvis, mut border, mut bg) in &mut mode_pills {
        pvis.set_if_neq(if show_pill {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        border.set_if_neq(BorderColor::all(pill_accent.with_alpha(0.62 * fade)));
        bg.set_if_neq(BackgroundColor(Color::srgba(0.08, 0.07, 0.11, 0.82 * fade)));
    }
    if let (Some(label), Some(fonts)) = (pill_label.as_deref(), bold_ready) {
        let wanted = fonts.bold.clone().into();
        for (mut text, mut font, mut color) in &mut mode_texts {
            if text.0 != label {
                label.clone_into(&mut text.0);
            }
            if font.font != wanted {
                font.font = wanted.clone();
            }
            color.set_if_neq(TextColor(pill_accent.with_alpha(fade)));
        }
    }

    for (mut visibility, mut border, mut bg) in &mut exit {
        visibility.set_if_neq(if fade > 0. {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        border.set_if_neq(BorderColor::all(Color::srgba(
            0.65,
            0.52,
            0.35,
            0.38 * fade,
        )));
        bg.set_if_neq(BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.72 * fade)));
    }
}

/// The size a cover word is written at, in the canvas's units.
const fn word_size(word: u8) -> f32 {
    match word {
        0 => 26.0,
        1 => 16.0,
        3 => 14.0,
        4 => 22.0,
        _ => PILL_SIZE,
    }
}

/// The mode's badge, and the smallest of the words.
const PILL_SIZE: f32 = 11.5;
const CREST_SIZE: f32 = 13.5;

/// On a phone the lines under the dial would reach into it and be too small
/// to read, and the button too small to press: the steps give up their line,
/// the button stands in the lower left corner beside the words, and all of it
/// is held to points of the glass. The canvas can change under the cover, from
/// the lobby's to the table's.
#[allow(clippy::type_complexity)] // the words' own filters
fn fit_a_phone(
    windows: Query<&Window, With<PrimaryWindow>>,
    (scale, input): (
        Option<Res<UiScale>>,
        Option<Res<crate::shellkit::InputClass>>,
    ),
    mut words: Query<
        (&Words, &mut Node, &mut TextFont),
        (Without<Exit>, Without<ModePillText>, Without<Crest>),
    >,
    mut marks: Query<(&mut TextFont, Option<&Crest>), Or<(With<ModePillText>, With<Crest>)>>,
    mut exit: Query<&mut Node, (With<Exit>, Without<Words>)>,
) {
    let Ok(window) = windows.single() else { return };
    let phone = crate::hud::scale::is_phone(
        Vec2::new(window.width(), window.height()),
        input.as_deref().copied().unwrap_or_default(),
    );
    let unit = scale.map_or(1.0, |s| s.0.max(f32::EPSILON));
    let size = |units: f32, fit: f32| {
        let least = if phone { LETTERS / (unit * fit) } else { 0.0 };
        bevy::text::FontSize::from(units.max(least))
    };
    for (word, mut node, mut font) in &mut words {
        if word.0 == 2 {
            let display = if phone { Display::None } else { Display::Flex };
            if node.display != display {
                node.display = display;
            }
        }
        let size = size(word_size(word.0), 1.0);
        if font.font_size != size {
            font.font_size = size;
        }
    }
    for (mut font, crest) in &mut marks {
        let size = crest.map_or_else(
            || size(PILL_SIZE, 1.0),
            |crest| size(CREST_SIZE, crest.0.max(f32::EPSILON)),
        );
        if font.font_size != size {
            font.font_size = size;
        }
    }
    for mut node in &mut exit {
        let mut wanted = node.clone();
        (wanted.position_type, wanted.left, wanted.bottom) = if phone {
            (PositionType::Absolute, px(0), px(0))
        } else {
            (PositionType::Relative, Val::Auto, Val::Auto)
        };
        wanted.min_height = if phone {
            px(crate::shellkit::tokens::HIT / unit)
        } else {
            Val::Auto
        };
        if *node != wanted {
            *node = wanted;
        }
    }
}

/// The smallest letters on a phone, in points of its glass.
const LETTERS: f32 = 11.5;

fn status(journey: &Journey, now: f64, lang: Lang) -> String {
    if let Some(error) = &journey.error {
        return error.text(lang);
    }
    if journey.progress(now) > 0.0 {
        return Phrase::ArrivalPortal.text(lang).into();
    }
    let table = journey.destination == Destination::Table;
    if table && let Some(departure) = journey.visible_departure().filter(|at| *at > now) {
        return Phrase::ArrivalCountdown.fill(lang, &[&(departure - now).ceil().to_string()]);
    }
    if journey.milestone == 3 && table && journey.total > 0 {
        return Phrase::ArrivalPlayers.fill(
            lang,
            &[&journey.ready.to_string(), &journey.total.to_string()],
        );
    }
    match (table, journey.milestone) {
        (_, 0) => Phrase::ArrivalWorld,
        (false, 1) => Phrase::ArrivalGateways,
        (true, 1) => Phrase::ArrivalCards,
        (_, 2) => Phrase::ArrivalGraphics,
        _ => Phrase::ArrivalReady,
    }
    .text(lang)
    .into()
}

fn cancel(
    journey: Res<Journey>,
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: MessageWriter<DuelCommand>,
    mut presses: MessageReader<bevy::picking::events::PointerPress>,
    buttons: Query<(), With<bevy::ui_widgets::Button>>,
    exits: Query<(), (With<Exit>, Without<bevy::ui::InteractionDisabled>)>,
    parents: Query<&ChildOf>,
) {
    // Cancel is deliberately a down action, not a click. A press and release
    // in one frame must still cancel even though Pressed is already gone.
    let pressed = presses.read().fold(false, |pressed, event| {
        if event.button != bevy::picking::pointer::PointerButton::Primary {
            return pressed;
        }
        let mut at = Some(event.entity);
        while let Some(entity) = at {
            if buttons.contains(entity) {
                return pressed || exits.contains(entity);
            }
            at = parents.get(entity).ok().map(ChildOf::parent);
        }
        pressed
    });
    if journey.destination == Destination::Table && (keys.just_pressed(KeyCode::Escape) || pressed)
    {
        commands.write(DuelCommand::Close);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn optional_scenery_only_delays_the_initial_reveal_and_has_a_deadline() {
        let mut journey = Journey {
            destination: Destination::Login,
            ..default()
        };
        assert!(wait_for_scenery(&journey, 0.1, false));
        assert!(wait_for_scenery(&journey, 11.99, false));
        assert!(!wait_for_scenery(&journey, 12.0, false));
        assert!(!wait_for_scenery(&journey, 0.1, true));
        journey.departure = Some(0.5);
        assert!(!wait_for_scenery(&journey, 0.6, false));
        journey.departure = None;
        journey.destination = Destination::Table;
        assert!(!wait_for_scenery(&journey, 0.1, false));
    }

    /// A pipeline that never comes keeps the cover for a while and not for
    /// ever; one after the other arriving is headway, however slow.
    #[test]
    fn the_cover_gives_up_only_on_pipelines_that_make_no_headway() {
        let start = Instant::now();
        let at = |seconds| start + Duration::from_secs(seconds);
        let mut stalled = Stalled::default();
        assert!(!stalled.past(3, at(0)));
        assert!(!stalled.past(3, at(14)));
        assert!(!stalled.past(2, at(16)), "one of them arrived");
        assert!(!stalled.past(2, at(30)));
        assert!(stalled.past(2, at(31)));
        assert!(!stalled.past(0, at(60)), "nothing is missing");
        assert!(!stalled.past(0, at(90)));
        assert!(!stalled.past(1, at(91)), "a new one gets its own time");
    }

    #[test]
    fn stale_render_acknowledgements_do_not_release_the_next_table() {
        let mut prepared = Prepared::default();
        prepared.reset();
        prepared.requested = true;
        prepared
            .acknowledged
            .store(prepared.generation, Ordering::Release);
        assert!(prepared.ready());
        prepared.reset();
        prepared.requested = true;
        assert!(!prepared.ready());
    }

    #[test]
    fn an_image_taken_out_of_the_store_is_not_waited_for() {
        let mut images = Assets::<Image>::default();
        let kept = images.add(Image::default());
        let recut = images.add(Image::default());
        let mut prepared = Prepared::default();
        prepared.reset();
        prepared.images = [kept.id(), recut.id()]
            .into_iter()
            .filter_map(|id| images.get_strong_handle(id))
            .collect();
        prepared.requested = true;
        assert!(!prepared.waits_on_the_gone(&images));
        let _ = images.remove(recut.id());
        assert!(prepared.waits_on_the_gone(&images));
        prepared.forget_the_gone(&images);
        assert!(!prepared.waits_on_the_gone(&images));
        assert_eq!(prepared.images.len(), 1);
        assert_eq!(prepared.images[0].id(), kept.id());
    }

    #[test]
    fn arrival_does_not_reopen_a_game_that_already_ended() {
        use baylee_engine::win::{EndReason, GameResult};
        let mut duel = Duel::default();
        duel.receive_choice(baylee_engine::choice::Pending::GameOver(GameResult {
            winner: None,
            reason: EndReason::LastPlayerStanding,
        }));
        let mut next = NextState::default();
        next.set(DuelPhase::Finished);
        play_after_table_arrival(&duel, &mut next);
        assert!(matches!(next, NextState::Pending(DuelPhase::Finished)));

        duel.interaction = None;
        let mut next = NextState::default();
        next.set(DuelPhase::Finished);
        play_after_table_arrival(&duel, &mut next);
        assert!(matches!(next, NextState::Pending(DuelPhase::Playing)));
    }

    #[test]
    #[allow(clippy::float_cmp)] // the exact endpoints produced by clamp
    fn synchronization_cancels_and_reschedules_a_flight_without_accumulating_time() {
        let mut journey = Journey {
            destination: Destination::Table,
            lineup_since: Some(5.0),
            ..default()
        };
        journey.synchronize(2, 2, Some(1.5), 10.0);
        assert_eq!(journey.progress(11.0), 0.0);
        assert!((journey.progress(12.325) - 0.5).abs() < 0.0001);
        journey.synchronize(1, 2, None, 12.0);
        assert_eq!(journey.progress(20.0), 0.0);
        journey.synchronize(2, 2, Some(1.5), 20.0);
        assert_eq!(journey.progress(23.15), 1.0);
    }

    #[test]
    fn begin_table_preserves_existing_table_journey_without_double_reset() {
        let mut app = App::new();
        app.insert_resource(Journey {
            destination: Destination::Table,
            since: Some(42.0),
            milestone: 2,
            ..default()
        })
        .init_resource::<Prepared>()
        .add_systems(Update, begin_table);
        app.update();
        let journey = app.world().resource::<Journey>();
        assert_eq!(journey.destination, Destination::Table);
        assert_eq!(journey.since, Some(42.0));
        assert_eq!(journey.milestone, 2);
    }

    #[test]
    fn loading_shader_is_valid() {
        crate::cardmat::testing::check_wgsl(
            include_str!("shaders/loading.wesl"),
            "
struct UiVertexOutput {
    @location(0) uv: vec2<f32>,
    @builtin(position) position: vec4<f32>,
};",
        );
    }

    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    #[test]
    fn arrival_words_stay_hidden_until_their_own_font_is_loaded() {
        let mut store = Assets::<Font>::default();
        let mut load = |file: &str| {
            let path = format!("{}/assets/fonts/{file}", env!("CARGO_MANIFEST_DIR"));
            store.add(Font::from_bytes(std::fs::read(path).expect(file)))
        };
        let fonts = UiFonts {
            text: load("AlegreyaSans-Regular.ttf"),
            serif: load("Faustina.ttf"),
            ..default()
        };
        for word in 0..=4 {
            assert!(ready_word_font(word, None, |_| true).is_none());
            assert!(ready_word_font(word, Some(&fonts), |_| false).is_none());
        }
        let text_id = fonts.text.id();
        let serif_id = fonts.serif.id();
        assert!(ready_word_font(0, Some(&fonts), |id| id == text_id).is_none());
        for word in 1..=4 {
            assert_eq!(
                ready_word_font(word, Some(&fonts), |id| id == text_id).map(|h| h.id()),
                Some(text_id)
            );
        }
        assert_eq!(
            ready_word_font(0, Some(&fonts), |id| id == text_id || id == serif_id).map(|h| h.id()),
            Some(serif_id)
        );

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Font>()
            .init_asset::<PassageMaterial>()
            .insert_resource(Journey {
                destination: Destination::Login,
                ..default()
            })
            .insert_resource(UiFonts::default())
            .add_systems(Startup, spawn)
            .add_systems(Update, paint);
        app.update();
        let mut q = app.world_mut().query::<(&Words, &Visibility)>();
        let shown: Vec<u8> = q
            .iter(app.world())
            .filter(|(_, vis)| **vis != Visibility::Hidden)
            .map(|(w, _)| w.0)
            .collect();
        assert!(
            shown.is_empty(),
            "arrival cover words must stay hidden while their fonts are unloaded: {shown:?}"
        );
    }
}

#[cfg(test)]
mod pointer_tests;
