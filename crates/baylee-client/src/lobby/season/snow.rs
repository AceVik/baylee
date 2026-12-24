//! Snow, for as long as a tree stands in the tavern: from December to the days
//! after New Year.
//!
//! At the sign-in one is outdoors: it falls over the painting there, and lies
//! along the lower edge and on the panels. In the tavern one looks in from
//! outside: there is frost in the pane's corners with flakes before it, and what
//! is warm in the room keeps both off (`Room::warm`). None is before a face,
//! there or here (`Room::quiet`, `faces`). While the wish for the new year
//! is there, the pane is clear.
//!
//! It is always under every page: at the sign-in right over the painting, and
//! in the tavern among what is painted there, over the tree and under the words
//! on the table.

use super::tree::{Pictures, Tavern, Tree, after, lit};
use super::{Holidays, calm};
use crate::lobby::home::again::full;
use crate::lobby::scenery::Scenery;
use crate::quality::{self, FilmOnly, InUse};
use crate::vista::{FrontScene, VistaArt};
use baylee_client_core::lobby::home::Area;
use baylee_client_core::season::TURN;
use baylee_client_core::season::place::{QUIET, Room, bank, faces};
use baylee_client_kit::motion::ReduceMotion;
use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType};
use bevy::shader::ShaderRef;
use bevy::ui::{UiGlobalTransform, UiSystems};
use bevy::window::PrimaryWindow;

/// The frost on the pane before the tavern.
pub(super) const FROST: &str = "scenes/lobby/holiday/frost.webp";

/// What lies at the sign-in: the bank along the lower edge, and the cap a
/// panel has.
const LYING: &str = "scenes/lobby/holiday/snow.webp";

/// How long the snow at the sign-in takes to come, in seconds. It goes as
/// slowly as everything of a season does.
const COMES: f32 = 2.0;

/// How much of the flight into the lobby it is still seen in.
const FLIGHT: f32 = 0.35;

/// How long the pane takes to clear, and to freeze again.
const CLEARS: f32 = 3.0;

/// How many panels the shader can be told of. The sign-in has ten: the form,
/// the tagline, the notice, four links, the version, the information and the
/// call for support.
pub(super) const PANELS: usize = 14;

/// A panel of the sign-in that the snow knows of. None lies behind it, where
/// it would shine through the glass and take from the words there.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct Glass {
    /// The radius of its corners, in layout units.
    radius: f32,
    /// Whether snow lies on its upper edge.
    ledge: bool,
}

impl Glass {
    /// One with corners of this radius, on which snow lies.
    pub(crate) const fn ledge(radius: f32) -> Self {
        Self {
            radius,
            ledge: true,
        }
    }

    /// One too small for that, or with something right over it.
    pub(crate) const fn bare(radius: f32) -> Self {
        Self {
            radius,
            ledge: false,
        }
    }
}

/// What the shader reads (`snow.wesl`).
#[derive(Clone, Copy, PartialEq, ShaderType, Debug, Default)]
pub(super) struct SnowParams {
    pub(super) look: Vec4,
    pub(super) size: Vec4,
    warm: [Vec4; 3],
    pub(super) fades: Vec4,
    pub(super) quiet: [Vec4; QUIET],
    pub(super) panels: [Vec4; PANELS],
    rims: [Vec4; PANELS],
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct SnowMaterial {
    #[uniform(0)]
    pub(super) params: SnowParams,
    #[texture(1)]
    #[sampler(2)]
    picture: Handle<Image>,
}

impl UiMaterial for SnowMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/lobby/season/snow.wesl".into()
    }

    fn specialize(descriptor: &mut RenderPipelineDescriptor, _: UiMaterialKey<Self>) {
        lit(descriptor);
    }
}

/// The pane before one drawing of the tavern.
#[derive(Component)]
pub(super) struct Pane;

/// The snow at the sign-in.
#[derive(Component)]
pub(super) struct Outdoors;

/// How much snow there is at the sign-in, and what lies there.
#[derive(Resource, Default)]
pub(super) struct Falling {
    much: f32,
    /// How clear the pane before the tavern is where it could be frozen.
    clear: f32,
    pub(super) picture: Option<Handle<Image>>,
}

pub(super) fn install(app: &mut App) {
    embedded_asset!(app, "snow.wesl");
    app.add_plugins(UiMaterialPlugin::<SnowMaterial>::default());
    systems(app);
}

/// What needs no renderer.
pub(super) fn systems(app: &mut App) {
    app.init_resource::<Falling>().add_systems(
        PostUpdate,
        (
            (glaze, keep)
                .chain()
                .after(super::tree::dress)
                .before(UiSystems::Prepare),
            // It lies on what was laid out in this frame.
            fall.after(UiSystems::PostLayout),
        )
            .before(bevy::asset::AssetEventSystems)
            .run_if(in_state(crate::lobby::destination::LobbyShown)),
    );
}

