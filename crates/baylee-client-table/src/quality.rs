//! Applies this device's graphics settings (`baylee_client_core::graphics`):
//! how often a frame is drawn, whether it waits for the display, how the
//! table's edges are smoothed and how much the ambient surfaces do — and
//! draws the knobs on the settings screen, with the sound knobs beside them.
//!
//! The decisions are client-core's; this module only reads the window and
//! the settings and hands bevy what they decided. What each knob costs is in
//! `docs/client/perf-client.md`.
//!
//! # Pacing
//!
//! While used and focused, menus (sign-in, lobby, settings) run at up to
//! 120 fps (`MENU_ACTIVE_FPS` on `High` and `Ultra`, 60 fps on `Medium`, and
//! 30 fps on `Low`), capped to the monitor's refresh rate when known (e.g.
//! 60 fps on a 60 Hz display, 120 fps on 120 Hz `ProMotion`). `MENU_SMOOTH_SECS`
//! after the last input a menu draws at the track rate (30 fps on phones,
//! 60 fps on desktop). 3D tables and the active Adventure world run at the
//! preset's full rate (60 fps on `Medium`, 120 fps on `High`, unlimited on
//! `Ultra`).
//! When `VSync` is active and the display's refresh rate is at or below the
//! target cap (60 Hz at `Fps60`, 120 Hz `ProMotion` at `Fps120`),
//! `UpdateMode::Continuous` hands pacing directly to hardware `VBlank`
//! (`PresentMode::Fifo` / `AutoVsync`) with zero OS timer beat or dropped ticks;
//! sub-refresh caps use exact `VBlank` multiples in nanoseconds. After `120.0`
//! seconds without user or game activity, both menus and tables ease smoothly
//! to 30 fps (or an explicit `RestLimit` override at the table), waking back to
//! the active rate immediately on any input or game event. While visible —
//! explicitly including when unfocused — the frame rate never drops below
//! 30 fps. Only when minimised or completely occluded (`WindowOccluded`) does
//! the window pause at 0 fps (`UpdateMode::reactive_low_power(Duration::MAX)`),
//! and never before it is first shown: nothing would wake it to be shown.

use crate::scenepass::ScenePass;
use baylee_client_core::graphics::{
    AntiAliasing, DISPLAY_REVERT_SECS, DisplayMode, Graphics, LoadWindow, Pace, RestLimit,
    SceneSize, Showing, VSync,
};
use bevy::anti_alias::fxaa::Fxaa;
use bevy::input::gestures::{DoubleTapGesture, PanGesture, PinchGesture, RotationGesture};
use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::{MouseButtonInput, MouseMotion, MouseWheel};
use bevy::input::touch::TouchInput;
use bevy::prelude::*;
use bevy::render::renderer::{RenderAdapter, RenderAdapterInfo, RenderDevice};
use bevy::render::view::Msaa;
use bevy::window::{
    CursorMoved, Monitor, OnMonitor, PresentMode, PrimaryMonitor, PrimaryWindow, WindowOccluded,
};
use bevy::winit::{UpdateMode, WinitSettings};
use std::time::Duration;

use crate::settings::ClientSettings;

// PLATFORM(browser): a page finds out from its browser what a window is told.
#[cfg(target_arch = "wasm32")]
#[path = "quality/page.rs"]
mod around;
// PLATFORM(browser): the other half of the line above.
#[cfg(not(target_arch = "wasm32"))]
#[path = "quality/window.rs"]
mod around;

/// The graphics settings in force this frame: the device's choice, or the
/// preset its GPU picked when it never chose.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct InUse(pub Graphics);

impl Default for InUse {
    fn default() -> Self {
        Self(Graphics::of(Graphics::auto_preset("", MOBILE)))
    }
}

/// Whether this chip can draw the smoothing with two samples
/// (`gpu::two_samples`). Not before it was asked, and never without one.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TwoSamples(pub bool);

/// How edges are smoothed on the table and in every other 3D view, the
/// adventure's above all. The two part where only one of them is short of
/// time, and where the table is drawn smaller than its window.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
struct Edges {
    table: AntiAliasing,
    elsewhere: AntiAliasing,
}

/// Whether ambient clocks pause (`Graphics::rests`): when hidden (minimised or
/// occluded), or on an idle menu with ambient motion already disabled.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resting(pub bool);

/// The local hero's position during exploration. An ongoing walk can span
/// many frames without input. Only displacement, not unrelated snapshots or
/// NPC animations, should reset the gameplay idle clock.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldPosition(pub Option<(i16, i16)>);

/// What the pacer watches: when anything was last touched, and whether the
/// window can be seen.
#[allow(clippy::struct_excessive_bools)] // four answers, none of which says another
#[derive(Resource, Default, Debug)]
pub struct Watch {
    lobby_load: LoadWindow,
    table_load: LoadWindow,
    world_load: LoadWindow,
    /// What was on screen when the load was last looked at.
    loaded: Option<(crate::DuelPhase, bool)>,
    last_input: f64,
    hidden: bool,
    was_hidden: bool,
    /// The front door's passage as last seen: a passage on the move counts
    /// as activity, so a flight that outlasts the settle time is not drawn
    /// at the settled rate.
    scene: Option<(crate::vista::Stage, bool, f32)>,
    /// The game at the table as last seen: a change is activity.
    game: Option<TableMotion>,
    /// Meant to stand behind other windows ([`watched_from_behind`]).
    behind: bool,
    /// Something goes on that nobody needs to see ([`Watch::keep_going`]).
    goes_on: bool,
}

/// Let the video supply all the moving pixels when the device is struggling.
/// The UI, card artwork, picking and layout remain at native resolution.
#[derive(Resource, Default, PartialEq, Eq)]
pub struct FilmOnly(pub(crate) bool);

impl FilmOnly {
    /// Whether it does: everything else that moves by itself does less then.
    #[must_use]
    pub const fn on(&self) -> bool {
        self.0
    }
}

impl Watch {
    /// Whether the window is minimised or completely occluded.
    #[must_use]
    pub fn hidden(&self) -> bool {
        self.hidden
    }

    /// Keeps the client ticking slowly while its window is hidden, as a call
    /// rings and goes on there too. What wakes a client that stands still is
    /// an event of its own (`WinitUserEvent::WakeUp`).
    pub fn keep_going(&mut self, goes_on: bool) {
        self.goes_on = goes_on;
    }

    /// Takes a frame of `dt` seconds drawn at `pace` for the scene it shows,
    /// if it says anything of what that scene costs (`interactive`).
    fn measure(
        &mut self,
        dt: f32,
        pace: Pace,
        phase: crate::DuelPhase,
        exploring: bool,
        interactive: bool,
    ) {
        use crate::DuelPhase::{Closed, Opening};
        let scene = Some((phase, exploring));
        let loads = [
            (&mut self.lobby_load, !exploring && phase == Closed),
            // Beneath its cover a table loads, however long that takes.
            (
                &mut self.table_load,
                !exploring && phase != Closed && phase != Opening,
            ),
            (&mut self.world_load, exploring),
        ];
        for (load, shown) in loads {
            if self.loaded != scene {
                load.arrive();
            }
            load.observe(dt, pace, interactive && shown);
        }
        self.loaded = scene;
    }
}

/// A phone: never `Continuous` (iOS stops asking for frames, see
/// `standalone::run`), and its own starting preset.
pub const MOBILE: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// Whether a painting is loaded only when something shows it.
// PLATFORM(browser, mobile): each is a transfer of its own in a page, and a phone has no
// memory for all of them at once. A desktop has them ready before the first frame.
pub const LOADS_LATE: bool = cfg!(target_arch = "wasm32") || MOBILE;

/// Installs the pacer and the knobs' effects.
pub struct QualityPlugin;

