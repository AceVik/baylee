//! Baylee's sunlit world: a distant garden city under a wide cloud horizon.
//! The approved sleeping portrait is an independent interactive UI material
//! (`lobby::memorial`); this surface supplies atmosphere, reading contrast and
//! the existing login passage. Provenance: `art/baylee/README.md`.
//! All ambient movement stops under reduced motion or low ambient quality.

use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::ui::UiGlobalTransform;

mod interior;
pub(crate) use interior::WORLD;

/// How fast the scene's frame follows its panel when the panel changes size
/// (the account form's two tabs are not the same height).
const FRAME_RATE: f32 = 10.0;

/// How long the scene takes to come or go when the front door does.
const PRESENCE_SECONDS: f32 = 0.4;

/// How long the hour takes to turn when nothing may move.
const STILL_HOUR_SECONDS: f32 = 0.25;

/// How long the hour takes to turn while a wait is held open: the longest
/// wait, taking a seat, lasts up to half a minute.
const WAIT_HOUR_SECONDS: f32 = 40.0;

/// How long a wait's own light takes to come up, so a wait that ends first
/// shows nothing of it.
const WAIT_RISE_SECONDS: f32 = 0.4;

/// How much of a wait's scene there is: nearly all, so the screen it covers
/// stays faintly in sight and a player can tell they have not been thrown
/// back to the beginning. Faintly: over a bright sky a form showing through
/// at a twelfth reads as clutter, not as a place.
const WAIT_PRESENCE: f32 = 0.96;

/// What the scene draws at one moment, apart from where it stands.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stage {
    /// 0 on the gateway's side, 1 on the far side: the same world with the
    /// light broadened, seen from beyond the arch.
    pub hour: f32,
    /// The accent's fog, which hides the hour turning. Never white.
    pub haze: f32,
    /// How bright the rim's glow is, 1 at rest.
    pub glow: f32,
    /// The frame walked through.
    pub before: GateStage,
    /// How far the viewer has walked, 0 to 1: the ridge and the floor come
    /// nearer with it, less than the frame does.
    pub dolly: f32,
    /// The frame arrived in.
    pub after: GateStage,
    /// How bright the light's path on the floor runs, 1 at rest.
    pub river: f32,
    /// Strength of the inward dust stream, 1 at rest.
    pub sparks: f32,
}

/// One frame of a passage.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GateStage {
    /// How far the arch stands off the panel: 1 in front of it, wider once
    /// the viewer stands inside it.
    pub opening: f32,
    /// How much of it there is.
    pub alpha: f32,
    /// How near it has come: 1 where it stands, larger as it passes.
    pub zoom: f32,
}

impl GateStage {
    const GONE: Self = Self {
        opening: 1.0,
        alpha: 0.0,
        zoom: 1.0,
    };
}

/// The opening of the arch the viewer stands inside, on the far side.
const INSIDE: f32 = 1.35;

/// The haze's peak on the way in, and on the way back out.
pub const HAZE_IN: f32 = 0.55;
/// See [`HAZE_IN`].
pub const HAZE_OUT: f32 = 0.25;

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The scene `progress` of the way through the gate, 0 standing before it
/// and 1 arrived, with the haze peaking at `peak`.
///
/// Read as a second of film, which is what the way in takes (the way back
/// takes 0.8 s over the same curves): the rim brightens for a fifth of it,
/// then the viewer walks, the gate passing them from 0.20 to 0.68 while the
/// haze rises and falls once; the hour turns inside the haze (0.40 to 0.72),
/// and the far gate settles round the viewer from 0.55. Both ends are
/// complete stills: one gate, no haze.
#[must_use]
pub fn passage(progress: f32, peak: f32) -> Stage {
    let p = progress.clamp(0.0, 1.0);
    // Up in the first fifth, back to rest over the last half.
    let charge = smoothstep(0.0, 0.20, p) * (1.0 - smoothstep(0.55, 1.0, p));
    let dolly = smoothstep(0.20, 0.68, p);
    let settle = ((p - 0.55) / 0.45).clamp(0.0, 1.0);
    let settle = 1.0 - (1.0 - settle) * (1.0 - settle);
    Stage {
        hour: smoothstep(0.40, 0.72, p),
        haze: (std::f32::consts::PI * ((p - 0.20) / 0.70).clamp(0.0, 1.0)).sin() * peak,
        glow: 1.0 + 1.2 * charge,
        before: GateStage {
            opening: 1.0,
            alpha: 1.0 - smoothstep(0.55, 0.70, p),
            zoom: 1.0 / (1.0 - 0.55 * dolly),
        },
        dolly,
        after: GateStage {
            opening: 3.0 + (INSIDE - 3.0) * settle,
            alpha: smoothstep(0.55, 0.70, p),
            zoom: 1.0,
        },
        river: 1.0 + 0.5 * charge,
        sparks: 1.0 + 2.0 * charge,
    }
}

