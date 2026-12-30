//! The sky behind the table, and the clock that decides which one it is.
//!
//! `baylee_client_core::sky` decides *what* to draw — day, night, or where in
//! a dawn — and this draws it. The split is the usual one, and it is load
//! bearing here for a specific reason: the decision needs a wall clock, and a
//! wall clock is the one thing this crate can read and that one cannot.
//! `std::time::SystemTime::now` panics on `wasm32-unknown-unknown`, so the
//! hour is read through [`wallclock`](crate::wallclock), which knows the
//! browser's own clock and how far from UTC a player's device stands.
//!
//! # The quad
//!
//! One rectangle, parented to the camera, big enough to cover the frustum at
//! the distance it is placed at. It is a **child** rather than a system that
//! moves it, because a sky that was repositioned once a frame would lag the
//! camera by exactly one frame while the player was dragging it, and a sky
//! that swims behind a moving table is worse than no sky.
//!
//! It is drawn in screen space by the shader, so the mesh is nothing but a
//! surface to run a fragment over; its size only has to be *enough*. That is
//! also why it needs no resize system: a window that grows wider is still
//! looking at the middle of a quad cut for a much wider one.
//!
//! Depth does the rest. The quad stands at [`SKY_DISTANCE`], further than
//! anything else in the scene and nearer than the camera's far plane, so the
//! table and every card on it pass the depth test in front of it without a
//! render-layer or a bias being involved.

use baylee_client_core::sky::{Passage, SkyPhase, palette};
use bevy::asset::embedded_asset;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;
use bevy::window::PrimaryWindow;

/// How far in front of the camera the sky stands, in table units.
///
/// Well past [`crate::table::MAX_DISTANCE`] — which is the framing's own
/// ceiling now and no longer a player's zoom — so no shot the client takes
/// can reach it, and well inside the default far plane (1000) so it is never
/// clipped away.
pub const SKY_DISTANCE: f32 = 500.0;

/// The widest window the quad is cut for, as width over height.
///
/// Generous: overdraw here is a handful of fragments outside the frustum,
/// which are clipped, and the alternative is a system that re-cuts a mesh on
/// every resize for a surface with nothing on it.
const WIDEST: f32 = 4.0;

/// How long the sky takes to follow a change of setting, in seconds.
///
/// Long, and it has to be: a dawn takes two hours of the player's clock, so
/// the only time this is visible at all is the moment a player changes the
/// setting in `settingsui`, and that moment is the one it is chosen for. The
/// sun goes down in it, through the gold and the blue hour ([`Passage`]):
/// long enough that a player watches the stars come out over the table
/// rather than finding that they have, and short enough that nobody waits
/// for the setting they just chose.
///
/// It costs nothing when nobody is watching: [`sync_sky`] writes nothing
/// while the sky stands where it is wanted.
const AMBIENT_SECONDS: f32 = 6.0;
/// A change the rules make is an event, and settles in a little over one.
const RULES_SECONDS: f32 = 1.2;

/// The sky an Advent puzzle is solved under, whatever the hour: night, with
/// a rest of warmth on the table.
fn advent_night() -> SkyPhase {
    SkyPhase {
        glow: 0.22,
        ..baylee_client_core::sky::phase(baylee_client_core::sky::SkyMode::Night, 0.0)
    }
}

fn sky_target(
    mode: baylee_client_core::sky::SkyMode,
    designation: Option<baylee_view::DayNight>,
    hour: f32,
) -> (SkyPhase, f32) {
    use baylee_client_core::sky::SkyMode;
    let (mode, seconds) = match designation {
        Some(baylee_view::DayNight::Day) => (SkyMode::Day, RULES_SECONDS),
        Some(baylee_view::DayNight::Night) => (SkyMode::Night, RULES_SECONDS),
        None => (mode, AMBIENT_SECONDS),
    };
    (baylee_client_core::sky::phase(mode, hour), seconds)
}

