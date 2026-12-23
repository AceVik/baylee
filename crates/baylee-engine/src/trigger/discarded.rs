//! Hand-only discard triggers retain the discarded incarnation and causing player.
#[allow(clippy::wildcard_imports)]
use super::*;

pub(super) fn collect(
    state: &GameState,
    lookup: &impl CardLookup,
    events: &[crate::event::JournalEntry],
    triggers: &mut Vec<PendingTrigger>,
) {
    collect_madness(state, events, triggers);
    collect_own_discards(state, lookup, events, triggers);
}

fn collect_madness(
    state: &GameState,
    events: &[crate::event::JournalEntry],
    triggers: &mut Vec<PendingTrigger>,
) {
    static MADNESS: &[baylee_cards_dsl::Effect] = &[baylee_cards_dsl::Effect::Madness];
    for entry in events {
        let GameEvent::MadnessExiled {
            object,
            version,
            owner,
        } = entry.event
        else {
            continue;
        };
        if state.has_left(owner) {
            continue;
        }
        // Triggering uses the discarded incarnation, even if a replacement
        // moves the exile card again before the trigger reaches the stack.
        let Some(card) = state.source_object(baylee_core::ids::DamageSourceRef { object, version })
        else {
            continue;
        };
        triggers.push(PendingTrigger {
            event_counters: None,
            text: TextChangeMap::IDENTITY,
            source: object,
            source_version: Some(version),
            ability_index: baylee_core::ids::AbilityRef::SYNTHETIC,
            abilities: None,
            controller: owner,
            timestamp: card.timestamp,
            event_object: Some(object),
            related_objects: None,
            found_objects: None,
            grantor: None,
            event_subject: None,
            event_ability: None,
            event_object_identity: Some((version, card.characteristics().power.unwrap_or(0))),
            counter_source_version: None,
            event_mana: None,
            event_mana_value: None,
            event_tap_snapshot: None,
            event_departure: None,
            event_amount: None,
            event_player: Some(owner),
            implicit_target: None,
            synthetic_effects: Some(MADNESS),
            once_per_turn: false,
            synthetic_target: None,
            chosen_mode: None,
            synthetic_condition: None,
            in_chosen_order: false,
        });
    }
}

fn collect_own_discards(
    state: &GameState,
    lookup: &impl CardLookup,
    events: &[crate::event::JournalEntry],
    triggers: &mut Vec<PendingTrigger>,
) {
    for entry in events {
        let GameEvent::Discarded {
            object,
            version,
            player,
            by,
            known: true,
        } = entry.event
        else {
            continue;
        };
        if state.has_left(player) {
            continue;
        }
        let by_opponent = by.is_some_and(|by| state.is_opponent(by, player));
        let Some(card) = state.source_object(baylee_core::ids::DamageSourceRef { object, version })
        else {
            continue;
        };
        let list = card.ability_list(lookup);
        for (index, ability) in list.abilities.iter().enumerate() {
            let Some(firing) = triggered_parts(ability) else {
                continue;
            };
            // "That player" is who made them discard it, or the player
            // themselves where nobody is asked for.
            let event_player = match firing.trigger {
                Trigger::DiscardedThisByOpponent if by_opponent => by,
                Trigger::DiscardedThis => Some(player),
                _ => continue,
            };
            let context = ability_context(state, card, &list, index);
            if !condition_matches(
                state,
                firing.condition,
                player,
                context,
                Some(version),
                Some(super::AskedOf {
                    trigger: firing.trigger,
                    entry,
                    batch: events,
                }),
            ) {
                continue;
            }
            let arrived_in_graveyard = version.checked_add(1).filter(|&next| {
                state.per_turn.discarded_to_graveyard.contains(&(
                    baylee_core::ids::DamageSourceRef {
                        object,
                        version: next,
                    },
                    player,
                ))
            });
            let (event_object_identity, event_departure) = match arrived_in_graveyard {
                Some(next) => (
                    Some((next, card.characteristics().power.unwrap_or(0))),
                    Some((player, card.characteristics().toughness.unwrap_or(0))),
                ),
                None => (
                    Some((version, card.characteristics().power.unwrap_or(0))),
                    None,
                ),
            };
            triggers.push(PendingTrigger {
                event_counters: None,
                text: TextChangeMap::IDENTITY,
                source: object,
                source_version: Some(version),
                ability_index: index as u32,
                abilities: Some(list.clone()),
                controller: player,
                timestamp: card.timestamp,
                event_object: Some(object),
                related_objects: None,
                found_objects: None,
                grantor: None,
                event_subject: None,
                event_ability: None,
                event_object_identity,
                counter_source_version: None,
                event_mana: None,
                event_mana_value: None,
                event_tap_snapshot: None,
                event_departure,
                event_amount: None,
                event_player,
                implicit_target: None,
                synthetic_effects: None,
                once_per_turn: firing.once_per_turn,
                synthetic_target: None,
                chosen_mode: None,
                synthetic_condition: None,
                in_chosen_order: false,
            });
        }
    }
}