impl Plugin for QualityPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InUse>()
            .init_resource::<TwoSamples>()
            .init_resource::<Edges>()
            .add_systems(Startup, ask_the_chip)
            .add_message::<crate::shellkit::hands::PadSign>()
            .insert_resource(Watch {
                behind: watched_from_behind(),
                table_load: table_load(),
                ..default()
            })
            .init_resource::<FilmOnly>()
            .init_resource::<Resting>()
            .init_resource::<Lively>()
            .init_resource::<DisplayTrial>()
            .add_systems(
                Update,
                (try_display_mode, apply_display_mode, show_frame_rate)
                    .chain()
                    .after(resolve),
            )
            .add_systems(
                PreUpdate,
                (note_input, note_hidden, note_motion).after(bevy::input::InputSystems),
            )
            .add_systems(
                Update,
                (resolve, (apply_present_mode, apply_anti_aliasing)).chain(),
            )
            .add_systems(Last, pace);
    }

    /// Every main-world schedule runs on one thread.
    ///
    /// This client's systems are hundreds of small ones, most of them an
    /// early return, and the multi-threaded executor paid more in waking and
    /// parking its pool than it won in parallelism. Measured on the M1 Max at
    /// a busy duel (46 permanents, 60 frames, `/executor` A/B in one
    /// process): process CPU 66 % -> 56 %, energy impact 62 -> 52, and the
    /// main schedules' own time per frame 1.9 -> 1.3 ms. Rendering keeps its
    /// own pipelined thread and the task pools stay for async work. Here, in
    /// `finish`, because every schedule exists only once all plugins have
    /// added their systems.
    fn finish(&self, app: &mut App) {
        let mut schedules = app.world_mut().resource_mut::<Schedules>();
        for (_, schedule) in schedules.iter_mut() {
            schedule.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
        }
        // Extraction too, for the same reason: it runs on the main thread
        // between two frames and is mostly copying, and the multi-threaded
        // executor spawned a task per extract system every frame — on a
        // duel at rest about a third of the main thread's allocations, and
        // process CPU 39 % -> 35 %
        // (`docs/dev/perf-baseline.md`, 08.10.2026). The render schedule
        // itself keeps its own executor: some of its systems must reach the
        // window on the main thread, which only the multi-threaded executor
        // arranges (a single-threaded one runs them on the render thread and
        // AppKit aborts), and a phone needs neither (`any_thread_may_draw`).
        if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
            let one_thread = MOBILE && any_thread_may_draw(render.world_mut());
            if MOBILE {
                render.insert_resource(small_mesh_buffers());
            }
            if let Some(mut schedules) = render.world_mut().get_resource_mut::<Schedules>() {
                let extract =
                    bevy::ecs::schedule::ScheduleLabel::intern(&bevy::render::ExtractSchedule);
                for (_, schedule) in schedules.iter_mut() {
                    if one_thread || schedule.label() == extract {
                        schedule.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
                    }
                }
            }
        }
    }
}

/// Lets the buffers bevy packs meshes into begin small.
///
/// There is one for each layout of vertices and of indices, and each begins
/// at 1 MB for a few meshes of a few kilobytes. They grow by half when full.
///
/// The other knob, `large_threshold`, would give a mesh a buffer of its own and
/// save each shared one's book of 4 MB. It is no use here: bevy 0.20 does not
/// pad such a buffer, and wgpu refuses one of three 16-bit indices, after which
/// nothing is drawn any more.
fn small_mesh_buffers() -> bevy::render::mesh::allocator::MeshAllocatorSettings {
    let mut settings = bevy::render::mesh::allocator::MeshAllocatorSettings::default();
    settings.slab_allocator_settings.min_slab_size = 64 << 10;
    settings
}

/// Whether the render schedule may run on whichever thread it likes. Bevy says
/// so itself: its system for the window's surface asks for the main thread
/// where the platform wants that, on Apple's.
///
/// A phone then draws on one thread. On a Pixel 6 Pro the pool's four took
/// 42 % of the client's processor time at an untouched table and spent more
/// than a third of that on waking one another, and processor and graphics chip
/// share one heat budget: a frame took 48 million cycles before and takes 30,
/// at the same frame rate, and a start or a table's opening no longer
/// (29.12.2026, `docs/client/perf-client.md` §"The phone").
fn any_thread_may_draw(world: &mut World) -> bool {
    let mut surfaces = IntoSystem::into_system(bevy::render::view::create_surfaces);
    surfaces.initialize(world);
    surfaces.is_send()
}

/// A display mode on trial (S4-7): the mode it replaced and the seconds
/// left before it is put back, unless Keep is pressed. The settings screen
/// starts it by changing the mode; nothing else does.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct DisplayTrial {
    /// The mode to go back to, while a trial runs.
    pub previous: Option<DisplayMode>,
    /// Seconds left.
    pub left: f32,
    /// The mode being tried, as last seen (a change starts a trial).
    seen: Option<DisplayMode>,
}

impl DisplayTrial {
    /// Keep the mode on trial.
    pub fn keep(&mut self) {
        self.previous = None;
    }

    /// The whole seconds left, for the question's countdown.
    #[must_use]
    pub fn seconds(&self) -> u32 {
        // In 0..=15 by construction.
        self.left.max(0.0).ceil() as u32
    }
}

/// Starts a trial when the chosen mode changes, and puts the old one back
/// when the trial runs out unkept.
fn try_display_mode(
    time: Res<Time<Real>>,
    mut trial: ResMut<DisplayTrial>,
    settings: Option<ResMut<ClientSettings>>,
) {
    let Some(mut settings) = settings else {
        return;
    };
    let now = settings
        .graphics
        .map_or(DisplayMode::Windowed, |g| g.display_mode);
    match trial.seen {
        None => trial.seen = Some(now),
        Some(was) if was != now => {
            trial.seen = Some(now);
            if trial.previous.is_none() {
                trial.previous = Some(was);
            }
            trial.left = DISPLAY_REVERT_SECS;
        }
        Some(_) => {}
    }
    let Some(previous) = trial.previous else {
        return;
    };
    trial.left -= time.delta_secs();
    if trial.left <= 0.0 {
        trial.previous = None;
        trial.seen = Some(previous);
        if let Some(graphics) = settings.graphics.as_mut() {
            graphics.display_mode = previous;
        }
        settings.save();
    }
}

/// The window mode the setting asks for (desktop builds; a browser and a
/// phone own their window).
#[must_use]
pub fn window_mode(mode: DisplayMode) -> bevy::window::WindowMode {
    use bevy::window::{MonitorSelection, VideoModeSelection, WindowMode};
    match mode {
        DisplayMode::Windowed => WindowMode::Windowed,
        DisplayMode::Borderless => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
        DisplayMode::Fullscreen => {
            WindowMode::Fullscreen(MonitorSelection::Current, VideoModeSelection::Current)
        }
    }
}

fn apply_display_mode(in_use: Res<InUse>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    if !DESKTOP_WINDOW || !in_use.is_changed() {
        return;
    }
    let want = window_mode(in_use.0.display_mode);
    for mut window in &mut windows {
        if window.mode != want {
            window.mode = want;
        }
    }
}

/// Whether this build owns its window's mode (a desktop's).
pub const DESKTOP_WINDOW: bool = !cfg!(any(
    target_arch = "wasm32",
    target_os = "android",
    target_os = "ios"
));

/// The frame-rate counter in the top-left corner (Show frame rate).
#[derive(Component)]
pub struct FrameRateCounter;

/// A tile standing in the window's top-left corner (the front door's
/// *Support Baylee* tile): the frame-rate counter stands below it.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct CornerTile;

/// Shows the counter while the setting asks for it: the frame time and the
/// rate, averaged over about half a second.
#[allow(clippy::too_many_arguments)]
fn show_frame_rate(
    mut commands: Commands,
    time: Res<Time<Real>>,
    in_use: Res<InUse>,
    fonts: Option<Res<crate::hud::UiFonts>>,
    mut counters: Query<(Entity, &mut Text, &mut Node), With<FrameRateCounter>>,
    mut average: Local<(f32, f32)>,
    tiles: Query<(&ComputedNode, &UiGlobalTransform), With<CornerTile>>,
    bars: Query<(&ComputedNode, &UiGlobalTransform), With<crate::shellkit::header::HeaderSurface>>,
) {
    let want = in_use.0.show_frame_rate;
    if !want {
        for (entity, ..) in &counters {
            commands.entity(entity).try_despawn();
        }
        return;
    }
    let dt = time.delta_secs().max(1e-4);
    let (mean, since) = &mut *average;
    *mean = if *mean == 0.0 {
        dt
    } else {
        *mean * 0.9 + dt * 0.1
    };
    *since += dt;
    let said = format!("{:.1} ms \u{b7} {:.0} fps", *mean * 1000.0, 1.0 / *mean);
    // Below any top-left front-door tile or shell header/strip so the counter
    // never covers the Baylee logo or top-bar controls.
    let tile_top = tiles
        .iter()
        .filter(|(node, _)| node.size().y > 0.0)
        .map(|(node, at)| frame_rate_top(node, at, 4.0))
        .fold(4.0_f32, f32::max);
    let top = bars
        .iter()
        .filter(|(node, _)| node.size().y > 0.0)
        .map(|(node, at)| frame_rate_top(node, at, 2.0))
        .fold(tile_top, f32::max);
    if let Ok((_, mut text, mut node)) = counters.single_mut() {
        if node.top != Val::Px(top) {
            node.top = Val::Px(top);
        }
        if *since >= 0.5 && text.0 != said {
            *since = 0.0;
            text.0 = said;
        }
        return;
    }
    let Some(fonts) = fonts else {
        return;
    };
    commands.spawn((
        FrameRateCounter,
        Text::new(said),
        crate::hud::tf(&fonts, 11.0),
        TextColor(crate::hud::palette::INK),
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(4.0),
            top: Val::Px(top),
            padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
            ..default()
        },
        GlobalZIndex(crate::shellkit::tokens::z::VEIL + 5),
        Pickable::IGNORE,
    ));
}

/// The counter's top below a tile or header bar: its bottom edge in logical
/// pixels, plus `air`.
fn frame_rate_top(node: &ComputedNode, at: &UiGlobalTransform, air: f32) -> f32 {
    let scale = node.inverse_scale_factor;
    at.translation.y * scale + node.size().y * scale / 2.0 + air
}