/// Everything the sky shader reads: the colours of the moment, and in their
/// fourth components what else it needs. `shaders/sky.wesl` names each.
#[derive(Clone, Copy, ShaderType, Debug, PartialEq)]
pub struct SkyParams {
    zenith: Vec4,
    middle: Vec4,
    horizon: Vec4,
    lit: Vec4,
    shade: Vec4,
    glow: Vec4,
    hills: Vec4,
    sun: Vec4,
    moon: Vec4,
    /// Shared table theme uniform (`ActiveTableTheme` / `TableTheme::to_uniform`).
    theme: Vec4,
    glass: Vec4,
}

/// How the sky is drawn, whatever its hour.
#[derive(Clone, Copy, Debug)]
struct Manner {
    /// The clock everything moves on: [`MOVING`](crate::cardmat::MOVING) or
    /// [`STILL`](crate::cardmat::STILL), the same two values the cards and
    /// the table use.
    motion: f32,
    /// Atmosphere preference: scales the aurora and a theme's sparks.
    budget: f32,
    /// 1 for the full detail (`quality::ambient_detail`), 0 for the lighter.
    detail: f32,
    /// What the table is dressed as.
    theme: crate::feltmat::TableTheme,
    /// How many points high the window is: what a star's size is read in.
    points: f32,
    /// The sky of a device that asked for the least (`Effects::Low`).
    simple: bool,
}

impl Manner {
    fn of(
        settings: &baylee_client_core::prefs::Preferences,
        quality: Option<&crate::quality::InUse>,
        theme: crate::feltmat::TableTheme,
        window: Option<&Window>,
    ) -> Self {
        Self {
            motion: if crate::quality::ambient_still(settings.reduce_motion, quality) {
                crate::cardmat::STILL
            } else {
                crate::cardmat::MOVING
            },
            budget: settings.atmosphere.budget(),
            detail: crate::quality::ambient_detail(quality),
            theme,
            points: window.map_or(1080.0, |window| window.height().max(1.0)),
            simple: quality
                .is_some_and(|q| q.0.effects == baylee_client_core::graphics::Effects::Low),
        }
    }
}

impl SkyParams {
    fn of(phase: SkyPhase, manner: Manner) -> Self {
        let colours = palette(phase);
        let with = |rgb: [f32; 3], w: f32| Vec3::from_array(rgb).extend(w);
        let place = |at: [f32; 2], strength: f32, w: f32| Vec4::new(at[0], at[1], strength, w);
        Self {
            zenith: with(colours.zenith, colours.stars),
            middle: with(colours.middle, phase.day),
            horizon: with(colours.horizon, colours.cover),
            lit: with(colours.lit, manner.budget),
            shade: with(colours.shade, manner.motion),
            glow: with(colours.glow, colours.glow_strength),
            hills: with(colours.hills, manner.detail),
            sun: place(colours.sun, colours.sun_strength, colours.from_below),
            moon: place(colours.moon, colours.moon_strength, colours.mist),
            theme: manner.theme.to_uniform(),
            glass: Vec4::new(manner.points, 0.0, 0.0, 0.0),
        }
    }
}

/// The sky.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, PartialEq)]
#[bind_group_data(SkyKey)]
pub struct SkyMaterial {
    /// Everything the shader reads.
    #[uniform(0)]
    params: SkyParams,
    /// The one picture its fields are read from
    /// ([`TileNoise`](crate::tilenoise::TileNoise)).
    #[texture(1)]
    #[sampler(2)]
    noise: Handle<Image>,
    /// Whether it is the simple one ([`SkyKey`]).
    simple: bool,
}

impl SkyMaterial {
    fn of(phase: SkyPhase, manner: Manner, noise: &crate::tilenoise::TileNoise) -> Self {
        Self {
            params: SkyParams::of(phase, manner),
            noise: noise.0.clone(),
            simple: manner.simple,
        }
    }
}

/// Which sky a pipeline is built for: a themed table's holds the theme's
/// landscape, the standard one is compiled without any of it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SkyKey {
    themed: bool,
    /// One deck of cloud, no look towards the light, no aurora: for a device whose
    /// ambient effects are at `Low`, which is where a browser without a
    /// graphics card draws every pixel by hand.
    simple: bool,
}

impl From<&SkyMaterial> for SkyKey {
    fn from(material: &SkyMaterial) -> Self {
        Self {
            themed: material.params.theme.x > 0.5,
            simple: material.simple,
        }
    }
}

