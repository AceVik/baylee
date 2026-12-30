//! The things on the round table as they lift off it: one node over the
//! painting's lower third, drawn while something moves or shows its news,
//! and the words that ride along on the plates and pages.
//!
//! What moves how far is [`Stir`]'s, in the core. The shader takes every
//! colour from the painting itself (`table.wesl`), so a thing that lies still
//! here is the painting to the last pixel.

use super::Home;
use super::light::Heat;
use super::scene::{HomeParams, LIGHTS, PLATES, Pictures, Stage};
use crate::sizes::Sizes;
use baylee_client_core::lobby::home::{
    Fit, Layer, Look, MASTER, Plane, STRIP, Stir, Thing, View, wave,
};
use baylee_client_kit::motion::ReduceMotion;
use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

const LAYERS: usize = Layer::ALL.len();

/// How many frames the node is drawn with nothing in it once its pictures are
/// read: the first touch must not wait for a pipeline or an upload.
const WARM: u8 = 30;

/// A layer as the shader reads it (`table.wesl`).
#[derive(Clone, Copy, PartialEq, ShaderType, Debug, Default)]
struct LayerParams {
    back: Vec4,
    foot: Vec4,
    area: Vec4,
    shape: Vec4,
    shadow: Vec4,
    shine: Vec4,
    metal: Vec4,
    mood: Vec4,
    news: Vec4,
}

impl LayerParams {
    /// A layer that looks like this, the `turn`th to show its news.
    fn of(layer: Layer, look: &Look, turn: f32) -> Self {
        let four = |(a, b, c, d): (f32, f32, f32, f32)| Vec4::new(a, b, c, d);
        let [[xx, xy], [yx, yy]] = look.pose.back();
        let (u, v) = layer.in_the_atlas();
        Self {
            back: Vec4::new(xx, xy, yx, yy),
            foot: Vec4::new(
                look.pose.foot.0,
                look.pose.foot.1,
                look.pose.shift.0,
                look.pose.shift.1,
            ),
            area: four(layer.area()),
            shape: Vec4::new(u, v, look.over, look.there),
            shadow: Vec4::new(look.shadow.0, look.shadow.1, look.soft, look.dark),
            shine: Vec4::new(look.runs.0, look.runs.1, look.stands.0, look.stands.1),
            metal: four(layer.metal()),
            mood: Vec4::new(look.grey, look.outline, look.ripple.0, look.ripple.1),
            news: Vec4::new(look.fresh, turn, 0.0, 0.0),
        }
    }
}

/// What the shader reads (`table.wesl`).
#[derive(Clone, Copy, PartialEq, ShaderType, Debug, Default)]
struct TableParams {
    master: Vec4,
    strip: Vec4,
    look: Vec4,
    shapes: [Vec4; LIGHTS],
    powers: [Vec4; LIGHTS],
    since: Vec4,
    plates: [Vec4; PLATES],
    turns: [Vec4; PLATES],
    band: Vec4,
    ribbon: Vec4,
    layers: [LayerParams; LAYERS],
}

/// The things that moved, as one picture over the painting.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct TableMaterial {
    #[uniform(0)]
    params: TableParams,
    #[texture(1)]
    #[sampler(2)]
    master: Handle<Image>,
    #[texture(3)]
    lit: Handle<Image>,
    #[texture(4)]
    bare: Handle<Image>,
    #[texture(5)]
    shapes: Handle<Image>,
    #[texture(6)]
    soft: Handle<Image>,
}

impl UiMaterial for TableMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/lobby/home/table.wesl".into()
    }
}

/// The node the things are drawn in.
#[derive(Component)]
pub(super) struct Lifted;

/// Draws every thing as a layer of its own though it rests: what a layer
/// costs, and whether it is the painting, is read against it in one run
/// (`/hide {"what":"rest"}`).
#[derive(Resource, Default)]
pub(crate) struct Restless;

/// The table without its things, and their shapes, once asked for.
#[derive(Resource, Default)]
pub(super) struct Cut {
    handles: Option<[Handle<Image>; 2]>,
    warm: u8,
}

