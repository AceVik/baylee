//! "When they lose the game, …" for as long as a player keeps a counter
//! (`Effect::WhenPlayerLoses`, CR 603.7, 603.10f).

use super::{Resolution, source_version};
use crate::state::{
    DelayedAction, DelayedTrigger, DelayedTriggerSpec, DelayedWhen, GameState, RememberedContext,
};
use crate::text_changes::RuleContext;
use baylee_cards_dsl::{CounterKind, Effect, Filter, PlayerRel};
use baylee_core::ids::{DamageSourceRef, PlayerId};

/// One delayed trigger for each of `who`. A player without the counter gets
/// none: "for as long as" had already ended (CR 611.2b).
pub(super) fn register(
    state: &mut GameState,
    res: &Resolution,
    who: PlayerRel,
    while_counter: Option<CounterKind>,
    remember: &'static Filter,
    effects: &'static [Effect],
) {
    let after = state.journal.last_seq();
    let source_version = source_version(state, res).unwrap_or(0);
    for player in super::players_of(who, state, res.controller, res) {
        let still = while_counter
            .is_none_or(|kind| crate::eval::player_counter_count(state, player, kind) > 0);
        if !still || state.has_left(player) {
            continue;
        }
        state.delayed.push(DelayedTrigger {
            controller: res.controller,
            when: DelayedWhen::PlayerLoses {
                player,
                while_counter,
                remember,
                after,
            },
            action: DelayedAction::GeneralTrigger(Box::new(DelayedTriggerSpec {
                source: res.source,
                source_version,
                effects,
                text: res.text,
                condition: None,
                targets: None,
                remembered: Some(RememberedContext {
                    player: Some(player),
                    ..RememberedContext::default()
                }),
                related_objects: Vec::new(),
            })),
        });
    }
}

/// Notes what each of `leaving` controls as they lose the game together,
/// before any of it leaves with them (CR 603.10f, 800.4a).
pub(crate) fn note_boards(state: &mut GameState, leaving: &[PlayerId]) {
    let waits = |watch: &DelayedTrigger| match watch.when {
        DelayedWhen::PlayerLoses {
            player, remember, ..
        } if leaving.contains(&player) => Some((player, remember)),
        _ => None,
    };
    if !state.delayed.iter().any(|watch| waits(watch).is_some()) {
        return;
    }
    let mut delayed = std::mem::take(&mut state.delayed);
    for watch in &mut delayed {
        let Some((player, remember)) = waits(watch) else {
            continue;
        };
        let DelayedAction::GeneralTrigger(spec) = &mut watch.action else {
            continue;
        };
        if !spec.related_objects.is_empty() {
            continue;
        }
        let context = RuleContext {
            source: spec.source,
            text: spec.text,
            resolved_name: None,
            resolved_subtype: None,
            reference: None,
            event_mana_value: None,
            event_amount: None,
        };
        let you = watch.controller;
        // What is phased out is treated as though it did not exist (CR
        // 702.26b): they controlled no such permanent.
        let theirs: Vec<_> = state
            .battlefield_seen()
            .filter_map(|id| state.object(id))
            .filter(|object| {
                object.controller == player
                    && crate::eval::matches_with_context(remember, state, object, you, context)
            })
            .map(|object| DamageSourceRef {
                object: object.id,
                version: object.version,
            })
            .collect();
        for reference in &theirs {
            state.remember_damage_source(reference.object);
        }
        spec.related_objects = theirs;
    }
    state.delayed = delayed;
}
