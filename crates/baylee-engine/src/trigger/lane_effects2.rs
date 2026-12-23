//! "Whenever a spell or ability you control causes one or more cards to be
//! exiled from an opponent's library" ([`Trigger::ExiledFromLibraryBy`]).
//!
//! [`Trigger::ExiledFromLibraryBy`]: baylee_cards_dsl::Trigger::ExiledFromLibraryBy

use super::event_groups;
use crate::event::{Cause, GameEvent, JournalEntry};
use crate::object::Rider;
use crate::state::GameState;
use crate::zone::Zone;
use baylee_cards_dsl::PlayerRel;
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

/// The cards of one player that were exiled from a library together with the
/// one `event` is about, by an effect of a player `by` names; only on the
/// first of them. Together is what every other "one or more" trigger means by it
/// ([`event_groups::breaks_zone_run`]): two instructions of one resolution
/// with nothing between them are taken as one. Who exiled a card is written on it as it moves
/// ([`Rider::ExiledBy`]), so one that has left exile again since is not told
/// apart from any other and is not among them.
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
    let exiled = |event: &GameEvent| match *event {
        GameEvent::ZoneChanged {
            object,
            from: Zone::Library,
            to: Zone::Exile,
            cause,
            ..
        } if cause != Cause::Cost => state.object(object).filter(|card| {
            card.zone == Zone::Exile
                && whose.contains(&card.owner)
                && card
                    .riders
                    .iter()
                    .any(|rider| matches!(rider, Rider::ExiledBy(player) if by.contains(player)))
        }),
        _ => None,
    };
    let owner = exiled(event)?.owner;
    let at = event_groups::index_of_event(event, batch)?;
    let together = |entry: &&JournalEntry| !event_groups::breaks_zone_run(&entry.event);
    let of_owner = |entry: &JournalEntry| exiled(&entry.event).filter(|card| card.owner == owner);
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
            .map(|card| DamageSourceRef {
                object: card.id,
                version: card.version,
            })
            .collect(),
    )
}
