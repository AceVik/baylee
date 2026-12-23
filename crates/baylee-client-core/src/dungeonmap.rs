//! A dungeon as a map: its rooms in columns, the ways between them, and what
//! a view says about whoever is in it (CR 309, 701.49).
//!
//! One rule draws every dungeon. A room's column is the longest way to it
//! from the entrance, so every way leads to the right and none runs back; a
//! way that skips a column passes through an empty slot there, so no line
//! crosses a room. The drawing is ours and resembles no printed dungeon card:
//! it holds the graph and nothing of the card's picture.
//!
//! The view tells the room a player is in and not the rooms they walked
//! through. The client remembers the route it watched ([`Walks`]); of one it
//! did not, it claims only the rooms every way to the present one passes
//! ([`certain`]).
//!
//! The table's half (`hud::dungeonmap` in the client) spawns what is laid out
//! here ([`Paper`]); a question about the next room or the dungeon to enter
//! is answered on the same map.

use crate::i18n::{Lang, Phrase};
use baylee_core::dungeon::Dungeon;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::types::TypeSet;
use baylee_engine::choice::{CastModeDesc, CastModeKind, Pending};
use baylee_view::PlayerView;
use glam::Vec2;

mod figures;
mod kind;
mod paper;

pub use figures::{colour, signs};
pub use kind::{ATLAS, Kind};
pub use paper::Paper;

/// What stands in a column: a room, or the slot a way passes through.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cell {
    /// A room, by its graph index.
    Room(u8),
    /// An empty slot, for the way between two rooms.
    Way(u8, u8),
}

/// `dungeon`'s rooms in columns, the entrance alone in the first.
#[must_use]
pub fn columns(dungeon: Dungeon) -> Vec<Vec<Cell>> {
    let rooms = 0..u8::try_from(dungeon.rooms().len()).unwrap_or(u8::MAX);
    let mut depth = vec![0_usize; dungeon.rooms().len()];
    // Every arrow leads to a room of a higher index, so one pass in index
    // order has a room's longest way before it is asked for.
    for room in rooms.clone() {
        for &next in dungeon.next(room) {
            depth[usize::from(next)] = depth[usize::from(next)].max(depth[usize::from(room)] + 1);
        }
    }
    let mut columns = vec![Vec::new(); depth.iter().max().map_or(0, |last| last + 1)];
    for room in rooms.clone() {
        columns[depth[usize::from(room)]].push(Cell::Room(room));
    }
    for room in rooms {
        for &next in dungeon.next(room) {
            let (from, to) = (depth[usize::from(room)], depth[usize::from(next)]);
            for passed in columns.iter_mut().take(to).skip(from + 1) {
                passed.push(Cell::Way(room, next));
            }
        }
    }
    columns
}

/// One way, a corridor straight from point to point.
#[derive(Clone, PartialEq, Debug)]
pub struct Way {
    /// The room it leaves.
    pub from: u8,
    /// The room it enters.
    pub to: u8,
    /// The middles of its two rooms and of the slots it passes between them.
    pub points: Vec<Vec2>,
}

/// Whether room `to` can still be entered from room `from`.
#[must_use]
pub fn reaches(dungeon: Dungeon, from: u8, to: u8) -> bool {
    dungeon
        .next(from)
        .iter()
        .any(|&next| next == to || reaches(dungeon, next, to))
}

/// The rooms every route from room `from` to room `to` passes, both ends
/// with them: what is known of a walk nobody watched.
#[must_use]
pub fn certain(dungeon: Dungeon, from: u8, to: u8) -> Vec<u8> {
    fn around(dungeon: Dungeon, from: u8, to: u8, shut: u8) -> bool {
        from == to
            || dungeon
                .next(from)
                .iter()
                .any(|&next| next != shut && around(dungeon, next, to, shut))
    }
    (from..=to)
        .filter(|&room| {
            room == from
                || room == to
                || (reaches(dungeon, from, room) && !around(dungeon, from, to, room))
        })
        .collect()
}

/// How far through `dungeon` its `room` is: the column it stands in, and how
/// many there are. The room's index says nothing of the sort, because no route
/// passes them all.
#[must_use]
pub fn progress(dungeon: Dungeon, room: u8) -> (usize, usize) {
    let columns = columns(dungeon);
    let at = columns
        .iter()
        .position(|cells| cells.contains(&Cell::Room(room)));
    (at.map_or(1, |at| at + 1), columns.len())
}

