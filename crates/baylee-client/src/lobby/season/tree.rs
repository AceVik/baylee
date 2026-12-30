//! The tree in every drawing of the tavern: the stage's own, the second
//! drawings of a passage from one page to another, and the clear view.
//!
//! One node for each look that is there, as large as the tree and its glow.
//! While one look passes into the next the coming tree is drawn over the
//! going one, which stays whole behind it: two trees of one outline then
//! dissolve into each other and are never seen through.

use super::{Holidays, calm};
use crate::lobby::home::again::Again;
use crate::lobby::home::scene::{Reel, Stage};
use crate::lobby::home::{Heat, Home};
use crate::lobby::scenery::{Cover, Scenery};
use crate::quality::{FilmOnly, InUse};
use crate::sizes::Sizes;
use crate::vista::{FrontScene, Vista};
use baylee_client_core::lobby::home::{Area, MASTER, View};
use baylee_client_core::season::lights::{CELLS, EACH, Kind, LIGHTS, Light, Lights};
use baylee_client_core::season::place::{BRANCHES, Room, TREE};
use baylee_client_core::season::{Look, Shown};
use baylee_client_kit::motion::ReduceMotion;
use bevy::asset::{LoadState, embedded_asset};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendState, RenderPipelineDescriptor, ShaderType,
};
use bevy::shader::ShaderRef;

/// The looks that have a tree, the later one over the earlier.
const TREES: [Look; 2] = [Look::Christmas, Look::NewYear];

/// The lights on each, as the painting's makers measured them: on the tree, and
/// on the branches a small window has of it.
const TABLES: [[&str; 2]; 2] = [
    [
        include_str!("../../../../../art/baylee/lobby/holiday/christmas.json"),
        include_str!("../../../../../art/baylee/lobby/holiday/new-year.json"),
    ],
    [
        include_str!("../../../../../art/baylee/lobby/holiday/christmas-branches.json"),
        include_str!("../../../../../art/baylee/lobby/holiday/new-year-branches.json"),
    ],
];

/// The painting of each.
const PICTURES: [[&str; 2]; 2] = [
    [
        "scenes/lobby/holiday/christmas.webp",
        "scenes/lobby/holiday/new-year.webp",
    ],
    [
        "scenes/lobby/holiday/christmas-branches.webp",
        "scenes/lobby/holiday/new-year-branches.webp",
    ],
];

/// What glimmers on the tree of December and on its branches: numbers and no
/// colours, which `tree.wesl` reads.
const GLIMMER: [&str; 2] = [
    "scenes/lobby/holiday/christmas-glimmer.webp",
    "scenes/lobby/holiday/christmas-branches-glimmer.webp",
];

/// The shadow and the glow either has about it.
const HALO: &str = "scenes/lobby/holiday/around.png";

/// What stands before the tree in the home and at the close table, and where
/// each mask lies in the master's pixels.
const FRONTS: [(&str, Area); 2] = [
    (
        "scenes/lobby/holiday/front-home.png",
        Area::of(0.0, 768.0, 1224.0, 1536.0),
    ),
    (
        "scenes/lobby/holiday/front-close.png",
        Area::of(-432.0, 0.0, 1104.0, 1536.0),
    ),
];

/// Where the shadow and the glow lie about the tree, as shares of its box
/// (`art/baylee/lobby/README.md`: 1325 x 1697 about 663 x 1381 at 331, 230).
const AROUND: Area = Area::of(-0.4992, -0.1665, 1.4992, 1.0623);

/// A place no pixel lies in.
const NOWHERE: Vec4 = Vec4::new(-1e5, -1e5, 1.0, 1.0);

/// How far apart the tree's four taps are at the close table, in pixels of its
/// picture.
const SOFT: f32 = 3.0;

/// How many seconds before a look begins its pictures are read.
const AHEAD: f64 = 900.0;

