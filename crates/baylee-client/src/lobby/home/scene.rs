//! The painted scenes: each picture with its lit twin, and the film set into
//! the home's.

use super::{Home, View};
use crate::sizes::Sizes;
use crate::vista::{FrontScene, Inset, Settled, Vista};
use baylee_client_core::lobby::home::{Area, Ellipse, FILM, Fit, MASTER, Material, Says, Thing};
use baylee_client_kit::motion::ReduceMotion;
use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// The paintings, in the order they are wanted.
const VIEWS: [View; 3] = [View::Home, View::Close, View::Book];

/// The open book, which the profile lays over a page as well.
pub(in crate::lobby) const MASTER_PICTURE: &str = "scenes/lobby/book.webp";

/// The pictures of each painting, under the client's `assets`
/// (`art/baylee/lobby/README.md`).
const PICTURES: [[&str; 4]; 3] = [
    [
        "scenes/lobby/master.webp",
        "scenes/lobby/lit.webp",
        "scenes/lobby/wing-left.webp",
        "scenes/lobby/wing-right.webp",
    ],
    [
        "scenes/lobby/close.webp",
        "scenes/lobby/close-lit.webp",
        "scenes/lobby/close-wing-left.webp",
        "scenes/lobby/close-wing-right.webp",
    ],
    // The book is one picture: nothing of it is lit by the pointer, and
    // beside it lies the dark.
    [MASTER_PICTURE; 4],
];

/// Where a painting's lit twin lies in it: its first row and its height in
/// the master's pixels, whether dust hangs over the table, and the row under
/// which the twin may show at all (27 per cent: the close table's guests sit
/// above it).
const fn band(view: View) -> Vec4 {
    match view {
        View::Home => Vec4::new(1074.0, 462.0, 1.0, 0.0),
        View::Close => Vec4::new(330.0, 500.0, 0.0, 415.0),
        // Under the picture's last row: nowhere.
        View::Book => Vec4::new(MASTER.1, 1.0, 0.0, 0.0),
    }
}

/// What lies beside a painting in a window wider than it: nothing is seen
/// there, its wings, or the dark it ends in.
fn beside(fit: &Fit, view: View) -> f32 {
    match (fit.wide(), view) {
        (false, _) => 0.0,
        (true, View::Home | View::Close) => 1.0,
        (true, View::Book) => 2.0,
    }
}

/// How many lights fall on the table at once.
pub(super) const LIGHTS: usize = 10;

/// How many plates of brass the shader keeps readable.
pub(super) const PLATES: usize = 3;

/// The film's soft edge: the shares of its width and height that fade out.
const FEATHER: Inset = Inset {
    sides: 0.046,
    foot: 0.054,
    shown: 1.0,
};

/// How many frames the picture is drawn under the full-screen tavern before
/// that one gives way: its textures reach the graphics card a frame or two
/// after they are read.
pub(in crate::lobby) const SETTLE: u8 = 4;

/// What the shader reads (`scene.wesl`).
#[derive(Clone, Copy, PartialEq, ShaderType, Debug, Default)]
pub(super) struct HomeParams {
    /// Where the master lies in the node, as shares of the node's size.
    pub(super) master: Vec4,
    /// Presence, whether anything may move, the wings, and how many of the
    /// master's pixels one of the screen covers.
    pub(super) look: Vec4,
    /// Each light's middle and radii, as shares of the master, those that
    /// burn first.
    pub(super) shapes: [Vec4; LIGHTS],
    /// Each light's strength: at rest, from the flicker, from the slow
    /// breath, from the invitation.
    pub(super) powers: [Vec4; LIGHTS],
    /// When the wait for the next invitation began, and how much of the words
    /// is there, how far the flame leans, and how many lights burn.
    pub(super) since: Vec4,
    /// Where raised letters stand on brass ([`plates`]).
    pub(super) plates: [Vec4; PLATES],
    pub(super) turns: [Vec4; PLATES],
    /// Where the lit twin lies ([`band`]).
    pub(super) band: Vec4,
    /// The colour of the guest book's ribbon, and how much of it is there.
    pub(super) ribbon: Vec4,
}