impl Material for SkyMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/shaders/sky.wesl".into()
    }

    /// Opaque, and drawn **after** everything else that is: Bevy keeps no
    /// order among opaque things, so as one of them the sky was shaded over
    /// the whole window and the table painted over most of it. `Mask` puts it
    /// in the phase that follows them in the same pass, where the depth test
    /// throws a covered pixel away before it is shaded. The shader discards
    /// nothing, which is what lets that test come first.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Mask(0.0)
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Nothing is drawn behind it, so there is no depth to leave.
        if let Some(depth) = &mut descriptor.depth_stencil {
            depth.depth_write_enabled = Some(false);
        }
        if let Some(fragment) = &mut descriptor.fragment {
            let SkyKey { themed, simple } = key.bind_group_data;
            for (wanted, name) in [(themed, "THEMED"), (simple, "SIMPLE")] {
                if wanted {
                    fragment.shader_defs.push(name.into());
                }
            }
        }
        Ok(())
    }
}

/// Marks the one quad, so the phase can be written to it.
#[derive(Component)]
pub struct Sky {
    /// The sky actually on screen, on its way to the one the clock asks for.
    passage: Passage,
}

impl Sky {
    /// The eased daylight, shared with the dust and light over the table.
    pub fn daylight(&self) -> f32 {
        self.passage.shown().day
    }
}