/// Successful authentication: gather light, accelerate through the current
/// arch, then reveal the already-loaded lobby from the centre outward.
#[must_use]
pub fn arrival(progress: f32) -> Stage {
    let p = progress.clamp(0.0, 1.0);
    let travel = smoothstep(0.10, 0.88, p);
    let charge = smoothstep(0.0, 0.22, p) * (1.0 - smoothstep(0.70, 1.0, p));
    Stage {
        hour: 1.0,
        haze: 0.16 * charge,
        glow: 1.0 + 1.8 * charge,
        before: GateStage {
            opening: INSIDE,
            alpha: 1.0 - smoothstep(0.65, 0.9, p),
            zoom: 1.0 / (1.0 - 0.94 * travel),
        },
        after: GateStage::GONE,
        dolly: travel,
        river: 1.0 + charge,
        sparks: 1.0 + 4.0 * charge,
    }
}

/// The scene of a wait `age` seconds old: the passage held open, the haze
/// standing like fog rather than passing like a flash, and the hour turning
/// slowly for as long as the wait lasts.
///
/// Lighter than the passage's own peak: a wait is looked at for up to half a
/// minute, and a haze held at the passage's strength washes the whole screen
/// pale.
#[must_use]
pub fn waiting(age: f32) -> Stage {
    let rise = smoothstep(0.0, WAIT_RISE_SECONDS, age);
    Stage {
        hour: (age / WAIT_HOUR_SECONDS).clamp(0.0, 1.0),
        haze: 0.10 * rise,
        glow: 1.0 + 0.4 * rise,
        before: GateStage {
            opening: 1.9,
            alpha: 1.0,
            zoom: 1.0,
        },
        dolly: 0.0,
        after: GateStage::GONE,
        river: 1.0 + 0.25 * rise,
        sparks: 1.0 + rise,
    }
}

/// The parameters of the scene, as the shader reads them.
#[derive(Clone, Copy, PartialEq, ShaderType, Debug, Default)]
pub struct VistaParams {
    /// The panel framed: centre xy, half extent zw, in the field's units.
    pub panel: Vec4,
    /// Baylee's screen-wide home: foot xy and height, independent of the panel.
    pub home: Vec4,
    /// Spare xy (zero), aspect, energy.
    pub view: Vec4,
    /// Hour, haze, glow, quality.
    pub hour: Vec4,
    /// The frame walked through: opening, alpha, zoom, dolly.
    pub gate_a: Vec4,
    /// The frame arrived in: opening, alpha, zoom, interior reading mode.
    pub gate_b: Vec4,
    /// The path's brightness, the ember rate, the scene's alpha, the floor's
    /// zoom.
    pub air: Vec4,
    /// Login flight progress, active flag, spare zero (`VistaClock` carries
    /// real nanoseconds outside the uniform), logical height.
    pub portal: Vec4,
    /// How much of the scene's moving picture is drawn over its still, 0–1
    /// (`vista::loops::light` writes x). Y fades out detail reconstruction. Z is
    /// 1 when its pictures are RGB, not three planes.
    pub moving: Vec4,
    /// Where the scene is set into a larger picture of the same place
    /// ([`Inset`]): how much of its width fades at either side, how much of
    /// its height at the foot, 1, and how much of it is there. Zero for a
    /// scene of its own.
    pub inset: Vec4,
}