/// Whether ambient surfaces stand still: the player asked for no motion, or
/// the device's ambient effects are at `Low`. Gameplay motion reads only the
/// first; the front door's world, the cloth and the sky read this.
#[must_use]
pub fn ambient_still(reduce_motion: bool, in_use: Option<&InUse>) -> bool {
    reduce_motion || in_use.is_some_and(|q| !q.0.effects.ambient_motion())
}

/// The detail flag the ambient shaders branch on (`Effects::detail`).
#[must_use]
pub fn ambient_detail(in_use: Option<&InUse>) -> f32 {
    in_use.map_or_else(
        || InUse::default().0.effects.detail(),
        |q| q.0.effects.detail(),
    )
}

/// Whether the player is at this window: it has the keyboard, rather than
/// standing beside or behind another one.
///
/// Everything that rests in the background asks here (the frame rate, the
/// sound, what counts as read), never `Window::focused` itself.
#[must_use]
pub fn in_front(window: &Window) -> bool {
    // In a page winit knows only whether the canvas has the keyboard, and
    // while the player types it is the page's own text field (`softkeys`)
    // that has it. The page knows whether it is the one in front.
    // `Window::focused` stays as winit left it: writing it would take the
    // keyboard back from the field.
    in_front_of(window.focused, around::has_focus())
}

/// The window's focus, unless the page it stands in says otherwise.
fn in_front_of(window: bool, page: Option<bool>) -> bool {
    page.unwrap_or(window)
}

/// Whether the player is at the primary window ([`in_front`]); `true` without
/// one (a test, an embedding host), which keeps everything audible and paced
/// as in front.
pub fn focused(windows: &Query<&Window, With<PrimaryWindow>>) -> bool {
    windows.single().map_or(true, in_front)
}

#[allow(clippy::too_many_arguments)] // Bevy system: every input stream that wakes an idle window
fn note_input(
    time: Res<Time<Real>>,
    mut watch: ResMut<Watch>,
    mut keys: MessageReader<KeyboardInput>,
    mut buttons: MessageReader<MouseButtonInput>,
    mut moves: MessageReader<CursorMoved>,
    mut motions: MessageReader<MouseMotion>,
    mut wheels: MessageReader<MouseWheel>,
    mut touches: MessageReader<TouchInput>,
    held: (Option<Res<Touches>>, Option<Res<crate::pad::Pads>>),
    mut pads: MessageReader<crate::shellkit::hands::PadSign>,
    mut gestures: (
        MessageReader<PinchGesture>,
        MessageReader<RotationGesture>,
        MessageReader<DoubleTapGesture>,
        MessageReader<PanGesture>,
    ),
) {
    let touched = keys.read().count()
        + buttons.read().count()
        + moves.read().count()
        + motions.read().count()
        + wheels.read().count()
        + touches.read().count()
        + pads.read().count()
        + gestures.0.read().count()
        + gestures.1.read().count()
        + gestures.2.read().count()
        + gestures.3.read().count();
    // A finger that rests on the glass sends nothing, and is still there; so
    // is the thumb on a stick that is held over.
    let (glass, stick) = held;
    let held = glass.is_some_and(|held| held.iter().next().is_some())
        || stick.is_some_and(|pads| pads.in_hand());
    if touched > 0 || held {
        watch.last_input = time.elapsed_secs_f64();
    }
}

/// Whether a menu shows something that happens once and is looked at without a
/// hand on the mouse, such as the fireworks of the new year: it keeps the full
/// rate for as long as that takes.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lively(pub bool);

/// On whatever moves once for longer than a few seconds without anybody
/// touching anything: while it is there the window keeps the full rate.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct OnTheMove;

/// A screen changing, the front door's passage moving, the players coming in
/// before a duel, or the game at the table moving (a new view or log line, a
/// tear running) is activity: the settle clock starts again, as if the player had touched
/// something. That is what brings a table at rest back to the full rate for
/// the cards an opponent's move deals.
#[allow(clippy::too_many_arguments)] // Bevy system: everything that can move
fn note_motion(
    time: Res<Time<Real>>,
    mut watch: ResMut<Watch>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    front: Option<Res<crate::vista::FrontScene>>,
    duel: Option<Res<crate::Duel>>,
    lively: Res<Lively>,
    journey: Option<Res<crate::journey::Journey>>,
    shows: Query<(), With<OnTheMove>>,
) {
    let changed_screen = phase.is_some_and(|p| p.is_changed());
    let scene = front.map(|f| (f.stage, f.entering, f.portal));
    let moving = scene.is_some() && scene != watch.scene;
    watch.scene = scene;
    if moving {
        watch.lobby_load.arrive();
    }
    let game = duel.as_deref().map(table_motion);
    let playing = game.is_some_and(|g| g.tearing) || game != watch.game;
    watch.game = game;
    let now = time.elapsed_secs_f64();
    let shown = !shows.is_empty() || journey.is_some_and(|it| it.moving(now));
    if changed_screen || moving || playing || lively.0 || shown {
        watch.last_input = now;
    }
}

/// What of the game at the table tells the pacer something happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TableMotion {
    /// The view's snapshot.
    seq: Option<u64>,
    /// How many log lines have arrived (a frame may carry lines and repeat
    /// the view).
    log: usize,
    /// A tear is running (`Duel::tear`): it moves for as long as it lasts.
    tearing: bool,
}

fn table_motion(duel: &crate::Duel) -> TableMotion {
    TableMotion {
        seq: duel.view.as_ref().map(|v| v.seq),
        log: duel.log.entries().len(),
        tearing: duel.tear.is_some(),
    }
}

/// Whether the primary window is minimised: checks OS-level
/// `winit::Window::is_minimized` on native targets alongside `0 × 0` physical
/// resolution (Windows resizes minimised windows to `0 × 0` without sending
/// `WindowOccluded`).
///
/// A window that is not visible is not minimised, and [`pace`] never parks
/// it: the only one is the desktop window drawing the frames it will be shown
/// with (`standalone::opening`).
fn window_minimised(entity: Entity, window: &Window) -> bool {
    if window.resolution.physical_width() == 0 || window.resolution.physical_height() == 0 {
        return true;
    }
    around::minimised(entity)
}

fn note_hidden(mut watch: ResMut<Watch>, mut occluded: MessageReader<WindowOccluded>) {
    if let Some(last) = occluded.read().last() {
        watch.hidden = last.occluded && !watch.behind;
    }
}

/// A dev-control window opened passive (`BAYLEE_DEV_PASSIVE=1`) is *meant* to
/// stand behind everything else while a harness drives it, so being covered
/// is not being hidden: at 0 fps a click or screenshot would never advance.
/// Never in a shipped build. Read once, as the client starts.
fn watched_from_behind() -> bool {
    #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
    {
        crate::harness::passive()
    }
    #[cfg(not(all(feature = "dev-control", not(target_arch = "wasm32"))))]
    {
        false
    }
}

fn ask_the_chip(
    adapter: Option<Res<RenderAdapter>>,
    device: Option<Res<RenderDevice>>,
    mut two: ResMut<TwoSamples>,
) {
    if let (Some(adapter), Some(device)) = (adapter, device) {
        two.0 = crate::gpu::two_samples(&adapter, &device);
    }
}

/// What gives a table relief. On a phone it is the size its scene is drawn at.
/// It starts at three quarters, where a board's cards look as they do at the
/// full size and a warm chip still has time enough. A further step makes their
/// lines of text run together, so it waits until time is short, and one is
/// taken back after a minute drawn at the full rate. In a browser it is one
/// step, the edges' samples: a smaller scene looks right there too, but only
/// who asks for it gets it. A desktop has none and is not measured ([`pace`]).
const fn table_load() -> LoadWindow {
    if MOBILE {
        LoadWindow::with_steps(SceneSize::RELIEF, 60.).relieved(1)
    } else {
        LoadWindow::with_steps(1, 12.)
    }
}

/// The settings in force: the device's choice, else its GPU's preset.
#[allow(clippy::too_many_arguments)] // Bevy system: what they come from and go to
fn resolve(
    settings: Option<Res<ClientSettings>>,
    adapter: Option<Res<RenderAdapterInfo>>,
    watch: Option<Res<Watch>>,
    film: Option<ResMut<FilmOnly>>,
    two: Res<TwoSamples>,
    pass: Option<ResMut<ScenePass>>,
    mut drawn_at: Local<Option<f32>>,
    mut edges: ResMut<Edges>,
    mut in_use: ResMut<InUse>,
) {
    let chosen = settings.as_deref().and_then(|s| s.graphics);
    let mut want = chosen.unwrap_or_else(|| {
        let name = adapter.as_deref().map_or_default(around::gpu_name);
        Graphics::of(Graphics::auto_preset(&name, MOBILE))
    });
    let auto = chosen.is_none() && (MOBILE || around::WEB);
    if let Some(mut film) = film {
        film.set_if_neq(FilmOnly(
            auto && watch.as_ref().is_some_and(|w| w.lobby_load.constrained()),
        ));
    }
    let dear = around::shades_every_sample();
    // Each scene is relieved for itself: a duel does not pay for the woods
    // that led to it.
    let (table, world) = watch.map_or((0, false), |w| {
        (w.table_load.level(), w.world_load.constrained())
    });
    let scale = want.scene_size.scale(if MOBILE { table } else { 0 });
    // Only when it changes, or the harness could not set it.
    if let Some(mut pass) = pass
        && *drawn_at != Some(scale)
    {
        pass.scale = scale;
        *drawn_at = Some(scale);
    }
    let samples = !dear && crate::gpu::msaa(adapter.as_deref()) != Msaa::Off;
    let edges_when = |short| smoothing(want.anti_aliasing, auto && (dear || short), two.0);
    let on_the_table = edges_when(around::WEB && table > 0);
    edges.set_if_neq(Edges {
        // Where the size may change by itself the samples do not change with
        // it: every pipeline of the table would be compiled for another number
        // of them, and what has none is missing from the picture.
        table: if scale < 1.0 || (MOBILE && samples && want.scene_size == SceneSize::Auto) {
            on_a_smaller_scene(on_the_table, samples)
        } else {
            on_the_table
        },
        elsewhere: edges_when(world),
    });
    want.anti_aliasing = edges_when(false);
    in_use.set_if_neq(InUse(want));
}

