//! A card put at a place in its owner's library ([`Effect::PutInLibrary`]).
//!
//! [`Effect::PutInLibrary`]: baylee_cards_dsl::Effect::PutInLibrary

use super::{GameState, Pending, Resolution, TargetSpec, eval, subjects, zones};
use crate::event::Cause;
use crate::object::{GameObject, ObjectKind, Status};
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_cards_dsl::{Filter, LibraryPlace};
use baylee_core::ids::ObjectId;
use smallvec::SmallVec;

pub(super) fn exec(
    state: &mut GameState,
    res: &mut Resolution,
    card: TargetSpec,
    departed: bool,
    place: LibraryPlace,
) -> Option<Pending> {
    let moves: Vec<(ObjectId, ZoneLocation)> = named(state, res, card, departed)
        .into_iter()
        .filter_map(|card| Some((card, ZoneLocation::Library(state.object(card)?.owner))))
        .collect();
    // CR 903.9b: a commander's owner may put it in the command zone.
    if let Some(pending) = super::ask_commander_replace(state, res, &moves) {
        return Some(pending);
    }
    // A host that is gone is not moved, and its owner shuffles all the same
    // (CR 701.24c).
    if moves.is_empty()
        && place == LibraryPlace::Shuffled
        && card == TargetSpec::Object(&Filter::AttachedToBySource)
        && let Some((host, _)) = super::source_attachment_lki(state, res.on_stack)
        && let Some(owner) = state.object(host).map(|host| host.owner)
    {
        state.shuffle_library(owner);
    }
    for (card, to) in moves {
        if let Some(object) = state.object_mut(card) {
            object.kind = ObjectKind::Card;
        }
        let position = match place {
            LibraryPlace::Beneath(above) => ZonePosition::Index(
                state
                    .zones
                    .list(to)
                    .len()
                    .saturating_sub(usize::from(above)),
            ),
            LibraryPlace::Bottom => ZonePosition::Bottom,
            LibraryPlace::Shuffled => ZonePosition::Top,
        };
        let _ = state.move_object(card, to, position, Cause::Effect);
        // Its owner shuffles whatever became of the card on its way (CR
        // 701.24c).
        if place == LibraryPlace::Shuffled
            && let ZoneLocation::Library(owner) = to
        {
            state.shuffle_library(owner);
        }
    }
    None
}

/// Whether a sweep takes `object`. A filter that names only the permanent the
/// source is attached to means the one it was last attached to when the source
/// has paid for the ability or has left since (CR 608.2h).
pub(super) fn swept(
    state: &GameState,
    res: &Resolution,
    filter: &Filter,
    object: &GameObject,
) -> bool {
    // COMPAT(rules_revision 6): below it only a source that was still there
    // found its permanent.
    if *filter == Filter::AttachedToBySource && state.rules_revision >= 6 {
        let host = super::attached_host(state, res);
        // A trigger on the source's own departure has nothing noted on it,
        // and the filter reads that departure itself.
        if host.is_some() || super::source_attachment_lki(state, res.on_stack).is_some() {
            return host.is_some_and(|(host, _)| host == object.id);
        }
    }
    eval::matches_with_context(filter, state, object, res.controller, res.rule_context())
}

/// The objects meant, as long as they are still what they were.
fn named(
    state: &GameState,
    res: &Resolution,
    card: TargetSpec,
    departed: bool,
) -> SmallVec<[ObjectId; 2]> {
    if card == TargetSpec::Object(&Filter::AttachedToBySource) && !res.targeted {
        return super::attached_host(state, res)
            .into_iter()
            .map(|(host, _)| host)
            .collect();
    }
    if card != TargetSpec::EventObject {
        return zones::moving_objects(state, res, card);
    }
    let subject = if departed {
        subjects::event_departed_to(state, res, &[Zone::Graveyard, Zone::Exile])
    } else {
        subjects::event(state, res).filter(|subject| {
            subjects::is_current(state, *subject)
                && state
                    .object(subject.object)
                    .is_some_and(|object| !object.status.contains(Status::PHASED_OUT))
        })
    };
    subject.into_iter().map(|subject| subject.object).collect()
}