/// What the shader reads (`tree.wesl`).
#[derive(Clone, Copy, PartialEq, ShaderType, Debug)]
pub(super) struct TreeParams {
    node: Vec4,
    tree: Vec4,
    front: Vec4,
    around: Vec4,
    pub(super) look: Vec4,
    pub(super) glimmer: Vec4,
    lights: [Vec4; LIGHTS],
    colours: [Vec4; LIGHTS],
    cells: [UVec4; CELLS.0 * CELLS.1],
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct TreeMaterial {
    #[uniform(0)]
    pub(super) params: TreeParams,
    #[texture(1)]
    #[sampler(2)]
    tree: Handle<Image>,
    #[texture(3)]
    around: Handle<Image>,
    #[texture(4)]
    front: Handle<Image>,
    /// The tree of January has none and glimmers less.
    #[texture(5)]
    glimmer: Option<Handle<Image>>,
}

impl UiMaterial for TreeMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/lobby/season/tree.wesl".into()
    }

    fn specialize(descriptor: &mut RenderPipelineDescriptor, _: UiMaterialKey<Self>) {
        lit(descriptor);
    }
}

/// The colour carries its alpha already: one quad covers and adds light.
pub(super) fn lit(descriptor: &mut RenderPipelineDescriptor) {
    let targets = descriptor.fragment.iter_mut().flat_map(|f| &mut f.targets);
    for target in targets.flatten() {
        target.blend = Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
    }
}

/// The node of one look's tree in one drawing.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(super) struct Tree(pub(super) Look);

/// The pictures of the looks whose time is near.
#[derive(Resource, Default)]
pub(super) struct Pictures {
    trees: [Option<Handle<Image>>; 2],
    /// Whether they are those of the branches.
    branches: bool,
    /// What glimmers on the tree of December.
    glimmer: Option<Handle<Image>>,
    /// The frost on the pane, which either tree has before it.
    pub(super) frost: Option<Handle<Image>>,
    /// What both share: the masks of [`FRONTS`] and [`HALO`].
    shared: Option<[Handle<Image>; 3]>,
    /// The countdown's frame. It is read ahead like the trees, because an image
    /// still being read is drawn as a card on its way (`card_loading`).
    frame: Option<Handle<Image>>,
}

impl Pictures {
    /// The picture whose alpha is the outline of what stands there now.
    pub(super) fn outline(&self, branches: bool) -> Option<Handle<Image>> {
        let [christmas, new_year] = &self.trees;
        new_year
            .as_ref()
            .or(christmas.as_ref())
            .filter(|_| self.branches == branches)
            .cloned()
    }
}

/// The lights of [`TABLES`], ready for the shader.
#[derive(Resource)]
pub(super) struct Shining([[TreeParams; 2]; 2]);

impl Default for Shining {
    fn default() -> Self {
        let read = |tables: [&str; 2], (wide, high): (f32, f32)| {
            let [christmas, new_year] =
                tables.map(|table| Lights::read(table, wide / high).unwrap_or_else(none));
            [shining(&christmas, 1.0), shining(&new_year, 0.0)]
        };
        Self([read(TABLES[0], TREE), read(TABLES[1], BRANCHES)])
    }
}

/// No light at all: what a broken table gives. The tests read both.
fn none() -> Lights {
    Lights {
        all: Vec::new(),
        cells: [[u8::MAX; EACH]; CELLS.0 * CELLS.1],
    }
}

