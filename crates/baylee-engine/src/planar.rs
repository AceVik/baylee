//! The planar deck, the plane it shows and the planar die of a Planechase
//! game (CR 901), played with one planar deck for the whole table (CR
//! 901.15).
//!
//! Planechase, lane A: the start, the roll, the planeswalk and the hand-over
//! to the next planar controller go here. A game without the mode has no
//! [`Planar`] and runs none of it.
use crate::state::GameState;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::preset::DeckEntry;
use smallvec::SmallVec;

/// What a Planechase game holds beside its zones.
///
/// The deck is a list here and no zone: its order is hidden from everybody,
/// and only the face-up plane is an object, in the command zone of its owner,
/// who is the planar controller (CR 311.2, CR 901.15b).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Planar {
    /// The face-down planar deck, the top card last. Never in a view, a log
    /// line or a fork.
    pub(crate) deck: Vec<DeckEntry>,
    /// The face-up plane; `None` until the opening hands are kept (CR 901.5).
    pub face_up: Option<ObjectId>,
    /// The planar controller (CR 311.5).
    pub controller: PlayerId,
    /// How often each seat took the special action of rolling the planar die
    /// this turn, which is what its next roll costs (CR 901.9).
    pub rolls: SmallVec<[u8; 8]>,
}

/// The planar controller planeswalks (CR 701.31). Without a planar deck it is
/// nothing (CR 701.31a).
///
/// Planechase, lane A: does nothing yet.
pub(crate) const fn planeswalk(_state: &mut GameState) {}
