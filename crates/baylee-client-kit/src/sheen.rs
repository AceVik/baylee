//! The light on a primary button (owner, 09.10.2026: "an animated shader or
//! similar"): a quiet glow from the top edge at rest, and while the pointer
//! is on the button a soft band of light sweeping across it.
//!
//! One small UI material per primary button (`shaders/kit_sheen.wesl`,
//! uniforms only), laid over the button's ground and under its words. The
//! band moves on `globals.time`, never on a time written into the material;
//! the material is written only while the pointer's warmth on the button
//! changes ([`Feel`]), and at rest the shader reads no clock at all, so an
//! idle screen draws the same pixels and asks for no frame (the rest pacing,
//! `quality.rs`). Under `reduce_motion` the band holds still in the middle.
//!
//! A test app has no render world: [`install`] registers the material only
//! where an asset server exists, and [`dress`] does nothing without one, the
//! same shape as `ambience`.

use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use super::look::{Kept, Look};
use super::metrics::px_fixed;
use super::tokens;
use crate::feel::Feel;

/// A button that wears the light (the kit puts it on `Weight::Primary`).
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Sheen;

/// The light laid on a [`Sheen`] button: its material, which [`drive`]
/// writes.
#[derive(Component, Clone, Debug)]
pub struct SheenSurface(pub Handle<SheenMaterial>);

/// What the shader reads.
#[derive(Clone, Copy, ShaderType, Debug, PartialEq)]
pub struct SheenParams {
    /// The light's colour (linear).
    pub light: Vec4,
    /// How far the pointer is on the button, 0 to 1.
    pub hover: f32,
    /// The resting glow's strength.
    pub glow: f32,
    /// 1 moves the band, 0 holds it (`reduce_motion`).
    pub sweep: f32,
    /// Padding to the 16-byte boundary.
    pub pad: f32,
}

/// The light, as a UI material.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SheenMaterial {
    /// Everything the shader reads.
    #[uniform(0)]
    pub params: SheenParams,
}

impl UiMaterial for SheenMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/shaders/kit_sheen.wesl".into()
    }
}

/// The resting glow: enough to read as light on the face, not as a
/// second colour.
pub const GLOW: f32 = 0.06;

/// The light's colour: the primary face's rim, lifted towards white.
fn light(look: &Look) -> Vec4 {
    crate::feel::lighter(look.primary_edge, 0.55)
        .to_linear()
        .to_vec4()
}

/// What the material says for a button the pointer warms by `warmth` (the
/// [`Feel`]'s: negative under a press), with motion allowed or not.
#[must_use]
pub fn params(look: &Look, warmth: f32, still: bool) -> SheenParams {
    SheenParams {
        light: light(look),
        hover: warmth.clamp(0.0, 1.0),
        glow: GLOW,
        sweep: if still { 0.0 } else { 1.0 },
        pad: 0.0,
    }
}

/// A [`Sheen`] button not yet wearing its light.
type Undressed = (With<Sheen>, Without<SheenSurface>);

/// Such a button's warmth, shape and family of colours.
type Bare = (
    Entity,
    &'static Feel,
    Option<&'static Node>,
    Option<&'static Kept>,
);

/// Lays the light on every [`Sheen`] button that has none yet.
///
/// The button may be gone by the time the light is laid: this runs beside
/// the screens' rebuilds, unordered, and a rebuild that despawns the tree in
/// the same frame (likely the lobby's, drawn twice in a row as a sign-in
/// is followed at once by the account's preferences) can have its despawn
/// applied before this insert. A plain `insert` on the dead button was a panic (Bevy's default error handler),
/// so the surface is stood up inside one entity command that runs only if
/// the button still lives: a light for a button nobody sees is no loss, and
/// no orphaned surface is left at the window's root either.
pub fn dress(
    mut commands: Commands,
    faces: Query<Bare, Undressed>,
    materials: Option<ResMut<Assets<SheenMaterial>>>,
    reduce: Option<Res<crate::motion::ReduceMotion>>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    let still = crate::motion::ReduceMotion::on(reduce.as_deref());
    let pill = BorderRadius::all(px_fixed(tokens::RADIUS_PILL));
    for (face, feel, node, kept) in &faces {
        let border_radius = if node.is_some_and(|n| n.border_radius == pill) {
            BorderRadius::all(px_fixed(tokens::RADIUS_PILL - 1.0))
        } else {
            BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL - 1.0))
        };
        let handle = materials.add(SheenMaterial {
            params: params(Kept::look(kept), feel.warmth, still),
        });
        commands
            .entity(face)
            .queue_silenced(move |mut face: EntityWorldMut| {
                if face.contains::<SheenSurface>() {
                    return;
                }
                let surface = face.world_scope(|world| {
                    world
                        .spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px_fixed(0.0),
                                right: px_fixed(0.0),
                                top: px_fixed(0.0),
                                bottom: px_fixed(0.0),
                                border_radius,
                                ..default()
                            },
                            MaterialNode(handle.clone()),
                            Pickable::IGNORE,
                        ))
                        .id()
                });
                face.insert(SheenSurface(handle))
                    .insert_children(0, &[surface]);
            });
    }
}

/// A lit face: the warmth the pointer left on it, its surface, and the
/// pulse a click left, when one did.
type LitFaces<'w, 's> = Query<
    'w,
    's,
    (
        Ref<'static, Feel>,
        &'static SheenSurface,
        Option<Ref<'static, crate::feel::ClickPulse>>,
        Option<&'static Kept>,
    ),
>;