/// The scene, as a UI material.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct VistaMaterial {
    /// Everything the shader reads.
    #[uniform(0)]
    pub params: VistaParams,
    /// Original sanctuary matte painting, decoded in sRGB.
    #[texture(1)]
    #[sampler(2)]
    pub sanctuary: Handle<Image>,
    /// The moving picture's running frame: luma, and the two chroma planes
    /// at half its size (`vista::loops`). A white pixel each until a loop is
    /// wired, which `VistaParams::moving` keeps unseen until then.
    #[texture(3)]
    pub loop_y: Handle<Image>,
    /// As `loop_y`.
    #[texture(4)]
    pub loop_u: Handle<Image>,
    /// As `loop_y`.
    #[texture(5)]
    pub loop_v: Handle<Image>,
    /// The moving picture's first frame, which is the still at the loop's
    /// size: where the running frame agrees with it, the still's own detail
    /// is drawn.
    #[texture(6)]
    pub first_y: Handle<Image>,
    /// As `first_y`.
    #[texture(7)]
    pub first_u: Handle<Image>,
    /// As `first_y`.
    #[texture(8)]
    pub first_v: Handle<Image>,
}

impl VistaMaterial {
    /// A scene over this still, with no moving picture yet.
    #[must_use]
    pub fn of(sanctuary: Handle<Image>) -> Self {
        Self {
            params: VistaParams::default(),
            sanctuary,
            loop_y: Handle::default(),
            loop_u: Handle::default(),
            loop_v: Handle::default(),
            first_y: Handle::default(),
            first_u: Handle::default(),
            first_v: Handle::default(),
        }
    }

    /// The six planes of the moving picture, in `loops::Planes`' order.
    fn planes(&self) -> impl Iterator<Item = &Handle<Image>> {
        [
            &self.loop_y,
            &self.loop_u,
            &self.loop_v,
            &self.first_y,
            &self.first_u,
            &self.first_v,
        ]
        .into_iter()
    }

    /// Draws this loop's planes; `whole` when each is an RGB picture already.
    fn wire(&mut self, planes: &loops::Planes, whole: bool) {
        self.params.moving.z = if whole { 1.0 } else { 0.0 };
        let [loop_y, loop_u, loop_v, first_y, first_u, first_v] = planes.clone();
        self.loop_y = loop_y;
        self.loop_u = loop_u;
        self.loop_v = loop_v;
        self.first_y = first_y;
        self.first_u = first_u;
        self.first_v = first_v;
    }
}

impl UiMaterial for VistaMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/shaders/vista.wesl".into()
    }
}

/// Which scene a surface draws.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vista {
    /// The front door's, scheduled by the lobby through [`FrontScene`].
    Front,
    /// The same garden, quietly lit behind the lobby and deck editor.
    Interior,
    /// A wait's, which schedules itself by its age.
    Wait,
}

/// The scene is set into a larger still picture that already holds it (the
/// lobby's home): only its moving picture is drawn, without the camera's own
/// step nearer, and it fades out towards the sides and the foot, so that the
/// two pictures meet without an edge. The surface's node is the rectangle it
/// is set into, which whoever inserts this keeps in place.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct Inset {
    /// How much of the width fades out at the left and at the right.
    pub sides: f32,
    /// How much of the height fades out at the foot.
    pub foot: f32,
    /// How much of the whole is there: 1, but while something else shows
    /// through it.
    pub shown: f32,
}

