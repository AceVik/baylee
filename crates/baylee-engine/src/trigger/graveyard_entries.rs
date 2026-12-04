//! Forward-looking graveyard arrival triggers (CR 603.6c, 603.10).

use super::{
    PendingTrigger, ability_context, eval, events, freeze_trigger, graveyard_observers, matching,
    triggered_parts, was_phased_out_at,
};
use crate::event::{GameEvent, JournalEntry};
use crate::object::{GameObject, Rider, Status};
use crate::state::{CardLookup, GameState};
use crate::text_changes::TextChangeMap;
use crate::zone::{Zone, ZoneLocation};
use baylee_cards_dsl::{AbilityDef, Trigger, TriggerZone};
use baylee_core::ids::DamageSourceRef;
use smallvec::SmallVec;

pub(super) fn collect(
    state: &GameState,
    lookup: &impl CardLookup,
    journal: &[JournalEntry],
    triggers: &mut Vec<PendingTrigger>,
) {
    if state.bases.watches_graveyard_arrivals {
        collect_at(state, lookup, journal, None, triggers);
    }
}

pub(crate) fn watches_graveyard_arrivals(ability: &'static AbilityDef) -> bool {
    triggered_parts(ability).is_some_and(|firing| reads_arrival(firing.trigger))
}

const fn reads_arrival(trigger: &Trigger) -> bool {
    matches!(
        trigger,
        Trigger::CardPutIntoGraveyard(_) | Trigger::SelfPutIntoGraveyard
    )
}

fn arriving_object(event: &GameEvent) -> Option<baylee_core::ids::ObjectId> {
    match *event {
        GameEvent::ZoneChanged {
            object,
            from,
            to: Zone::Graveyard,
            ..
        } if from != Zone::Graveyard => Some(object),
        _ => None,
    }
}

/// Read the post-event battlefield before the next instruction can change a
/// permanent in the same incarnation, e.g. by turning it face down.
pub(crate) fn capture(state: &mut GameState, since: u64) {
    if !state.bases.watches_graveyard_arrivals {
        return;
    }
    let start = state.journal.unclosed_zone_changes_since(since);
    if !state.journal.entries()[start..]
        .iter()
        .any(|entry| arriving_object(&entry.event).is_some())
    {
        return;
    }
    let lookup = state.bases.clone();
    state.sync_board_rules(lookup.as_ref());
    state.refresh_characteristics();
    let mut triggers = Vec::new();
    collect_at(
        state,
        lookup.as_ref(),
        &state.journal.entries()[start..],
        Some(state.journal.last_seq()),
        &mut triggers,
    );
    for trigger in &mut triggers {
        freeze_trigger(state, trigger);
    }
    state.journal.close_graveyard_arrivals(start, triggers);
}