/// A player in a dungeon.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Traveller {
    /// Who.
    pub player: PlayerId,
    /// The dungeon in their command zone.
    pub dungeon: Dungeon,
    /// The room their marker is in, by its graph index.
    pub room: u8,
    /// That dungeon's object, which a press opens the map with.
    pub object: ObjectId,
}

/// Everybody in a dungeon: the reader first, then in turn order.
#[must_use]
pub fn travellers(view: &PlayerView) -> Vec<Traveller> {
    let seats = view.command.len();
    let own = usize::from(view.seat.get());
    (0..seats)
        .map(|after| (own + after) % seats)
        .filter_map(|seat| {
            let (object, (dungeon, room)) = view.command[seat].iter().find_map(|object| {
                object
                    .types
                    .contains(TypeSet::DUNGEON)
                    .then(|| Dungeon::from_public_name(&object.name))
                    .flatten()
                    .map(|at| (object.id, at))
            })?;
            Some(Traveller {
                player: PlayerId::new(u8::try_from(seat).ok()?),
                dungeon,
                room: u8::try_from(room).ok()?,
                object,
            })
        })
        .collect()
}

/// What the engine asks on a map.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Question {
    /// Which dungeon to enter, in the order it is asked.
    Enter(Vec<Dungeon>),
    /// Which room of this one is next, likewise.
    Go(Dungeon, Vec<u8>),
}

impl Question {
    /// The question in a resolving venture's `options`, or `None` where they
    /// are any other choice.
    #[must_use]
    pub fn of(options: &[CastModeDesc]) -> Option<Self> {
        match options.first()?.kind {
            CastModeKind::Dungeon(_) => options
                .iter()
                .map(|option| match option.kind {
                    CastModeKind::Dungeon(dungeon) => Some(dungeon),
                    _ => None,
                })
                .collect::<Option<_>>()
                .map(Self::Enter),
            CastModeKind::DungeonRoom { dungeon, .. } => options
                .iter()
                .map(|option| match option.kind {
                    CastModeKind::DungeonRoom { dungeon: of, room } if of == dungeon => {
                        dungeon.room_name(room).map(|_| room)
                    }
                    _ => None,
                })
                .collect::<Option<_>>()
                .map(|rooms| Self::Go(dungeon, rooms)),
            _ => None,
        }
    }

    /// The same, off the engine's question, with the player it asks.
    #[must_use]
    pub fn asked(pending: &Pending) -> Option<(PlayerId, Self)> {
        let Pending::ChooseCastMode {
            player, options, ..
        } = pending
        else {
            return None;
        };
        Self::of(options).map(|question| (*player, question))
    }

    /// How many answers it has.
    #[must_use]
    pub const fn len(&self) -> usize {
        match self {
            Self::Enter(dungeons) => dungeons.len(),
            Self::Go(_, rooms) => rooms.len(),
        }
    }

    /// Whether there is nothing to choose, which the engine never asks.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// What answer `index` enters, by its printed name.
    #[must_use]
    pub fn place(&self, index: usize) -> Option<&'static str> {
        match self {
            Self::Enter(dungeons) => dungeons.get(index).map(|dungeon| dungeon.name()),
            Self::Go(dungeon, rooms) => dungeon.room_name(*rooms.get(index)?),
        }
    }

    /// The answer a step away from `chosen`, round and round. The first step
    /// takes the first answer, whichever way it goes: nothing is chosen yet.
    #[must_use]
    pub fn step(&self, chosen: Option<usize>, forward: bool) -> Option<usize> {
        walk(chosen, self.len(), forward)
    }
}

/// `at`, one on or one back of `count`, round and round; the first of them
/// where nothing is taken yet.
#[must_use]
pub fn walk(at: Option<usize>, count: usize, forward: bool) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match at {
        None => 0,
        Some(at) if forward => {
            if at >= last {
                0
            } else {
                at + 1
            }
        }
        Some(at) => at.checked_sub(1).unwrap_or(last),
    })
}

/// How a room is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RoomState {
    /// The shown player is in it.
    Here,
    /// They came through it, or somebody else stands in it.
    Walked,
    /// It is one step away.
    Next,
    /// It can still be entered, farther on: it lies in thin mist.
    Ahead,
    /// It cannot any more.
    Closed,
    /// The question offers it.
    Offered,
    /// It is the answer so far.
    Chosen,
}

/// How a way is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WayState {
    /// The shown player went along it.
    Walked,
    /// It leaves the room they are in.
    Open,
    /// It can still be walked.
    Ahead,
    /// It cannot any more.
    Closed,
}