/// The node a scene of this kind frames: the front door's panels, or the
/// wait's line of text.
#[derive(Component, Clone, Copy)]
pub struct Framed(pub Vista);

/// What the lobby asks of the front door's scene.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct FrontScene {
    /// This frame of the passage.
    pub stage: Stage,
    /// Whether the front door is on screen at all.
    pub shown: bool,
    /// The authenticated flight draws over the lobby while it is revealed.
    pub entering: bool,
    /// Successful login progress (0..1), zero before authentication.
    pub portal: f32,
}

impl Default for FrontScene {
    fn default() -> Self {
        Self {
            stage: passage(0.0, HAZE_IN),
            shown: true,
            entering: false,
            portal: 0.0,
        }
    }
}

/// What one surface has settled on so far: the things that follow their
/// targets rather than jump to them.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Settled {
    panel: Option<Vec4>,
    presence: f32,
    hour: f32,
    age: f32,
}

/// Registers the material, ships its shader inside the binary, and keeps
/// every surface's uniforms in step with the screen.
pub struct VistaPlugin;

/// An asset the arrival waits for failed to load.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoadFailed;

/// Keep the front door's art resident, including while a restored session
/// skips its form. The arrival curtain waits for these handles before it lifts.
#[derive(Resource)]
pub struct VistaArt(Vec<Handle<Image>>);

impl VistaArt {
    fn load(assets: &AssetServer) -> Self {
        let mut first = vec![interior::WORLD, "brand/baylee-logo.png"];
        // PLATFORM(browser): each is a transfer of its own there. The lobby asks for the
        // portrait when it is revealed, and the interior for the tavern at sign-in.
        if !cfg!(target_arch = "wasm32") {
            first.extend(["scenes/baylee-cloud.png", interior::TAVERN]);
        }
        Self(first.into_iter().map(|path| assets.load(path)).collect())
    }

    /// Whether every picture of the front door is loaded, with its dependencies.
    ///
    /// # Errors
    ///
    /// Errs with [`LoadFailed`] when any of the pictures failed to load.
    pub fn ready(&self, assets: &AssetServer) -> Result<bool, LoadFailed> {
        // None is held while a phone plays ([`rest_at_a_table`]).
        let mut ready = !self.0.is_empty();
        for image in &self.0 {
            if matches!(
                assets.get_load_state(image.id()),
                Some(bevy::asset::LoadState::Failed(_))
            ) {
                return Err(LoadFailed);
            }
            ready &= assets.is_loaded_with_dependencies(image.id());
        }
        Ok(ready)
    }
}

/// Puts the two poster frames, [`interior::WORLD`] and [`interior::TAVERN`],
/// in memory under `embedded://baylee_client_table/stills/`. They are the
/// client's `assets/scenes` files, so this crate holds no copy of them; a phone
/// gets smaller ones (`vista/stills`, `art/baylee/README.md`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn embed_stills(registry: &bevy::asset::io::embedded::EmbeddedAssetRegistry) {
    macro_rules! still {
        ($dir:literal, $name:literal) => {
            registry.insert_asset(
                bevy::asset::io::embedded::watched_path(file!(), concat!($dir, $name)),
                std::path::Path::new(concat!("baylee_client_table/stills/", $name)),
                include_bytes!(concat!($dir, $name)).as_slice(),
            );
        };
    }
    if crate::quality::MOBILE {
        still!("vista/stills/", "baylees-world.phone.webp");
        still!("vista/stills/", "tavern-lobby.phone.webp");
    } else {
        still!("../../baylee-client/assets/scenes/", "baylees-world.png");
        still!("../../baylee-client/assets/scenes/", "tavern-lobby.png");
    }
}

/// A phone has no memory for the front door while a game is played: its
/// paintings are given back once the table stands, and read again as the game
/// ends, before the way out shows them.
fn rest_at_a_table(app: &mut App) {
    app.add_systems(
        OnEnter(crate::DuelPhase::Playing),
        |mut art: ResMut<VistaArt>| art.0.clear(),
    )
    .add_systems(
        OnExit(crate::DuelPhase::Playing),
        |mut art: ResMut<VistaArt>, assets: Res<AssetServer>| *art = VistaArt::load(&assets),
    );
}