fn collect_at(
    state: &GameState,
    lookup: &impl CardLookup,
    journal: &[JournalEntry],
    same_event_end: Option<u64>,
    triggers: &mut Vec<PendingTrigger>,
) {
    let arrivals: SmallVec<[_; 4]> = journal
        .iter()
        .filter_map(|entry| {
            if entry.zone_change_end.is_some() {
                return None;
            }
            let object = arriving_object(&entry.event)?;
            let current = state.object_or_departed(object)?;
            let moves = events::object_moves(journal, true, object);
            let object = events::exact_object_at_event(state, current, &moves, entry.seq)?;
            (object.zone == Zone::Graveyard).then_some((entry, object))
        })
        .collect();
    if arrivals.is_empty() {
        return;
    }

    let changes = events::control_changes(journal);
    for source in observers(state, lookup, journal, &arrivals) {
        let Some(current) = state.object_or_departed(source.id) else {
            continue;
        };
        let emblem_after = source.riders.iter().find_map(|rider| match rider {
            Rider::GraveyardEmblemAfter(after) => Some(*after),
            _ => None,
        });
        let moves = events::object_moves(journal, true, source.id);
        let list = source.ability_list(lookup);
        for (index, ability) in list.abilities.iter().enumerate() {
            let Some(firing) = triggered_parts(ability) else {
                continue;
            };
            if !reads_arrival(firing.trigger)
                || !functions_in(firing.zone, source.zone)
                || crate::layers::ability_is_lost(state, source, index as u32)
            {
                continue;
            }
            let context = ability_context(state, source, &list, index);
            for &(entry, card) in &arrivals {
                if emblem_after.is_some_and(|after| entry.seq <= after) {
                    continue;
                }
                // All cards in one simultaneous instruction see the same
                // observers. A later instruction may move an observer away.
                let end = same_event_end.unwrap_or(entry.seq);
                let Some(at_event) = events::exact_object_at_event(state, current, &moves, end)
                else {
                    continue;
                };
                if at_event.version != source.version {
                    continue;
                }
                let phased = source.status.contains(Status::PHASED_OUT);
                if source.zone == Zone::Battlefield
                    && if same_event_end.is_some() {
                        phased
                    } else {
                        was_phased_out_at(journal, source.id, phased, end, false)
                    }
                {
                    continue;
                }
                let controller = if source.zone == Zone::Battlefield {
                    events::observer_controller_at(source, end, &changes, &moves)
                } else {
                    source.owner
                };
                let matched = match firing.trigger {
                    Trigger::CardPutIntoGraveyard(filter) => {
                        card.is_card()
                            && eval::matches_with_context(filter, state, card, controller, context)
                    }
                    Trigger::SelfPutIntoGraveyard => {
                        source.id == card.id && source.version == card.version
                    }
                    _ => unreachable!("an arrival trigger"),
                };
                if !matched
                    || firing.condition.is_some_and(|condition| {
                        !eval::condition_with_event(
                            state,
                            controller,
                            context,
                            condition,
                            Some(source.version),
                            Some(DamageSourceRef {
                                object: card.id,
                                version: card.version,
                            }),
                        )
                    })
                {
                    continue;
                }
                let count = if source.zone == Zone::Battlefield {
                    matching::trigger_count_for_source_at(
                        state,
                        firing.trigger,
                        source,
                        controller,
                        Some(entry),
                    )
                } else {
                    1
                };
                for _ in 0..count {
                    triggers.push(PendingTrigger {
                        source: source.id,
                        source_version: Some(source.version),
                        ability_index: index as u32,
                        abilities: Some(list.clone()),
                        text: TextChangeMap::IDENTITY,
                        controller,
                        timestamp: source.timestamp,
                        event_object: Some(card.id),
                        event_object_identity: Some((
                            card.version,
                            card.characteristics().power.unwrap_or_default(),
                        )),
                        event_mana_value: Some(card.characteristics().mana_value()),
                        event_player: Some(card.owner),
                        event_ability: None,
                        event_subject: None,
                        event_tap_snapshot: None,
                        event_departure: None,
                        event_mana: None,
                        event_amount: None,
                        counter_source_version: None,
                        related_objects: None,
                        found_objects: None,
                        grantor: None,
                        implicit_target: None,
                        synthetic_effects: None,
                        synthetic_target: None,
                        synthetic_condition: None,
                        once_per_turn: firing.once_per_turn,
                        chosen_mode: None,
                        in_chosen_order: false,
                    });
                }
            }
        }
    }
}

fn observers<'a>(
    state: &'a GameState,
    lookup: &impl CardLookup,
    journal: &[JournalEntry],
    arrivals: &[(&JournalEntry, &'a GameObject)],
) -> SmallVec<[&'a GameObject; 4]> {
    let mut observers = graveyard_observers(state, lookup, journal, true);
    observers.extend(super::emblems::command_emblems(state));
    // Tokens can lose their arena slot before the next trigger scan. Their
    // exact graveyard incarnation is still available for the self trigger.
    observers.extend(
        arrivals
            .iter()
            .filter_map(|(_, object)| (!object.is_card()).then_some(*object)),
    );
    observers.extend(
        state
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .filter_map(|id| state.object(*id)),
    );
    for entry in journal {
        let GameEvent::ZoneChanged {
            object,
            from: Zone::Battlefield,
            ..
        } = entry.event
        else {
            continue;
        };
        if let Some(departure) = &entry.departure {
            observers.extend(state.source_object(DamageSourceRef {
                object,
                version: departure.version,
            }));
        }
    }
    observers.retain(|source| {
        source.abilities(lookup).iter().any(|ability| {
            triggered_parts(ability).is_some_and(|firing| {
                reads_arrival(firing.trigger) && functions_in(firing.zone, source.zone)
            })
        })
    });
    observers.sort_unstable_by_key(|object| (object.id, object.version));
    observers.dedup_by_key(|object| (object.id, object.version));
    observers
}

const fn functions_in(trigger_zone: TriggerZone, object_zone: Zone) -> bool {
    matches!(
        (trigger_zone, object_zone),
        (TriggerZone::Graveyard, Zone::Graveyard)
            | (TriggerZone::Exile, Zone::Exile)
            | (
                TriggerZone::Command | TriggerZone::BattlefieldOrCommand,
                Zone::Command
            )
            | (
                TriggerZone::Battlefield | TriggerZone::BattlefieldOrCommand,
                Zone::Battlefield
            )
    )
}
