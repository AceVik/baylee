//! "An opponent chooses one of those piles", of two piles the ability has
//! already made (`Effect::ChooseGivenPile`, CR 700.3).

use baylee_cards_dsl::{Effect, GivenPile, PlayerRel};
use baylee_core::ids::{DamageSourceRef, ObjectId};

use super::wave13a::{TwoPilesState, advance_branch_frame, two_piles_after_separation};
use super::{Resolution, subjects};
use crate::choice::Pending;
use crate::object::Status;
use crate::state::GameState;

/// Asks for the choice; the question about the piles and the branches after
/// it are those of `Effect::SeparateIntoTwoPiles`.
pub(super) fn start(
    state: &mut GameState,
    res: &mut Resolution,
    pile_chooser: PlayerRel,
    first: GivenPile,
    (chosen_pile, unchosen_pile): (&'static [Effect], &'static [Effect]),
    op: Effect,
) -> Option<Pending> {
    // Back here between the two branches, or after them.
    let after = res.effects.len().saturating_sub(res.pc + 1);
    if res
        .subject
        .branch_frames
        .last()
        .is_some_and(|frame| frame.tail_from_end == after)
    {
        advance_branch_frame(state, res, op);
        return None;
    }
    let cards: Vec<DamageSourceRef> = res
        .subject
        .remembered_objects
        .as_deref()
        .unwrap_or_default()
        .iter()
        .map(|entry| entry.reference)
        .collect();
    let first: Vec<ObjectId> = cards
        .iter()
        .enumerate()
        .filter(|(at, card)| match first {
            GivenPile::First(n) => *at < usize::from(n),
            GivenPile::FaceDown => state
                .object(card.object)
                .is_some_and(|o| o.status.contains(Status::FACE_DOWN)),
        })
        .map(|(_, card)| card.object)
        .collect();
    let candidates = cards
        .into_iter()
        .filter(|card| subjects::is_current(state, *card))
        .collect();
    let piles = TwoPilesState {
        candidates,
        pile_chooser,
        chosen_pile,
        unchosen_pile,
        op,
    };
    two_piles_after_separation(state, res, piles, &first)
}