/// Writes a button's light where the pointer's warmth on it changed, or the
/// motion preference did; never at rest.
pub fn drive(
    faces: LitFaces,
    materials: Option<ResMut<Assets<SheenMaterial>>>,
    reduce: Option<Res<crate::motion::ReduceMotion>>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    let switched = reduce.as_ref().is_some_and(Res::is_changed);
    let still = crate::motion::ReduceMotion::on(reduce.as_deref());
    for (feel, surface, pulse, kept) in &faces {
        if !feel.is_changed() && !switched && !pulse.as_ref().is_some_and(Ref::is_changed) {
            continue;
        }
        let mut want = params(Kept::look(kept), feel.warmth, still);
        if let Some(pulse) = pulse
            && pulse.energy > 0.0
        {
            want.glow = GLOW + 0.28 * pulse.energy;
        }
        // Read before written: a write uploads the block again.
        if materials.get(&surface.0).is_some_and(|m| m.params == want) {
            continue;
        }
        if let Some(mut material) = materials.get_mut(&surface.0) {
            material.params = want;
        }
    }
}

/// Registers the material and its shader where there is a renderer, and
/// the two systems everywhere (they do nothing without the material).
pub fn install(app: &mut App) {
    app.add_systems(
        Update,
        (
            dress,
            drive
                .after(crate::feel::feel)
                .after(crate::feel::PulseSystems),
        ),
    );
    if !app.world().contains_resource::<AssetServer>() {
        return;
    }
    // The shader is filed by `ambience`, whose file sits beside `shaders/`
    // (`embedded_asset!` names a shader by the path of the file it is in).
    app.add_plugins(UiMaterialPlugin::<SheenMaterial>::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At rest the band is off and the glow is the resting one; the pointer
    /// lights it, a press does not (it sinks); `reduce_motion` holds the band.
    #[test]
    fn the_light_follows_the_pointer_and_holds_still_when_asked() {
        let rest = params(&crate::look::TAVERN, 0.0, false);
        assert!(rest.hover.abs() < f32::EPSILON && (rest.glow - GLOW).abs() < f32::EPSILON);
        assert!((params(&crate::look::TAVERN, 1.0, false).hover - 1.0).abs() < f32::EPSILON);
        assert!(
            params(&crate::look::TAVERN, -1.0, false).hover.abs() < f32::EPSILON,
            "a press is no hover"
        );
        assert!(
            params(&crate::look::TAVERN, 1.0, true).sweep.abs() < f32::EPSILON,
            "reduce_motion"
        );
        assert!((params(&crate::look::TAVERN, 1.0, false).sweep - 1.0).abs() < f32::EPSILON);
    }

    /// The material is written while the warmth changes and not at rest.
    #[test]
    fn the_material_is_written_only_while_the_warmth_moves() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<SheenMaterial>()
            .add_systems(Update, drive);
        let handle = app
            .world_mut()
            .resource_mut::<Assets<SheenMaterial>>()
            .add(SheenMaterial {
                params: params(&crate::look::TAVERN, 0.0, false),
            });
        let face = app
            .world_mut()
            .spawn((Feel::new(tokens::PRIMARY), SheenSurface(handle.clone())))
            .id();
        app.update();
        app.update();
        let written = |app: &mut App| {
            app.world_mut()
                .resource_mut::<Messages<AssetEvent<SheenMaterial>>>()
                .drain()
                .filter(|e| matches!(e, AssetEvent::Modified { .. }))
                .count()
        };
        let _ = written(&mut app);
        app.update();
        app.update();
        assert_eq!(written(&mut app), 0, "a button at rest wrote its light");
        app.world_mut()
            .get_mut::<Feel>(face)
            .expect("a feel")
            .warmth = 0.5;
        app.update();
        assert!(
            written(&mut app) > 0,
            "the pointer's warmth reached the light"
        );
        let hover = app
            .world()
            .resource::<Assets<SheenMaterial>>()
            .get(&handle)
            .map(|m| m.params.hover);
        assert_eq!(hover, Some(0.5));
    }

    /// A rebuild that despawns a button in the frame the light is laid on it
    /// is no panic, and leaves no surface behind (the release blocker of
    /// 09.10.: a returning guest's preferences arrived a frame after the
    /// sign-in's rebuild, the lobby was drawn again, and the light's insert
    /// landed on a button the second rebuild had despawned).
    ///
    /// The race laid out: the rebuild's despawn is queued first, the light
    /// still sees the button, and both buffers are applied together in that
    /// order, as two unordered systems' are at one sync point.
    #[test]
    fn a_button_despawned_while_its_light_is_laid_is_no_panic() {
        #[derive(Component)]
        struct Tree;
        let rebuild = |mut commands: Commands, tree: Query<Entity, With<Tree>>| {
            for entity in &tree {
                commands.entity(entity).try_despawn();
            }
        };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<SheenMaterial>()
            .add_systems(Update, (rebuild, dress).chain_ignore_deferred());
        let root = app.world_mut().spawn((Tree, Node::default())).id();
        let face = app
            .world_mut()
            .spawn((
                Sheen,
                Feel::new(tokens::PRIMARY),
                Node::default(),
                ChildOf(root),
            ))
            .id();
        app.update();
        assert!(
            app.world().get_entity(face).is_err(),
            "the rebuild took the button"
        );
        let mut nodes = app.world_mut().query::<&Node>();
        assert_eq!(
            nodes.iter(app.world()).count(),
            0,
            "a surface was left standing without its button"
        );
        // And a button that lives is still dressed.
        let kept = app
            .world_mut()
            .spawn((Sheen, Feel::new(tokens::PRIMARY), Node::default()))
            .id();
        app.update();
        assert!(
            app.world().get::<SheenSurface>(kept).is_some(),
            "the light was not laid"
        );
        assert_eq!(
            app.world()
                .get::<Children>(kept)
                .map(bevy::ecs::relationship::RelationshipTarget::len),
            Some(1),
            "the surface stands inside its button"
        );
    }
}