/// How much there is to draw: 1 all of it and 0 less. It is none where the
/// player chose the least or the device is struggling: a layer over the whole
/// window is dear on a small graphics chip, however little is in it.
pub(super) fn detail(in_use: Option<&InUse>, film: Option<&FilmOnly>) -> Option<f32> {
    let least = in_use.is_some_and(|in_use| !in_use.0.effects.ambient_motion());
    (!least && !film.is_some_and(FilmOnly::on)).then(|| quality::ambient_detail(in_use))
}

/// Tells a material what it does not know yet.
fn tell(
    materials: &mut Assets<SnowMaterial>,
    handle: &MaterialNode<SnowMaterial>,
    params: &SnowParams,
) {
    if materials
        .get(&handle.0)
        .is_some_and(|m| m.params != *params)
        && let Some(mut material) = materials.get_mut(&handle.0)
    {
        material.params = *params;
    }
}

/// What the pane before this room is told. `much` is how much of it is there,
/// `moves` whether anything may, and `pixel` the size of a pixel.
fn pane(room: &Room, (much, moves): (f32, f32), pixel: f32, detail: f32) -> Option<SnowParams> {
    let (w, h) = room.window;
    let (frost, keeps_off) = room.frost();
    let mut params = SnowParams {
        look: Vec4::new(much, moves, detail, 0.0),
        size: Vec4::new(w / h, pixel / h, keeps_off, frost),
        ..default()
    };
    let rect = |at: Area| Vec4::new(at.x0, at.y0, at.x1, at.y1) / h;
    for (i, warm) in room.warm()?.into_iter().enumerate() {
        if let Some(warm) = warm {
            params.warm[i] = rect(warm.area);
            params.fades[i] = warm.fades / h;
        }
    }
    params.fades.w = room.passing();
    for (to, area) in params.quiet.iter_mut().zip(room.quiet()) {
        *to = rect(area);
    }
    Some(params)
}

/// Sets the pane before every drawing of the tavern.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn glaze(
    mut commands: Commands,
    time: Res<Time>,
    holidays: Option<Res<Holidays>>,
    tavern: Tavern,
    scenery: Res<Scenery>,
    pictures: Res<Pictures>,
    mut falling: ResMut<Falling>,
    (reduce, in_use): (Option<Res<ReduceMotion>>, Option<Res<InUse>>),
    film: Option<Res<FilmOnly>>,
    materials: Option<ResMut<Assets<SnowMaterial>>>,
    children: Query<&Children>,
    trees: Query<(), With<Tree>>,
    panes: Query<&MaterialNode<SnowMaterial>, With<Pane>>,
) {
    let (Some(holidays), Some(mut materials)) = (holidays, materials) else {
        return;
    };
    let still = calm(reduce.as_deref(), in_use.as_deref());
    let detail = detail(in_use.as_deref(), film.as_deref());
    // It clears for the fireworks and for the wish, which reaches the frosted
    // corner and is there without them too.
    let clears = detail.is_none() || holidays.show().is_some();
    let step = time.delta_secs() / CLEARS;
    let clear = match (clears, panes.is_empty()) {
        (true, true) => 1.0,
        (true, false) => (falling.clear + step).min(1.0),
        (false, _) => (falling.clear - step).max(0.0),
    };
    if falling.clear.to_bits() != clear.to_bits() {
        falling.clear = clear;
    }
    let much = holidays.shown.snow() * (1.0 - clear);
    if much <= 0.0 && panes.is_empty() {
        return;
    }
    let Some((stage, size, pixel)) = tavern.size() else {
        return;
    };
    let moves = f32::from(!still);
    let detail = detail.unwrap_or(0.0);
    for drawing in tavern.drawings(stage, scenery.shown()) {
        let siblings: &[Entity] = children.get(drawing.root).map_or(&[], |c| c);
        let hangs = siblings.iter().copied().find(|c| panes.contains(*c));
        let much = much * drawing.shown;
        let params = (much > 0.0 && size.0 > 0.0 && size.1 > 0.0)
            .then(|| {
                pane(
                    &tavern.room(size, drawing.view),
                    (much, moves),
                    pixel,
                    detail,
                )
            })
            .flatten();
        let (Some(params), Some(frost)) = (params, &pictures.frost) else {
            if let Some(hangs) = hangs {
                commands.entity(hangs).try_despawn();
            }
            continue;
        };
        if let Some(handle) = hangs.and_then(|pane| panes.get(pane).ok()) {
            tell(&mut materials, handle, &params);
            continue;
        }
        let picture = frost.clone();
        let material = MaterialNode(materials.add(SnowMaterial { params, picture }));
        let pane = commands
            .spawn((Pane, full(), material, Pickable::IGNORE))
            .id();
        let place = drawing
            .after
            .and_then(|film| after(film, siblings, |child| trees.contains(child)));
        if let Some((first, hung)) = place {
            commands
                .entity(drawing.root)
                .insert_children(first + hung, &[pane]);
        } else {
            // Over either tree there.
            commands.entity(pane).insert(ZIndex(3));
            commands.entity(drawing.root).add_child(pane);
        }
    }
}

/// What hangs in a drawing of the tavern.
type Hung = Or<(With<Tree>, With<Pane>)>;