impl Plugin for VistaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FrontScene>()
            .init_resource::<VistaClock>()
            .add_systems(Update, paint);
        // As for the ambient field: a headless test has no asset server and
        // no render world, and there is nothing to draw on there.
        if !app.world().contains_resource::<AssetServer>() {
            return;
        }
        // Register the exact poster frames before requesting either movie.
        // An offline launch has no dependency on an HTTP server or cache.
        #[cfg(not(target_arch = "wasm32"))]
        embed_stills(app.world().resource());
        let art = VistaArt::load(app.world().resource());
        app.insert_resource(art).init_resource::<Moving>();
        if crate::quality::MOBILE {
            rest_at_a_table(app);
        }
        if cfg!(target_arch = "wasm32") {
            app.add_systems(Update, interior::reveal.after(paint));
        }
        // Each client requests just the verified rendition for its device.
        loops::install(app);
        embedded_asset!(app, "shaders/vista.wesl");
        embedded_asset!(app, "shaders/memorial.wesl");
        embedded_asset!(app, "shaders/memorial_paper.wesl");
        embedded_asset!(app, "shaders/memorial_preview.wesl");
        app.add_plugins(UiMaterialPlugin::<VistaMaterial>::default());
    }
}

/// Adds [`VistaPlugin`] unless another plugin already did: the lobby and the
/// wait's veil both draw a scene, and either may be the only one present.
pub fn install(app: &mut App) {
    if !app.is_plugin_added::<VistaPlugin>() {
        app.add_plugins(VistaPlugin);
    }
}

/// Spawns a full-bleed scene of `kind`, returning it for the caller to place
/// (under the screen, or inside a veil, as [`crate::ambience::backdrop`]).
pub fn surface(
    commands: &mut Commands,
    materials: &mut Assets<VistaMaterial>,
    kind: Vista,
    assets: Option<&AssetServer>,
) -> Entity {
    // Both layers already exist on the sign-in screen. Share its painting
    // until the first transition to the interior in a browser.
    let lazy = cfg!(target_arch = "wasm32") && kind == Vista::Interior;
    let scene_path = interior::initial_path(kind, lazy);
    let handle = materials.add(VistaMaterial::of(
        assets.map_or_else(Handle::default, |a| a.load(scene_path)),
    ));
    let mut surface = commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        MaterialNode(handle),
        kind,
        Settled::default(),
        Pickable::IGNORE,
    ));
    if lazy {
        surface.insert(interior::Pending::default());
    }
    surface.id()
}

/// Where a framed node stands, in the field's units of a surface `size`
/// (physical pixels, like the node's own).
fn frame_of(computed: &ComputedNode, place: &UiGlobalTransform, size: Vec2) -> Vec4 {
    let centre = place.translation / size.y;
    let half = computed.size() * 0.5 / size.y;
    Vec4::new(centre.x, centre.y, half.x, half.y)
}

/// A frame for a scene with nothing in it to frame yet: a panel of about the
/// front door's size in the middle.
fn unframed(aspect: f32) -> Vec4 {
    Vec4::new(aspect * 0.5, 0.5, (aspect * 0.4).min(0.3), 0.3)
}

/// Baylee's home belongs to the window, not to whichever panel a scene draws.
fn home_anchor(aspect: f32) -> Vec4 {
    Vec4::new(aspect * 0.235, 0.968, 0.30, 0.0)
}

/// Moves `from` towards `to` by `step` of the way.
fn towards(from: f32, to: f32, step: f32) -> f32 {
    if (to - from).abs() <= step {
        to
    } else {
        from + (to - from).signum() * step
    }
}