/// One dungeon as a map shows it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Shown {
    /// Which.
    pub dungeon: Dungeon,
    /// The room the shown player is in; none in a dungeon not entered yet.
    pub here: Option<u8>,
    /// The rooms they are known to have come through, that one the last.
    pub route: Vec<u8>,
    /// The rooms others stand in.
    pub others: Vec<u8>,
    /// The rooms the question offers, in its order.
    pub offered: Vec<u8>,
    /// The offered room that is the answer so far.
    pub chosen: Option<u8>,
}

impl Shown {
    /// `whose` map with nothing asked: everybody's in `travellers` who is in
    /// a dungeon of that name stands on it.
    #[must_use]
    pub fn walked(whose: &Traveller, travellers: &[Traveller], walks: &Walks) -> Self {
        Self {
            dungeon: whose.dungeon,
            here: Some(whose.room),
            route: walks.route(whose),
            others: travellers
                .iter()
                .filter(|at| at.player != whose.player && at.dungeon == whose.dungeon)
                .map(|at| at.room)
                .collect(),
            offered: Vec::new(),
            chosen: None,
        }
    }

    /// The map `question` is answered on, with answer `chosen` taken so far;
    /// `now` is the asked player's own, where they are in a dungeon. Asked
    /// for a dungeon, it is the taken one's, and the first one's until one is
    /// taken.
    #[must_use]
    pub fn asked(question: &Question, chosen: Option<usize>, now: Option<Self>) -> Self {
        let (dungeon, offered) = match question {
            Question::Enter(dungeons) => (
                chosen
                    .and_then(|index| dungeons.get(index))
                    .or(dungeons.first())
                    .copied()
                    .unwrap_or(Dungeon::LostMine),
                Vec::new(),
            ),
            Question::Go(dungeon, rooms) => (*dungeon, rooms.clone()),
        };
        Self {
            chosen: chosen.and_then(|index| offered.get(index)).copied(),
            offered,
            ..now.filter(|now| now.dungeon == dungeon).unwrap_or(Self {
                dungeon,
                here: None,
                route: Vec::new(),
                others: Vec::new(),
                offered: Vec::new(),
                chosen: None,
            })
        }
    }

    /// How `room` is drawn. While a room is chosen, what that choice gives
    /// up is closed: the map says what lies behind each way before it is
    /// taken.
    #[must_use]
    pub fn room(&self, room: u8) -> RoomState {
        if self.here == Some(room) {
            RoomState::Here
        } else if self.chosen == Some(room) {
            RoomState::Chosen
        } else if self.offered.contains(&room) {
            RoomState::Offered
        } else if self.route.contains(&room) || self.others.contains(&room) {
            RoomState::Walked
        } else if self.offered.is_empty()
            && self
                .here
                .map_or(room == 0, |here| self.dungeon.next(here).contains(&room))
        {
            RoomState::Next
        } else if self
            .chosen
            .or(self.here)
            .is_none_or(|from| reaches(self.dungeon, from, room))
        {
            RoomState::Ahead
        } else {
            RoomState::Closed
        }
    }

    /// How the way between two rooms is drawn.
    #[must_use]
    pub fn way(&self, from: u8, to: u8) -> WayState {
        if self.route.windows(2).any(|step| step == [from, to]) {
            return WayState::Walked;
        }
        if self.here == Some(from) && self.chosen.is_none_or(|chosen| chosen == to) {
            return WayState::Open;
        }
        let ahead = self
            .chosen
            .or(self.here)
            .is_none_or(|at| at == from || reaches(self.dungeon, at, from));
        if ahead {
            WayState::Ahead
        } else {
            WayState::Closed
        }
    }

    /// `room`'s name, and whether the marker is in it.
    #[must_use]
    pub fn heading(&self, room: u8, lang: Lang) -> String {
        let name = self.dungeon.room_name(room).unwrap_or_default();
        if self.here == Some(room) {
            format!("{name} {}", Phrase::DungeonHere.text(lang))
        } else {
            name.to_string()
        }
    }

    /// What `room` does, as printed.
    #[must_use]
    pub fn effect(&self, room: u8) -> &'static str {
        self.dungeon
            .room_effects()
            .get(usize::from(room))
            .copied()
            .unwrap_or_default()
    }

    /// The room its words are about while no other is pointed at: the
    /// marker's, or the entrance.
    #[must_use]
    pub fn read(&self) -> u8 {
        self.here.unwrap_or_default()
    }
}

/// How long the marker walks to the next room, in seconds.
pub const WALK: f32 = 0.6;
/// How long the new room stands lit where nothing may move, in seconds.
pub const LIT: f32 = 1.2;

