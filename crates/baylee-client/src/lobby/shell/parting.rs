//! The page one leaves goes, instead of being gone.
//!
//! The lobby's tree is thrown away and built anew for every page, so a page
//! has nothing left of its own that could go: its words were gone between two
//! frames, and what came after stood there at once. What was seen last is
//! still on the graphics card, however. In the frame a page changes that
//! picture is kept ([`last`]), laid over the new page, and fades there. The
//! frame that builds the new page, the longest of all, is hidden under it.
//!
//! A sheet that opens over a page, or closes, does the same without a step in
//! or out: everything else is where it was, so nothing but the sheet is seen
//! to come and go.
//!
//! The way out of the painted home has a movement of its own, the camera's
//! (`home::light`), and so has the way in from the front door
//! (`lobby::entrance`): there no picture is laid.

use super::LobbyScreen;
use crate::arrival::return_trip::Trip;
use crate::lobby::header::RetainedHeader;
use crate::lobby::home::{self, Home, light::Heat, scene::Pictures};
use crate::lobby::over;
use crate::lobby::play::StepPage;
use crate::lobby::preview::{CardPreview, Hovered};
use crate::lobby::{Hub, LobbyState, Screen};
use crate::shellkit::tokens;
use baylee_client_kit::motion::{ReduceMotion, sanitize_dt};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use std::cmp::Ordering;

pub(crate) mod entry;
pub(in crate::lobby) mod last;

/// A page is gone after this many seconds.
const GOES: f32 = 0.22;
/// And a sheet after so many.
const SHEET_GOES: f32 = 0.16;
/// How much smaller a page is by then on the way back, and how much larger on
/// the way on: one step out of it, or one step in.
const BACK: f32 = -0.035;
const ON: f32 = 0.02;
/// The first frames of a page take long, and none of them may swallow what is
/// to be seen of the movement: so many count for no more than this.
const FIRST: u8 = 3;
const SHORT: f32 = 1.0 / 60.0;
/// A table one comes back from lies over the lobby until the painting behind
/// the page is there, for this many frames at the least and this many seconds
/// at the most: the lobby stood on bare black for a moment.
const STANDS: (u8, f32) = (3, 1.5);
/// And no later one for more than this.
const LONGEST: f32 = 1.0 / 30.0;
/// Over every page and its top line (`shellkit::header`), under the menus and
/// the sheets.
const LIES: (GlobalZIndex, ZIndex) = (GlobalZIndex(tokens::z::POPOVER - 1), ZIndex(1));

/// The page in front, as far as leaving it is concerned: what opens on a page
/// is none, nor is what is written on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::lobby) enum Page {
    /// The front door, and the choice of a gateway in it.
    Door,
    /// The home, painted or not.
    Home,
    /// Play's step, or the tables where nothing is painted.
    Step,
    /// The page of the next game against the house.
    House,
    /// The own book.
    Book,
    /// One of the lobby's other pages.
    Other(Hub),
    Tower,
    Draft,
    /// The waiting room of a table.
    Room,
    /// The deck's editor.
    Builder,
    Settings,
}

impl Page {
    /// The page in front. `None` where the lobby is about to go.
    fn of(state: &LobbyState) -> Option<Self> {
        if state.settings_open() {
            return Some(Self::Settings);
        }
        Some(match state.lobby.screen() {
            Screen::Seated(_) | Screen::Replay(_) => return None,
            Screen::Build => Self::Builder,
            _ if state.showing_gateway_hub() => Self::Door,
            Screen::SignIn { .. } if !state.central_ready() => {
                if state.hub == Hub::Ranked {
                    Self::Other(Hub::Ranked)
                } else {
                    Self::Door
                }
            }
            Screen::Table | Screen::SignIn { .. } => {
                if home::in_a_room(state) {
                    Self::Room
                } else if state.draft.visible(state) {
                    Self::Draft
                } else if state.book_open() {
                    Self::Book
                } else {
                    match state.hub {
                        Hub::Tables if state.play.page == StepPage::House => Self::House,
                        Hub::Tables => Self::Step,
                        Hub::Play | Hub::Gateways => Self::Home,
                        Hub::Challenges if state.echoes.opened => Self::Tower,
                        hub => Self::Other(hub),
                    }
                }
            }
        })
    }

    /// How far in from the door a page lies: a way to a lesser one leads back.
    const fn depth(self) -> u8 {
        match self {
            Self::Door => 0,
            Self::Home => 1,
            Self::Step | Self::Book | Self::Tower | Self::Other(_) => 2,
            Self::House | Self::Draft | Self::Room => 3,
            Self::Builder => 4,
            Self::Settings => 5,
        }
    }

    /// Whether what this page looked like is laid over the next one. The door
    /// is flown through, and the camera moves in from the `painted` home.
    fn leaves_a_picture(self, next: Self, painted: bool) -> bool {
        match self {
            Self::Door => next == Self::Settings,
            Self::Home => !painted,
            _ => true,
        }
    }
}