/// The scene as one picture.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct HomeMaterial {
    #[uniform(0)]
    pub(super) params: HomeParams,
    #[texture(1)]
    #[sampler(2)]
    master: Handle<Image>,
    #[texture(3)]
    lit: Handle<Image>,
    #[texture(4)]
    left: Handle<Image>,
    #[texture(5)]
    right: Handle<Image>,
    #[texture(6)]
    shapes: Handle<Image>,
}

impl UiMaterial for HomeMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/lobby/home/scene.wesl".into()
    }
}

/// The paintings, the film and the words: what the camera moves.
#[derive(Component)]
pub(in crate::lobby) struct Stage;

/// The stage's layer: under every page.
pub(super) const UNDER: GlobalZIndex = GlobalZIndex(-2);

/// Over the painting, and under every page's own nodes.
pub(in crate::lobby) const OVER_THE_PAINTING: GlobalZIndex = GlobalZIndex(UNDER.0 + 1);

/// The node a painting is drawn in.
#[derive(Component)]
pub(super) struct Picture(pub(super) View);

/// What the film hangs in, which is hidden with the home's painting: a film
/// nobody sees is not decoded.
#[derive(Component)]
pub(in crate::lobby) struct Reel;

/// The pictures of the paintings, once they were asked for, and how far
/// they are.
#[derive(Resource, Default)]
pub(in crate::lobby) struct Pictures {
    asked: [Option<[Handle<Image>; 4]>; 3],
    /// The shapes of the things on the table (`super::table`).
    shapes: Handle<Image>,
    settled: [u8; 3],
}

impl Pictures {
    /// A painting's pictures: itself, its lit copy and its wings.
    pub(super) fn of(&self, view: View) -> Option<&[Handle<Image>; 4]> {
        self.asked[view as usize].as_ref()
    }

    /// The shapes of what lies on the home's table.
    pub(super) const fn shapes(&self) -> &Handle<Image> {
        &self.shapes
    }

    /// Whether a painting can be shown: it is read, and has had the time to
    /// reach the graphics card. Before that its place would be dark.
    pub(in crate::lobby) fn read(&self, view: View) -> bool {
        self.settled[view as usize] >= SETTLE
    }
}

/// The home's root, for the lobby's camera to spawn: it holds the tavern's
/// film from the start, full-screen until the home is drawn.
pub(in crate::lobby) fn stage(commands: &mut Commands, film: Entity) -> Entity {
    let reel = commands
        .spawn((Reel, super::again::full(), Pickable::IGNORE))
        .add_child(film)
        .id();
    commands
        .spawn((
            Stage,
            super::again::full(),
            UiTransform::IDENTITY,
            UNDER,
            Pickable::IGNORE,
        ))
        .add_child(reel)
        .id()
}

/// The second drawings of the tavern are there.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(in crate::lobby) struct DrawnAgain;

pub(super) fn install(app: &mut App) {
    if !app.world().contains_resource::<AssetServer>() {
        return;
    }
    bevy::shader::load_shader_library!(app, "painting.wesl");
    embedded_asset!(app, "scene.wesl");
    crate::sizes::install(app);
    app.init_resource::<Pictures>();
    if crate::quality::MOBILE {
        rest_at_a_table::<Pictures>(app);
    }
    if app.get_sub_app(bevy::render::RenderApp).is_none() {
        return;
    }
    app.add_plugins(UiMaterialPlugin::<HomeMaterial>::default())
        .add_systems(
            Update,
            (ask, set_in, paint)
                .chain()
                .after(super::light::feel)
                .before(crate::vista::paint)
                .run_if(in_state(crate::lobby::destination::LobbyShown)),
        )
        .add_systems(
            PostUpdate,
            (
                super::again::lay_below,
                super::again::lay_over,
                super::again::draw,
            )
                .chain()
                .in_set(DrawnAgain)
                .after(crate::lobby::scenery::Painted)
                .before(bevy::ui::UiSystems::Prepare)
                .before(bevy::asset::AssetEventSystems)
                .run_if(in_state(crate::lobby::destination::LobbyShown)),
        );
}

/// A phone has no memory for the lobby's paintings while a game is played:
/// they are given back once the table stands. The lobby asks for them again
/// when it is shown, and until they are there the tavern fills the window.
pub(in crate::lobby) fn rest_at_a_table<T>(app: &mut App)
where
    T: Resource<Mutability = bevy::ecs::component::Mutable> + Default,
{
    app.add_systems(
        OnEnter(crate::DuelPhase::Playing),
        |mut pictures: ResMut<T>| *pictures = T::default(),
    );
}

