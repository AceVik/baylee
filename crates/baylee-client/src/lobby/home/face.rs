//! What the open guest book on the table wears: the player's picture in a
//! ring of their league's metal, and the seal of their best award. A picture
//! that moves moves here too: it is the same image everywhere.

use super::light::Heat;
use super::table::Rides;
use super::words::Words;
use super::{Said, Staged};
use crate::lobby::LobbyState;
use crate::shellkit::avatar::Portraits;
use baylee_client_core::awards::MedalKind;
use baylee_client_core::challenges::api::Tier;
use baylee_client_core::lobby::home::{Fit, Layer, League, MASTER, Page, Place, Thing, View, What};
use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// The painted oval and the seal: their middles and their radii, in the
/// master's pixels.
const OVAL: ((f32, f32), (f32, f32)) = ((1211.8, 1429.2), (30.6, 28.4));
const SEAL: ((f32, f32), (f32, f32)) = ((1624.0, 1466.0), (20.0, 20.0));
/// The ring's width.
const RING: f32 = 5.0;
/// The room for the ring, its stone and their shadow on every side.
const ROOM: f32 = 14.0;
/// The ring of somebody who has no league: plain brass.
const BRASS: [u8; 3] = [176, 128, 62];

/// What the shader reads (`face.wesl`).
#[derive(Clone, Copy, PartialEq, ShaderType, Debug, Default)]
struct FaceParams {
    look: Vec4,
    metal: Vec4,
    gem: Vec4,
    size: Vec4,
    room: Vec4,
    shine: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct FaceMaterial {
    #[uniform(0)]
    params: FaceParams,
    #[texture(1)]
    #[sampler(2)]
    picture: Option<Handle<Image>>,
}

impl UiMaterial for FaceMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/lobby/home/face.wesl".into()
    }
}

/// One of the two on the book.
#[derive(Component)]
pub(super) struct Worn;

pub(super) fn install(app: &mut App) {
    if !app.world().contains_resource::<AssetServer>() {
        return;
    }
    embedded_asset!(app, "face.wesl");
    if app.get_sub_app(bevy::render::RenderApp).is_none() {
        return;
    }
    app.add_plugins(UiMaterialPlugin::<FaceMaterial>::default())
        .add_systems(
            Update,
            (dress, glow)
                .chain()
                .after(super::light::feel)
                .run_if(in_state(crate::lobby::destination::LobbyShown)),
        );
}

/// What the two are drawn from.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct From {
    fit: Fit,
    /// A guest's oval stays as it is painted.
    ring: bool,
    league: Option<League>,
    away: bool,
    award: Option<(MedalKind, Option<Tier>)>,
    picture: Option<Handle<Image>>,
}

impl From {
    fn of(fit: Fit, page: &Page, picture: Option<Handle<Image>>) -> Self {
        Self {
            fit,
            ring: !page.guest,
            league: page.league,
            away: page.away(),
            award: page.award.map(|medal| (medal.kind, medal.tier)),
            picture: picture.filter(|_| page.pictured),
        }
    }
}