/// A page, and which sheets lie over it.
pub(in crate::lobby) type Front = (Option<Page>, u64);

/// A page on its way out.
#[derive(Clone, Copy, Debug)]
struct Going {
    age: f32,
    /// After how long it is gone.
    goes: f32,
    frames: u8,
    /// How much larger it is by then.
    grows: f32,
    /// The point it grows larger or smaller about, from its own middle.
    about: Vec2,
    /// For how much longer it waits for what comes under it to be there.
    waits: Option<f32>,
}

impl Going {
    /// Lets it go for so long, once what comes under it is `there`, and says
    /// whether it is gone.
    fn passes(&mut self, seconds: f32, there: bool) -> bool {
        self.frames = self.frames.saturating_add(1);
        self.waits = self
            .waits
            .map(|left| left - seconds)
            .filter(|left| *left > 0.0 && (!there || self.frames < STANDS.0));
        if self.waits.is_none() {
            self.age += seconds;
        }
        self.age >= self.goes
    }

    /// How much of it is there.
    fn shown(&self) -> f32 {
        (1.0 - self.age / self.goes).clamp(0.0, 1.0).powi(2)
    }

    /// How much larger it is than it was.
    fn grown(&self) -> f32 {
        let gone = (self.age / self.goes).clamp(0.0, 1.0);
        let gone = 1.0 - (1.0 - gone).powi(3);
        1.0 + gone * self.grows
    }

    fn pose(&self) -> UiTransform {
        let scale = self.grown();
        let off = self.about * (1.0 - scale);
        UiTransform {
            scale: Vec2::splat(scale),
            translation: Val2::px(off.x, off.y),
            ..default()
        }
    }
}

/// The page that was in front a frame ago with the sheets over it, and what
/// is going.
#[derive(Resource, Default)]
pub(in crate::lobby) struct Parting {
    page: Option<Page>,
    sheets: u64,
    going: Option<Going>,
    /// The lobby was left for a table, and has not been seen since.
    away: bool,
}

impl Parting {
    /// Whether the picture of a page still lies over the next one.
    pub(in crate::lobby) const fn lies(&self) -> bool {
        self.going.is_some()
    }

    /// The page in front, and the sheets over it.
    pub(super) const fn front(&self) -> Front {
        (self.page, self.sheets)
    }

    /// How much time a frame may move what comes up under the picture by:
    /// everything starts together, once the new page stands.
    pub(in crate::lobby) fn passed(&self, seconds: f32) -> f32 {
        match self.going {
            Some(going) if going.frames <= FIRST => seconds.min(SHORT),
            _ => seconds,
        }
    }
}

/// Pages are gone at once, as they were without a picture: what one costs is
/// read against it in one run (`/hide {"what":"parting"}`).
#[derive(Resource, Default)]
pub(crate) struct AtOnce;

/// The picture of the page, whole.
#[derive(Component)]
pub(in crate::lobby) struct Picture;

/// The part of it that moves: everything under the top line, which stands
/// still on every page. It is cut before it moves, so that the picture's own
/// top line stays out of it.
#[derive(Component)]
pub(crate) struct Moves;

/// What is drawn of it.
#[derive(Component)]
pub(crate) struct Ink;

/// What the page in front is drawn over.
type Behind<'w> = (
    Option<Res<'w, Home>>,
    Option<Res<'w, Pictures>>,
    Option<Res<'w, Heat>>,
);

