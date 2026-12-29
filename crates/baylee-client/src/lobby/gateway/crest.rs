//! A gateway's crest on the screen: the shader that draws what
//! [`baylee_client_core::lobby::gateway_crest`] made of an address.

use baylee_client_core::lobby::gateway_crest::{Arms, Crest, METALS, TINCTURES, Tint};
use bevy::asset::embedded_asset;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// Baylee's mark, small enough to be read whole at a card's size.
const MARK: &str = "brand/baylee-window.png";
/// The rim of the round one it stands in.
const GOLD: Tint = METALS[0];

/// What the shader reads (`crest.wesl`).
#[derive(Clone, Copy, PartialEq, ShaderType, Debug, Default)]
struct CrestParams {
    shape: Vec4,
    low: Vec4,
    high: Vec4,
    metal: Vec4,
    how: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct CrestMaterial {
    #[uniform(0)]
    params: CrestParams,
    #[texture(1)]
    #[sampler(2)]
    picture: Option<Handle<Image>>,
}

impl UiMaterial for CrestMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/lobby/gateway/crest.wesl".into()
    }
}

/// A node that shows a crest, and whether it is shown grey: nobody is there.
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(in crate::lobby) struct Shown {
    pub(in crate::lobby) crest: Crest,
    pub(in crate::lobby) grey: bool,
}

/// The crest `shown`, `side` high and wide.
pub(super) fn crest(commands: &mut Commands, side: f32, shown: Shown) -> Entity {
    commands
        .spawn((
            shown,
            Node {
                width: px(side),
                height: px(side),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// Every crest drawn so far. The lobby stands its tree up anew at every
/// change, and the same gateway is the same material again.
#[derive(Resource, Default)]
struct Cut {
    crests: HashMap<Shown, Handle<CrestMaterial>>,
    /// Baylee's mark, read with the client: the first card that bears it
    /// would stand without a crest until it is.
    mark: Handle<Image>,
    /// How much of them is there: they go with the panel they stand on.
    there: f32,
}

pub(super) fn install(app: &mut App) {
    if !app.world().contains_resource::<AssetServer>() {
        return;
    }
    embedded_asset!(app, "crest.wesl");
    if app.get_sub_app(bevy::render::RenderApp).is_none() {
        return;
    }
    let mark = app.world().resource::<AssetServer>().load(MARK);
    app.add_plugins(UiMaterialPlugin::<CrestMaterial>::default())
        .insert_resource(Cut {
            there: 1.0,
            mark,
            ..default()
        })
        .add_systems(
            PostUpdate,
            (dress, fade)
                .chain()
                .before(bevy::ui::UiSystems::Prepare)
                .run_if(in_state(crate::lobby::destination::LobbyShown)),
        );
}

fn linear([r, g, b]: Tint) -> Vec4 {
    let colour = Color::srgb_u8(r, g, b).to_linear();
    Vec4::new(colour.red, colour.green, colour.blue, 1.0)
}

impl CrestParams {
    fn of(shown: Shown, there: f32) -> Self {
        let how = Vec4::new(f32::from(u8::from(shown.grey)), there, 0.0, 0.0);
        match shown.crest {
            Crest::Baylee => Self {
                shape: Vec4::W,
                metal: linear(GOLD),
                how,
                ..default()
            },
            Crest::Arms(Arms {
                shield,
                field,
                charge,
                tincture,
                metal,
            }) => {
                let [low, high] = TINCTURES[usize::from(tincture)];
                Self {
                    shape: Vec4::new(f32::from(shield), f32::from(field), f32::from(charge), 0.0),
                    low: linear(low),
                    high: linear(high),
                    metal: linear(METALS[usize::from(metal)]),
                    how,
                }
            }
        }
    }
}

/// Gives every crest that stands without one its material.
#[allow(clippy::type_complexity)] // one question
fn dress(
    mut commands: Commands,
    bare: Query<(Entity, &Shown), Without<MaterialNode<CrestMaterial>>>,
    mut cut: ResMut<Cut>,
    mut materials: ResMut<Assets<CrestMaterial>>,
) {
    for (entity, shown) in &bare {
        let there = cut.there;
        let mark = &cut.mark.clone();
        let handle = cut
            .crests
            .entry(*shown)
            .or_insert_with(|| {
                materials.add(CrestMaterial {
                    params: CrestParams::of(*shown, there),
                    picture: (shown.crest == Crest::Baylee).then(|| mark.clone()),
                })
            })
            .clone();
        commands.entity(entity).try_insert(MaterialNode(handle));
    }
}

/// The crests fade with the panel they stand on, on its way through the door.
fn fade(
    motion: Res<crate::lobby::front::FrontMotion>,
    mut cut: ResMut<Cut>,
    mut materials: ResMut<Assets<CrestMaterial>>,
) {
    let there = motion.gateways_there();
    if (cut.there - there).abs() < 1e-4 {
        return;
    }
    cut.there = there;
    for handle in cut.crests.values() {
        if let Some(mut material) = materials.get_mut(handle) {
            material.params.how.y = there;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shader compiles against the interface Bevy gives it.
    #[test]
    fn the_shader_is_read() {
        let prelude = "struct UiVertexOutput {\n    \
            @location(0) uv: vec2<f32>,\n    \
            @location(1) border_widths: vec4<f32>,\n    \
            @location(2) border_radius: vec4<f32>,\n    \
            @location(3) @interpolate(flat) size: vec2<f32>,\n    \
            @builtin(position) position: vec4<f32>,\n}\n";
        crate::cardmat::testing::check_wgsl(include_str!("crest.wesl"), prelude);
    }
}
