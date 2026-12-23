//! Booster draft: what a client and the host of a draft tell each other.
//! Dealing, the pod and the house drafter are `baylee-draft`, which only a
//! host links.

mod sets;
mod source;
mod wire;

use baylee_core::generated::index::{FOREST, ISLAND, MOUNTAIN, PLAINS, SWAMP};
use baylee_core::ids::CardIndex;
pub use sets::{DraftSet, DraftSets, FACES, MISSING_NAMED, PackKind, PackSlot, SlotKind};
pub use source::DraftSource;
pub use wire::{
    DraftAction, DraftLobby, DraftMatch, DraftPhase, DraftProduct, DraftRequest, DraftRoom,
    DraftStanding, DraftStandings, DraftTable, DraftView, MatchResult, ProductKind,
};

/// The land station. MTR 7.2 names exactly these five; snow basics and
/// Wastes must be drafted.
pub const BASICS: [CardIndex; 5] = [PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST];

/// CR 100.2b, counting only the main deck.
pub const MIN_MAIN: usize = 40;
/// The gateway's per-list bound.
pub const MAX_MAIN: usize = 250;