/// A marker that has just moved.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Walk {
    /// Whose.
    pub player: PlayerId,
    /// The room it left.
    pub from: u8,
    age: f32,
}

impl Walk {
    /// How far along it is, zero to one, slowing at both ends.
    #[must_use]
    pub fn along(&self) -> f32 {
        let t = (self.age / WALK).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// A light that swells and goes once on the way, 0 to 1 and back.
    #[must_use]
    pub fn pulse(&self) -> f32 {
        ((self.age / WALK).clamp(0.0, 1.0) * std::f32::consts::PI)
            .sin()
            .max(0.0)
    }

    /// Seconds since the marker stood in its new room, below zero while it is
    /// on its way.
    #[must_use]
    pub fn since_arrival(&self) -> f32 {
        self.age - WALK
    }
}

/// What one view moved through the dungeons.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Steps {
    /// Who went on to another room.
    pub walked: Vec<PlayerId>,
    /// Who completed a dungeon.
    pub completed: Vec<PlayerId>,
}

/// The room last seen of every player in a dungeon, and the markers moving.
///
/// Read off the difference between two views, beside them and not in the map
/// ([`crate::lifeflash`] says why): the map is drawn again by the very move.
#[derive(Clone, Default, Debug)]
pub struct Walks {
    last: Vec<Traveller>,
    /// How many dungeons every player had completed.
    completed: Vec<(PlayerId, u8)>,
    /// The markers moving.
    moving: Vec<Walk>,
    /// Every route watched, by the dungeon it leads through.
    routes: Vec<(ObjectId, Vec<u8>)>,
}

impl Walks {
    /// Takes a new view. A player seen in a dungeon for the first time has
    /// walked nowhere, and neither has one who entered another dungeon. Says
    /// who went on and who completed one.
    pub fn read(&mut self, view: &PlayerView) -> Steps {
        let mut steps = Steps::default();
        for seat in &view.seats {
            let count = seat.dungeons_completed;
            match self
                .completed
                .iter_mut()
                .find(|(who, _)| *who == seat.player)
            {
                Some((_, last)) => {
                    if count > std::mem::replace(last, count) {
                        steps.completed.push(seat.player);
                    }
                }
                None => self.completed.push((seat.player, count)),
            }
        }
        let now = travellers(view);
        self.routes
            .retain(|(dungeon, _)| now.iter().any(|at| at.object == *dungeon));
        for at in &now {
            self.follow(*at);
            let Some(was) = self.last.iter().find(|was| was.player == at.player) else {
                continue;
            };
            if was.object == at.object && reaches(at.dungeon, was.room, at.room) {
                self.moving.retain(|walk| walk.player != at.player);
                self.moving.push(Walk {
                    player: at.player,
                    from: was.room,
                    age: 0.0,
                });
                steps.walked.push(at.player);
            }
        }
        self.last = now;
        steps
    }

    /// Writes `at`'s step into the route it is on. A route that does not lead
    /// here (a first view, a replay turned back) is told afresh.
    fn follow(&mut self, at: Traveller) {
        let known = self.routes.iter_mut().find(|(of, _)| *of == at.object);
        let Some((_, route)) = known else {
            self.routes
                .push((at.object, certain(at.dungeon, 0, at.room)));
            return;
        };
        match route.last() {
            Some(&last) if last == at.room => {}
            Some(&last) if reaches(at.dungeon, last, at.room) => {
                route.extend(certain(at.dungeon, last, at.room).into_iter().skip(1));
            }
            _ => *route = certain(at.dungeon, 0, at.room),
        }
    }

    /// The rooms `at` is known to have come through, their own the last.
    #[must_use]
    pub fn route(&self, at: &Traveller) -> Vec<u8> {
        self.routes
            .iter()
            .find(|(of, route)| *of == at.object && route.last() == Some(&at.room))
            .map_or_else(
                || certain(at.dungeon, 0, at.room),
                |(_, route)| route.clone(),
            )
    }

    /// Moves every marker `dt` seconds on and drops the ones long arrived.
    pub fn tick(&mut self, dt: f32) {
        for walk in &mut self.moving {
            walk.age += dt;
        }
        self.moving.retain(|walk| walk.age < LIT);
    }

    /// Whether every marker stands.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.moving.is_empty()
    }

    /// `player`'s, if it has just moved.
    #[must_use]
    pub fn of(&self, player: PlayerId) -> Option<&Walk> {
        self.moving.iter().find(|walk| walk.player == player)
    }
}

#[cfg(test)]
mod tests;
