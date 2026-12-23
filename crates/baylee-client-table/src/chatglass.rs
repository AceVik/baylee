//! The chat's light (owner, 29.10.2026: "make the chat input and the chat
//! window more attractive, with light shader animations").
//!
//! One small UI material (`shaders/chat_glass.wesl`, uniforms only) in two
//! looks, each laid as light over a chat surface and never over the middle
//! of what is read:
//!
//! - **the window**: a rim of light just inside the panel's edge, brightest
//!   along the top, and a band that climbs the sides for 0.9 s when a chat
//!   line arrives (the chat says so with a [`LineArrived`]);
//! - **the field**: the composer's box, whose rim lights and carries a
//!   travelling glint while it has the caret.
//!
//! A surface asks for its light with a [`Glass`] node; [`dress`] lays the
//! material on it, so the window and the composer, rebuilt as they are, know
//! nothing of materials and a test app without a renderer draws them bare.
//! A few shared materials serve every surface ([`Lights`]), written only when the
//! caret comes or goes ([`Caret`], which the chat keeps), `reduce_motion`
//! changes, or a line arrives ([`light`]); the band and the glint move on `globals.time`, so a resting
//! window writes nothing (`/changed`), and with no band running and no
//! caret the shader draws the same pixels every frame.

use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use crate::shellkit::look::{Hour, Kept, Look};

/// The composer has the caret: the field's rim lights. The chat writes it
/// (`social::cue_glass`), before [`GlassSystems`].
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Caret(pub bool);

/// A chat line arrived: the window's band climbs. A game-log line in the
/// table's window sends none; at a busy table that would be a band every
/// few frames.
#[derive(Message, Clone, Copy, Default, Debug)]
pub struct LineArrived;

/// Rose: whispers, and the pill of a whisper or a mention (the chat's, and
/// the table tray's badge when something waits there).
pub const WHISPER_INK: Color = Color::srgb(0.890, 0.631, 0.812);

/// Top-lit frosted sheen for the head of the tower's panel over the table.
pub fn head_glass() -> BackgroundGradient {
    BackgroundGradient::from(LinearGradient::new(
        std::f32::consts::PI,
        vec![
            ColorStop::auto(Color::srgba(0.11, 0.20, 0.27, 0.56)),
            ColorStop::auto(Color::srgba(0.05, 0.10, 0.15, 0.24)),
        ],
    ))
}

/// The light's systems, which whoever cues them runs before.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GlassSystems;

/// Which look a [`Glass`] node wears.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glass {
    /// Over the whole chat window, above its parts; carries chat arrivals.
    Window,
    /// Over a static glass surface (game log, drawer, sheet, pill): wears the
    /// cut-glass frost rim without reacting to chat arrivals.
    Panel,
    /// Inside the composer's box.
    Field,
}

/// What the shader reads.
#[derive(Clone, Copy, ShaderType, Debug, PartialEq)]
pub struct GlassParams {
    /// The light's colour (linear).
    pub light: Vec4,
    /// The field has the caret: 0 or 1.
    pub focus: f32,
    /// `Time::elapsed_secs_wrapped` (the clock `globals.time` is written
    /// from) when the last line arrived; [`NEVER`] for none.
    pub arrived: f32,
    /// 1 moves, 0 holds still (`reduce_motion`).
    pub motion: f32,
    /// 0 the window, 1 the field.
    pub kind: f32,
}

/// The light, as a UI material.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct GlassMaterial {
    /// Everything the shader reads.
    #[uniform(0)]
    pub params: GlassParams,
}

impl UiMaterial for GlassMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/shaders/chat_glass.wesl".into()
    }
}

/// An arrival long enough ago that its band has run.
pub const NEVER: f32 = -1.0e6;

/// The materials shared across glass surfaces, made once on first use.
#[derive(Resource, Default)]
pub struct Lights {
    /// Candle light, in the shell.
    tavern: Set,
    /// Cool light, over the game table.
    dusk: Set,
}

/// One family's materials.
#[derive(Default)]
struct Set {
    window: Option<Handle<GlassMaterial>>,
    panel: Option<Handle<GlassMaterial>>,
    field: Option<Handle<GlassMaterial>>,
}