/// Lays the two onto the page, and lays them anew when what they show or the
/// window changes.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn dress(
    mut commands: Commands,
    home: Res<super::Home>,
    (said, state): (Res<Said>, Res<LobbyState>),
    (portraits, staged): (Option<Res<Portraits>>, Option<Res<Staged>>),
    server: Res<AssetServer>,
    mut materials: ResMut<Assets<FaceMaterial>>,
    words: Query<(Entity, &Words)>,
    standing: Query<Entity, With<Worn>>,
    mut drawn: Local<Option<From>>,
) {
    let next = home.fit.zip(said.0.page.as_ref()).map(|(fit, page)| {
        let picture = match staged.as_ref().and_then(|staged| staged.picture) {
            Some(path) => Some(server.load(path)),
            None => crate::lobby::header::handle(&state)
                .zip(portraits.as_deref())
                .and_then(|(handle, all)| all.of(&handle)),
        };
        From::of(fit, page, picture)
    });
    let Some((root, _)) = words.iter().find(|(_, words)| words.0 == View::Home) else {
        *drawn = None;
        return;
    };
    if *drawn == next {
        return;
    }
    for old in &standing {
        commands.entity(old).try_despawn();
    }
    drawn.clone_from(&next);
    let Some(from) = next else {
        return;
    };
    let rows = Thing::Place(Place::Profile)
        .carriers()
        .iter()
        .find(|carrier| carrier.what == What::Portrait)
        .map_or([[1.0, 0.0], [0.0, 1.0]], |carrier| carrier.tilt.matrix());
    for ((middle, radii), params) in [(OVAL, from.portrait()), (SEAL, from.seal())] {
        let Some(params) = params else {
            continue;
        };
        let u = from.fit.master.width() / MASTER.0;
        let size = Vec2::new(radii.0 + ROOM, radii.1 + ROOM) * 2.0;
        let (x, y) = from
            .fit
            .point((middle.0 / MASTER.0 * 100.0, middle.1 / MASTER.1 * 100.0));
        let outer = commands
            .spawn((
                Worn,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(x - size.x * 0.5 * u),
                    top: px(y - size.y * 0.5 * u),
                    width: px(size.x * u),
                    height: px(size.y * u),
                    ..default()
                },
                UiTransform::IDENTITY,
                // Under the letters that stand in for a picture.
                ZIndex(-1),
                Pickable::IGNORE,
            ))
            .id();
        let inner = commands
            .spawn((
                ChildOf(outer),
                Node {
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                UiTransform::IDENTITY,
                MaterialNode(materials.add(FaceMaterial {
                    params,
                    picture: from.picture.clone(),
                })),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(outer).insert(Rides {
            layer: Layer::Book,
            middle,
            rows,
            sharp: 1.0,
            inner,
        });
        commands.entity(root).add_child(outer);
    }
}

fn linear([r, g, b]: [u8; 3], much: f32) -> Vec4 {
    let colour = Color::srgb_u8(r, g, b).to_linear();
    Vec4::new(colour.red, colour.green, colour.blue, much)
}

impl From {
    fn room(radii: (f32, f32), picture: bool) -> Vec4 {
        Vec4::new(
            2.0 * (radii.0 + ROOM),
            2.0 * (radii.1 + ROOM),
            f32::from(u8::from(picture)),
            0.0,
        )
    }

    /// One pixel of the screen, in the master's; [`glow`] knows it better.
    fn fine(&self) -> f32 {
        MASTER.0 / self.fit.master.width()
    }

    /// The picture and its ring, for whoever has one of the two.
    fn portrait(&self) -> Option<FaceParams> {
        if !self.ring && self.picture.is_none() {
            return None;
        }
        let league = self.league;
        // What was worn before the connection went is worn half as strongly.
        let much = if self.away { 0.5 } else { 1.0 };
        let ring = if self.ring { much } else { 0.0 };
        let (_, (across, down)) = OVAL;
        Some(FaceParams {
            look: Vec4::new(0.0, 0.0, 0.0, f32::from(u8::from(self.away))),
            metal: linear(league.map_or(BRASS, |league| league.metal), ring),
            gem: league.map_or(Vec4::ZERO, |league| linear(league.gem, much)),
            size: Vec4::new(across, down, RING, self.fine()),
            room: Self::room((across, down), self.picture.is_some()),
            shine: Vec4::ZERO,
        })
    }

    /// The best award's seal: its metal is the wax's, and its sign is pressed
    /// into it. What was won is not shown for whoever is away.
    fn seal(&self) -> Option<FaceParams> {
        let (kind, tier) = self.award.filter(|_| !self.away)?;
        let (light, shade) = wax(tier);
        let (_, radii) = SEAL;
        let mut room = Self::room(radii, false);
        #[allow(clippy::cast_precision_loss)] // fourteen signs
        {
            room.w = crate::insignia::sign(kind) as f32;
        }
        Some(FaceParams {
            look: Vec4::X,
            metal: linear(light, 1.0),
            gem: linear(shade, 1.0),
            size: Vec4::new(radii.0, radii.1, 0.0, self.fine()),
            room,
            shine: Vec4::ZERO,
        })
    }
}

/// A tier's wax in the light and in the shade; a medal without a metal is
/// sealed in plain red.
const fn wax(tier: Option<Tier>) -> ([u8; 3], [u8; 3]) {
    let Some(tier) = tier else {
        return ([204, 58, 44], [104, 20, 18]);
    };
    match tier {
        Tier::Bronze => ([211, 138, 81], [122, 68, 32]),
        Tier::Silver => ([223, 227, 230], [139, 147, 154]),
        Tier::Gold => ([231, 199, 104], [154, 116, 32]),
        Tier::Platinum => ([200, 229, 224], [108, 148, 144]),
        Tier::Obsidian => ([90, 81, 99], [22, 18, 28]),
    }
}

/// Lets the light on the book play on what it wears.
fn glow(
    heat: Res<Heat>,
    nodes: Query<(&MaterialNode<FaceMaterial>, &ComputedNode)>,
    mut materials: ResMut<Assets<FaceMaterial>>,
) {
    if nodes.is_empty() {
        return;
    }
    let look = heat.stir(Layer::Book).look(Layer::Book);
    let light = heat.light(Thing::Place(Place::Profile));
    let there = heat.words(View::Home);
    for (node, computed) in &nodes {
        let Some(params) = materials.get(&node.0).map(|m| m.params) else {
            continue;
        };
        let mut next = params;
        (next.look.y, next.look.z) = (there, light);
        next.shine = Vec4::new(look.runs.0, look.runs.1, look.stands.0, look.stands.1);
        if next.shine.y <= 0.0 && next.shine.w <= 0.0 {
            // Where a light that is not there would be is no change.
            next.shine = Vec4::ZERO;
        }
        if computed.size().x > 0.0 {
            next.size.w = params.room.x / computed.size().x;
        }
        if next != params
            && let Some(mut material) = materials.get_mut(&node.0)
        {
            material.params = next;
        }
    }
}
