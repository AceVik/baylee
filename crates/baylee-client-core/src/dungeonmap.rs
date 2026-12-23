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
//! through, so a map says where the marker stands, what can still be reached
//! from there and what cannot. It never claims a room was entered.
//!
//! The table's half (`hud::dungeonmap` in the client) spawns what is measured
//! here; a question about the next room or the dungeon to enter is answered
//! on the same map.

use crate::annotations::Bounds;
use crate::i18n::{Lang, Phrase};
use baylee_core::dungeon::Dungeon;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::types::TypeSet;
use baylee_engine::choice::{CastModeDesc, CastModeKind, Pending};
use baylee_view::PlayerView;
use glam::Vec2;

/// The measures of a map: a table's, and a phone's, whose rooms are pressed
/// with a finger and have less paper to stand on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Scale {
    /// Between two columns, and between two rooms of one.
    pub gap: Vec2,
    /// A room's height.
    pub height: f32,
}

impl Scale {
    /// At the table.
    pub const TABLE: Self = Self {
        gap: Vec2::new(28.0, 12.0),
        height: 52.0,
    };
    /// On a phone: every room is still a finger tall.
    pub const PHONE: Self = Self {
        gap: Vec2::new(16.0, 8.0),
        height: 44.0,
    };

    /// A phone's, where a finger is `tall` in the layout's own pixels: a
    /// table squeezed into a phone's window has more of them to a finger.
    #[must_use]
    pub const fn finger(tall: f32) -> Self {
        Self {
            height: tall,
            ..Self::PHONE
        }
    }
}

/// The width a room's name reads in on two lines.
pub const NARROW: f32 = 96.0;
/// The widest a room is drawn.
pub const WIDE: f32 = 168.0;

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

/// One way, drawn as straight lines through `points`.
#[derive(Clone, PartialEq, Debug)]
pub struct Way {
    /// The room it leaves.
    pub from: u8,
    /// The room it enters.
    pub to: u8,
    /// Its ends and the slots it passes, left to right.
    pub points: Vec<Vec2>,
}

/// A map measured out: where every room and way stands, from its top left.
#[derive(Clone, PartialEq, Debug)]
pub struct Chart {
    /// Which dungeon.
    pub dungeon: Dungeon,
    /// How much paper it takes.
    pub size: Vec2,
    /// Every room's box, by its graph index.
    pub rooms: Vec<Bounds>,
    /// Every way.
    pub ways: Vec<Way>,
}

/// How wide a map of `dungeon` is with every room `room` wide.
#[must_use]
#[allow(clippy::cast_precision_loss)] // a handful of columns
pub fn width(dungeon: Dungeon, scale: Scale, room: f32) -> f32 {
    let columns = columns(dungeon).len() as f32;
    columns.mul_add(room, (columns - 1.0) * scale.gap.x)
}

impl Chart {
    /// Measures `dungeon` out on paper `inner` wide. Rooms share the width
    /// and are never wider than [`WIDE`]; where [`NARROW`] ones do not fit
    /// they are narrower rather than past the paper's edge.
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // a handful of columns and rows
    pub fn of(dungeon: Dungeon, inner: f32, scale: Scale) -> Self {
        let columns = columns(dungeon);
        let across = columns.len() as f32;
        let wide = ((inner - (across - 1.0) * scale.gap.x) / across).clamp(1.0, WIDE);
        let room = Vec2::new(wide, scale.height);
        let step = room + scale.gap;
        let tallest = columns.iter().map(Vec::len).max().unwrap_or(0) as f32;
        let size = Vec2::new(across, tallest) * step - scale.gap;
        let mut rooms = vec![
            Bounds {
                min: Vec2::ZERO,
                max: Vec2::ZERO
            };
            dungeon.rooms().len()
        ];
        let mut slots = Vec::new();
        for (column, cells) in columns.iter().enumerate() {
            let tall = (cells.len() as f32).mul_add(step.y, -scale.gap.y);
            for (row, cell) in cells.iter().enumerate() {
                let min = Vec2::new(
                    column as f32 * step.x,
                    (row as f32).mul_add(step.y, (size.y - tall) * 0.5),
                );
                match *cell {
                    Cell::Room(index) => {
                        rooms[usize::from(index)] = Bounds {
                            min,
                            max: min + room,
                        }
                    }
                    Cell::Way(from, to) => slots.push(((from, to), min + room * 0.5)),
                }
            }
        }
        let mut ways = Vec::new();
        for from in (0_u8..).take(rooms.len()) {
            for &to in dungeon.next(from) {
                let (left, right) = (rooms[usize::from(from)], rooms[usize::from(to)]);
                let mut points = vec![Vec2::new(left.max.x, f32::midpoint(left.min.y, left.max.y))];
                for (_, middle) in slots.iter().filter(|(way, _)| *way == (from, to)) {
                    let half = Vec2::new(room.x * 0.5, 0.0);
                    points.extend([*middle - half, *middle + half]);
                }
                points.push(Vec2::new(
                    right.min.x,
                    f32::midpoint(right.min.y, right.max.y),
                ));
                ways.push(Way { from, to, points });
            }
        }
        Self {
            dungeon,
            size,
            rooms,
            ways,
        }
    }
}