/// The light's colour: the primary's rim lifted towards white, as the light
/// on the primary buttons is.
fn colour(look: &Look) -> Vec4 {
    crate::ambience::lighter(look.primary_edge, 0.55)
        .to_linear()
        .to_vec4()
}

/// What the material says for `glass`, with the caret in the field or not,
/// the last arrival at `arrived`, and motion allowed or not.
#[must_use]
pub fn params(look: &Look, glass: Glass, focus: bool, arrived: f32, still: bool) -> GlassParams {
    match glass {
        Glass::Panel => GlassParams {
            light: colour(look),
            focus: 0.0,
            arrived: NEVER,
            motion: 0.0,
            kind: 0.0,
        },
        Glass::Window | Glass::Field => GlassParams {
            light: colour(look),
            focus: if glass == Glass::Field && focus {
                1.0
            } else {
                0.0
            },
            arrived,
            motion: if still { 0.0 } else { 1.0 },
            kind: match glass {
                Glass::Window | Glass::Panel => 0.0,
                Glass::Field => 1.0,
            },
        },
    }
}

/// A node of light filling its parent, for `glass`, in an hour's colour.
pub fn layer(hour: Hour, glass: Glass, radius: Val) -> impl Bundle {
    (
        glass,
        Kept(hour),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            top: Val::Px(0.0),
            bottom: Val::Px(0.0),
            border_radius: BorderRadius::all(radius),
            ..default()
        },
        // Over the window's parts, which stand at 1.
        ZIndex(2),
        Pickable::IGNORE,
    )
}

/// Registers the material and its systems (which do nothing without a
/// renderer, the shape of `shellkit::sheen`).
pub fn install(app: &mut App) {
    app.init_resource::<Lights>()
        .init_resource::<Caret>()
        .add_message::<LineArrived>()
        .add_systems(Update, (dress, light).chain().in_set(GlassSystems));
    if !app.world().contains_resource::<AssetServer>() {
        return;
    }
    // Filed by `ambience`, beside `shaders/`, as the sheen's is.
    app.add_plugins(UiMaterialPlugin::<GlassMaterial>::default());
}

/// A [`Glass`] node with no light yet, and the hour it keeps.
type Unlit = (Entity, &'static Glass, Option<&'static Kept>);

/// Lays the light on every [`Glass`] node that has none yet, making the two
/// materials the first time one is needed.
fn dress(
    mut commands: Commands,
    nodes: Query<Unlit, Without<MaterialNode<GlassMaterial>>>,
    materials: Option<ResMut<Assets<GlassMaterial>>>,
    mut lights: ResMut<Lights>,
    caret: Option<Res<Caret>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    if nodes.is_empty() {
        return;
    }
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    let focus = caret.is_some_and(|c| c.0);
    for (node, glass, kept) in &nodes {
        let hour = kept.copied().unwrap_or_default().0;
        let set = match hour {
            Hour::Tavern | Hour::Paper => &mut lights.tavern,
            Hour::Dusk => &mut lights.dusk,
        };
        let slot = match glass {
            Glass::Window => &mut set.window,
            Glass::Panel => &mut set.panel,
            Glass::Field => &mut set.field,
        };
        let handle = slot
            .get_or_insert_with(|| {
                materials.add(GlassMaterial {
                    params: params(hour.look(), *glass, focus, NEVER, still),
                })
            })
            .clone();
        commands.entity(node).try_insert(MaterialNode(handle));
    }
}