/// Names what the clear view keeps of the season while all behind it is left
/// out.
fn keep(tavern: Tavern, mut scenery: ResMut<Scenery>, hung: Query<(Entity, &ChildOf), Hung>) {
    let kept: Vec<Entity> = hung
        .iter()
        .filter(|(_, hangs)| tavern.covers.contains(hangs.parent()))
        .map(|(one, _)| one)
        .collect();
    if scenery.season != kept {
        scenery.season = kept;
    }
}

/// A panel, and where it is.
type Panel<'a> = (
    &'a Glass,
    &'a ComputedNode,
    &'a UiGlobalTransform,
    &'a InheritedVisibility,
);

/// Lets it snow at the sign-in.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn fall(
    mut commands: Commands,
    time: Res<Time>,
    server: Option<Res<AssetServer>>,
    holidays: Option<Res<Holidays>>,
    (front, art): (Option<Res<FrontScene>>, Option<Res<VistaArt>>),
    (reduce, in_use): (Option<Res<ReduceMotion>>, Option<Res<InUse>>),
    film: Option<Res<FilmOnly>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    panels: Query<Panel>,
    materials: Option<ResMut<Assets<SnowMaterial>>>,
    mut standing: Query<(Entity, &MaterialNode<SnowMaterial>, &mut GlobalZIndex), With<Outdoors>>,
    images: Res<Assets<Image>>,
    mut falling: ResMut<Falling>,
) {
    let (Some(server), Some(holidays), Some(front), Some(mut materials), Ok(window)) =
        (server, holidays, front, materials, windows.single())
    else {
        return;
    };
    let still = calm(reduce.as_deref(), in_use.as_deref());
    let outdoors = front.shown || front.entering;
    // The painting flies and fades wherever the player did not ask for less
    // motion, and the snow with it.
    let less = ReduceMotion::on(reduce.as_deref());
    let detail = detail(in_use.as_deref(), film.as_deref());
    let snows = holidays.season.look.snows() && detail.is_some();
    // The painting comes first, and no snow falls where the player wants none
    // of it.
    let behind = in_use.as_deref().map_or(1.0, |q| q.0.backdrop.share());
    let painted = art.is_none_or(|art| art.ready(&server) != Ok(false)) && behind > 0.0;
    let Falling { much, picture, .. } = &mut *falling;
    if !outdoors || !snows && *much <= 0.0 {
        *picture = None;
    } else if painted && picture.is_none() {
        *picture = Some(server.load(LYING));
    }
    let come = picture.as_ref().is_some_and(|p| images.contains(p.id()));
    let (step, goal) = if snows {
        (time.delta_secs() / COMES, 1.0)
    } else {
        (time.delta_secs() / TURN, 0.0)
    };
    *much = if !come {
        0.0
    } else if less {
        goal
    } else {
        *much + (goal - *much).clamp(-step, step)
    };
    // In the flight through the gate it stays behind.
    let flies = front.entering && !less;
    let left = if front.entering {
        (1.0 - front.portal / FLIGHT).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let there = *much * behind * left;
    let (w, h) = (window.physical_width(), window.physical_height());
    let Some(picture) = picture.as_ref().filter(|_| there > 0.0 && w > 0 && h > 0) else {
        for (snow, ..) in &standing {
            commands.entity(snow).try_despawn();
        }
        return;
    };
    #[allow(clippy::cast_precision_loss)] // a window
    let (w, h) = (w as f32, h as f32);
    let mut params = SnowParams {
        look: Vec4::new(there, f32::from(!still), detail.unwrap_or(0.0), 1.0),
        size: Vec4::new(w / h, 1.0 / h, 0.0, bank(w / h)),
        ..default()
    };
    for (to, at) in params.quiet.iter_mut().zip(faces(w / h)) {
        *to = Vec4::new(at.x0, at.y0, at.x1, at.y1);
    }
    let seen = |panel: &Panel| panel.3.get() && panel.1.size().x > 0.0 && !front.entering;
    let ledges = panels.iter().filter(|panel| panel.0.ledge && seen(panel));
    let bare = panels.iter().filter(|panel| !panel.0.ledge && seen(panel));
    let rows = params.panels.iter_mut().zip(&mut params.rims);
    for ((to, rim), (glass, node, place, _)) in rows.zip(ledges.chain(bare)) {
        let size = node.size() / h;
        let radius = glass.radius / node.inverse_scale_factor().max(1e-3) / h;
        *to = (place.translation / h - size * 0.5)
            .extend(size.x)
            .extend(size.y);
        *rim = Vec4::new(radius, 0.0, 0.0, 0.0);
        params.fades.x += f32::from(glass.ledge);
        params.fades.y += 1.0;
    }
    // Right over the painting, which flies over the lobby.
    let layer = GlobalZIndex(if flies { 50 } else { -1 });
    if let Some((_, handle, mut over)) = standing.iter_mut().next() {
        over.set_if_neq(layer);
        tell(&mut materials, handle, &params);
        return;
    }
    let picture = picture.clone();
    commands.spawn((
        Outdoors,
        crate::lobby::shell::LobbyScreen,
        full(),
        MaterialNode(materials.add(SnowMaterial { params, picture })),
        layer,
        ZIndex(1),
        Pickable::IGNORE,
    ));
}
