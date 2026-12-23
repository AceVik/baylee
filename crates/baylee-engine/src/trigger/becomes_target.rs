//! Generalized targeting triggers (`Trigger::BecomesTargetEx`, CR 603.2):
//! Valiant, Heroic, spell-only / Aura-only / Instant-or-Sorcery / opponent-spell
//! / other-permanent / player targeting, and per-turn first-time targeting.

use crate::eval;
use crate::event::{GameEvent, JournalEntry};
use crate::object::ObjectKind;
use crate::state::GameState;
use crate::state::per_turn::TargetedRecord;
use crate::text_changes::RuleContext;
use crate::zone::Zone;
use baylee_cards_dsl::{PlayerRel, TargetSourceKind, Trigger};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};
use smallvec::SmallVec;

/// One distinct target hit produced by a [`Trigger::BecomesTargetEx`] match.
#[derive(Clone, Copy, Debug)]
pub(super) struct TargetHit {
    /// Targeted permanent (for permanent hits) or targeting stack object (for
    /// player-only hits).
    pub(super) event_object: Option<ObjectId>,
    /// Targeting spell or ability on the stack (for `CounterEventSpellOrAbility`).
    pub(super) stack_ref: Option<DamageSourceRef>,
    /// Controller of the targeting spell or ability (for `PlayerRel::EventPlayer`).
    pub(super) controller: PlayerId,
}

struct StackTargeting {
    stack_obj: ObjectId,
    controller: PlayerId,
    by_spell: bool,
    object_targets: SmallVec<[ObjectId; 4]>,
    player_targets: SmallVec<[PlayerId; 2]>,
}

fn extract_targeting(event: &GameEvent, state: &GameState) -> Option<StackTargeting> {
    let (stack_obj, controller, single_obj, single_player) = match *event {
        GameEvent::BecameTarget {
            object,
            target,
            controller,
        } => (object, controller, Some(target), None),
        GameEvent::PlayerBecameTarget {
            object,
            player,
            controller,
        } => (object, controller, None, Some(player)),
        GameEvent::SpellCast {
            object,
            player: controller,
            ..
        }
        | GameEvent::AbilityTriggered {
            object, controller, ..
        } => (object, controller, None, None),
        GameEvent::AbilityActivated {
            ability: Some(ability_ref),
            player: controller,
            loyalty: true,
            ..
        } => (ability_ref.object, controller, None, None),
        _ => return None,
    };
    let obj = state.object(stack_obj)?;
    let by_spell = match obj.kind {
        ObjectKind::Spell => true,
        ObjectKind::AbilityOnStack => false,
        _ => return None,
    };
    let mut object_targets: SmallVec<[ObjectId; 4]> = SmallVec::new();
    let mut player_targets: SmallVec<[PlayerId; 2]> = SmallVec::new();
    if let Some(target) = single_obj {
        object_targets.push(target);
    } else if let Some(player) = single_player {
        player_targets.push(player);
    } else {
        for &t in obj.targets.iter().chain(obj.second_targets()).chain(
            obj.extra_target_instances()
                .iter()
                .flat_map(|inst| inst.targets.iter()),
        ) {
            if state.targets_current_object(stack_obj, t) && !object_targets.contains(&t) {
                object_targets.push(t);
            }
        }
        for p in obj
            .target_players
            .iter()
            .chain(obj.second_target_players().iter())
            .chain(
                obj.extra_target_instances()
                    .iter()
                    .flat_map(|inst| inst.players.iter()),
            )
            .chain(obj.chosen_player)
        {
            if !player_targets.contains(&p) {
                player_targets.push(p);
            }
        }
    }
    Some(StackTargeting {
        stack_obj,
        controller,
        by_spell,
        object_targets,
        player_targets,
    })
}

