//! "Whenever a spell or ability you control causes one or more cards to be
//! exiled from an opponent's library" ([`Trigger::ExiledFromLibraryBy`]).
//!
//! [`Trigger::ExiledFromLibraryBy`]: baylee_cards_dsl::Trigger::ExiledFromLibraryBy

use super::event_groups;
use crate::event::{Cause, GameEvent, JournalEntry};
use crate::state::GameState;
use crate::zone::Zone;
use baylee_cards_dsl::PlayerRel;
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

/// The cards of one player that were exiled from a library together with the
/// one `event` is about, by an effect of a player `by` names; only on the
/// first of them. Together is what every other "one or more" trigger means by
/// it ([`event_groups::breaks_zone_run`]): two instructions of one resolution
/// with nothing between them are taken as one. Who exiled a card was noted as
/// it moved (`PerTurn::library_exiles`), so one that has left exile again
/// since, cast or put into a hand by the same resolution, is among them as the
/// card it was in exile.
pub(super) fn exiled_from_library(
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    source: ObjectId,
    by: PlayerRel,
    whose: PlayerRel,
) -> Option<Vec<DamageSourceRef>> {
    let by = crate::eval::players_for_source(by, state, you, Some(source))?;
    let whose = crate::eval::players_for_source(whose, state, you, Some(source))?;
    let exiled = |entry: &JournalEntry| {
        let GameEvent::ZoneChanged {
            object,
            from: Zone::Library,
            to: Zone::Exile,
            cause,
            ..
        } = entry.event
        else {
            return None;
        };
        let owner = state.object(object)?.owner;
        let noted = &state.per_turn.library_exiles.0.items;
        let &(_, exiler, card) = noted.iter().find(|(seq, ..)| *seq == entry.seq)?;
        (cause != Cause::Cost && whose.contains(&owner) && by.contains(&exiler))
            .then_some((owner, card))
    };
    let at = event_groups::index_of_event(event, batch)?;
    let (owner, _) = exiled(&batch[at])?;
    let together = |entry: &&JournalEntry| !event_groups::breaks_zone_run(&entry.event);
    let of_owner = |entry: &JournalEntry| {
        exiled(entry)
            .filter(|(whose, _)| *whose == owner)
            .map(|(_, card)| card)
    };
    if batch[..at]
        .iter()
        .rev()
        .take_while(together)
        .any(|entry| of_owner(entry).is_some())
    {
        return None;
    }
    Some(
        batch[at..]
            .iter()
            .take_while(together)
            .filter_map(of_owner)
            .collect(),
    )
}