/// The page in front has changed: what was seen last stays, to go from here.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(in crate::lobby) fn leave(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<LobbyState>,
    reduce: Option<Res<ReduceMotion>>,
    (home, pictures, heat): Behind,
    (at_once, trip): (Option<Res<AtOnce>>, Option<Res<Trip>>),
    windows: Query<&Window, With<PrimaryWindow>>,
    headers: Query<&ComputedNode, With<RetainedHeader>>,
    lying: Query<Entity, With<Picture>>,
    previews: Query<Entity, With<CardPreview>>,
    hovered: Option<ResMut<Hovered>>,
    images: Option<ResMut<Assets<Image>>>,
    wanted: Option<ResMut<last::Wanted>>,
    mut parting: ResMut<Parting>,
) {
    let seconds = parting.passed(sanitize_dt(time.delta_secs()).min(LONGEST));
    let painted = home.as_ref().is_none_or(|home| {
        home.fit.is_none() || pictures.is_none_or(|pictures| pictures.read(home.view))
    });
    if parting
        .going
        .as_mut()
        .is_some_and(|going| going.passes(seconds, painted))
    {
        parting.going = None;
    }
    let mut wanted = wanted;
    let (page, sheets) = if state.is_changed() || parting.away {
        (Page::of(&state), over::sheets(&state))
    } else {
        (parting.page, parting.sheets)
    };
    let (before, under) = (parting.page, parting.sheets);
    if (before, under) != (page, sheets) {
        (parting.page, parting.sheets) = (page, sheets);
        // A chair is taken: what is seen from here on is the table's.
        parting.away |= before.is_some() && page.is_none();
        for picture in &lying {
            commands.entity(picture).try_despawn();
        }
        // Whatever is still on its way is part of what is seen now.
        let on_its_way = parting.going.take().is_some();
        // A table is a page as well, all of the window.
        let table = parting.away && page.is_some();
        parting.away &= !table;
        if let (Some(before), Some(page)) = (before.or(page.filter(|_| table)), page)
            && (table
                || on_its_way
                || before == page
                || before.leaves_a_picture(page, state.covered))
            && !ReduceMotion::on(reduce.as_deref())
            && at_once.is_none()
            // The verdict's own way home covers the change.
            && !(table && trip.is_some_and(|trip| trip.covers()))
            && let Ok(window) = windows.single()
            && let (Some(mut images), Some(wanted)) = (images, wanted.as_mut())
        {
            let fit = home.and_then(|home| home.fit);
            // Every page has the beam where there is one, the editor too.
            let line = match fit {
                _ if table => 0.0,
                Some(fit) => fit.beam,
                None => headers.iter().map(top_line).fold(0.0, f32::max),
            };
            let middle = Vec2::new(window.width(), window.height() + line) * 0.5;
            let about = fit
                .filter(|_| page == Page::Home && !table)
                .and_then(|fit| Some(Vec2::from(fit.point(heat?.came_out_of())) - middle))
                .unwrap_or_default();
            parting.going = Some(Going {
                age: 0.0,
                goes: if page == before && !table {
                    SHEET_GOES
                } else {
                    GOES
                },
                frames: 0,
                grows: match page.depth().cmp(&before.depth()) {
                    _ if table => BACK,
                    _ if page == before => 0.0,
                    Ordering::Less => BACK,
                    Ordering::Equal => 0.0,
                    Ordering::Greater => ON,
                },
                about,
                waits: table.then_some(STANDS.1),
            });
            let picture = images.add(last::empty(window));
            wanted.ask(picture.clone());
            let whole = lay(&mut commands, &picture, line);
            commands.entity(whole).insert((Picture, LobbyScreen, LIES));
            // The card under the pointer is in the picture, and its page gone.
            for preview in &previews {
                commands.entity(preview).try_despawn();
            }
            if let Some(mut hovered) = hovered {
                hovered.leave();
            }
        }
    } else if parting.going.is_none() {
        for picture in &lying {
            commands.entity(picture).try_despawn();
        }
        if let Some(mut wanted) = wanted
            && wanted.holds()
        {
            wanted.done();
        }
    }
}

/// The lobby goes for a table. Nothing of its own is on its way any more, and
/// what is seen last there is what one comes back from.
pub(in crate::lobby) fn go_away(mut parting: ResMut<Parting>) {
    *parting = Parting {
        away: true,
        ..default()
    };
}

/// How high the top line is, in the interface's pixels.
fn top_line(header: &ComputedNode) -> f32 {
    header.size().y * header.inverse_scale_factor()
}

/// Lays the picture over the window, in two: the top line, and the rest.
fn lay(commands: &mut Commands, picture: &Handle<Image>, line: f32) -> Entity {
    let whole = |top: f32| {
        (
            Ink,
            ImageNode::new(picture.clone()),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(-top),
                width: vw(100),
                height: vh(100),
                ..default()
            },
            Pickable::IGNORE,
        )
    };
    let part = |top: Val, height: Val, bottom: Val| {
        (
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top,
                height,
                bottom,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        )
    };
    let root = commands.spawn((home::again::full(), Pickable::IGNORE)).id();
    if line > 0.0 {
        let still = commands
            .spawn((part(px(0), px(line), Val::Auto), ChildOf(root)))
            .id();
        commands.spawn((whole(0.0), ChildOf(still)));
    }
    let body = commands
        .spawn((Moves, part(px(line), Val::Auto, px(0)), ChildOf(root)))
        .id();
    commands.spawn((whole(line), ChildOf(body)));
    root
}

/// Lets the picture go: less of it in every frame, and a little smaller.
pub(in crate::lobby) fn go(
    parting: Res<Parting>,
    mut moving: Query<&mut UiTransform, With<Moves>>,
    mut inks: Query<&mut ImageNode, With<Ink>>,
) {
    let Some(going) = &parting.going else {
        return;
    };
    for mut at in &mut moving {
        at.set_if_neq(going.pose());
    }
    let ink = Color::WHITE.with_alpha(going.shown());
    for mut image in &mut inks {
        if image.color != ink {
            image.color = ink;
        }
    }
}
