//! What kind of place a room is: the scene painted for it. A scene shows the
//! kind and never a printed card's picture; names and effects stay the
//! game's data.

use baylee_core::dungeon::Dungeon;

/// A kind of room, in the order the atlas of scenes holds them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(missing_docs)] // each names its own scene
#[repr(u8)]
pub enum Kind {
    Cave,
    Camp,
    Mine,
    Stores,
    Pool,
    Fungi,
    Temple,
    Gate,
    Stairs,
    Stall,
    Maze,
    Stones,
    Graves,
    Study,
    Trap,
    Veil,
    Sand,
    Pit,
    Idol,
    Forge,
    Well,
    Arena,
    Hoard,
    Throne,
}

/// The atlas: so many scenes to a row, and so many rows.
pub const ATLAS: [u8; 2] = [6, 4];

impl Kind {
    /// The column and the row of its scene in the atlas.
    #[must_use]
    pub const fn cell(self) -> [u8; 2] {
        [self as u8 % ATLAS[0], self as u8 / ATLAS[0]]
    }

    /// What kind of place `room` of `dungeon` is; a room no dungeon has is a
    /// cave.
    #[must_use]
    pub fn of(dungeon: Dungeon, room: u8) -> Self {
        use Kind::{
            Arena, Camp, Cave, Forge, Fungi, Gate, Graves, Hoard, Idol, Maze, Mine, Pit, Pool,
            Sand, Stairs, Stall, Stones, Stores, Study, Temple, Throne, Trap, Veil, Well,
        };
        let rooms: &[Self] = match dungeon {
            Dungeon::LostMine => &[Cave, Camp, Mine, Stores, Pool, Fungi, Temple],
            Dungeon::MadMage => &[Gate, Stairs, Stall, Cave, Maze, Stones, Graves, Mine, Study],
            Dungeon::Tomb => &[Trap, Veil, Sand, Pit, Idol],
            Dungeon::Undercity => &[Gate, Forge, Well, Trap, Arena, Hoard, Study, Graves, Throne],
        };
        rooms.get(usize::from(room)).copied().unwrap_or(Cave)
    }
}