/// The edge smoothing drawn for `asked`: samples only where they are to be had
/// (`web` has no two), and none where the client chose them itself and they
/// are too `dear`.
fn smoothing(asked: AntiAliasing, dear: bool, two: bool) -> AntiAliasing {
    if dear && asked.samples() > 1 {
        AntiAliasing::Fxaa
    } else {
        asked.on(two)
    }
}

/// The same for a table drawn smaller than its window: it is enlarged where
/// FXAA would stand (`scenepass`), so `samples` smooth its edges, or nothing
/// does where there are none to be had.
const fn on_a_smaller_scene(asked: AntiAliasing, samples: bool) -> AntiAliasing {
    match asked {
        AntiAliasing::Fxaa if samples => AntiAliasing::Msaa4,
        AntiAliasing::Fxaa => AntiAliasing::Off,
        _ => asked,
    }
}

/// The present mode `vsync` asks for. Each falls back by itself where the
/// platform lacks it (a browser has only `Fifo`).
#[must_use]
pub const fn present_mode(vsync: VSync) -> PresentMode {
    match vsync {
        VSync::On => PresentMode::Fifo,
        VSync::Adaptive => PresentMode::AutoVsync,
        VSync::Off => PresentMode::AutoNoVsync,
    }
}

fn apply_present_mode(
    in_use: Res<InUse>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    added: Query<(), Added<PrimaryWindow>>,
) {
    if !in_use.is_changed() && added.is_empty() {
        return;
    }
    let want = present_mode(in_use.0.vsync);
    for mut window in &mut windows {
        if window.present_mode != want {
            window.present_mode = want;
        }
    }
}

/// Each 3D camera's multisampling and FXAA, whenever the setting changes or a
/// camera appears. A driver that cannot multisample keeps `Off` whatever is
/// asked (`crate::gpu::msaa`).
#[allow(clippy::type_complexity)]
fn apply_anti_aliasing(
    mut commands: Commands,
    edges: Res<Edges>,
    adapter: Option<Res<RenderAdapterInfo>>,
    mut cameras: Query<
        (Entity, &mut Msaa, Has<Fxaa>, Has<crate::table::TableCamera>),
        With<Camera3d>,
    >,
    added: Query<(), Added<Camera3d>>,
) {
    if !edges.is_changed() && added.is_empty() {
        return;
    }
    let able = crate::gpu::msaa(adapter.as_deref()) != Msaa::Off;
    for (entity, mut msaa, has_fxaa, table) in &mut cameras {
        let aa = if table { edges.table } else { edges.elsewhere };
        let want = match aa.samples() {
            2 if able => Msaa::Sample2,
            4 if able => Msaa::Sample4,
            _ => Msaa::Off,
        };
        if *msaa != want {
            *msaa = want;
        }
        match (aa == AntiAliasing::Fxaa, has_fxaa) {
            (true, false) => {
                commands.entity(entity).try_insert(Fxaa::default());
            }
            (false, true) => {
                commands.entity(entity).try_remove::<Fxaa>();
            }
            _ => {}
        }
    }
}

/// Exact wait interval for `fps`, snapped to an integer multiple of the
/// display's `VBlank` period when `monitor_mhz` divides cleanly.
fn frame_wait(fps: u32, monitor_mhz: Option<u32>) -> Duration {
    let fps = u64::from(fps.max(1));
    if let Some(mhz) = monitor_mhz.filter(|&m| m > 0) {
        let mhz = u64::from(mhz);
        let target_mhz = fps * 1000;
        let div = (mhz + target_mhz / 2) / target_mhz;
        if div >= 2 {
            let approx = div * target_mhz;
            let diff = approx.abs_diff(mhz);
            // Within 2% of an exact VBlank harmonic (e.g. 60/30 on 120 Hz or
            // 59.94/119.88 Hz): lock to exact `div` hardware VBlanks.
            if diff * 50 <= mhz {
                return Duration::from_nanos(div * 1_000_000_000_000 / mhz);
            }
        }
    }
    Duration::from_nanos(1_000_000_000 / fps)
}

/// How often a hidden client does what it has to ([`Watch::keep_going`]).
const BEHIND: Duration = Duration::from_millis(100);

/// Display-aware update mode:
/// - [`Pace::Paused`]: `UpdateMode::reactive_low_power(Duration::MAX)` (0 fps
///   while minimised or occluded; wakes immediately on window restore/unocclude).
/// - [`Pace::Unlimited`]: `UpdateMode::Continuous` on desktop.
/// - [`Pace::Fps`]: when `VSync` is enabled on desktop and the display refresh
///   rate is at or below `fps` (60 Hz at `Fps60`, 120 Hz `ProMotion` at `Fps120`),
///   uses `UpdateMode::Continuous` so `CAMetalLayer` / hardware `VBlank` paces
///   every frame without `CFRunLoopTimer` beat or dropped ticks; otherwise uses
///   `UpdateMode::Reactive` with exact nanosecond / `VBlank`-harmonic intervals.
#[must_use]
pub fn update_mode_for_display(
    pace: Pace,
    waking: bool,
    vsync: VSync,
    monitor_mhz: Option<u32>,
) -> UpdateMode {
    match pace {
        Pace::Paused => UpdateMode::reactive_low_power(Duration::MAX),
        Pace::Unlimited if !MOBILE => UpdateMode::Continuous,
        Pace::Unlimited => UpdateMode::reactive(Duration::from_nanos(8_333_333)),
        Pace::Fps(fps) => {
            let vsync_caps = !MOBILE
                && vsync != VSync::Off
                && monitor_mhz
                    .filter(|&m| m > 0)
                    .is_some_and(|mhz| u64::from(fps) * 1000 + 500 >= u64::from(mhz));
            if vsync_caps {
                UpdateMode::Continuous
            } else {
                UpdateMode::Reactive {
                    wait: until_asked(frame_wait(fps, monitor_mhz), monitor_mhz),
                    react_to_device_events: false,
                    react_to_user_events: true,
                    react_to_window_events: waking,
                }
            }
        }
    }
}

/// The update mode for a pace without monitor refresh-rate metadata.
#[must_use]
pub fn update_mode(pace: Pace, waking: bool) -> UpdateMode {
    update_mode_for_display(pace, waking, VSync::On, None)
}

fn monitor_refresh_mhz(monitor: &Monitor) -> Option<u32> {
    monitor
        .refresh_rate_millihertz
        .filter(|&mhz| mhz > 0)
        .or_else(|| {
            let native = UVec2::new(monitor.physical_width, monitor.physical_height);
            monitor
                .video_modes
                .iter()
                .filter(|mode| mode.physical_size == native && mode.refresh_rate_millihertz > 0)
                .map(|mode| mode.refresh_rate_millihertz)
                .max()
                .or_else(|| {
                    monitor
                        .video_modes
                        .iter()
                        .map(|mode| mode.refresh_rate_millihertz)
                        .filter(|&mhz| mhz > 0)
                        .max()
                })
        })
}

/// How long to wait before asking for the picture that is due after `wait`.
///
/// A window's own timer ends when the picture is drawn. A page can only ask
/// for its display's next refresh: a timer that ended with the refresh it
/// meant would miss it, and a film at 60 on a 120 Hz display would run at 40.
/// It ends half a refresh before.
fn until_asked(wait: Duration, monitor_mhz: Option<u32>) -> Duration {
    if around::WEB {
        half_a_refresh_less(wait, monitor_mhz)
    } else {
        wait
    }
}

fn half_a_refresh_less(wait: Duration, monitor_mhz: Option<u32>) -> Duration {
    let half = monitor_mhz.map_or(Duration::ZERO, |mhz| {
        Duration::from_nanos(500_000_000_000 / u64::from(mhz.max(1)))
    });
    wait.saturating_sub(half)
}

/// A display's refresh rate in millihertz from when its refreshes were seen,
/// in milliseconds. The quicker half counts: a slow picture hides refreshes,
/// and none comes early. Slower than any display is no answer.
// PLATFORM(browser): a window is told the rate (`current_monitor_mhz`).
#[cfg(any(test, target_arch = "wasm32"))]
fn refresh_of(seen: &[f64]) -> Option<u32> {
    let mut apart: Vec<f64> = seen.windows(2).map(|two| two[1] - two[0]).collect();
    apart.sort_by(f64::total_cmp);
    apart.truncate(apart.len().div_ceil(2));
    #[allow(clippy::cast_precision_loss)] // A few dozen.
    let mean = apart.iter().sum::<f64>() / apart.len().max(1) as f64;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Within the range.
    (1.0..=21.0)
        .contains(&mean)
        .then(|| (1_000_000.0 / mean).round() as u32)
}