/// Writes the two dynamic lights when the caret comes or goes, `reduce_motion`
/// changes, or a chat line arrives; never at rest, and never for [`Glass::Panel`].
/// A game log line arriving in the table's window moves its row but lights
/// nothing: at a busy table that would be a band every few frames.
fn light(
    time: Res<Time>,
    caret: Option<Res<Caret>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    lights: Res<Lights>,
    mut arrivals: MessageReader<LineArrived>,
    materials: Option<ResMut<Assets<GlassMaterial>>>,
) {
    // Read whether or not there is a material to write, so an arrival never
    // waits to start a band later.
    let arrived = (arrivals.read().count() > 0).then(|| time.elapsed_secs_wrapped());
    let Some(mut materials) = materials else {
        return;
    };
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    let focus = caret.is_some_and(|c| c.0);
    for (hour, glass, handle) in [
        (Hour::Tavern, Glass::Window, &lights.tavern.window),
        (Hour::Tavern, Glass::Field, &lights.tavern.field),
        (Hour::Dusk, Glass::Window, &lights.dusk.window),
        (Hour::Dusk, Glass::Field, &lights.dusk.field),
    ] {
        let Some(handle) = handle else {
            continue;
        };
        let Some(was) = materials.get(handle).map(|m| m.params) else {
            continue;
        };
        // Only the window carries an arrival; the field never moves for one.
        let since = match glass {
            Glass::Window | Glass::Panel => arrived.unwrap_or(was.arrived),
            Glass::Field => was.arrived,
        };
        let want = params(hour.look(), glass, focus, since, still);
        // Read before written: a write uploads the block again.
        if want != was
            && let Some(mut material) = materials.get_mut(handle)
        {
            material.params = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The field lights only with the caret, a window carries the arrival,
    /// and `reduce_motion` stills both.
    #[test]
    fn the_light_follows_the_caret_and_holds_still_when_asked() {
        let rest = params(Hour::Dusk.look(), Glass::Field, false, NEVER, false);
        assert!(rest.focus.abs() < f32::EPSILON && (rest.kind - 1.0).abs() < f32::EPSILON);
        assert!(
            (params(Hour::Dusk.look(), Glass::Field, true, NEVER, false).focus - 1.0).abs()
                < f32::EPSILON
        );
        let window = params(Hour::Dusk.look(), Glass::Window, true, 12.5, false);
        assert!(window.kind.abs() < f32::EPSILON);
        assert!((window.arrived - 12.5).abs() < f32::EPSILON);
        assert!(
            params(Hour::Dusk.look(), Glass::Window, false, NEVER, true)
                .motion
                .abs()
                < f32::EPSILON
        );
    }

    /// A resting chat writes nothing: the system run twice with nothing
    /// changed leaves both materials as they were (`/changed`'s promise),
    /// and an arrival is the one thing besides the caret that writes.
    #[test]
    fn a_resting_chat_writes_no_light() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<GlassMaterial>()
            .init_resource::<Caret>()
            .add_message::<LineArrived>()
            .init_resource::<Lights>()
            .add_systems(Update, (dress, light).chain());
        app.world_mut()
            .spawn(layer(Hour::Dusk, Glass::Window, Val::Px(6.0)));
        app.world_mut()
            .spawn(layer(Hour::Dusk, Glass::Panel, Val::Px(6.0)));
        app.world_mut()
            .spawn(layer(Hour::Dusk, Glass::Field, Val::Px(4.0)));
        app.update();
        app.update();
        let modified = |app: &mut App| {
            app.world_mut()
                .resource_mut::<Messages<AssetEvent<GlassMaterial>>>()
                .drain()
                .filter(|e| matches!(e, AssetEvent::Modified { .. }))
                .count()
        };
        modified(&mut app);
        app.update();
        app.update();
        assert_eq!(modified(&mut app), 0, "a resting chat wrote its light");

        // A chat line arriving starts the window's band (which lines are
        // chat lines is the chat's to say: `social::cue_glass`).
        app.world_mut().write_message(LineArrived);
        app.update();
        assert_eq!(modified(&mut app), 1, "an arrival starts the window's band");
        app.world_mut().resource_mut::<Caret>().0 = true;
        app.update();
        assert_eq!(
            modified(&mut app),
            1,
            "the caret lights only the field while static panels stay untouched"
        );
    }

    #[test]
    fn the_chat_glass_shader_compiles_and_fits_std140_alignment() {
        let prelude = "\
struct Globals {
    time: f32,
};
struct UiVertexOutput {
    @location(0) uv: vec2<f32>,
    @location(1) border_widths: vec4<f32>,
    @location(2) border_radius_x: vec4<f32>,
    @location(3) border_radius_y: vec4<f32>,
    @location(4) @interpolate(flat) size: vec2<f32>,
    @builtin(position) position: vec4<f32>,
};
";
        crate::cardmat::tests::check_wgsl(include_str!("shaders/chat_glass.wesl"), prelude);
        assert_eq!(GlassParams::min_size().get(), 32);
    }
}
