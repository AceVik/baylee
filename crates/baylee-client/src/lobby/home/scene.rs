//! The painted scene: the picture, its lit twin and the film set into it.

use super::Home;
use crate::vista::{FrontScene, Inset, Settled, Vista};
use baylee_client_core::lobby::home::{Ellipse, FILM, Fit, MASTER, Material, Place, Says};
use baylee_client_kit::motion::ReduceMotion;
use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// The pictures, under the client's `assets` (`art/baylee/lobby/README.md`).
const PICTURES: [&str; 4] = [
    "scenes/lobby/master.webp",
    "scenes/lobby/lit.webp",
    "scenes/lobby/wing-left.webp",
    "scenes/lobby/wing-right.webp",
];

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
const SETTLE: u8 = 4;

/// What the shader reads (`scene.wesl`).
#[derive(Clone, Copy, PartialEq, ShaderType, Debug, Default)]
pub(super) struct HomeParams {
    /// Where the master lies in the node, as shares of the node's size.
    pub(super) master: Vec4,
    /// Presence, whether anything may move, the wings, and how many of the
    /// master's pixels one of the screen covers.
    pub(super) look: Vec4,
    /// Each light's middle and radii, as shares of the master.
    pub(super) shapes: [Vec4; LIGHTS],
    /// Each light's strength: at rest, from the flicker, from the slow
    /// breath, from the invitation.
    pub(super) powers: [Vec4; LIGHTS],
    /// When the wait for the next invitation began, and how much of the words
    /// is there.
    pub(super) since: Vec4,
    /// Where raised letters stand on brass ([`plates`]).
    pub(super) plates: [Vec4; PLATES],
    pub(super) turns: [Vec4; PLATES],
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
}

impl UiMaterial for HomeMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/lobby/home/scene.wesl".into()
    }
}

/// The whole home, picture, film and words: what the camera moves.
#[derive(Component)]
pub(in crate::lobby) struct Stage;

/// The stage's layer: under every page.
pub(super) const UNDER: GlobalZIndex = GlobalZIndex(-2);

/// The node the picture is drawn in.
#[derive(Component)]
pub(super) struct Picture;

/// The pictures, once they were asked for, and how far they are.
#[derive(Resource, Default)]
struct Pictures {
    asked: Option<[Handle<Image>; 4]>,
    settled: u8,
}

/// The home's root, for the lobby's camera to spawn: it holds the tavern's
/// film from the start, full-screen until the home is drawn.
pub(in crate::lobby) fn stage(commands: &mut Commands, film: Entity) -> Entity {
    commands
        .spawn((
            Stage,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                ..default()
            },
            UiTransform::IDENTITY,
            UNDER,
            Pickable::IGNORE,
        ))
        .add_child(film)
        .id()
}

pub(super) fn install(app: &mut App) {
    if !app.world().contains_resource::<AssetServer>() {
        return;
    }
    embedded_asset!(app, "scene.wesl");
    app.init_resource::<Pictures>();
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
            (super::again::lay_below, super::again::draw)
                .chain()
                .after(crate::lobby::scenery::Painted)
                .before(bevy::ui::UiSystems::Prepare)
                .before(bevy::asset::AssetEventSystems)
                .run_if(in_state(crate::lobby::destination::LobbyShown)),
        );
}

/// Reads the pictures once the front door has its own, and stands the
/// picture's node up under the film.
fn ask(
    mut commands: Commands,
    server: Res<AssetServer>,
    front: Option<Res<crate::vista::VistaArt>>,
    mut pictures: ResMut<Pictures>,
    materials: Option<ResMut<Assets<HomeMaterial>>>,
    stages: Query<(Entity, &Children), With<Stage>>,
    drawn: Query<(), With<Picture>>,
) {
    if front.is_some_and(|art| art.ready(&server) == Ok(false)) {
        return;
    }
    let handles = pictures
        .asked
        .get_or_insert_with(|| PICTURES.map(|path| server.load(path)))
        .clone();
    if let Some(mut materials) = materials {
        for (stage, children) in &stages {
            if children.iter().any(|c| drawn.contains(c)) {
                continue;
            }
            let [master, lit, left, right] = handles.clone();
            let picture = commands
                .spawn((
                    Picture,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        top: px(0),
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    },
                    Visibility::Hidden,
                    MaterialNode(materials.add(HomeMaterial {
                        params: HomeParams::default(),
                        master,
                        lit,
                        left,
                        right,
                    })),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(stage).insert_children(0, &[picture]);
        }
    }
    if pictures.settled < SETTLE && handles.iter().all(|h| server.is_loaded(h.id())) {
        pictures.settled += 1;
    }
}

/// Sets the film into the picture where the window is one the home covers,
/// and gives it the whole window back where it is not.
fn set_in(
    mut commands: Commands,
    home: Res<Home>,
    heat: Res<super::light::Heat>,
    front: Res<FrontScene>,
    pictures: Res<Pictures>,
    mut picture: Query<&mut Visibility, With<Picture>>,
    mut films: Query<(Entity, &Vista, &mut Node, Option<&mut Inset>), With<Settled>>,
) {
    let behind = !front.shown || front.entering;
    let fit = home.fit.filter(|_| pictures.settled > 0);
    for mut shown in &mut picture {
        shown.set_if_neq(if behind && fit.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let inset = fit.filter(|_| pictures.settled >= SETTLE);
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
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn paint(
    home: Res<Home>,
    said: Res<super::Said>,
    heat: Res<super::light::Heat>,
    reduce: Option<Res<ReduceMotion>>,
    materials: Option<ResMut<Assets<HomeMaterial>>>,
    picture: Query<(&ComputedNode, &MaterialNode<HomeMaterial>), With<Picture>>,
) {
    let (Some(fit), Some(mut materials)) = (home.fit, materials) else {
        return;
    };
    let moves = f32::from(!ReduceMotion::on(reduce.as_deref()));
    let (shapes, powers) = heat.lights(&said);
    let (plates, turns) = plates(&said.0);
    for (computed, handle) in &picture {
        let high = computed.size().y;
        if high <= 0.0 {
            continue;
        }
        let params = HomeParams {
            master: master_in(&fit),
            look: Vec4::new(
                heat.over_the_page().unwrap_or(1.0),
                moves,
                f32::from(fit.wide()),
                MASTER.1 / high,
            ),
            shapes,
            powers,
            since: Vec4::new(heat.waiting_since(), heat.words_shown(), 0.0, 0.0),
            plates,
            turns,
        };
        if materials.get(&handle.0).is_some_and(|m| m.params != params)
            && let Some(mut material) = materials.get_mut(&handle.0)
        {
            material.params = params;
        }
    }
}

/// The plates whose letters stand on brass, as the shader reads them: where
/// each lies, and what lays the picture straight for its letters.
pub(super) fn plates(says: &Says) -> ([Vec4; PLATES], [Vec4; PLATES]) {
    let (mut plates, mut turns) = ([Vec4::ZERO; PLATES], [Vec4::ZERO; PLATES]);
    let brass = Place::ALL
        .into_iter()
        .filter(|place| says.stand(*place).offered())
        .flat_map(|place| place.carriers().iter())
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
    let (w, h) = fit.window;
    Vec4::new(
        fit.master.x0 / w,
        fit.master.y0 / h,
        fit.master.width() / w,
        fit.master.height() / h,
    )
}

/// An ellipse as the shader reads it.
pub(super) fn shape(e: Ellipse) -> Vec4 {
    Vec4::new(e.x, e.y, e.w * 0.5, e.h * 0.5) / 100.0
}