/// What the shader is told of these lights, on a tree that glimmers this much.
fn shining(lights: &Lights, glimmers: f32) -> TreeParams {
    let flashes = |light: &Light| light.kind == Kind::Spark;
    let first = lights.all.iter().position(flashes).unwrap_or_default();
    let count = lights.all.iter().filter(|light| flashes(light)).count();
    #[allow(clippy::cast_precision_loss)] // LIGHTS at most
    let glimmer = Vec4::new(glimmers, 0.0, first as f32, count as f32);
    let mut params = TreeParams {
        node: Vec4::ZERO,
        tree: Vec4::ZERO,
        front: Vec4::ZERO,
        around: Vec4::ZERO,
        look: Vec4::ZERO,
        glimmer,
        lights: [Vec4::ZERO; LIGHTS],
        colours: [Vec4::ZERO; LIGHTS],
        cells: [UVec4::ZERO; CELLS.0 * CELLS.1],
    };
    let rows = params.lights.iter_mut().zip(&mut params.colours);
    for (light, (at, colour)) in lights.all.iter().zip(rows) {
        let kind = match light.kind {
            Kind::Candle => 0.0,
            Kind::Ball => 1.0,
            Kind::Lamp => 2.0,
            Kind::Star => 3.0,
            Kind::Spark => 4.0,
        };
        let phase = light.phase.rem_euclid(1.0).min(0.999);
        *at = Vec4::new(light.at.0, light.at.1, light.size, kind + phase);
        *colour = Vec3::from(light.colour).extend(0.0);
    }
    let bytes: Vec<u8> = lights.cells.iter().flatten().copied().collect();
    for (cells, four) in params.cells.iter_mut().zip(bytes.as_chunks::<16>().0) {
        let word = |i: usize| u32::from_le_bytes([four[i], four[i + 1], four[i + 2], four[i + 3]]);
        *cells = UVec4::new(word(0), word(4), word(8), word(12));
    }
    params
}

pub(super) fn install(app: &mut App) {
    embedded_asset!(app, "tree.wesl");
    app.add_plugins(UiMaterialPlugin::<TreeMaterial>::default());
    systems(app);
    if crate::quality::MOBILE {
        crate::lobby::home::scene::rest_at_a_table::<Pictures>(app);
    }
}

/// What needs no renderer.
pub(super) fn systems(app: &mut App) {
    crate::sizes::install(app);
    app.init_resource::<Pictures>()
        .init_resource::<Shining>()
        .add_systems(PreUpdate, ask.after(super::tell))
        .add_systems(
            PostUpdate,
            dress
                .after(crate::lobby::home::scene::DrawnAgain)
                .after(crate::lobby::scenery::Painted)
                .before(bevy::ui::UiSystems::Prepare)
                .before(bevy::asset::AssetEventSystems)
                .run_if(in_state(crate::lobby::destination::LobbyShown)),
        );
}

/// Reads a look's pictures shortly before they are wanted, and gives them
/// back when the look is over.
fn ask(
    server: Res<AssetServer>,
    mut sizes: ResMut<Sizes>,
    front: Option<Res<crate::vista::VistaArt>>,
    holidays: Option<ResMut<Holidays>>,
    home: Option<Res<Home>>,
    mut pictures: ResMut<Pictures>,
) {
    let Some(mut holidays) = holidays else {
        return;
    };
    // The front door's own pictures come first.
    if front.is_some_and(|art| art.ready(&server) == Ok(false)) {
        return;
    }
    let branches = home.is_none_or(|home| home.fit.is_none());
    if pictures.branches != branches {
        pictures.branches = branches;
        pictures.trees = [None, None];
        pictures.glimmer = None;
    }
    let mut any = false;
    let mut december = false;
    let paths = PICTURES[usize::from(branches)];
    for (look, (tree, path)) in TREES.into_iter().zip(pictures.trees.iter_mut().zip(paths)) {
        let season = &holidays.season;
        let near = season.look == look || season.next.1 == look && season.next.0 < AHEAD;
        let wanted = near || holidays.shown.much(look) > 0.0;
        any |= wanted;
        december |= wanted && look == Look::Christmas;
        if !wanted {
            *tree = None;
        } else if tree.is_none() {
            *tree = Some(sizes.colours(&server, path));
        }
    }
    if !december {
        pictures.glimmer = None;
    } else if pictures.glimmer.is_none() {
        let path = GLIMMER[usize::from(branches)];
        pictures.glimmer = Some(sizes.numbers(&server, path));
    }
    if !any {
        pictures.frost = None;
    } else if pictures.frost.is_none() {
        pictures.frost = Some(server.load(super::snow::FROST));
    }
    if any && pictures.shared.is_none() {
        pictures.shared = Some([FRONTS[0].0, FRONTS[1].0, HALO].map(|path| server.load(path)));
        pictures.frame = Some(server.load(super::words::FRAME));
    } else if !any {
        pictures.shared = None;
        pictures.frame = None;
    }
    let frame = pictures.frame.as_ref();
    let frame = frame.is_some_and(|frame| server.is_loaded(frame.id()));
    if holidays.frame != frame {
        holidays.frame = frame;
    }
    // One that cannot be read is not waited for: the season then turns
    // without it.
    let come = |handle: &Handle<Image>| {
        sizes.are_there(&server, handle)
            || matches!(server.load_state(handle.id()), LoadState::Failed(_))
    };
    let shared = pictures.shared.iter().flatten().all(come);
    for (look, tree) in TREES.into_iter().zip(&pictures.trees) {
        let glimmer = pictures.glimmer.iter().filter(|_| look == Look::Christmas);
        let more = glimmer.chain(&pictures.frost).all(come);
        let ready = shared && more && tree.as_ref().is_some_and(come);
        if holidays.ready[look.index()] != ready {
            holidays.ready[look.index()] = ready;
        }
    }
}

