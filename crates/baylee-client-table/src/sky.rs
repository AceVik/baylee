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

use baylee_client_core::sky::SkyPhase;
use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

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

/// How fast the sky follows a change of hour, per second.
///
/// Slow, and it has to be: a dawn takes two hours of the player's clock, so
/// the only time this rate is visible at all is the moment a player changes
/// the setting in `settingsui` — and that moment is now the one this number
/// is chosen for. That sentence is only true because [`hang_sky`] seeds the
/// sky at the hour it is; a sky that started at noon would spend these six
/// seconds every launch after dark correcting itself in front of the player.
/// At 2.5 the crossfade was over inside a second and a half,
/// which reads as a cut with a smear on it. At 0.55 it takes about six
/// seconds: long enough that a player watches the stars come out over the
/// table rather than finding that they have, and short enough that nobody
/// waits for the setting they just chose.
///
/// It costs nothing when nobody is watching. The rate only applies while the
/// phase is actually moving, and [`sync_sky`] stops writing the moment it
/// arrives.
const FADE_RATE: f32 = 0.55;
/// Rules changes settle in about 1.2 seconds; ambient changes take six.
const RULES_FADE_RATE: f32 = 2.5;

fn sky_target(
    mode: baylee_client_core::sky::SkyMode,
    designation: Option<baylee_view::DayNight>,
    hour: f32,
) -> (SkyPhase, f32) {
    use baylee_client_core::sky::SkyMode;
    let (mode, rate) = match designation {
        Some(baylee_view::DayNight::Day) => (SkyMode::Day, RULES_FADE_RATE),
        Some(baylee_view::DayNight::Night) => (SkyMode::Night, RULES_FADE_RATE),
        None => (mode, FADE_RATE),
    };
    (baylee_client_core::sky::phase(mode, hour), rate)
}

/// Everything the sky shader reads.
#[derive(Clone, Copy, ShaderType, Debug)]
pub struct SkyParams {
    /// 0 is full night, 1 is full day.
    pub day: f32,
    /// 0 at noon and at midnight, 1 in the middle of a dawn or a dusk.
    pub glow: f32,
    /// The clock everything moves on: [`MOVING`](crate::cardmat::MOVING) or
    /// [`STILL`](crate::cardmat::STILL), the same two values the cards and
    /// the table use.
    pub motion: f32,
    /// Atmosphere preference: scales aurora and suspended sparks.
    pub budget: f32,
    /// Shared table theme uniform (`ActiveTableTheme` / `TableTheme::to_uniform`).
    pub theme: Vec4,
}

/// The sky.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SkyMaterial {
    /// Everything the shader reads. No textures: see `shaders/sky.wesl`.
    #[uniform(0)]
    pub params: SkyParams,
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
}

/// Marks the one quad, so the phase can be written to it.
#[derive(Component)]
pub struct Sky {
    /// The phase actually on screen, eased towards the one the clock asks
    /// for. Kept here rather than recomputed because easing towards a target
    /// needs somewhere to keep where it started.
    shown: SkyPhase,
}

