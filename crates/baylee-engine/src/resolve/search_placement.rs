//! Move found cards after any Commander replacements have been chosen.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_cards_dsl::effect::Find;
use baylee_core::ids::DamageSourceRef;

#[derive(Clone, Debug, Hash)]
struct FoundCard {
    reference: DamageSourceRef,
    source: ZoneLocation,
    destination: ZoneLocation,
    find: Find,
}

/// A selection whose public reveal and any preceding shuffle have already run.
#[derive(Clone, Debug, Hash)]
pub struct Placement {
    cards: Vec<FoundCard>,
    library: PlayerId,
    receiver: PlayerId,
    shuffle_after: bool,
}

pub(super) fn chosen(
    state: &mut GameState,
    res: &mut Resolution,
    chosen: &[ObjectId],
    finds: &'static [Find],
    reveal: bool,
    library: PlayerId,
    receiver: PlayerId,
) -> Option<Pending> {
    // A conditional find reads the card before any member of the group moves.
    let cards = chosen
        .iter()
        .enumerate()
        .filter_map(|(at, &id)| {
            let object = state.object(id)?;
            let find = find_for(state, res, receiver, finds, at, id)?;
            // A card goes to its owner's hand or library (CR 400.3).
            let destination = match find.dest {
                SearchDest::Hand => ZoneLocation::Hand(object.owner),
                SearchDest::TopOfLibrary => ZoneLocation::Library(object.owner),
                SearchDest::Battlefield => ZoneLocation::Battlefield,
                SearchDest::Graveyard => ZoneLocation::Graveyard(object.owner),
                SearchDest::Exile => ZoneLocation::Exile(object.owner),
            };
            Some(FoundCard {
                reference: DamageSourceRef {
                    object: id,
                    version: object.version,
                },
                source: ZoneLocation::of(object.zone, object.zone_owner.unwrap_or(object.owner)),
                destination,
                find,
            })
        })
        .collect();
    if reveal && !chosen.is_empty() {
        state.journal.record(GameEvent::Revealed {
            player: receiver,
            cards: chosen.to_vec(),
        });
    }
    let shuffle_after = matches!(
        res.effects.get(res.pc),
        Some(Effect::SearchLibraryAndGraveyard { .. } | Effect::SearchLibraryOrGraveyard { .. })
    );
    // The effect's own sequence decides the shuffle timing. SearchLibraryBeforeShuffle
    // reserves it for a later explicit instruction.
    if !shuffle_after {
        search::finish_shuffle(state, res, library);
    }
    let placement = Placement {
        cards,
        library,
        receiver,
        shuffle_after,
    };
    let moves: Vec<_> = placement
        .cards
        .iter()
        .filter(|card| {
            matches!(
                card.destination,
                ZoneLocation::Hand(_) | ZoneLocation::Library(_)
            )
        })
        .map(|card| (card.reference.object, card.destination))
        .collect();
    if let Some(pending) = ask_selected_commander_replace(
        state,
        res,
        &moves,
        || AwaitingOp::SearchPlacement(Box::new(placement.clone())),
        &[],
    ) {
        return Some(pending);
    }
    place(state, res, placement);
    None
}

pub(super) fn place(state: &mut GameState, res: &mut Resolution, placement: Placement) {
    let Placement {
        cards,
        library,
        receiver,
        shuffle_after,
    } = placement;
    state.entries.set_putter(receiver);
    for FoundCard {
        reference,
        source,
        destination,
        find,
    } in cards
    {
        let id = reference.object;
        if !state
            .object(id)
            .is_some_and(|object| object.version == reference.version)
            || !state.zones.contains(id, source)
        {
            state.commander_redirect.retain(|(card, _)| *card != id);
            continue;
        }
        match find.dest {
            SearchDest::Graveyard | SearchDest::Exile => {
                search::put_found_with_link(state, res, receiver, id, find);
            }
            SearchDest::Hand | SearchDest::TopOfLibrary => {
                let _ = state.move_object(id, destination, ZonePosition::Top, Cause::Effect);
            }
            SearchDest::Battlefield => {
                if let Some(object) = state.object_mut(id) {
                    object.kind = ObjectKind::Permanent;
                    object.set_controller(receiver);
                }
                if find.tapped {
                    state.set_tapped(id, true);
                }
                let _ = state.move_object(id, destination, ZonePosition::Top, Cause::Effect);
                if let Some((kind, n)) = find.counter {
                    crate::entry::put_counters(state, res.controller, id, kind, n);
                }
                if let Some(reference) = crate::entry::battlefield_reference(state, id) {
                    res.subject.found.push(reference);
                }
            }
        }
    }
    if shuffle_after {
        search::finish_shuffle(state, res, library);
    }
}