/// Whether room `to` can still be entered from room `from`.
#[must_use]
pub fn reaches(dungeon: Dungeon, from: u8, to: u8) -> bool {
    dungeon
        .next(from)
        .iter()
        .any(|&next| next == to || reaches(dungeon, next, to))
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
    /// The marker is in it.
    Here,
    /// It can still be entered.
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
    /// It leaves the marker's room.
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
    /// Where the marker stands; nowhere on a dungeon not entered yet.
    pub here: Option<u8>,
    /// The rooms the question offers, in its order.
    pub offered: Vec<u8>,
    /// The offered room that is the answer so far.
    pub chosen: Option<u8>,
}

impl Shown {
    /// `traveller`'s map with nothing asked.
    #[must_use]
    pub const fn walked(traveller: &Traveller) -> Self {
        Self {
            dungeon: traveller.dungeon,
            here: Some(traveller.room),
            offered: Vec::new(),
            chosen: None,
        }
    }

    /// The map `question` is answered on, with answer `chosen` taken so far.
    /// Asked for a dungeon, it is the taken one's, and the first one's until
    /// one is taken.
    #[must_use]
    pub fn asked(question: &Question, chosen: Option<usize>, here: Option<Traveller>) -> Self {
        match question {
            Question::Enter(dungeons) => Self {
                dungeon: chosen
                    .and_then(|index| dungeons.get(index))
                    .or(dungeons.first())
                    .copied()
                    .unwrap_or(Dungeon::LostMine),
                here: None,
                offered: Vec::new(),
                chosen: None,
            },
            Question::Go(dungeon, rooms) => Self {
                dungeon: *dungeon,
                here: here.filter(|at| at.dungeon == *dungeon).map(|at| at.room),
                offered: rooms.clone(),
                chosen: chosen.and_then(|index| rooms.get(index)).copied(),
            },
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
pub const WALK: f32 = 0.3;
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
}

/// The room last seen of every player in a dungeon, and the markers moving.
///
/// Read off the difference between two views, beside them and not in the map
/// ([`crate::lifeflash`] says why): the map is drawn again by the very move.
#[derive(Clone, Default, Debug)]
pub struct Walks {
    last: Vec<Traveller>,
    walks: Vec<Walk>,
}

impl Walks {
    /// Takes a new view. A player seen in a dungeon for the first time has
    /// walked nowhere, and neither has one who entered another dungeon.
    pub fn read(&mut self, view: &PlayerView) {
        let now = travellers(view);
        for at in &now {
            let Some(was) = self.last.iter().find(|was| was.player == at.player) else {
                continue;
            };
            if was.dungeon == at.dungeon && reaches(at.dungeon, was.room, at.room) {
                self.walks.retain(|walk| walk.player != at.player);
                self.walks.push(Walk {
                    player: at.player,
                    from: was.room,
                    age: 0.0,
                });
            }
        }
        self.last = now;
    }

    /// Moves every marker `dt` seconds on and drops the ones long arrived.
    pub fn tick(&mut self, dt: f32) {
        for walk in &mut self.walks {
            walk.age += dt;
        }
        self.walks.retain(|walk| walk.age < LIT);
    }

    /// Whether every marker stands.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.walks.is_empty()
    }

    /// `player`'s, if it has just moved.
    #[must_use]
    pub fn of(&self, player: PlayerId) -> Option<&Walk> {
        self.walks.iter().find(|walk| walk.player == player)
    }
}

#[cfg(test)]
mod tests;
