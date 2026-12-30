//! What single planes of 2009 need beside the rules of Planechase itself
//! ([`crate::planar`]).
//!
//! Planechase, lane B: the engine side of the planes' own effects goes here;
//! the dispatch in `resolve` already calls it.
use super::Resolution;
use crate::choice::Pending;
use crate::state::GameState;

/// *Pools of Becoming*: reveals the top `count` cards of the planar deck,
/// triggers each one's chaos ability (CR 311.7) and asks in which order they
/// go to the bottom.
///
/// Planechase, lane B: does nothing yet.
pub(super) const fn chaos_of_revealed_planes(
    _state: &mut GameState,
    _res: &mut Resolution,
    _count: u8,
) -> Option<Pending> {
    None
}