fn current_monitor_mhz(
    on_monitor: Option<&OnMonitor>,
    monitors: &Query<(&Monitor, Has<PrimaryMonitor>)>,
) -> Option<u32> {
    if let Some(on) = on_monitor
        && let Ok((monitor, _)) = monitors.get(on.0)
        && let Some(mhz) = monitor_refresh_mhz(monitor)
    {
        return Some(mhz);
    }
    monitors
        .iter()
        .find_map(|(m, primary)| primary.then(|| monitor_refresh_mhz(m)).flatten())
        .or_else(|| monitors.iter().find_map(|(m, _)| monitor_refresh_mhz(m)))
}

#[allow(clippy::type_complexity)]
#[allow(clippy::too_many_arguments)] // Bevy system: the clocks, the window and the settings it reads
fn pace(
    time: Res<Time<Real>>,
    mut watch: ResMut<Watch>,
    in_use: Res<InUse>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    position: Option<Res<WorldPosition>>,
    windows: Query<(Entity, &Window, Option<&OnMonitor>), With<PrimaryWindow>>,
    monitors: Query<(&Monitor, Has<PrimaryMonitor>)>,
    winit: Option<ResMut<WinitSettings>>,
    film: Option<Res<crate::vista::Moving>>,
    mut resting: ResMut<Resting>,
) {
    let passive = watch.behind;
    let exploring = position.as_ref().is_some_and(|p| p.0.is_some());
    if position.is_some_and(|p| p.is_changed()) {
        watch.last_input = time.elapsed_secs_f64();
    }
    let menu = !exploring
        && phase
            .as_ref()
            .is_none_or(|p| *p.get() == crate::DuelPhase::Closed);
    let still = ambient_still(prefs.is_some_and(|p| p.all().reduce_motion), Some(&in_use));
    let (is_focused, shown, is_min, monitor_mhz) = match windows.single() {
        Ok((entity, w, on_mon)) => (
            in_front(w),
            w.visible,
            window_minimised(entity, w),
            current_monitor_mhz(on_mon, &monitors),
        ),
        Err(_) => (true, true, false, current_monitor_mhz(None, &monitors)),
    };
    let monitor_mhz = monitor_mhz.or_else(|| around::refresh_mhz(time.elapsed_secs_f64()));
    // A window not shown yet is drawing the frames it will be shown with
    // (`standalone::opening`), whatever the system said about it
    // meanwhile. Windows sends a hidden window no event at all, not even the
    // redraw winit asks for, so parked at 0 fps it could sleep before it was
    // shown: 0.2.3-beta.o1 on Windows played its music with no window on
    // screen and none in the taskbar (28.11.2026; the pause since 84b743bca).
    let hidden = !passive && shown && (watch.hidden || is_min);
    if watch.was_hidden != hidden {
        let waking_from_hidden = watch.was_hidden && !hidden;
        watch.was_hidden = hidden;
        if waking_from_hidden {
            watch.last_input = time.elapsed_secs_f64();
            // The first scene after it loads like a new one.
            watch.loaded = None;
        }
    }
    let untouched_secs = if passive {
        0.0
    } else {
        (time.elapsed_secs_f64() - watch.last_input).max(0.0) as f32
    };
    let showing = Showing {
        focused: is_focused || passive,
        hidden,
        menu,
        untouched_secs,
        still,
        picture: film.is_some_and(|film| film.0),
    };
    resting.set_if_neq(Resting(in_use.0.rests(showing)));
    let Some(mut winit) = winit else {
        return;
    };
    let (pace, waking) = in_use.0.pace_for_monitor(showing, monitor_mhz);
    let (pace, waking) = if MOBILE {
        phone_pace(showing, in_use.0.rest_limit, (pace, waking))
    } else {
        (pace, waking)
    };
    if MOBILE || around::WEB {
        let interactive =
            !hidden && !passive && is_focused && monitor_mhz.is_none_or(|hz| hz >= 55_000);
        let phase = phase.as_ref().map_or_default(|p| *p.get());
        watch.measure(time.delta_secs(), pace, phase, exploring, interactive);
    }
    let mode = if pace == Pace::Paused && watch.goes_on {
        UpdateMode::reactive_low_power(BEHIND)
    } else {
        update_mode_for_display(pace, waking, in_use.0.vsync, monitor_mhz)
    };
    if winit.focused_mode != mode || winit.unfocused_mode != mode {
        winit.focused_mode = mode;
        winit.unfocused_mode = mode;
    }
}