pub(super) fn install(app: &mut App) {
    if !app.world().contains_resource::<AssetServer>() {
        return;
    }
    embedded_asset!(app, "table.wesl");
    crate::sizes::install(app);
    app.init_resource::<Cut>();
    if crate::quality::MOBILE {
        super::scene::rest_at_a_table::<Cut>(app);
    }
    if app.get_sub_app(bevy::render::RenderApp).is_none() {
        return;
    }
    app.add_plugins(UiMaterialPlugin::<TableMaterial>::default())
        .add_systems(
            Update,
            (lay, draw)
                .chain()
                .after(super::scene::paint)
                .run_if(in_state(crate::lobby::destination::LobbyShown)),
        );
}

/// Reads the shapes once the painting they are cut from is drawn, and lays
/// the node over it.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn lay(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut sizes: ResMut<Sizes>,
    pictures: Res<Pictures>,
    mut cut: ResMut<Cut>,
    materials: Option<ResMut<Assets<TableMaterial>>>,
    stages: Query<Entity, With<Stage>>,
    standing: Query<(), With<Lifted>>,
) {
    let (Some([master, lit, ..]), Some(mut materials)) = (pictures.of(View::Home), materials)
    else {
        return;
    };
    let [bare, soft] = cut.handles.get_or_insert_with(|| {
        [
            sizes.colours(&server, "scenes/lobby/table-plate.webp"),
            sizes.numbers(&server, "scenes/lobby/things-soft.webp"),
        ]
    });
    if !standing.is_empty() {
        return;
    }
    for stage in &stages {
        let table = commands
            .spawn((
                Lifted,
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
                Visibility::Hidden,
                MaterialNode(materials.add(TableMaterial {
                    params: TableParams::default(),
                    master: master.clone(),
                    lit: lit.clone(),
                    bare: bare.clone(),
                    shapes: pictures.shapes().clone(),
                    soft: soft.clone(),
                })),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(stage).add_child(table);
    }
}

/// Hands the shader what moved, and hides the node while nothing does.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // a Bevy system: every one is an injection
fn draw(
    server: Res<AssetServer>,
    sizes: Res<Sizes>,
    home: Res<Home>,
    heat: Res<Heat>,
    reduce: Option<Res<ReduceMotion>>,
    restless: Option<Res<Restless>>,
    mut cut: ResMut<Cut>,
    pictures: Query<
        (
            &super::scene::Picture,
            &ComputedNode,
            &Visibility,
            &MaterialNode<super::scene::HomeMaterial>,
        ),
        Without<Lifted>,
    >,
    paintings: Option<Res<Assets<super::scene::HomeMaterial>>>,
    materials: Option<ResMut<Assets<TableMaterial>>>,
    mut nodes: Query<(&mut Node, &mut Visibility, &MaterialNode<TableMaterial>), With<Lifted>>,
) {
    let (Some(fit), Some(paintings), Some(mut materials)) = (home.fit, paintings, materials) else {
        for (_, mut shown, _) in &mut nodes {
            shown.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let Some((_, size, there, painting)) = pictures.iter().find(|(p, ..)| p.0 == View::Home) else {
        return;
    };
    let read = cut
        .handles
        .as_ref()
        .is_some_and(|all| all.iter().all(|h| sizes.are_there(&server, h)));
    let seen = read && *there != Visibility::Hidden && size.size().y > 0.0;
    let layers = Layer::ALL.map(|layer| {
        let mut look = heat.stir(layer).look(layer);
        if restless.is_some() {
            look.over = 1.0;
        }
        (layer, look)
    });
    let warming = seen && cut.warm < WARM;
    if warming {
        cut.warm += 1;
    }
    let wanted = seen && (warming || layers.iter().any(|(_, look)| look.over > 0.0));
    for (mut node, mut shown, handle) in &mut nodes {
        shown.set_if_neq(if wanted {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !wanted {
            continue;
        }
        let Some(painting) = paintings.get(&painting.0) else {
            continue;
        };
        // The quad begins on a whole pixel of the screen, so that its
        // picture and the one below are read at the same points.
        let sharp = size.size().y / fit.window.1;
        let top = (fit.point((0.0, STRIP.0 / MASTER.1 * 100.0)).1 * sharp).floor() / sharp;
        let place = Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(top),
            bottom: px(0),
            ..default()
        };
        if *node != place {
            *node = place;
        }
        let moves = !ReduceMotion::on(reduce.as_deref());
        let next = params(&fit, top, size.size().y, &painting.params, moves, &layers);
        if materials.get(&handle.0).is_some_and(|m| m.params != next)
            && let Some(mut material) = materials.get_mut(&handle.0)
        {
            material.params = next;
        }
    }
}

/// Everything the shader reads, for a quad that begins at `top`.
fn params(
    fit: &Fit,
    top: f32,
    high: f32,
    painting: &HomeParams,
    moves: bool,
    layers: &[(Layer, Look); LAYERS],
) -> TableParams {
    let (w, h) = (fit.window.0, fit.window.1 - top);
    let mut each = [LayerParams::default(); LAYERS];
    // Each thing's news runs over it at a moment of its own.
    let turns = [0.0, 0.42, 0.0, 0.0, 0.66, 0.5, 0.25];
    for (((layer, look), to), turn) in layers.iter().zip(&mut each).zip(turns) {
        *to = LayerParams::of(*layer, look, turn);
    }
    TableParams {
        master: Vec4::new(
            fit.master.x0 / w,
            (fit.master.y0 - top) / h,
            fit.master.width() / w,
            fit.master.height() / h,
        ),
        strip: Vec4::new(STRIP.0, STRIP.1, MASTER.1 / high, 0.0),
        look: Vec4::new(
            painting.look.x,
            f32::from(u8::from(moves)),
            painting.since.y,
            painting.band.z,
        ),
        shapes: painting.shapes,
        powers: painting.powers,
        since: painting.since,
        plates: painting.plates,
        turns: painting.turns,
        band: painting.band,
        ribbon: painting.ribbon,
        layers: each,
    }
}

/// Words that lie on a thing and move with it: the node that carries them,
/// as it lies at rest.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Rides {
    pub(super) layer: Layer,
    /// Its middle, in the master's pixels.
    pub(super) middle: (f32, f32),
    /// How it lies, by rows.
    pub(super) rows: [[f32; 2]; 2],
    /// How many times larger it is laid out than it is drawn.
    pub(super) sharp: f32,
    /// The node inside it, which holds the other half of the turn.
    pub(super) inner: Entity,
}

impl Rides {
    /// The two nodes' transforms on a thing that looks like this, with `u`
    /// layout pixels to one of the master's.
    fn at(&self, look: &Look, u: f32) -> (UiTransform, UiTransform) {
        // Its own lie on the thing first, and then the thing's movement.
        let (moved, lies) = (look.pose.rows, self.rows);
        let both = |row: usize, column: usize| {
            moved[row][0] * lies[0][column] + moved[row][1] * lies[1][column]
        };
        let plane = Plane::of([[both(0, 0), both(0, 1)], [both(1, 0), both(1, 1)]]);
        let to = look.pose.point(self.middle);
        let (left, _, wide, _) = self.layer.area();
        let lifted = wave(look.ripple, (self.middle.0 - left) / wide);
        (
            UiTransform {
                translation: Val2::px(
                    (to.0 - self.middle.0) * u,
                    (to.1 - self.middle.1 - lifted) * u,
                ),
                rotation: Rot2::radians(plane.outer),
                scale: Vec2::new(plane.stretch.0, plane.stretch.1) / self.sharp,
            },
            UiTransform::from_rotation(Rot2::radians(plane.inner)),
        )
    }
}

/// Moves the words with what they lie on.
pub(super) fn carry(
    home: Res<Home>,
    heat: Res<Heat>,
    riders: Query<(Entity, &Rides)>,
    mut nodes: Query<&mut UiTransform>,
) {
    let Some(fit) = home.fit else {
        return;
    };
    let u = fit.master.width() / MASTER.0;
    for (outer, rides) in &riders {
        let (around, within) = rides.at(&heat.stir(rides.layer).look(rides.layer), u);
        for (node, next) in [(outer, around), (rides.inner, within)] {
            if let Ok(mut now) = nodes.get_mut(node) {
                now.set_if_neq(next);
            }
        }
    }
}

/// What a thing's stir is asked as.
impl Heat {
    /// How the thing a layer belongs to moves.
    pub(super) fn stir(&self, layer: Layer) -> &Stir {
        self.stir_of(Thing::Place(layer.place()))
    }
}