fn source_kind_matches(
    source: TargetSourceKind,
    stack_obj: ObjectId,
    by_spell: bool,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    match source {
        TargetSourceKind::SpellOrAbility => true,
        TargetSourceKind::Spell => by_spell,
        TargetSourceKind::Ability => !by_spell,
        TargetSourceKind::SpellMatching(filter) => {
            by_spell
                && state
                    .object(stack_obj)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        TargetSourceKind::AbilityMatching(filter) => {
            !by_spell
                && state
                    .object(stack_obj)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        TargetSourceKind::BackupAbility => !by_spell && super::at_once::is_backup(state, stack_obj),
        TargetSourceKind::Only(kind) => {
            target_count(state, stack_obj) == 1
                && source_kind_matches(*kind, stack_obj, by_spell, state, you, context)
        }
    }
}

/// How many different objects and players `stack_obj` targets now.
fn target_count(state: &GameState, stack_obj: ObjectId) -> usize {
    let Some(object) = state.object(stack_obj) else {
        return 0;
    };
    let mut objects: SmallVec<[ObjectId; 4]> = object
        .targets
        .iter()
        .chain(object.second_targets())
        .chain(
            object
                .extra_target_instances()
                .iter()
                .flat_map(|instance| instance.targets.iter()),
        )
        .copied()
        .collect();
    objects.sort_unstable();
    objects.dedup();
    let mut players: SmallVec<[PlayerId; 4]> = object
        .target_players
        .iter()
        .chain(object.second_target_players().iter())
        .chain(
            object
                .extra_target_instances()
                .iter()
                .flat_map(|instance| instance.players.iter()),
        )
        .collect();
    players.sort_unstable();
    players.dedup();
    objects.len() + players.len()
}

/// The hits of the trigger in a [`Trigger::TargetedTogether`], one for each
/// spell or ability: its first one. A copy or a new choice of targets has a
/// journal row for each target, and those of one stack object are one event.
fn together(
    trigger: &Trigger,
    entry: &JournalEntry,
    batch: &[JournalEntry],
    state: &GameState,
    context: RuleContext,
    you: PlayerId,
) -> SmallVec<[TargetHit; 2]> {
    let mut found = hits(trigger, entry, batch, state, context, you);
    found.truncate(1);
    let row_of = |event: &GameEvent| match *event {
        GameEvent::BecameTarget { object, .. } | GameEvent::PlayerBecameTarget { object, .. } => {
            Some(object)
        }
        _ => None,
    };
    let Some(stack_obj) = row_of(&entry.event).filter(|_| !found.is_empty()) else {
        return found;
    };
    let heard = batch
        .iter()
        .take_while(|earlier| earlier.seq < entry.seq)
        .filter(|earlier| row_of(&earlier.event) == Some(stack_obj))
        .any(|earlier| !hits(trigger, earlier, batch, state, context, you).is_empty());
    if heard {
        found.clear();
    }
    found
}

fn source_kind_matches_record(source: TargetSourceKind, by_spell: bool) -> bool {
    match source {
        TargetSourceKind::Only(kind) => source_kind_matches_record(*kind, by_spell),
        TargetSourceKind::SpellOrAbility => true,
        TargetSourceKind::Spell | TargetSourceKind::SpellMatching(_) => by_spell,
        TargetSourceKind::Ability
        | TargetSourceKind::AbilityMatching(_)
        | TargetSourceKind::BackupAbility => !by_spell,
    }
}

fn controller_matches(
    expected: Option<PlayerRel>,
    controller: PlayerId,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    match expected {
        None => true,
        Some(PlayerRel::You) => controller == you,
        Some(PlayerRel::Opponent | PlayerRel::EachOpponent) => state.is_opponent(controller, you),
        Some(rel) => eval::players_for_source(rel, state, you, Some(context.source))
            .is_some_and(|players| players.contains(&controller)),
    }
}

fn was_targeted_earlier_this_turn(
    target_ref: DamageSourceRef,
    filter: (TargetSourceKind, Option<PlayerRel>),
    entry_seq: u64,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    let (source, source_controller) = filter;
    let prior_recorded = state.per_turn.targeted_this_turn.items.iter().any(|rec| {
        rec.target == target_ref
            && source_kind_matches_record(source, rec.by_spell)
            && controller_matches(
                source_controller,
                rec.source_controller,
                state,
                you,
                context,
            )
    });
    if prior_recorded {
        return true;
    }
    batch.iter().take_while(|e| e.seq < entry_seq).any(|prior| {
        let Some(info) = extract_targeting(&prior.event, state) else {
            return false;
        };
        source_kind_matches(source, info.stack_obj, info.by_spell, state, you, context)
            && controller_matches(source_controller, info.controller, state, you, context)
            && info.object_targets.iter().any(|&tid| {
                state
                    .source_identity(tid)
                    .is_some_and(|id_ref| id_ref == target_ref)
            })
    })
}

/// Collects every distinct target hit for a [`Trigger::BecomesTargetEx`] on `entry`.
pub(super) fn hits(
    trigger: &Trigger,
    entry: &JournalEntry,
    batch: &[JournalEntry],
    state: &GameState,
    context: RuleContext,
    you: PlayerId,
) -> SmallVec<[TargetHit; 2]> {
    if let Trigger::TargetedTogether(one) = trigger {
        return together(one, entry, batch, state, context, you);
    }
    let Trigger::BecomesTargetEx {
        target,
        you: counts_you,
        any_player,
        source,
        source_controller,
        first_time_each_turn,
    } = *trigger
    else {
        return SmallVec::new();
    };
    let Some(info) = extract_targeting(&entry.event, state) else {
        return SmallVec::new();
    };
    if !source_kind_matches(source, info.stack_obj, info.by_spell, state, you, context)
        || !controller_matches(source_controller, info.controller, state, you, context)
    {
        return SmallVec::new();
    }
    let stack_ref = state.source_identity(info.stack_obj);
    let mut out = SmallVec::new();
    if let Some(filter) = target {
        for tid in info.object_targets {
            let Some(perm) = state.object(tid) else {
                continue;
            };
            if perm.zone != Zone::Battlefield
                || !eval::matches_with_context(filter, state, perm, you, context)
            {
                continue;
            }
            if first_time_each_turn {
                let target_ref = DamageSourceRef {
                    object: perm.id,
                    version: perm.version,
                };
                if was_targeted_earlier_this_turn(
                    target_ref,
                    (source, source_controller),
                    entry.seq,
                    batch,
                    state,
                    you,
                    context,
                ) {
                    continue;
                }
            }
            out.push(TargetHit {
                event_object: Some(tid),
                stack_ref,
                controller: info.controller,
            });
        }
    }
    if any_player {
        for _ in info.player_targets {
            out.push(TargetHit {
                event_object: Some(info.stack_obj),
                stack_ref,
                controller: info.controller,
            });
        }
    } else if counts_you && info.player_targets.contains(&you) {
        out.push(TargetHit {
            event_object: Some(info.stack_obj),
            stack_ref,
            controller: info.controller,
        });
    }
    out
}

/// Records all battlefield permanents targeted in journal entries after `since`
/// into [`PerTurn::targeted_this_turn`] when any card in the game tracks
/// first-time-each-turn targeting (`Valiant` / `FirstTime$ True`).
pub(crate) fn record_targeted_this_turn(state: &mut GameState, since: u64) {
    if !state.per_turn.targeted_this_turn.tracked {
        return;
    }
    let mut additions: SmallVec<[TargetedRecord; 4]> = SmallVec::new();
    let all_events = state.journal.entries();
    let events = &all_events[all_events.partition_point(|entry| entry.seq <= since)..];
    for entry in events {
        let Some(info) = extract_targeting(&entry.event, state) else {
            continue;
        };
        for tid in info.object_targets {
            let Some(perm) = state.object(tid) else {
                continue;
            };
            if perm.zone != Zone::Battlefield {
                continue;
            }
            let rec = TargetedRecord {
                target: DamageSourceRef {
                    object: perm.id,
                    version: perm.version,
                },
                source_controller: info.controller,
                by_spell: info.by_spell,
            };
            if !state.per_turn.targeted_this_turn.items.contains(&rec) && !additions.contains(&rec)
            {
                additions.push(rec);
            }
        }
    }
    state.per_turn.targeted_this_turn.items.extend(additions);
}