/// How much of each tree is drawn, so that together they are as much there as
/// both looks are. The two trees have one outline, and the going one stays
/// whole behind the coming one; the branches have not, and the going ones are
/// away before the coming ones are whole.
fn shares(shown: &Shown, branches: bool) -> [f32; 2] {
    let (under, over) = (shown.much(TREES[0]), shown.much(TREES[1]));
    let left = 1.0 - over;
    let under = (under / left.max(1e-4)).min(1.0);
    let goes = if branches { (left * 2.0).min(1.0) } else { 1.0 };
    [under * goes, over]
}

fn rect(area: Area) -> Vec4 {
    Vec4::new(area.x0, area.y0, area.width(), area.height())
}

/// A part of the tree's box.
fn part(tree: Area, share: Area) -> Area {
    let (w, h) = (tree.width(), tree.height());
    Area::of(
        tree.x0 + share.x0 * w,
        tree.y0 + share.y0 * h,
        tree.x0 + share.x1 * w,
        tree.y0 + share.y1 * h,
    )
}

/// One drawing of the tavern: its root, how much of it is there, which
/// painting it shows, and the child the trees come after.
pub(super) struct Drawing {
    pub(super) root: Entity,
    pub(super) shown: f32,
    pub(super) view: View,
    pub(super) after: Option<Entity>,
}