/// Hangs the sky on the camera, the first time there is a camera to hang it
/// on.
///
/// A system rather than part of `spawn_stage` because the sky belongs to the
/// camera and `spawn_stage` is where the camera is *made*: adding a child in
/// the same command batch that creates the parent works, and reads as if the
/// order were an accident. This runs after, sees the camera, and is a no-op
/// on every frame after the first.
///
/// It reads the clock itself rather than leaving that to [`sync_sky`],
/// because the two would then disagree for six seconds. A sky hung at full
/// day and left to ease towards the truth means a player opening the game at
/// eleven at night watches a sunset they did not ask for — and a picture that
/// visibly corrects itself on launch reads as a bug, not as weather.
/// [`AMBIENT_SECONDS`] is for a change of *setting*, and on the first frame there
/// is nothing to change from.
#[allow(clippy::too_many_arguments)] // Bevy system: everything a sky is drawn with
pub fn hang_sky(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
    prefs: Res<crate::prefs::Prefs>,
    theme: Option<Res<crate::feltmat::ActiveTableTheme>>,
    noise: Res<crate::tilenoise::TileNoise>,
    quality: Option<Res<crate::quality::InUse>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<Entity, With<crate::table::TableCamera>>,
    hung: Query<(), With<Sky>>,
    mut hour: Hour,
) {
    if !hung.is_empty() {
        return;
    }
    let Ok(camera) = cameras.single() else {
        return;
    };
    // Half the frustum's height at the sky's distance, from the same `FOV`
    // the camera is built with. Doubled for the mesh, and widened by
    // `WIDEST` sideways.
    let half = SKY_DISTANCE * (crate::table::FOV * 0.5).tan();
    let quad = meshes.add(Rectangle::new(half * 2.0 * WIDEST, half * 2.0));
    let active_theme = theme
        .as_deref()
        .map_or(crate::feltmat::TableTheme::Standard, |t| t.0);
    // The hour it actually is, at the setting the player actually keeps —
    // the same call `sync_sky` makes every frame, made once here so the first
    // frame is already right. Advent puzzle tables open directly under a
    // cozy winter starlight night with zero frame-1 flash.
    let start = if active_theme.is_advent() {
        advent_night()
    } else {
        baylee_client_core::sky::phase(prefs.all().sky, hour.now().0)
    };
    let manner = Manner::of(
        prefs.all(),
        quality.as_deref(),
        active_theme,
        windows.single().ok(),
    );
    let sky = commands
        .spawn((
            Sky {
                passage: Passage::at(start),
            },
            Mesh3d(quad),
            MeshMaterial3d(materials.add(SkyMaterial::of(start, manner, &noise))),
            // The camera looks down its own −z, so the sky stands there,
            // facing back at it.
            Transform::from_xyz(0.0, 0.0, -SKY_DISTANCE),
            // A pointer on the sky means nothing: it is not in the world.
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(camera).add_child(sky);
}

/// The light the table stands in, as the felt shader wants it: `xyz` a
/// multiplier on the table's own colour, `w` how much of it arrives.
///
/// A resource rather than a second read of the clock, because the light has
/// to follow the sky through the *eased* phase and not the one the clock
/// asks for. That is what makes the change from day to night one movement:
/// the sky crossfades, and the table crossfades with it because both are
/// driven from the same number on the same frame.
#[derive(Resource, Clone, Copy, Debug)]
pub struct TableLight(pub Vec4);

impl Default for TableLight {
    /// The table's own colour, unlit — what it looks like before a clock has
    /// been read.
    fn default() -> Self {
        Self(Vec4::new(1.0, 1.0, 1.0, 0.0))
    }
}

/// Puts the sky's light on the table.
///
/// Split from [`sync_sky`] because it writes a different asset, and kept out
/// of `table::sync_table` because that system is already at clippy's argument
/// budget and this needs neither the layout nor the board. What it does need
/// is to run *after* the phase has been eased, which the system order in
/// `lib.rs` gives it.
///
/// Writes only when the light moves, for the reason the whole file keeps
/// repeating: a material touched every frame is a uniform uploaded every
/// frame for a table that has not changed.
pub fn light_the_table(
    light: Res<TableLight>,
    mut materials: ResMut<Assets<crate::feltmat::FeltMaterial>>,
    slabs: Query<&MeshMaterial3d<crate::feltmat::FeltMaterial>>,
) {
    let Ok(handle) = slabs.single() else {
        return;
    };
    let Some(mut material) = materials.get_mut(&handle.0) else {
        return;
    };
    if (material.params.ambient - light.0).abs().max_element() <= 1e-4 {
        return;
    }
    material.params.ambient = light.0;
}

/// Keeps the sky at the hour it is, and at the setting the player asked for.
///
/// Writes only when something of it changed. A sky that reached its target
/// and went on writing would touch a material — and so a uniform upload —
/// every frame for the rest of the game, which is the same garbage
/// `sync_zones` exists to avoid.
#[allow(clippy::too_many_arguments)] // Bevy system with injected table theme & lighting resources
pub fn sync_sky(
    time: Res<Time>,
    prefs: Res<crate::prefs::Prefs>,
    duel: Res<crate::Duel>,
    mut light: ResMut<TableLight>,
    mut materials: ResMut<Assets<SkyMaterial>>,
    mut sky: Query<(&mut Sky, &MeshMaterial3d<SkyMaterial>)>,
    quality: Option<Res<crate::quality::InUse>>,
    theme: Option<Res<crate::feltmat::ActiveTableTheme>>,
    noise: Res<crate::tilenoise::TileNoise>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut hour: Hour,
) {
    let Ok((mut sky, handle)) = sky.single_mut() else {
        return;
    };
    let settings = prefs.all();
    let active_theme = theme
        .as_deref()
        .map_or(crate::feltmat::TableTheme::Standard, |t| t.0);
    let designation = duel.view.as_ref().and_then(|view| view.day_night);
    let (hour, at_once) = hour.now();
    let (want, seconds) = if active_theme.is_advent() && designation.is_none() {
        (advent_night(), RULES_SECONDS)
    } else {
        sky_target(settings.sky, designation, hour)
    };
    let seconds = if settings.reduce_motion || at_once {
        0.0
    } else {
        seconds
    };
    sky.passage.toward(want, seconds, time.delta_secs());
    let shown = sky.passage.shown();

    // The table's light comes off the sky on screen and not the one that is
    // wanted, so that the two change as one.
    let lit = baylee_client_core::sky::table_light(shown);
    // Daylight lifts the mineral surface as well as warming it. Work on
    // the effective multiplier so night remains exactly the existing grade.
    let base = Vec3::ONE.lerp(Vec3::from_array(lit.rgb), lit.strength);
    let daylight = Vec3::ONE.lerp(Vec3::new(2.25, 1.90, 1.45), shown.day);
    light.0 = (base * daylight).extend(1.0);

    let manner = Manner::of(
        settings,
        quality.as_deref(),
        active_theme,
        windows.single().ok(),
    );
    let mut drawn = SkyMaterial::of(shown, manner, &noise);
    if let Some([high, low]) = crate::planeworld::lights(&duel) {
        let tint = |part: &mut Vec4, hue: Vec3| {
            let rgb = part.truncate();
            *part = rgb.lerp(hue * rgb.max_element(), 0.62).extend(part.w);
        };
        tint(&mut drawn.params.zenith, high);
        tint(&mut drawn.params.shade, high);
        tint(&mut drawn.params.middle, high.lerp(low, 0.5));
        tint(&mut drawn.params.horizon, low);
        tint(&mut drawn.params.lit, low);
    }
    if materials.get(&handle.0) != Some(&drawn)
        && let Some(mut material) = materials.get_mut(&handle.0)
    {
        *material = drawn;
    }
}

/// The hour on the player's own clock, with its minutes as a fraction.
///
/// [`wallclock`](crate::wallclock) says how far from UTC this device stands,
/// and asking it is a system call, so it is asked once a minute and not once
/// a frame: a clock put back an hour in autumn moves the sky within a minute.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Hour<'w, 's> {
    offset: Local<'s, Option<(i64, i32)>>,
    pinned: Option<ResMut<'w, PinnedHour>>,
    time: Res<'w, Time>,
}

impl Hour<'_, '_> {
    /// The hour now, and whether the sky is to stand there at once (only the
    /// harness asks for that).
    fn now(&mut self) -> (f32, bool) {
        if let Some(pinned) = &mut self.pinned
            && let Some(hour) = pinned.hour
        {
            if pinned.pace != 0.0 {
                let on = pinned.pace * self.time.delta_secs();
                pinned.hour = Some((hour + on).rem_euclid(24.0));
            }
            return (hour, !pinned.ease);
        }
        let now = crate::wallclock::unix();
        let offset = match *self.offset {
            Some((asked, offset)) if (now - asked).abs() < 60 => offset,
            _ => {
                let offset = crate::wallclock::offset_at(now).unwrap_or(0);
                *self.offset = Some((now, offset));
                offset
            }
        };
        (hour_of(now + i64::from(offset)), false)
    }
}

/// The hour a dev-control harness holds the sky at (`/sky`); no other build
/// inserts it.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct PinnedHour {
    /// The hour, 0 to 24; `None` is the player's own clock again.
    pub hour: Option<f32>,
    /// Get there as a change of setting does, instead of at once.
    pub ease: bool,
    /// Hours it goes on by in a second, to film an evening in twenty.
    pub pace: f32,
}