/// A phone's pace: its processor and its graphics chip share one small heat
/// budget, so it rests as soon as nothing moves, not after two minutes. A menu
/// then draws at the rate of the film behind it, a table at the player's own
/// limit for one at rest. A finger or anything that happens in the game wakes
/// it at once.
fn phone_pace(showing: Showing, rest: RestLimit, asked: (Pace, bool)) -> (Pace, bool) {
    let film = showing.menu && showing.picture && !showing.still;
    let fps = if film {
        crate::vista::PHONE_FILM_FPS
    } else {
        rest.fps()
    };
    let faster = match asked.0 {
        Pace::Unlimited => true,
        Pace::Fps(rate) => rate > fps,
        Pace::Paused => false,
    };
    if faster
        && (film || !showing.menu)
        && showing.focused
        && showing.untouched_secs >= baylee_client_core::graphics::MENU_SMOOTH_SECS
    {
        (Pace::Fps(fps), true)
    } else {
        asked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pacer of a window that nobody watches from behind, whatever the
    /// environment says: a test run started from a harness's shell inherits
    /// `BAYLEE_DEV_PASSIVE=1`, and such a window never rests.
    struct Untouched;

    impl Plugin for Untouched {
        fn build(&self, app: &mut App) {
            app.add_plugins(QualityPlugin);
            app.world_mut().resource_mut::<Watch>().behind = false;
        }
    }

    /// A page whose text field has the keyboard is still in front: its canvas
    /// alone would say otherwise, and the front door ran at the background's
    /// thirty pictures a second.
    #[test]
    fn a_page_answers_for_the_canvas_inside_it() {
        assert!(in_front_of(false, Some(true)));
        assert!(!in_front_of(true, Some(false)));
        assert!(in_front_of(true, None));
        assert!(!in_front_of(false, None));
    }

    #[test]
    fn dear_samples_give_way_and_a_page_never_asks_for_two() {
        use AntiAliasing::{Fxaa, Msaa2, Msaa4, Off};
        assert_eq!(smoothing(Msaa4, true, true), Fxaa);
        assert_eq!(smoothing(Off, true, true), Off);
        assert_eq!(smoothing(Msaa4, false, true), Msaa4);
        assert_eq!(smoothing(Msaa2, false, false), Fxaa);
        assert_eq!(smoothing(Msaa2, false, true), Msaa2);
    }

    /// Only the table is drawn small, so only its camera takes samples for an
    /// FXAA that has no place there; and the adventure's slow frames are the
    /// adventure's own.
    #[test]
    fn the_table_and_the_adventure_are_smoothed_and_relieved_apart() {
        use AntiAliasing::{Fxaa, Msaa2, Msaa4, Off};
        assert_eq!(on_a_smaller_scene(Fxaa, true), Msaa4);
        assert_eq!(on_a_smaller_scene(Fxaa, false), Off);
        for asked in [Off, Msaa2, Msaa4] {
            assert_eq!(on_a_smaller_scene(asked, true), asked);
        }

        let mut small = Graphics::of(baylee_client_core::graphics::Preset::Medium);
        small.adjust(|g| {
            g.anti_aliasing = Fxaa;
            g.scene_size = SceneSize::ThreeQuarters;
        });
        let mut app = table_app(ClientSettings {
            graphics: Some(small),
            ..default()
        });
        app.init_resource::<ScenePass>();
        let world = app
            .world_mut()
            .spawn((Camera3d::default(), Msaa::default()))
            .id();
        let table = app
            .world_mut()
            .spawn((
                Camera3d::default(),
                Msaa::default(),
                crate::table::TableCamera,
            ))
            .id();
        app.update();
        let drawn = |app: &App, camera: Entity| {
            let camera = app.world().entity(camera);
            let samples = *camera.get::<Msaa>().unwrap();
            (samples, camera.contains::<bevy::anti_alias::fxaa::Fxaa>())
        };
        assert_eq!(drawn(&app, table), (Msaa::Sample4, false));
        assert_eq!(drawn(&app, world), (Msaa::Off, true));
        assert_eq!(app.world().resource::<InUse>().0.anti_aliasing, Fxaa);

        small.adjust(|g| g.scene_size = SceneSize::Full);
        app.world_mut().resource_mut::<ClientSettings>().graphics = Some(small);
        app.update();
        assert_eq!(drawn(&app, table), (Msaa::Off, true));
        assert_eq!(drawn(&app, world), (Msaa::Off, true));
    }

    #[test]
    fn a_slow_adventure_leaves_the_table_as_it_was() {
        use crate::DuelPhase::{Closed, Playing};
        let mut watch = Watch::default();
        let mut frames = |phase, exploring, rate: u8| {
            for _ in 0..u16::from(rate) * 12 {
                let dt = 1.0 / f32::from(rate);
                watch.measure(dt, Pace::Fps(60), phase, exploring, true);
            }
            [&watch.lobby_load, &watch.table_load, &watch.world_load].map(LoadWindow::constrained)
        };
        assert_eq!(frames(Closed, true, 20), [false, false, true]);
        // A duel out of the adventure is at a table.
        assert_eq!(frames(Playing, false, 60), [false, false, true]);
        assert_eq!(frames(Playing, false, 20), [false, true, true]);
        assert_eq!(frames(Closed, false, 60), [false, true, true]);
    }

    /// Sixty pictures a second on a page: each is asked for in the middle of
    /// the refresh before its own, whatever the display.
    #[test]
    fn a_page_asks_for_a_picture_before_the_refresh_it_is_for() {
        let asked = |fps, mhz| half_a_refresh_less(frame_wait(fps, mhz), mhz).as_micros();
        assert_eq!(asked(60, Some(120_000)), 12_500);
        assert_eq!(asked(30, Some(120_000)), 29_166);
        assert_eq!(asked(30, Some(60_000)), 25_000);
        assert_eq!(asked(60, None), frame_wait(60, None).as_micros());
    }

    #[test]
    fn a_display_s_refresh_rate_is_read_from_its_beats() {
        let beats = |apart: f64, slow: usize| -> Vec<f64> {
            let mut at = 0.0;
            (0..25)
                .map(|n| {
                    at += if n % 5 < slow { apart * 2.0 } else { apart };
                    at
                })
                .collect()
        };
        assert_eq!(refresh_of(&beats(8.0, 0)), Some(125_000));
        assert_eq!(refresh_of(&beats(16.0, 2)), Some(62_500));
        // A page too busy to see its display's refreshes says nothing.
        assert_eq!(refresh_of(&beats(33.0, 0)), None);
        assert_eq!(refresh_of(&[]), None);
    }

    #[test]
    fn a_phone_rests_as_soon_as_nothing_moves() {
        let film = Showing {
            menu: true,
            picture: true,
            still: false,
            focused: true,
            hidden: false,
            untouched_secs: baylee_client_core::graphics::MENU_SMOOTH_SECS,
        };
        assert_eq!(
            phone_pace(film, RestLimit::Fps60, (Pace::Fps(60), false)),
            (Pace::Fps(30), true)
        );
        assert_eq!(
            phone_pace(film, RestLimit::Fps60, (Pace::Paused, true)),
            (Pace::Paused, true)
        );
        let table = Showing {
            menu: false,
            picture: false,
            ..film
        };
        assert_eq!(
            phone_pace(table, RestLimit::Fps30, (Pace::Fps(60), false)),
            (Pace::Fps(30), true)
        );
        // The player asked for a table that stays at 60.
        assert_eq!(
            phone_pace(table, RestLimit::Fps60, (Pace::Fps(60), false)),
            (Pace::Fps(60), false)
        );
        for state in [
            Showing {
                untouched_secs: 0.,
                ..table
            },
            Showing {
                picture: false,
                ..film
            },
            Showing {
                untouched_secs: 0.,
                ..film
            },
            Showing {
                still: true,
                ..film
            },
        ] {
            assert_eq!(
                phone_pace(state, RestLimit::Fps30, (Pace::Fps(60), false)),
                (Pace::Fps(60), false)
            );
        }
    }

    /// The players' entrance lasts five seconds, a promotion as long, and a
    /// thumb on a stick says nothing new: none of them is a table at rest.
    #[test]
    fn what_moves_for_long_is_not_at_rest() {
        let mut app = table_app(ClientSettings::default());
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_secs(1),
        ));
        app.update();
        app.update();
        let untouched = |app: &mut App, seconds: u8| {
            for _ in 0..seconds {
                app.update();
            }
            let now = app.world().resource::<Time<Real>>().elapsed_secs_f64();
            now - app.world().resource::<Watch>().last_input
        };
        assert!(untouched(&mut app, 5) > 4.0);

        let show = app.world_mut().spawn(OnTheMove).id();
        assert!(untouched(&mut app, 5) < 0.1);
        app.world_mut().despawn(show);
        assert!(untouched(&mut app, 5) > 4.0);

        let now = app.world().resource::<Time<Real>>().elapsed_secs_f64();
        app.insert_resource(crate::journey::Journey {
            destination: crate::journey::Destination::Table,
            lineup_since: Some(now + 1.0),
            ..default()
        });
        assert!(untouched(&mut app, 5) < 0.1, "they come in");
        assert!(untouched(&mut app, 5) > 3.0, "all there, and waiting");
    }

    /// Focused caps, reduced paces, `VBlank`-locked `Continuous` modes on 60 Hz
    /// and 120 Hz `ProMotion`, and `Duration::MAX` 0-fps pause when hidden.
    #[test]
    fn a_pace_becomes_an_update_mode() {
        match update_mode(Pace::Fps(60), false) {
            UpdateMode::Reactive {
                wait,
                react_to_window_events,
                react_to_device_events,
                ..
            } => {
                assert_eq!(wait, Duration::from_nanos(16_666_666));
                assert!(!react_to_window_events && !react_to_device_events);
            }
            UpdateMode::Continuous => panic!("headless cap without monitor is reactive"),
        }
        assert!(matches!(
            update_mode(Pace::Fps(30), true),
            UpdateMode::Reactive {
                react_to_window_events: true,
                ..
            }
        ));
        assert_eq!(
            update_mode(Pace::Paused, true),
            UpdateMode::reactive_low_power(Duration::MAX)
        );
        if !MOBILE {
            assert_eq!(update_mode(Pace::Unlimited, false), UpdateMode::Continuous);
            // 60 fps on 60 Hz / 59.94 Hz and 120 fps on 120 Hz ProMotion use
            // VSync-locked `Continuous` to avoid `CFRunLoopTimer` beat judder.
            assert_eq!(
                update_mode_for_display(Pace::Fps(60), false, VSync::On, Some(60_000)),
                UpdateMode::Continuous
            );
            assert_eq!(
                update_mode_for_display(Pace::Fps(60), false, VSync::On, Some(59_940)),
                UpdateMode::Continuous
            );
            assert_eq!(
                update_mode_for_display(Pace::Fps(120), false, VSync::On, Some(120_000)),
                UpdateMode::Continuous
            );
            // With VSync off, explicit caps stay timer-enforced instead of spinning.
            assert!(matches!(
                update_mode_for_display(Pace::Fps(60), false, VSync::Off, Some(60_000)),
                UpdateMode::Reactive { .. }
            ));
            // 60 fps and 30 fps on 120 Hz snap to exact 2- and 4-VBlank multiples.
            match update_mode_for_display(Pace::Fps(60), false, VSync::On, Some(120_000)) {
                UpdateMode::Reactive { wait, .. } => {
                    assert_eq!(wait, Duration::from_nanos(16_666_666));
                }
                UpdateMode::Continuous => panic!("60 on 120 Hz caps every 2 VBlanks"),
            }
            match update_mode_for_display(Pace::Fps(30), true, VSync::On, Some(120_000)) {
                UpdateMode::Reactive { wait, .. } => {
                    assert_eq!(wait, Duration::from_nanos(33_333_333));
                }
                UpdateMode::Continuous => panic!("30 on 120 Hz caps every 4 VBlanks"),
            }
        }
    }

    /// Focused active window runs at 60 fps; unfocused visible window stays at
    /// `>= 30` fps (never 15 fps!); occluded window pauses at 0 fps
    /// (`Duration::MAX`) and wakes back to 60 fps when un-occluded.
    #[test]
    fn the_pacer_writes_the_winit_settings() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::input::InputPlugin)
            .add_message::<CursorMoved>()
            .add_message::<WindowOccluded>()
            .insert_resource(WinitSettings::game())
            .insert_resource(ClientSettings::default())
            .add_plugins(Untouched);
        let win = app
            .world_mut()
            .spawn((
                Window {
                    focused: true,
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        app.update();
        let wait = |app: &App| match app.world().resource::<WinitSettings>().focused_mode {
            UpdateMode::Reactive { wait, .. } => Some(wait),
            UpdateMode::Continuous => None,
        };
        assert_eq!(wait(&app), Some(Duration::from_nanos(16_666_666)));
        assert_eq!(*app.world().resource::<Resting>(), Resting(false));

        // Unfocused but visible: hard >= 30 fps floor (`33_333_333 ns`).
        app.world_mut()
            .entity_mut(win)
            .get_mut::<Window>()
            .unwrap()
            .focused = false;
        app.update();
        assert_eq!(wait(&app), Some(Duration::from_nanos(33_333_333)));
        assert_eq!(*app.world().resource::<Resting>(), Resting(false));

        // Truly occluded: 0 fps (`Duration::MAX`) + `Resting(true)`.
        app.world_mut().write_message(WindowOccluded {
            window: win,
            occluded: true,
        });
        app.update();
        assert_eq!(wait(&app), Some(Duration::MAX));
        assert_eq!(*app.world().resource::<Resting>(), Resting(true));

        // A call goes on behind it: slowly, and only as long as it does.
        for (goes_on, paced) in [(true, BEHIND), (false, Duration::MAX)] {
            app.world_mut().resource_mut::<Watch>().keep_going(goes_on);
            app.update();
            assert_eq!(wait(&app), Some(paced));
        }

        // Visible and focused again: immediately back to 60 fps + `Resting(false)`.
        app.world_mut()
            .entity_mut(win)
            .get_mut::<Window>()
            .unwrap()
            .focused = true;
        app.world_mut().write_message(WindowOccluded {
            window: win,
            occluded: false,
        });
        app.update();
        assert_eq!(wait(&app), Some(Duration::from_nanos(16_666_666)));
        assert_eq!(*app.world().resource::<Resting>(), Resting(false));
    }

    /// A window not shown yet draws at the active rate, also once the system
    /// called it occluded, and is paced as any other once shown: hidden
    /// before its first frames is not minimised (`standalone::opening`,
    /// whose join with this pacer `standalone::tests` holds).
    #[test]
    fn a_window_not_shown_yet_is_never_parked() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::input::InputPlugin)
            .add_message::<CursorMoved>()
            .add_message::<WindowOccluded>()
            .insert_resource(WinitSettings::game())
            .insert_resource(ClientSettings::default())
            .add_plugins(Untouched);
        let win = app
            .world_mut()
            .spawn((
                Window {
                    visible: false,
                    focused: true,
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        let wait = |app: &App| match app.world().resource::<WinitSettings>().focused_mode {
            UpdateMode::Reactive { wait, .. } => wait,
            UpdateMode::Continuous => Duration::ZERO,
        };
        app.update();
        assert_eq!(wait(&app), Duration::from_nanos(16_666_666));
        assert_eq!(*app.world().resource::<Resting>(), Resting(false));

        app.world_mut().write_message(WindowOccluded {
            window: win,
            occluded: true,
        });
        app.update();
        assert_eq!(
            wait(&app),
            Duration::from_nanos(16_666_666),
            "parked while hidden"
        );

        // Shown while the system still calls it occluded: paused as before.
        app.world_mut()
            .entity_mut(win)
            .get_mut::<Window>()
            .unwrap()
            .visible = true;
        app.update();
        assert_eq!(wait(&app), Duration::MAX);
        assert_eq!(*app.world().resource::<Resting>(), Resting(true));
    }

    /// A minimised window (`0 × 0` physical pixels) pauses at 0 fps
    /// (`Duration::MAX`) and resumes at 60 fps when restored.
    #[test]
    fn a_minimised_window_draws_no_frames() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::input::InputPlugin)
            .add_message::<CursorMoved>()
            .add_message::<WindowOccluded>()
            .insert_resource(WinitSettings::game())
            .insert_resource(ClientSettings::default())
            .add_plugins(Untouched);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        let wait = |app: &App| match app.world().resource::<WinitSettings>().focused_mode {
            UpdateMode::Reactive { wait, .. } => wait,
            UpdateMode::Continuous => Duration::ZERO,
        };
        let resize = |app: &mut App, width: u32, height: u32| {
            let mut windows = app.world_mut().query::<&mut Window>();
            windows
                .single_mut(app.world_mut())
                .expect("one")
                .resolution
                .set_physical_resolution(width, height);
        };
        resize(&mut app, 0, 0);
        app.update();
        assert_eq!(wait(&app), Duration::MAX);
        assert_eq!(*app.world().resource::<Resting>(), Resting(true));

        resize(&mut app, 1280, 720);
        app.update();
        assert_eq!(wait(&app), Duration::from_nanos(16_666_666));
        assert_eq!(*app.world().resource::<Resting>(), Resting(false));
    }

    /// Menu pacing policy across `Medium` (60 fps) and `High` / `Ultra`
    /// (120 fps on unknown / 120 Hz+ displays, capped to monitor refresh rate
    /// when lower): holds the active rate while used, the film's 60 fps from
    /// `MENU_SMOOTH_SECS` until a full 120.0 seconds have passed, eases
    /// smoothly to 30 fps at 120.0 seconds (never freezing ambient motion), and
    /// returns immediately to the active rate on the very next frame after any
    /// user input.
    #[test]
    fn a_menu_holds_its_rate_then_its_films_then_thirty_and_wakes_on_input() {
        use baylee_client_core::graphics::{IDLE_AFTER_SECS, Preset};
        for (preset, active_fps, quiet_fps) in [
            (Preset::Medium, 60.0f32, 60.0f32),
            (Preset::High, 120.0, 60.0),
            (Preset::Ultra, 120.0, 60.0),
        ] {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .add_plugins(bevy::input::InputPlugin)
                .add_message::<CursorMoved>()
                .add_message::<WindowOccluded>()
                .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                    Duration::from_secs(30),
                ))
                .insert_resource(WinitSettings::game())
                .insert_resource(ClientSettings {
                    graphics: Some(Graphics::of(preset)),
                    ..default()
                })
                .add_plugins(Untouched);
            let win = app
                .world_mut()
                .spawn((
                    Window {
                        focused: true,
                        ..default()
                    },
                    PrimaryWindow,
                ))
                .id();
            // First update initializes `Time<Real>` (elapsed = 0s): active rate.
            app.update();
            assert!(
                (focused_wait(&app) - 1.0 / active_fps).abs() < 1e-4,
                "{preset:?} active menu"
            );
            // +30s, +60s, +90s (< 120.0s): nobody touched it, so its film's rate.
            for step in 1..=3 {
                app.update();
                assert!(
                    (focused_wait(&app) - 1.0 / quiet_fps).abs() < 1e-4,
                    "{preset:?} at {}s (< {IDLE_AFTER_SECS}s): {}",
                    step * 30,
                    focused_wait(&app)
                );
            }
            // +120s (`IDLE_AFTER_SECS`): eases smoothly to 30 fps without resting!
            app.update();
            assert!(
                (focused_wait(&app) - 1.0 / 30.0).abs() < 1e-4,
                "{preset:?} at 120s"
            );
            assert_eq!(*app.world().resource::<Resting>(), Resting(false));
            // Any user action (`CursorMoved`) returns immediately to active rate!
            app.world_mut().write_message(CursorMoved {
                window: win,
                position: Vec2::new(42.0, 24.0),
                delta: Some(Vec2::ONE),
            });
            app.update();
            assert!(
                (focused_wait(&app) - 1.0 / active_fps).abs() < 1e-4,
                "{preset:?} woke back to {active_fps} fps"
            );
        }
    }

    /// A window a harness watches from behind neither rests nor stops when it
    /// is covered: a click or a picture would never come.
    #[test]
    fn a_window_watched_from_behind_never_rests() {
        use baylee_client_core::graphics::Preset;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::input::InputPlugin)
            .add_message::<CursorMoved>()
            .add_message::<WindowOccluded>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_mins(5),
            ))
            .insert_resource(WinitSettings::game())
            .insert_resource(ClientSettings {
                graphics: Some(Graphics::of(Preset::Medium)),
                ..default()
            })
            .add_plugins(QualityPlugin);
        app.world_mut().resource_mut::<Watch>().behind = true;
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        app.update();
        app.world_mut().write_message(WindowOccluded {
            window,
            occluded: true,
        });
        for _ in 0..3 {
            app.update();
            assert!((focused_wait(&app) - 1.0 / 60.0).abs() < 1e-4);
        }
        app.world_mut().resource_mut::<Watch>().behind = false;
        app.update();
        assert!((focused_wait(&app) - 1.0 / 30.0).abs() < 1e-4, "untouched");
    }

    /// Active menu pacing respects `Monitor` refresh rate (`60 Hz`, `75 Hz` via
    /// `video_modes` fallback, `120 Hz` `ProMotion`, and `240 Hz` capped at
    /// `120` fps).
    #[test]
    fn active_menu_pacing_caps_to_monitor_refresh_rate_up_to_one_twenty() {
        use baylee_client_core::graphics::Preset;
        use bevy::window::VideoMode;

        let mut graphics = Graphics::of(Preset::Ultra);
        graphics.adjust(|g| g.vsync = VSync::Off);

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::input::InputPlugin)
            .add_message::<CursorMoved>()
            .add_message::<WindowOccluded>()
            .insert_resource(WinitSettings::game())
            .insert_resource(ClientSettings {
                graphics: Some(graphics),
                ..default()
            })
            .add_plugins(Untouched);
        let mon = app
            .world_mut()
            .spawn((
                Monitor {
                    name: Some("External 60Hz".into()),
                    physical_height: 2160,
                    physical_width: 3840,
                    physical_position: IVec2::ZERO,
                    refresh_rate_millihertz: Some(60_000),
                    scale_factor: 2.0,
                    video_modes: Vec::new(),
                },
                PrimaryMonitor,
            ))
            .id();
        app.world_mut().spawn((
            Window {
                focused: true,
                ..default()
            },
            OnMonitor(mon),
            PrimaryWindow,
        ));

        // 60 Hz monitor caps active menu to 60 fps (`16_666_666 ns`).
        app.update();
        assert!((focused_wait(&app) - 1.0 / 60.0).abs() < 1e-4);

        // Fallback to `video_modes` when `refresh_rate_millihertz` is `None` (`75 Hz`).
        {
            let mut m = app.world_mut().entity_mut(mon);
            let mut monitor = m.get_mut::<Monitor>().unwrap();
            monitor.refresh_rate_millihertz = None;
            monitor.video_modes = vec![VideoMode {
                physical_size: UVec2::new(3840, 2160),
                bit_depth: 24,
                refresh_rate_millihertz: 75_000,
            }];
        }
        app.update();
        assert!((focused_wait(&app) - 1.0 / 75.0).abs() < 1e-4);

        // 120 Hz ProMotion runs at 120 fps (`8_333_333 ns`).
        app.world_mut()
            .entity_mut(mon)
            .get_mut::<Monitor>()
            .unwrap()
            .refresh_rate_millihertz = Some(120_000);
        app.update();
        assert!((focused_wait(&app) - 1.0 / 120.0).abs() < 1e-4);

        // 240 Hz display still caps active menu at 120 fps (`8_333_333 ns`, 2 VBlanks).
        app.world_mut()
            .entity_mut(mon)
            .get_mut::<Monitor>()
            .unwrap()
            .refresh_rate_millihertz = Some(240_000);
        app.update();
        assert!((focused_wait(&app) - 1.0 / 120.0).abs() < 1e-4);
    }

    /// A table under `settings`, a duel on it, its clock stepping a quarter
    /// of the settle time a frame.
    fn table_app(settings: ClientSettings) -> App {
        use baylee_client_core::graphics::TABLE_SETTLE_SECS;
        use baylee_client_core::test_support::ViewBuilder;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::state::app::StatesPlugin)
            .add_plugins(bevy::input::InputPlugin)
            .add_message::<CursorMoved>()
            .add_message::<WindowOccluded>()
            .init_state::<crate::DuelPhase>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_secs_f32(TABLE_SETTLE_SECS / 4.0),
            ))
            .insert_resource(WinitSettings::game())
            .insert_resource(settings)
            .insert_resource(crate::Duel {
                view: Some(ViewBuilder::new(2).build()),
                ..default()
            })
            .add_plugins(Untouched);
        app.world_mut().spawn((
            Window {
                focused: true,
                ..default()
            },
            PrimaryWindow,
        ));
        app.world_mut()
            .resource_mut::<NextState<crate::DuelPhase>>()
            .set(crate::DuelPhase::Playing);
        app
    }

    /// The focused update mode's wait, in seconds (0 for continuous).
    fn focused_wait(app: &App) -> f32 {
        match app.world().resource::<WinitSettings>().focused_mode {
            UpdateMode::Reactive { wait, .. } => wait.as_secs_f32(),
            UpdateMode::Continuous => 0.0,
        }
    }

    #[test]
    fn exploration_keeps_game_pacing_until_the_hero_really_stops() {
        use baylee_client_core::graphics::Preset;
        let mut app = table_app(ClientSettings {
            graphics: Some(Graphics::of(Preset::High)),
            ..default()
        });
        app.world_mut()
            .resource_mut::<NextState<crate::DuelPhase>>()
            .set(crate::DuelPhase::Closed);
        app.init_resource::<WorldPosition>();
        let expect = |app: &App, fps: f32| {
            assert!((focused_wait(app) - 1.0 / fps).abs() < 1e-4, "{fps} fps");
        };
        app.update();
        app.update();
        expect(&app, 60.0); // Untouched lobby film.
        for x in 0..8 {
            app.insert_resource(WorldPosition(Some((x, 0))));
            app.update();
            app.update(); // No event for longer than the menu timeout.
            expect(&app, 120.0);
        }
        for _ in 0..6 {
            app.update();
        }
        expect(&app, 30.0);
        app.insert_resource(WorldPosition(Some((9, 0))));
        app.update();
        expect(&app, 120.0);
        app.insert_resource(WorldPosition(None));
        app.update();
        app.update();
        expect(&app, 60.0);
    }

    /// At "Bildrate in Ruhe" 60 under Medium's cap of 60 the table never
    /// eases down, untouched for as long as it likes, and input does not
    /// wake it — the pacing from before the setting. Red if the setting is
    /// ignored: the default rests at thirty.
    #[test]
    fn at_a_rest_rate_of_sixty_the_table_never_eases_down() {
        use baylee_client_core::graphics::{Graphics, Preset, RestLimit};
        let mut graphics = Graphics::of(Preset::Medium);
        graphics.adjust(|g| g.rest_limit = RestLimit::Fps60);
        let mut app = table_app(ClientSettings {
            graphics: Some(graphics),
            ..default()
        });
        for frame in 0..40 {
            app.update();
            assert!(
                (focused_wait(&app) - 1.0 / 60.0).abs() < 1e-4,
                "frame {frame}: eased to {}",
                focused_wait(&app)
            );
            assert!(matches!(
                app.world().resource::<WinitSettings>().focused_mode,
                UpdateMode::Reactive {
                    react_to_window_events: false,
                    ..
                }
            ));
        }
    }

    /// A table nobody touches and where nothing happens comes to rest at
    /// thirty frames; the game moving — a new view, a tear — brings the full
    /// rate back on the next frame, untouched as the window still is.
    /// Proved both ways: without the new view the table stays at rest.
    #[test]
    fn a_table_rests_until_its_game_moves() {
        use baylee_client_core::graphics::RestLimit;
        let mut app = table_app(ClientSettings::default());
        let wait = focused_wait;
        let full = 1.0 / 60.0;
        #[allow(clippy::cast_precision_loss)]
        let rest = 1.0 / RestLimit::Fps30.fps() as f32;
        app.update();
        assert!((wait(&app) - full).abs() < 1e-4, "a table just opened");
        for _ in 0..6 {
            app.update();
        }
        assert!((wait(&app) - rest).abs() < 1e-4, "at rest");
        // Nothing happens: still at rest.
        app.update();
        assert!((wait(&app) - rest).abs() < 1e-4, "still at rest");
        // The opponent moves: a new view arrives.
        app.world_mut()
            .resource_mut::<crate::Duel>()
            .view
            .as_mut()
            .expect("a view")
            .seq += 1;
        app.update();
        assert!((wait(&app) - full).abs() < 1e-4, "the game moved");
        for _ in 0..6 {
            app.update();
        }
        assert!((wait(&app) - rest).abs() < 1e-4, "at rest again");
    }

    #[test]
    fn frame_rate_counter_sits_below_header_strip_and_front_corner_tile() {
        use crate::shellkit::header::HeaderSurface;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let mut in_use = InUse::default();
        in_use.0.show_frame_rate = true;
        app.insert_resource(in_use)
            .insert_resource(crate::hud::UiFonts::default())
            .add_systems(Update, show_frame_rate);

        // With a 56 px lobby header at 2x Retina scale (112 physical px tall),
        // the counter drops below the header instead of covering the brand logo.
        let header = app
            .world_mut()
            .spawn((
                HeaderSurface(false),
                ComputedNode {
                    size: Vec2::new(3200.0, 112.0),
                    inverse_scale_factor: 0.5,
                    ..default()
                },
                UiGlobalTransform::from(bevy::math::Affine2::from_translation(Vec2::new(
                    1600.0, 56.0,
                ))),
            ))
            .id();
        app.update();
        let top = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&Node, With<FrameRateCounter>>()
                .single(app.world())
                .expect("FrameRateCounter")
                .top
        };
        assert_eq!(top(&mut app), Val::Px(58.0));

        // When a seated strip stands below the header (56..94), the counter
        // clears the strip too.
        let strip = app
            .world_mut()
            .spawn((
                HeaderSurface(true),
                ComputedNode {
                    size: Vec2::new(3200.0, 76.0),
                    inverse_scale_factor: 0.5,
                    ..default()
                },
                UiGlobalTransform::from(bevy::math::Affine2::from_translation(Vec2::new(
                    1600.0, 150.0,
                ))),
            ))
            .id();
        app.update();
        assert_eq!(top(&mut app), Val::Px(96.0));

        // On the front door (no header, left Support Baylee corner tile
        // ending at y = 94), it clears the corner tile.
        app.world_mut().despawn(header);
        app.world_mut().despawn(strip);
        let corner = app
            .world_mut()
            .spawn((
                CornerTile,
                ComputedNode {
                    size: Vec2::new(160.0, 80.0),
                    inverse_scale_factor: 1.0,
                    ..default()
                },
                UiGlobalTransform::from(bevy::math::Affine2::from_translation(Vec2::new(
                    96.0, 54.0,
                ))),
            ))
            .id();
        app.update();
        assert_eq!(top(&mut app), Val::Px(98.0));

        // With neither header nor corner tile (e.g. a 3D duel table), it sits
        // in the top-left corner at 4 px.
        app.world_mut().despawn(corner);
        app.update();
        assert_eq!(top(&mut app), Val::Px(4.0));
    }
}