/// The tavern as it is drawn now: the stage and every second drawing of it.
#[derive(SystemParam)]
pub(super) struct Tavern<'w, 's> {
    home: Res<'w, Home>,
    heat: Res<'w, Heat>,
    front: Res<'w, FrontScene>,
    stage: Query<'w, 's, (Entity, &'static ComputedNode), With<Stage>>,
    reels: Query<'w, 's, Entity, With<Reel>>,
    agains: Query<'w, 's, (Entity, &'static Again)>,
    pub(super) covers: Query<'w, 's, (Entity, Option<&'static Vista>), With<Cover>>,
}

impl Tavern<'_, '_> {
    /// The stage, its size in layout units, and the size of a pixel in them.
    pub(super) fn size(&self) -> Option<(Entity, (f32, f32), f32)> {
        let (stage, computed) = self.stage.single().ok()?;
        let pixel = computed.inverse_scale_factor().max(1e-3);
        Some((stage, (computed.size() * pixel).into(), pixel))
    }

    /// The room a drawing of this size with this painting is.
    pub(super) fn room(&self, window: (f32, f32), view: View) -> Room {
        let fit = self.home.fit;
        Room {
            window,
            fit,
            view,
            top: fit.map_or(super::TOP, |fit| fit.beam),
        }
    }

    /// All of them; `clear` is how much of the clear view is there.
    pub(super) fn drawings(&self, stage: Entity, clear: f32) -> Vec<Drawing> {
        let behind = !self.front.shown || self.front.entering;
        let mut drawings = vec![Drawing {
            root: stage,
            shown: if behind {
                self.heat.over_the_page().unwrap_or(1.0)
            } else {
                0.0
            },
            view: self.heat.drawn(),
            after: self.reels.iter().next(),
        }];
        drawings.extend(self.agains.iter().map(|(root, again)| Drawing {
            root,
            shown: again.shown,
            view: again.view.unwrap_or_else(|| self.heat.drawn()),
            after: None,
        }));
        // Over the home the clear view is a second drawing like the others.
        let films = self
            .covers
            .iter()
            .filter(|(_, film)| *film == Some(&Vista::Interior));
        drawings.extend(films.map(|(root, _)| Drawing {
            root,
            shown: clear,
            view: View::Home,
            after: None,
        }));
        drawings
    }
}

/// The part of the window a tree and its glow need, and what its shader is
/// told. `share` is how much of it is there, `glitters` whether the painted
/// highlights do, `pixel` the size of a pixel of the window, and `picture` the
/// size of its picture once that is read.
fn painted(
    tree: Area,
    room: &Room,
    lights: &TreeParams,
    (share, moves, glitters): (f32, f32, bool),
    pixel: f32,
    picture: Option<Vec2>,
) -> (Area, TreeParams) {
    // The branches are before the room and leave nothing on it but the halos
    // of their candles.
    let glow = if room.branches() {
        part(tree, Area::of(-0.2, -0.2, 1.2, 1.0))
    } else {
        part(tree, AROUND)
    };
    let node = Area::of(
        glow.x0.min(tree.x0).max(0.0).floor(),
        glow.y0.min(tree.y0).max(0.0).floor(),
        glow.x1.max(tree.x1).min(room.window.0).ceil(),
        glow.y1.max(tree.y1).min(room.window.1).ceil(),
    );
    let texel = picture.map_or(Vec2::ZERO, |picture| {
        let pixels = Vec2::new(tree.width(), tree.height()) / pixel;
        let covers = picture / pixels.max(Vec2::ONE);
        let covers = (covers.max(Vec2::ONE) - Vec2::ONE).min(Vec2::splat(4.0));
        // The room behind the close table is out of focus.
        let soft = if room.view == View::Close { SOFT } else { 0.0 };
        covers.max(Vec2::splat(soft)) / picture.max(Vec2::ONE)
    });
    let before = match room.view {
        View::Home => Some(FRONTS[0].1),
        View::Close => Some(FRONTS[1].1),
        View::Book => None,
    };
    let front = room.fit.zip(before).map_or(Vec4::ZERO, |(fit, at)| {
        rect(fit.area(Area::of(
            at.x0 / MASTER.0 * 100.0,
            at.y0 / MASTER.1 * 100.0,
            at.x1 / MASTER.0 * 100.0,
            at.y1 / MASTER.1 * 100.0,
        )))
    });
    let params = TreeParams {
        node: rect(node),
        tree: rect(tree),
        front,
        around: if room.branches() { NOWHERE } else { rect(glow) },
        look: Vec4::new(share, moves, texel.x, texel.y),
        glimmer: lights.glimmer.with_y(f32::from(glitters)),
        ..*lights
    };
    (node, params)
}

/// A tree's node, laid out.
fn laid(at: Area) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(at.x0),
        top: px(at.y0),
        width: px(at.width()),
        height: px(at.height()),
        ..default()
    }
}

/// The place right over the film among a drawing's children, and how many trees
/// are there already: the later look comes over the earlier.
pub(super) fn after(
    film: Entity,
    children: &[Entity],
    tree: impl Fn(Entity) -> bool,
) -> Option<(usize, usize)> {
    let first = children.iter().position(|child| *child == film)? + 1;
    let trees = children[first..].iter().take_while(|child| tree(**child));
    Some((first, trees.count()))
}

/// Hangs a tree into a drawing, at this place among its children, or over what
/// is drawn anew there, the later look over the earlier.
fn hang(
    commands: &mut Commands,
    drawing: Entity,
    place: Option<usize>,
    look: usize,
    tree: impl Bundle,
) {
    let tree = commands.spawn(tree).id();
    if let Some(place) = place {
        commands.entity(drawing).insert_children(place, &[tree]);
    } else {
        #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)] // 0 or 1
        commands.entity(tree).insert(ZIndex(1 + look as i32));
        commands.entity(drawing).add_child(tree);
    }
}

/// Hangs the trees that are there into every drawing of the tavern.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn dress(
    mut commands: Commands,
    holidays: Option<Res<Holidays>>,
    tavern: Tavern,
    scenery: Res<Scenery>,
    pictures: Res<Pictures>,
    shining: Res<Shining>,
    (reduce, in_use): (Option<Res<ReduceMotion>>, Option<Res<InUse>>),
    film: Option<Res<FilmOnly>>,
    images: Res<Assets<Image>>,
    materials: Option<ResMut<Assets<TreeMaterial>>>,
    children: Query<&Children>,
    mut trees: Query<(&Tree, &mut Node, &MaterialNode<TreeMaterial>)>,
    standing: Query<(Entity, &ChildOf), With<Tree>>,
) {
    let (Some(holidays), Some(mut materials)) = (holidays, materials) else {
        return;
    };
    let fit = tavern.home.fit;
    let branches = fit.is_none();
    let shares = shares(&holidays.shown, branches);
    if standing.is_empty() && shares.iter().all(|share| *share <= 0.0) {
        return;
    }
    let Some((stage, size, pixel)) = tavern.size() else {
        return;
    };
    let moves = f32::from(!calm(reduce.as_deref(), in_use.as_deref()));
    let glitters = super::snow::detail(in_use.as_deref(), film.as_deref()).is_some();
    let drawings = tavern.drawings(stage, scenery.shown());
    for drawing in &drawings {
        let room = tavern.room(size, drawing.view);
        let tree = room.tree().filter(|_| size.0 > 0.0 && drawing.shown > 0.0);
        let siblings: &[Entity] = children.get(drawing.root).map_or(&[], |c| c);
        let mut fresh = 0;
        for (i, look) in TREES.into_iter().enumerate() {
            let hangs = siblings
                .iter()
                .copied()
                .find(|child| trees.get(*child).is_ok_and(|(tree, ..)| tree.0 == look));
            let share = shares[i] * drawing.shown;
            let (Some(tree), Some(picture), Some([home_front, close_front, around])) = (
                tree.filter(|_| share > 0.0 && pictures.branches == branches),
                &pictures.trees[i],
                &pictures.shared,
            ) else {
                if let Some(hangs) = hangs {
                    commands.entity(hangs).try_despawn();
                }
                continue;
            };
            let before = if fit.is_some() && drawing.view == View::Close {
                close_front
            } else {
                home_front
            };
            // Without its picture, if that cannot be read, the tree stands there
            // and glimmers less.
            let glimmer = pictures.glimmer.as_ref();
            let glimmer = glimmer.filter(|g| look == Look::Christmas && images.contains(g.id()));
            let glitters = glitters && glimmer.is_some();
            let (node, params) = painted(
                tree,
                &room,
                &shining.0[usize::from(branches)][i],
                (share, moves, glitters),
                pixel,
                images.get(picture).map(Image::size_f32),
            );
            if let Some((_, mut at, handle)) = hangs.and_then(|e| trees.get_mut(e).ok()) {
                at.set_if_neq(laid(node));
                if materials
                    .get(&handle.0)
                    .is_some_and(|m| m.params != params || m.front != *before || m.tree != *picture)
                    && let Some(mut material) = materials.get_mut(&handle.0)
                {
                    material.params = params;
                    material.front = before.clone();
                    material.tree = picture.clone();
                    material.glimmer = glimmer.cloned();
                }
                continue;
            }
            let material = materials.add(TreeMaterial {
                params,
                tree: picture.clone(),
                around: around.clone(),
                front: before.clone(),
                glimmer: glimmer.cloned(),
            });
            let place = drawing
                .after
                .and_then(|film| after(film, siblings, |child| trees.contains(child)))
                .map(|(first, under)| first + if i == 0 { 0 } else { under + fresh });
            let hung = (
                Tree(look),
                laid(node),
                MaterialNode(material),
                Pickable::IGNORE,
            );
            hang(&mut commands, drawing.root, place, i, hung);
            fresh += 1;
        }
    }
}