/// Reads the pictures once the front door has its own, the home's first and
/// then the two behind it at once, and stands each painting's node up under
/// the film.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn ask(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut sizes: ResMut<Sizes>,
    front: Option<Res<crate::vista::VistaArt>>,
    mut pictures: ResMut<Pictures>,
    materials: Option<ResMut<Assets<HomeMaterial>>>,
    stages: Query<(Entity, &Children), With<Stage>>,
    drawn: Query<&Picture>,
) {
    if front.is_some_and(|art| art.ready(&server) == Ok(false)) {
        return;
    }
    let Pictures {
        asked,
        shapes,
        settled,
    } = &mut *pictures;
    if *shapes == Handle::default() {
        *shapes = sizes.numbers(&server, "scenes/lobby/things.webp");
    }
    let cut = sizes.are_there(&server, shapes);
    for view in VIEWS {
        let i = view as usize;
        if i > 0 && settled[View::Home as usize] < SETTLE {
            break;
        }
        let handles =
            asked[i].get_or_insert_with(|| PICTURES[i].map(|path| sizes.colours(&server, path)));
        if settled[i] < SETTLE && cut && handles.iter().all(|h| sizes.are_there(&server, h)) {
            settled[i] += 1;
        }
    }
    let Some(mut materials) = materials else {
        return;
    };
    for (stage, children) in &stages {
        for (view, handles) in VIEWS.into_iter().zip(&*asked) {
            let Some(handles) = handles else {
                continue;
            };
            if children
                .iter()
                .any(|c| drawn.get(c).is_ok_and(|p| p.0 == view))
            {
                continue;
            }
            let [master, lit, left, right] = handles.clone();
            let picture = commands
                .spawn((
                    Picture(view),
                    super::again::full(),
                    Visibility::Hidden,
                    MaterialNode(materials.add(HomeMaterial {
                        params: HomeParams::default(),
                        master,
                        lit,
                        left,
                        right,
                        shapes: shapes.clone(),
                    })),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(stage).insert_children(0, &[picture]);
        }
    }
}

/// Sets the film into the picture where the window is one the home covers,
/// and gives it the whole window back where it is not.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn set_in(
    mut commands: Commands,
    home: Res<Home>,
    heat: Res<super::light::Heat>,
    front: Res<FrontScene>,
    pictures: Res<Pictures>,
    mut picture: Query<(&Picture, &mut Visibility), Without<Reel>>,
    mut reels: Query<&mut Visibility, With<Reel>>,
    mut films: Query<(Entity, &Vista, &mut Node, Option<&mut Inset>), With<Settled>>,
) {
    let behind = !front.shown || front.entering;
    let seen = |on: bool| {
        if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    let settled = pictures.settled[View::Home as usize];
    let fit = home.fit.filter(|_| settled > 0);
    let drawn = heat.drawn();
    for (picture, mut shown) in &mut picture {
        shown.set_if_neq(seen(behind && fit.is_some() && picture.0 == drawn));
    }
    for mut shown in &mut reels {
        shown.set_if_neq(seen(fit.is_none() || !behind || drawn == View::Home));
    }
    let inset = fit.filter(|_| settled >= SETTLE);
    for (entity, kind, mut node, now) in &mut films {
        if *kind != Vista::Interior {
            continue;
        }
        let (left, top, width, height) =
            inset.map_or((px(0), px(0), percent(100), percent(100)), |fit| {
                let film = fit.area(FILM);
                (
                    px(film.x0),
                    px(film.y0),
                    px(film.width()),
                    px(film.height()),
                )
            });
        if (node.left, node.top, node.width, node.height) != (left, top, width, height) {
            (node.left, node.top, node.width, node.height) = (left, top, width, height);
        }
        let shown = heat.over_the_page().unwrap_or(1.0);
        match (inset.is_some(), now) {
            (true, None) => {
                commands.entity(entity).insert(FEATHER);
            }
            (true, Some(mut now)) if now.shown.to_bits() != shown.to_bits() => {
                now.shown = shown;
            }
            (false, Some(_)) => {
                commands.entity(entity).remove::<Inset>();
            }
            _ => {}
        }
    }
}

/// Hands the shader the picture's place and the lights on it, whenever one
/// of them has changed.
pub(super) fn paint(
    home: Res<Home>,
    said: Res<super::Said>,
    heat: Res<super::light::Heat>,
    reduce: Option<Res<ReduceMotion>>,
    materials: Option<ResMut<Assets<HomeMaterial>>>,
    picture: Query<(&Picture, &ComputedNode, &MaterialNode<HomeMaterial>)>,
) {
    let (Some(fit), Some(mut materials)) = (home.fit, materials) else {
        return;
    };
    let moves = f32::from(!ReduceMotion::on(reduce.as_deref()));
    for (picture, computed, handle) in &picture {
        let (shapes, powers, burning) = burning_first(heat.lights(picture.0));
        let (plates, turns) = plates(&said.0, picture.0);
        let high = computed.size().y;
        if high <= 0.0 {
            continue;
        }
        let params = HomeParams {
            master: master_in(&fit),
            look: Vec4::new(
                heat.over_the_page().unwrap_or(1.0),
                moves,
                beside(&fit, picture.0),
                MASTER.1 / (high * heat.sits()),
            ),
            shapes,
            powers,
            since: Vec4::new(
                heat.waiting_since(),
                heat.words(picture.0),
                if picture.0 == View::Home {
                    heat.leans()
                } else {
                    0.0
                },
                burning,
            ),
            plates,
            turns,
            band: band(picture.0),
            ribbon: if picture.0 == View::Home {
                heat.ribbon()
            } else {
                Vec4::ZERO
            },
        };
        if materials.get(&handle.0).is_some_and(|m| m.params != params)
            && let Some(mut material) = materials.get_mut(&handle.0)
        {
            material.params = params;
        }
    }
}

/// Lights as the shader goes through them: those that burn, and how many they
/// are. At rest two of the ten do, and it asks every pixel of the table.
fn burning_first(
    (mut shapes, mut powers): ([Vec4; LIGHTS], [Vec4; LIGHTS]),
) -> ([Vec4; LIGHTS], [Vec4; LIGHTS], f32) {
    let mut burning = 0;
    for at in 0..LIGHTS {
        if powers[at] != Vec4::ZERO && shapes[at].z > 0.0 {
            shapes.swap(burning, at);
            powers.swap(burning, at);
            burning += 1;
        }
    }
    (shapes, powers, burning as f32)
}

/// The plates of one table whose letters stand on brass, as the shader reads them: where
/// each lies, and what lays the picture straight for its letters.
pub(super) fn plates(says: &Says, view: View) -> ([Vec4; PLATES], [Vec4; PLATES]) {
    let (mut plates, mut turns) = ([Vec4::ZERO; PLATES], [Vec4::ZERO; PLATES]);
    let brass = Thing::ALL
        .into_iter()
        .filter(|thing| thing.view() == view && says.of(*thing).offered())
        .flat_map(|thing| thing.carriers().iter())
        .filter(|carrier| carrier.material == Material::Brass);
    for ((carrier, plate), turn) in brass.zip(&mut plates).zip(&mut turns) {
        let (x, y) = carrier.area.centre();
        let share = |of: f32, all: f32| of / 100.0 * all;
        *plate = Vec4::new(
            share(x, MASTER.0),
            share(y, MASTER.1),
            // A little past the letters' own box, for the soft edge.
            share(carrier.area.width(), MASTER.0) * 0.6,
            share(carrier.area.height(), MASTER.1) * 0.65,
        );
        // Turns and shears keep the area, so this is the matrix's inverse.
        let [[xx, xy], [yx, yy]] = carrier.tilt.matrix();
        *turn = Vec4::new(yy, -xy, -yx, xx);
    }
    (plates, turns)
}

/// Where the master lies, as shares of the window.
pub(super) fn master_in(fit: &Fit) -> Vec4 {
    master_shares(&fit.master, fit.window)
}

/// The same for any place of the master in any window.
pub(in crate::lobby) fn master_shares(master: &Area, (w, h): (f32, f32)) -> Vec4 {
    Vec4::new(
        master.x0 / w,
        master.y0 / h,
        master.width() / w,
        master.height() / h,
    )
}

/// An ellipse as the shader reads it.
pub(super) fn shape(e: Ellipse) -> Vec4 {
    Vec4::new(e.x, e.y, e.w * 0.5, e.h * 0.5) / 100.0
}