/// The hour of the day at `local` seconds of local time.
fn hour_of(local: i64) -> f32 {
    // A day's seconds are exact in an `f32`.
    #[expect(clippy::cast_precision_loss)]
    let seconds = local.rem_euclid(86_400) as f32;
    seconds / 3600.0
}

/// Installs the sky material, its shader and the two systems.
pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/sky.wesl");
        bevy::shader::load_shader_library!(app, "shaders/sky_themes.wesl");
        app.init_resource::<TableLight>()
            .add_plugins(MaterialPlugin::<SkyMaterial>::default());
    }
}

#[cfg(test)]
mod transition_tests {
    use super::*;
    use baylee_client_core::sky::SkyMode;

    #[test]
    fn rules_designation_overrides_ambient_mode_and_uses_fast_transition() {
        for (designation, expected) in [
            (baylee_view::DayNight::Day, 1.0),
            (baylee_view::DayNight::Night, 0.0),
        ] {
            let (phase, seconds) = sky_target(SkyMode::Auto, Some(designation), 12.0);
            assert!((phase.day - expected).abs() < f32::EPSILON);
            assert!(seconds < AMBIENT_SECONDS);
        }
        let (phase, seconds) = sky_target(SkyMode::Night, None, 12.0);
        assert!(phase.day.abs() < f32::EPSILON);
        assert!((seconds - AMBIENT_SECONDS).abs() < f32::EPSILON);
    }
}

#[cfg(test)]
mod tests;