impl Sky {
    /// The eased daylight, shared with the dust and light over the table.
    pub fn daylight(&self) -> f32 {
        self.shown.day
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
/// [`FADE_RATE`] is for a change of *setting*, and on the first frame there
/// is nothing to change from.
pub fn hang_sky(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
    prefs: Res<crate::prefs::Prefs>,
    theme: Option<Res<crate::feltmat::ActiveTableTheme>>,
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
        SkyPhase {
            day: 0.0,
            glow: 0.22,
        }
    } else {
        baylee_client_core::sky::phase(prefs.all().sky, hour.now().0)
    };
    let sky = commands
        .spawn((
            Sky { shown: start },
            Mesh3d(quad),
            MeshMaterial3d(materials.add(SkyMaterial {
                params: SkyParams {
                    day: start.day,
                    glow: start.glow,
                    motion: crate::cardmat::MOVING,
                    budget: 1.0,
                    theme: active_theme.to_uniform(),
                },
            })),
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
/// Writes only when the phase actually moves. A sky that reached its target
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
    mut hour: Hour,
) {
    let Ok((mut sky, handle)) = sky.single_mut() else {
        return;
    };
    let settings = prefs.all();
    let active_theme = theme
        .as_deref()
        .map_or(crate::feltmat::TableTheme::Standard, |t| t.0);
    let theme_uniform = active_theme.to_uniform();
    let designation = duel.view.as_ref().and_then(|view| view.day_night);
    let (hour, at_once) = hour.now();
    let (want, fade_rate) = if active_theme.is_advent() && designation.is_none() {
        (
            SkyPhase {
                day: 0.0,
                glow: 0.22,
            },
            RULES_FADE_RATE,
        )
    } else {
        sky_target(settings.sky, designation, hour)
    };
    let motion = if crate::quality::ambient_still(settings.reduce_motion, quality.as_deref()) {
        crate::cardmat::STILL
    } else {
        crate::cardmat::MOVING
    };
    let ease = if settings.reduce_motion || at_once {
        1.0
    } else {
        1.0 - (-fade_rate * time.delta_secs()).exp()
    };

    let mut next = SkyPhase {
        day: sky.shown.day + (want.day - sky.shown.day) * ease,
        glow: sky.shown.glow + (want.glow - sky.shown.glow) * ease,
    };
    // Settle against the target, not the distance travelled in this frame.
    // A high frame rate otherwise leaves the sky permanently in twilight.
    if (next.day - want.day).abs() < 1e-4 {
        next.day = want.day;
    }
    // A forced transition still passes through a warm dawn/dusk, rather
    // than merely dissolving one static sky into another.
    next.glow = next.glow.max(4.0 * next.day * (1.0 - next.day));
    if (next.glow - want.glow).abs() < 1e-4 {
        next.glow = want.glow;
    }
    // The table's light comes off the *eased* phase, and is written before
    // the early return below rather than after it: the sky stops writing when
    // it arrives, and the table has to have arrived with it.
    let lit = baylee_client_core::sky::table_light(next);
    // Daylight lifts the mineral surface as well as warming it. Work on
    // the effective multiplier so night remains exactly the existing grade.
    let base = Vec3::ONE.lerp(Vec3::from_array(lit.rgb), lit.strength);
    let daylight = Vec3::ONE.lerp(Vec3::new(2.25, 1.90, 1.45), next.day);
    light.0 = (base * daylight).extend(1.0);

    let Some(mut material) = materials.get_mut(&handle.0) else {
        return;
    };
    let budget = settings.atmosphere.budget();
    let still = (next.day - sky.shown.day).abs() <= f32::EPSILON
        && (next.glow - sky.shown.glow).abs() <= f32::EPSILON
        && (material.params.motion - motion).abs() <= f32::EPSILON
        && (material.params.budget - budget).abs() <= f32::EPSILON
        && (material.params.theme - theme_uniform).abs().max_element() <= 1e-4;
    if still {
        return;
    }
    sky.shown = next;
    material.params.day = next.day;
    material.params.glow = next.glow;
    material.params.motion = motion;
    material.params.budget = budget;
    material.params.theme = theme_uniform;
}

/// The hour on the player's own clock, with its minutes as a fraction.
///
/// [`wallclock`](crate::wallclock) says how far from UTC this device stands,
/// and asking it is a system call, so it is asked once a minute and not once
/// a frame: a clock put back an hour in autumn moves the sky within a minute.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Hour<'w, 's> {
    offset: Local<'s, Option<(i64, i32)>>,
    pinned: Option<Res<'w, PinnedHour>>,
}

impl Hour<'_, '_> {
    /// The hour now, and whether the sky is to stand there at once (only the
    /// harness asks for that).
    fn now(&mut self) -> (f32, bool) {
        if let Some(pinned) = &self.pinned
            && let Some(hour) = pinned.hour
        {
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
            let (phase, rate) = sky_target(SkyMode::Auto, Some(designation), 12.0);
            assert!((phase.day - expected).abs() < f32::EPSILON);
            assert!(rate > FADE_RATE);
        }
        let (phase, rate) = sky_target(SkyMode::Night, None, 12.0);
        assert!(phase.day.abs() < f32::EPSILON);
        assert!((rate - FADE_RATE).abs() < f32::EPSILON);
    }
}

#[cfg(test)]
mod shader_tests {
    #[test]
    fn sky_and_felt_share_cubic_noise_through_bevys_wesl_resolver() {
        for shader in [
            include_str!("shaders/sky.wesl"),
            include_str!("shaders/felt.wesl"),
        ] {
            assert!(!shader.contains("fn vnoise("));
            assert!(shader.lines().any(|line| {
                line.starts_with("import baylee_client_table::shaders::noise::")
                    && line.contains("vnoise")
            }));
        }
        crate::cardmat::testing::check_wesl(
            &[(
                "baylee_client_table/shaders/noise.wesl",
                include_str!("shaders/noise.wesl"),
            )],
            "baylee_client_table/shaders/noise_probe.wesl",
            "import baylee_client_table::shaders::noise::{hash_cell, vnoise};\n@fragment fn fragment() -> @location(0) vec4<f32> { return vec4<f32>(vnoise(vec2<f32>(0.25, -0.5)), hash_cell(vec2<i32>(1, 2)), 0.0, 1.0); }",
        );
    }

    #[test]
    fn sky_shader_compiles() {
        crate::cardmat::tests::check_wgsl(
            include_str!("shaders/sky.wesl"),
            &format!(
                "{}{}",
                "
struct VertexOutput { @builtin(position) position: vec4<f32>, };
struct Globals { time: f32 };
struct View { main_pass_viewport: vec4<f32> };
@group(0) @binding(11) var<uniform> globals: Globals;
@group(0) @binding(0) var<uniform> view: View;
",
                include_str!("shaders/noise.wesl")
            ),
        );
    }

    /// Every value noise under the table and in the sky hashes its lattice
    /// with the one integer hash in `noise.wesl`. The sky and the felt each
    /// kept a float hash of their own, and one Windows machine drew the sky
    /// and the table as squares with them (report of 28 September): a hash
    /// whose float rounding a compiler may change gives a corner two values.
    #[test]
    fn the_sky_and_the_felt_hash_their_lattice_in_integers() {
        for (name, source) in [
            ("sky.wesl", include_str!("shaders/sky.wesl")),
            ("felt.wesl", include_str!("shaders/felt.wesl")),
        ] {
            assert!(
                !source.contains("fn hash2"),
                "{name} keeps a hash of its own instead of noise.wesl's"
            );
            assert!(
                source
                    .lines()
                    .any(|line| line.starts_with("import baylee_client_table::shaders::noise::")),
                "{name} does not import noise.wesl's hash"
            );
        }
        let noise = include_str!("shaders/noise.wesl");
        let start = noise.find("fn hash2").expect("noise.wesl defines hash2");
        let body = &noise[start..start + noise[start..].find("\n}").expect("hash2 ends")];
        assert!(
            body.contains("vec2<i32>(floor(p))"),
            "hash2 hashes the cell in integers"
        );
        for float_step in ["dot(", "sin(", "fract(h"] {
            assert!(
                !body.contains(float_step),
                "hash2 does float arithmetic: {float_step}"
            );
        }
    }
}