/// Maximum single-frame wall-clock delta added to [`VistaClock`] (`250` ms),
/// preventing OS stalls from leaping the background video playhead.
const MAX_CLOCK_STEP_NS: u64 = 250_000_000;

/// Drift-free real-time clock shared by the painted world's surfaces and AVIF
/// loops: exact nanoseconds from `Time<Real>`, paused while `Resting` or
/// frozen (`reduce_motion` / `Effects::Low`), and kept out of `VistaParams` so
/// steady frames never dirty `Assets<VistaMaterial>` or rebuild its 8-texture
/// bind group.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct VistaClock {
    /// Elapsed real nanoseconds while active and moving.
    pub nanos: u64,
    /// Whether ambient motion is permitted this frame.
    pub energy: bool,
    /// Suppresses the sleep delta on the first frame after resuming from pause.
    was_paused: bool,
}

impl VistaClock {
    fn advance(&mut self, raw_ns: u64, frozen: bool, resting: bool) {
        let paused = frozen || resting;
        if paused {
            self.energy = !frozen;
            self.was_paused = true;
            return;
        }
        self.energy = true;
        if self.was_paused {
            self.was_paused = false;
            return;
        }
        self.nanos = self.nanos.wrapping_add(raw_ns.min(MAX_CLOCK_STEP_NS));
    }
}

/// Writes each surface's uniforms for this frame.
#[allow(clippy::type_complexity)]
#[allow(clippy::too_many_arguments)] // Bevy system: the stage, the screen and the settings it reads
#[allow(clippy::too_many_lines)] // one pass over the surfaces; its steps share the frame's numbers
pub fn paint(
    real_time: Option<Res<Time<Real>>>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    front: Res<FrontScene>,
    frames: Query<(&Framed, &ComputedNode, &UiGlobalTransform)>,
    mut surfaces: Query<(
        &Vista,
        &mut Settled,
        &ComputedNode,
        &MaterialNode<VistaMaterial>,
        &mut Visibility,
        Option<&mut GlobalZIndex>,
        Option<&Inset>,
    )>,
    materials: Option<ResMut<Assets<VistaMaterial>>>,
    quality: Option<Res<crate::quality::InUse>>,
    native_film: Option<Res<crate::quality::FilmOnly>>,
    resting: Option<Res<crate::quality::Resting>>,
    mut clock: Option<ResMut<VistaClock>>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    let delta = real_time
        .as_deref()
        .map_or_else(|| time.delta(), Time::delta);
    let dt = delta.as_secs_f32();
    let raw_ns = u64::try_from(delta.as_nanos()).unwrap_or(u64::MAX);
    let frozen = crate::quality::ambient_still(still, quality.as_deref());
    let detail = crate::quality::ambient_detail(quality.as_deref());
    let backdrop = quality.as_deref().map_or(1.0, |q| q.0.backdrop.share());
    let is_resting = resting.as_deref().is_some_and(|r| r.0);
    if let Some(clock_res) = clock.as_mut() {
        let mut next = **clock_res;
        next.advance(raw_ns, frozen, is_resting);
        clock_res.set_if_neq(next);
    }
    for (kind, mut settled, computed, handle, mut visibility, z, inset) in &mut surfaces {
        let size = computed.size();
        if size.y <= 0.0 {
            continue;
        }
        let aspect = size.x / size.y;
        let next_age =
            if *kind == Vista::Wait && !frozen && !is_resting && settled.age < WAIT_HOUR_SECONDS {
                (settled.age + dt).min(WAIT_HOUR_SECONDS)
            } else {
                settled.age
            };
        let (stage, presence) = match kind {
            Vista::Front => (front.stage, if front.shown { 1.0 } else { 0.0 }),
            Vista::Interior => (
                passage(1.0, HAZE_IN),
                if !front.shown || front.entering {
                    1.0
                } else {
                    0.0
                },
            ),
            Vista::Wait => (waiting(next_age), WAIT_PRESENCE),
        };
        let entering = *kind == Vista::Front && front.entering && !still;
        if *kind == Vista::Front
            && let Some(mut z) = z
        {
            z.set_if_neq(GlobalZIndex(if entering { 50 } else { -1 }));
        }
        let cut_to_interior =
            !front.shown && !front.entering && matches!(*kind, Vista::Front | Vista::Interior);
        let next_presence = if still
            || cut_to_interior
            || (*kind == Vista::Front && front.portal > 0.0 && !front.shown)
        {
            presence
        } else {
            towards(settled.presence, presence, dt / PRESENCE_SECONDS)
        };
        let next_hour = if still {
            towards(settled.hour, stage.hour, dt / STILL_HOUR_SECONDS)
        } else {
            stage.hour
        };
        let target = frames
            .iter()
            .find(|(framed, computed, _)| framed.0 == *kind && computed.size().y > 0.0)
            .map_or_else(
                || unframed(aspect),
                |(_, node, place)| frame_of(node, place, size),
            );
        let raw_panel = match settled.panel {
            // The form has already gone; keep its aperture throughout the
            // flight instead of chasing the fallback panel behind the lobby.
            Some(panel) if entering => panel,
            Some(panel) if !still => panel + (target - panel) * (1.0 - (-FRAME_RATE * dt).exp()),
            _ => target,
        };
        let panel = if !entering && (target - raw_panel).length_squared() < 1e-12 {
            target
        } else {
            raw_panel
        };
        let next_settled = Settled {
            panel: Some(panel),
            presence: next_presence,
            hour: next_hour,
            age: next_age,
        };
        settled.set_if_neq(next_settled);

        let shown = next_presence > 0.0 && backdrop > 0.0;
        let wanted = if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visibility.set_if_neq(wanted);
        if !shown {
            continue;
        }
        let energy = if frozen { 0.0 } else { 1.0 };
        let mut moving = materials
            .get(&handle.0)
            .map_or(Vec4::ZERO, |material| material.params.moving);
        let low = native_film.as_ref().is_some_and(|f| f.0) && !frozen;
        moving.y = towards(moving.y, if low { 1. } else { 0. }, dt * 3.);
        let next_params = VistaParams {
            moving,
            panel,
            home: home_anchor(aspect),
            view: Vec4::new(0.0, 0.0, aspect, energy),
            hour: Vec4::new(next_hour, stage.haze, stage.glow, detail),
            gate_a: Vec4::new(
                stage.before.opening,
                stage.before.alpha,
                stage.before.zoom,
                stage.dolly,
            ),
            gate_b: Vec4::new(
                stage.after.opening,
                stage.after.alpha,
                stage.after.zoom,
                if *kind == Vista::Interior { 1.0 } else { 0.0 },
            ),
            portal: Vec4::new(
                if entering { front.portal } else { 0.0 },
                if entering { 1.0 } else { 0.0 },
                0.0,
                size.y * computed.inverse_scale_factor(),
            ),
            air: Vec4::new(
                stage.river,
                stage.sparks,
                settled.presence * backdrop,
                1.0 / (1.0 - 0.35 * stage.dolly),
            ),
            inset: inset.map_or(Vec4::ZERO, |i| Vec4::new(i.sides, i.foot, 1.0, i.shown)),
        };
        if materials
            .get(&handle.0)
            .is_some_and(|m| m.params != next_params)
            && let Some(mut material) = materials.get_mut(&handle.0)
        {
            material.params = next_params;
        }
    }
}

/// Whether a moving picture is being shown: one of the loops is seen and
/// plays. `quality::pace` reads it, so that a menu left alone goes on
/// drawing while its film runs (`graphics::Showing::picture`); written by
/// `loops::step`.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Moving(pub bool);

/// Both phone tracks use this presentation rate.
pub(crate) const PHONE_FILM_FPS: u32 = 30;

pub(crate) mod loops;
pub use loops::{Loops, Still};

#[cfg(test)]
mod tests;
