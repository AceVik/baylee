//! Whether an event matches a trigger, and how many times it fires.

use super::damage_events;
use super::watches::{
    first_combat_damage_by, first_combat_damage_to, first_mana_of_a_tap, first_of_this_mana,
};
use super::{activations, begins_step, event_groups, targeting};
use crate::eval;
use crate::event::GameEvent;
use crate::state::GameState;
use crate::text_changes::RuleContext;
use crate::zone::Zone;
use baylee_cards_dsl::{PlayerRel, Trigger};
use baylee_core::ids::{ObjectId, PlayerId};

/// Ward keeps its ability, but no kind of ward cost may trigger while suppressed.
pub(super) fn ward_suppressed(state: &GameState, object: &crate::object::GameObject) -> bool {
    state.effects.iter().any(|effect| {
        effect.modifier == baylee_cards_dsl::Modifier::WardDoesntTrigger
            && crate::effects::applies_to(state, effect, object)
    })
}

/// How many times one journal entry fires `trigger` for this source.
///
/// Once for each happening the entry records ([`repeats`]) when [`matches`]
/// says so, for every trigger but two. The one that counts what an event
/// targeted: "whenever you or a permanent you control becomes the target of a
/// spell or ability an opponent controls" fires once for each of them, so one
/// spell aimed at you and at a creature of yours fires it twice. And the one
/// that watches all of an entry's draws but one: "whenever an opponent draws
/// a card except the first one they draw in each of their draw steps" skips
/// the step's first card and no other, so "draw three" that opens the step
/// fires it twice. That is a subtraction, which is why the count of
/// happenings is taken here rather than multiplied in by the callers.
#[cfg(any(test, feature = "test-support"))]
pub(super) fn hits(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[crate::event::JournalEntry],
    state: &GameState,
    source: ObjectId,
    you: PlayerId,
) -> u32 {
    hits_with_context(
        trigger,
        event,
        batch,
        state,
        eval::live_context(state, source),
        you,
    )
}

pub(super) fn hits_with_context(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[crate::event::JournalEntry],
    state: &GameState,
    context: RuleContext,
    you: PlayerId,
) -> u32 {
    if let Some(scope) = state.scope(you)
        && !matches!(trigger, Trigger::AnyOf(_))
        && !super::influence::observes(state, you, scope, trigger, event, batch)
    {
        return 0;
    }
    match trigger {
        Trigger::TargetedByOpponent {
            filter,
            you: counts_you,
        } => targeted_by_opponent(event, state, filter, *counts_you, context, you) * repeats(event),
        Trigger::AnyOf(alternatives) => alternatives
            .iter()
            .map(|one| hits_with_context(one, event, batch, state, context, you))
            .max()
            .unwrap_or(0),
        // "Whenever a counter is put on": once for each of them (CR 603.2c).
        Trigger::EachCounterPut { .. } => match event {
            GameEvent::CounterChanged { old, new, .. }
                if super::lane_triggers::matches(trigger, event, batch, state, you, context) =>
            {
                u32::from(new.saturating_sub(*old))
            }
            _ => 0,
        },
        Trigger::DrawsExceptFirst(rel) => match event {
            GameEvent::CardsDrawn {
                player,
                first_in_draw_step,
                ..
            } if match rel {
                PlayerRel::You => *player == you,
                PlayerRel::Opponent | PlayerRel::EachOpponent => state.is_opponent(*player, you),
                PlayerRel::EnchantedPlayer | PlayerRel::ControllerOfAttached => {
                    eval::players_for_source(*rel, state, you, Some(context.source))
                        .is_some_and(|seats| seats.contains(player))
                }
                _ => true,
            } =>
            {
                // A card drawn on somebody else's turn, or in their own
                // upkeep, is in none of their draw steps and always fires:
                // that is what the card is played for (Brainstorm, Rhystic
                // Study, a Howling Mine on my turn). Which entry holds the
                // step's one excepted card is written at the draw, because
                // a count of the turn's cards read here, at collection,
                // could not tell it apart.
                repeats(event).saturating_sub(u32::from(*first_in_draw_step))
            }
            _ => 0,
        },
        Trigger::NthCardDrawnInTurn { who, n } => match event {
            GameEvent::CardsDrawn {
                player,
                count,
                drawn_this_turn_after,
                ..
            } if *count > 0
                && eval::players_for_source(*who, state, you, Some(context.source))
                    .is_some_and(|seats| seats.contains(player)) =>
            {
                let first = drawn_this_turn_after.saturating_sub(u32::from(*count)) + 1;
                u32::from((first..=*drawn_this_turn_after).contains(&u32::from(*n)))
            }
            _ => 0,
        },
        _ => {
            let fires = matches(trigger, event, batch, state, context, you)
                && (trigger_event_kind(trigger)
                    != baylee_cards_dsl::TriggerEventKind::EntersBattlefield
                    || !entry_is_silent(state, event, seq_in(event, batch)));
            u32::from(fires) * repeats(event)
        }
    }
}

pub(super) fn departure_hit(
    trigger: &Trigger,
    entry: &crate::event::JournalEntry,
    source: ObjectId,
) -> Option<u32> {
    let attached_departure = matches!(
        (*trigger, &entry.event),
        (
            Trigger::Dies(&baylee_cards_dsl::Filter::AttachedToBySource),
            GameEvent::ZoneChanged {
                from: Zone::Battlefield,
                to: Zone::Graveyard,
                ..
            },
        ) | (
            Trigger::ExiledFromBattlefield(&baylee_cards_dsl::Filter::AttachedToBySource),
            GameEvent::ZoneChanged {
                from: Zone::Battlefield,
                to: Zone::Exile,
                ..
            },
        ) | (
            Trigger::DiesOrExiled(&baylee_cards_dsl::Filter::AttachedToBySource),
            GameEvent::ZoneChanged {
                from: Zone::Battlefield,
                to: Zone::Graveyard | Zone::Exile,
                ..
            },
        )
    );
    if attached_departure {
        return entry
            .departure
            .as_ref()
            .map(|d| u32::from(d.attachments.contains(&source)));
    }
    None
}

/// A leaves-the-battlefield trigger's filter, asked of the object as it
/// last existed on the battlefield (CR 603.10a): its projected
/// characteristics and its counters as it left, where the state still has
/// them, and the object as it is otherwise.
///
/// The counters are written onto a copy because `move_object` empties them
/// on the way out, so "with a -1/-1 counter on it" (The Reaper, King No
/// More) was never true of the card in the graveyard. A copy per departed
/// object and trigger source, which only a departure from the battlefield
/// pays for. The controller needs no such help here: the field still holds
/// the controller the permanent left with while triggers are collected, and
/// only a later refresh settles it back to the owner, which is why
/// `ltb_controllers` exists for what reads it at resolution.
pub(super) const fn trigger_looks_back(trigger: &Trigger) -> bool {
    match trigger {
        Trigger::Dies(_)
        | Trigger::DiesNotSacrificed(_)
        | Trigger::ExiledFromBattlefield(_)
        | Trigger::DiesOrExiled(_)
        | Trigger::LeavesBattlefield(_)
        | Trigger::LeavesBattlefieldTo { .. }
        | Trigger::LinkedCreatureLeaves
        | Trigger::Sacrificed { .. }
        | Trigger::Exploited { .. } => true,
        Trigger::ChangesZoneAll {
            origin,
            destination,
            ..
        } => event_groups::changes_zone_all_looks_back(*origin, *destination),
        _ => false,
    }
}

/// Whether the permanent of this tap or untap matches, as it was controlled
/// at that moment.
pub(super) fn becomes_tapped_matches(
    filter: &baylee_cards_dsl::Filter,
    event: &GameEvent,
    batch: &[crate::event::JournalEntry],
    state: &GameState,
    context: RuleContext,
    you: PlayerId,
) -> bool {
    let Some(object) = super::events::tap_event_object(event) else {
        return false;
    };
    let Some(index) = event_groups::index_of_event(event, batch) else {
        return state
            .object(object)
            .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context));
    };
    super::events::tap_subject_at_event(state, object, batch, index).is_some_and(
        |(subject, controller)| {
            if subject.controller == controller {
                return eval::matches_with_context(filter, state, subject, you, context);
            }
            let mut subject = subject.clone();
            subject.controller = controller;
            eval::matches_with_context(filter, state, &subject, you, context)
        },
    )
}

pub(super) fn departed_matches(
    filter: &baylee_cards_dsl::Filter,
    state: &GameState,
    entry: Option<&crate::event::JournalEntry>,
    object: ObjectId,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    // Prefer the frozen pre-departure snapshot keyed by this departure's exact
    // version (`CR 603.10a`). `GameState::move_object` clears per-ObjectId
    // `ltb_characteristics`/`ltb_counters` on any subsequent move, so a
    // permanent that dies and is reanimated in the same resolution (e.g.
    // noncreature Enduring Vitality sacrificed and reanimated by Scavenger's
    // Talent Level 3) would otherwise be read through its fresh battlefield
    // characteristics.
    if let Some(snapshot) = entry.and_then(|e| e.departure.as_ref()).and_then(|dep| {
        state.source_object(baylee_core::ids::DamageSourceRef {
            object,
            version: dep.version,
        })
    }) {
        return eval::matches_with_context(filter, state, snapshot, you, context);
    }
    let Some(o) = state.object_or_departed(object) else {
        return false;
    };
    let Some(was) = state.last_known_characteristics(object) else {
        return eval::matches_with_context(filter, state, o, you, context);
    };
    let mut as_it_was = o.clone();
    as_it_was.counters = state
        .ltb_counters
        .iter()
        .find(|(id, _)| *id == object)
        .map_or_default(|(_, counters)| counters.clone());
    eval::matches_projected_with_context(filter, state, &as_it_was, was, you, context)
}

/// The damage source as it existed when a `GameEvent::DamageDealt` occurred
/// (`CR 603.2`, `CR 608.2n`). A resolving instant or sorcery moves off the
/// stack in `finalize_spell` before triggers are collected, and an ability's
/// source may have already left the battlefield before resolution; reading its
/// exact recorded incarnation preserves `Zone::Stack`, types, colors, and
/// controller.
pub(super) fn damage_source_at_event<'a>(
    state: &'a GameState,
    entry: Option<&crate::event::JournalEntry>,
    batch: &[crate::event::JournalEntry],
    source: ObjectId,
) -> Option<&'a crate::object::GameObject> {
    if let Some(version) = entry.and_then(|e| e.damage_source_version)
        && let Some(snapshot) = state.damage_source(source, Some(version))
    {
        return Some(snapshot);
    }
    let current = state.object_or_departed(source)?;
    if let Some(entry) = entry {
        return Some(super::events::source_at_event(
            state, current, batch, entry, false,
        ));
    }
    Some(current)
}

/// CR 603.10b: abilities that trigger when a permanent phases out look back in
/// time to the game state immediately before it phased out. Its projected
/// characteristics and controller stay frozen at phase-out (`phasing.rs`), so
/// clearing the phased-out status bits reconstructs the pre-event permanent.
fn phased_out_matches(
    filter: &baylee_cards_dsl::Filter,
    state: &GameState,
    object: ObjectId,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    let Some(o) = state.object_or_departed(object) else {
        return false;
    };
    let mut as_it_was = o.clone();
    as_it_was.zone = Zone::Battlefield;
    as_it_was.status.remove(crate::object::Status::PHASED_OUT);
    as_it_was
        .status
        .remove(crate::object::Status::PHASED_OUT_INDIRECTLY);
    eval::matches_projected_with_context(
        filter,
        state,
        &as_it_was,
        o.characteristics(),
        you,
        context,
    )
}

/// [`Trigger::TargetedByOpponent`]'s count: the fitting targets an
/// opponent's spell or ability acquired in this event.
///
/// A cast or an activation announces its targets in its own event, and a
/// copy or a retargeting effect journals each target it newly acquired
/// ([`GameEvent::BecameTarget`], [`GameEvent::PlayerBecameTarget`]). An
/// object counts only while it is a permanent unless a branch names spells.
/// A card targeted in a graveyard is never a permanent.
fn targeted_by_opponent(
    event: &GameEvent,
    state: &GameState,
    filter: &baylee_cards_dsl::Filter,
    counts_you: bool,
    context: RuleContext,
    you: PlayerId,
) -> u32 {
    use baylee_cards_dsl::{Filter, ZoneRef};
    let fits = |target: ObjectId| {
        state.object(target).is_some_and(|o| {
            let matches = |f: &Filter| eval::matches_with_context(f, state, o, you, context);
            if o.zone == Zone::Battlefield {
                return matches(filter);
            }
            // COMPAT(rules_revision 9): even an explicit spell branch used
            // to be restricted to the battlefield.
            if state.rules_revision < 9
                || o.zone != Zone::Stack
                || o.kind != crate::object::ObjectKind::Spell
            {
                return false;
            }
            let spell = |branch: &Filter| match branch {
                Filter::And(parts) if parts.contains(&Filter::InZone(ZoneRef::Stack)) => {
                    matches(branch)
                }
                Filter::InZone(ZoneRef::Stack) => true,
                _ => false,
            };
            match filter {
                Filter::Or(branches) => branches.iter().any(spell),
                _ => spell(filter),
            }
        })
    };
    match *event {
        GameEvent::BecameTarget {
            target, controller, ..
        } => u32::from(state.is_opponent(controller, you) && fits(target)),
        GameEvent::PlayerBecameTarget {
            player, controller, ..
        } => u32::from(counts_you && player == you && state.is_opponent(controller, you)),
        GameEvent::SpellCast {
            object,
            player: controller,
            ..
        }
        | GameEvent::AbilityTriggered {
            object, controller, ..
        } => {
            if !state.is_opponent(controller, you) {
                return 0;
            }
            let Some(obj) = state.object(object) else {
                return 0;
            };
            let mut targets: Vec<ObjectId> = obj
                .targets
                .iter()
                .chain(obj.second_targets())
                .chain(
                    obj.extra_target_instances()
                        .iter()
                        .flat_map(|inst| inst.targets.iter()),
                )
                .copied()
                .collect();
            targets.sort_unstable();
            targets.dedup();
            let objects = targets
                .into_iter()
                .filter(|t| state.targets_current_object(object, *t) && fits(*t))
                .count();
            let player = counts_you
                && (obj.target_players.contains(you)
                    || obj.second_target_players().contains(you)
                    || obj
                        .extra_target_instances()
                        .iter()
                        .any(|inst| inst.players.contains(you))
                    || obj.chosen_player == Some(you));
            u32::try_from(objects).unwrap_or(u32::MAX) + u32::from(player)
        }
        _ => 0,
    }
}

/// How often a trigger fires: trigger multipliers (Panharmonicon) add,
/// suppressors (Elesh Norn) zero it out.
/// How many times the thing a journal entry records actually happened.
///
/// A journal entry is one happening and this returns 1 for all but one of
/// them. `GameEvent::CardsDrawn` is the exception: `GameState::draw_cards`
/// moves the cards one at a time and then records a *single* entry carrying
/// the count, and a player draws cards one at a time (so "draw two cards" is
/// two draws), which makes "whenever you draw a card" fire twice for it.
///
/// This is entry 35's defect in the one shape its fix could not see. That one
/// was a `break` firing an ability once for a whole *list* of matching
/// events; this is a batch that is a field, and no amount of not-breaking
/// finds it. The knowledge lives here rather than in the three collection
/// loops so that the next event to carry a count adds an arm to one `match`
/// instead of a multiplication to each of them.
///
/// [`hits`] asks it, so a trigger that watches all of an entry's happenings
/// but some can take them away. The number is multiplied with
/// [`trigger_count`], not confused with it:
/// that one is Panharmonicon asking how many times an ability triggers for
/// one happening, this one is how many happenings there were.
pub(super) fn repeats(event: &GameEvent) -> u32 {
    match event {
        // `.max(1)` is belt and braces, not a live case: `draw_cards`
        // records inside `if !drawn.is_empty()`, so a count of zero is
        // unreachable today. It is here because the failure it guards
        // against is silent in the wrong direction — a zero would
        // *suppress* a trigger that matched rather than over-fire it.
        GameEvent::CardsDrawn { count, .. } => u32::from(*count).max(1),
        _ => 1,
    }
}

#[cfg(test)]
pub(super) fn trigger_count(
    state: &GameState,
    trigger: &Trigger,
    source: ObjectId,
    controller: PlayerId,
) -> u32 {
    trigger_count_for_entry(state, trigger, source, controller, None)
}

pub(super) fn trigger_count_for_entry(
    state: &GameState,
    trigger: &Trigger,
    source: ObjectId,
    controller: PlayerId,
    entry: Option<&crate::event::JournalEntry>,
) -> u32 {
    let Some(source_obj) = state.object(source) else {
        return 1;
    };
    trigger_count_for_source_at(state, trigger, source_obj, controller, entry)
}

pub(super) fn trigger_count_for_source_at(
    state: &GameState,
    trigger: &Trigger,
    source: &crate::object::GameObject,
    controller: PlayerId,
    entry: Option<&crate::event::JournalEntry>,
) -> u32 {
    let look_back =
        trigger_looks_back(trigger) || matches!(trigger, Trigger::PhasesOutOrLeavesBattlefield(_));
    let kind = trigger_event_kind(trigger);
    if state.rules_revision >= super::ended_grants::REVISION
        && look_back
        && source.controller != controller
    {
        let mut then = source.clone();
        then.controller = controller;
        return count_at_event(state, kind, &then, entry, look_back);
    }
    count_at_event(state, kind, source, entry, look_back)
}

const fn trigger_event_kind(trigger: &Trigger) -> baylee_cards_dsl::TriggerEventKind {
    match trigger {
        Trigger::EntersBattlefield(_)
        | Trigger::EntersBattlefieldEvoked
        | Trigger::EntersBattlefieldFromGraveyardOrCast(_)
        | Trigger::EnteredThisFrom(_)
        | Trigger::EntersFrom { .. }
        | Trigger::ChangesZoneAll {
            destination: Some(baylee_cards_dsl::ZoneRef::Battlefield),
            ..
        } => baylee_cards_dsl::TriggerEventKind::EntersBattlefield,
        Trigger::Attacks(_)
        | Trigger::OneOrMoreAttack(_)
        | Trigger::AttackWithAtLeast(_)
        | Trigger::AttackWithAtLeastMatching { .. }
        | Trigger::AttackWithExactly(_)
        | Trigger::FirstAttackWithTotalPower(_)
        | Trigger::AttacksAlone(_)
        | Trigger::PlayerAttacked(_)
        | Trigger::AttackersDeclaredAtTarget { .. }
        | Trigger::AttackersNumber { .. }
        | Trigger::AttackersDeclaredAgainst { .. }
        | Trigger::AtOnce {
            what: baylee_cards_dsl::AtOnce::Attack(_),
            ..
        } => baylee_cards_dsl::TriggerEventKind::Attack,
        _ => baylee_cards_dsl::TriggerEventKind::Any,
    }
}

/// Where `event`, an event of `batch`, stands in the journal.
fn seq_in(event: &GameEvent, batch: &[crate::event::JournalEntry]) -> Option<u64> {
    super::event_groups::index_of_event(event, batch).map(|at| batch[at].seq)
}

/// Whether a rule keeps the entry `event` records from causing any ability to
/// trigger (`ReplacementRule::EntryTriggerSuppress`). Both are asked as they
/// were right after the event numbered `seq`: the rules that stood then, and the
/// permanent as it was on the battlefield, every continuous effect applied.
pub(super) fn entry_is_silent(state: &GameState, event: &GameEvent, seq: Option<u64>) -> bool {
    let GameEvent::ZoneChanged {
        object,
        to: Zone::Battlefield,
        ..
    } = event
    else {
        return false;
    };
    state.trigger_rules_at(seq).iter().any(|rule| {
        let baylee_cards_dsl::ReplacementRule::EntryTriggerSuppress(entering) = rule.rule else {
            return false;
        };
        let silent = entered_then(state, *object, seq).is_some_and(|entered| {
            eval::matches(entering, state, entered, rule.controller, rule.source)
        });
        #[cfg(any(test, feature = "test-support"))]
        if silent {
            crate::ability_log::replaced(rule);
        }
        silent
    })
}

/// The permanent `object` became in the entry numbered `seq`, its later moves
/// taken back.
fn entered_then(
    state: &GameState,
    object: ObjectId,
    seq: Option<u64>,
) -> Option<&crate::object::GameObject> {
    let now = state.object_or_departed(object)?;
    let later = seq.and_then(|seq| state.journal.entries().get(usize::try_from(seq).ok()?..));
    let moves = later.unwrap_or_default().iter().filter(
        |entry| matches!(entry.event, GameEvent::ZoneChanged { object: id, .. } if id == object),
    );
    let version = now
        .version
        .wrapping_sub(u32::try_from(moves.count()).expect("zone changes fit version"));
    state
        .source_object(baylee_core::ids::DamageSourceRef { object, version })
        .or(Some(now))
}

pub(super) fn tap_trigger_count(
    state: &GameState,
    source: &crate::object::GameObject,
    controller: PlayerId,
    entry: Option<&crate::event::JournalEntry>,
) -> u32 {
    let event = baylee_cards_dsl::TriggerEventKind::Any;
    if source.controller == controller {
        return times_triggered_for_entry(state, event, source, entry);
    }
    let mut source = source.clone();
    source.controller = controller;
    times_triggered_for_entry(state, event, &source, entry)
}

/// How many times a triggered ability of `source` triggers for one event
/// of `event_kind` (CR 603.2d): once, plus one for each multiplier whose
/// filter the source matches, or not at all under a suppressor.
///
/// Every triggered ability an object has asks this, the printed ones
/// through [`trigger_count`] and the keyword ones directly. Prowess is a
/// triggered ability (CR 702.108a), ward is one (CR 702.21a), undying
/// (CR 702.93a) and persist (CR 702.79a) are, and so is a granted trigger; Katara, the Fearless multiplies "a triggered
/// ability of an Ally you control", which is all of them. The keyword
/// pushes used to build one trigger each and never ask, so Katara doubled
/// Sokka's token and left his prowess, and every Ally's he granted, at one
/// (#318).
pub(crate) fn times_triggered_at(
    state: &GameState,
    event_kind: baylee_cards_dsl::TriggerEventKind,
    source: ObjectId,
    entry: Option<&crate::event::JournalEntry>,
) -> u32 {
    let Some(source_obj) = state.object(source) else {
        return 1;
    };
    times_triggered_for_entry(state, event_kind, source_obj, entry)
}

pub(super) fn times_triggered_with_source(
    state: &GameState,
    event_kind: baylee_cards_dsl::TriggerEventKind,
    source_obj: &crate::object::GameObject,
) -> u32 {
    times_triggered_for_entry(state, event_kind, source_obj, None)
}

/// Evaluates trigger count when a creature `victim` dies after being dealt
/// damage (`Trigger::DiesAfterDamageByThis`), before the graveyard journal
/// entry has been assigned its `seq`.
pub(crate) fn times_triggered_for_dying_victim(
    state: &GameState,
    source_obj: &crate::object::GameObject,
    victim: &crate::object::GameObject,
) -> u32 {
    let mut count = 1u32;
    for rule_entry in &state.replacement_rules {
        match rule_entry.rule {
            baylee_cards_dsl::ReplacementRule::TriggerMultiplier {
                source_filter,
                event: baylee_cards_dsl::TriggerEventKind::Any,
            } if eval::matches(
                source_filter,
                state,
                source_obj,
                rule_entry.controller,
                rule_entry.source,
            ) =>
            {
                #[cfg(any(test, feature = "test-support"))]
                crate::ability_log::replaced(rule_entry);
                count += 1;
            }
            baylee_cards_dsl::ReplacementRule::TriggerMultiplierMatching {
                source_filter,
                cause,
                condition,
            } if eval::matches(
                source_filter,
                state,
                source_obj,
                rule_entry.controller,
                rule_entry.source,
            ) && condition.is_none_or(|cond| {
                eval::condition_holds(state, rule_entry.controller, rule_entry.source, cond)
            }) && matches!(
                cause,
                baylee_cards_dsl::TriggerCause::Any
                    | baylee_cards_dsl::TriggerCause::Dies(_)
                    | baylee_cards_dsl::TriggerCause::LeavesBattlefield(_)
            ) && match cause {
                baylee_cards_dsl::TriggerCause::Any => true,
                baylee_cards_dsl::TriggerCause::Dies(f)
                | baylee_cards_dsl::TriggerCause::LeavesBattlefield(f) => {
                    eval::matches(f, state, victim, rule_entry.controller, rule_entry.source)
                }
                _ => false,
            } =>
            {
                #[cfg(any(test, feature = "test-support"))]
                crate::ability_log::replaced(rule_entry);
                count += 1;
            }
            baylee_cards_dsl::ReplacementRule::TriggerSuppress {
                source_filter,
                event: baylee_cards_dsl::TriggerEventKind::Any,
            } if eval::matches(
                source_filter,
                state,
                source_obj,
                rule_entry.controller,
                rule_entry.source,
            ) =>
            {
                #[cfg(any(test, feature = "test-support"))]
                crate::ability_log::replaced(rule_entry);
                return 0;
            }
            _ => {}
        }
    }
    count + crate::static_rules::triggers_again(state, source_obj, None)
}

pub(super) fn times_triggered_for_entry(
    state: &GameState,
    event_kind: baylee_cards_dsl::TriggerEventKind,
    source_obj: &crate::object::GameObject,
    journal_entry: Option<&crate::event::JournalEntry>,
) -> u32 {
    // The keyword abilities that ask here as something leaves (undying,
    // persist and modular) all look back.
    count_at_event(state, event_kind, source_obj, journal_entry, true)
}

fn count_at_event(
    state: &GameState,
    event_kind: baylee_cards_dsl::TriggerEventKind,
    source_obj: &crate::object::GameObject,
    journal_entry: Option<&crate::event::JournalEntry>,
    look_back: bool,
) -> u32 {
    let mut count = 1u32;
    if event_kind == baylee_cards_dsl::TriggerEventKind::EntersBattlefield
        && journal_entry.is_some_and(|entry| entry_is_silent(state, &entry.event, Some(entry.seq)))
    {
        return 0;
    }
    // COMPAT(rules_revision 8): earlier games asked the rules after the
    // instruction even for a death (CR 603.10a).
    let use_departure = look_back
        && state.rules_revision >= super::ended_grants::REVISION
        && journal_entry.is_some_and(super::ended_grants::is_departure);
    let rules = if use_departure && let Some(entry) = journal_entry {
        state
            .departure_at(entry.seq)
            .map_or(&[][..], |span| &span.rules)
    } else {
        state.trigger_rules_at(journal_entry.map(|entry| entry.seq))
    };
    for entry in rules {
        match entry.rule {
            baylee_cards_dsl::ReplacementRule::TriggerMultiplier {
                source_filter,
                event,
            } if (event == event_kind || event == baylee_cards_dsl::TriggerEventKind::Any)
                && eval::matches(
                    source_filter,
                    state,
                    source_obj,
                    entry.controller,
                    entry.source,
                ) =>
            {
                #[cfg(any(test, feature = "test-support"))]
                crate::ability_log::replaced(entry);
                count += 1;
            }
            baylee_cards_dsl::ReplacementRule::TriggerMultiplierMatching {
                source_filter,
                cause,
                condition,
            } if eval::matches(
                source_filter,
                state,
                source_obj,
                entry.controller,
                entry.source,
            ) && condition.is_none_or(|cond| {
                eval::condition_holds(state, entry.controller, entry.source, cond)
            }) && trigger_cause_matches(
                cause,
                state,
                journal_entry,
                entry.controller,
                entry.source,
            ) =>
            {
                #[cfg(any(test, feature = "test-support"))]
                crate::ability_log::replaced(entry);
                count += 1;
            }
            baylee_cards_dsl::ReplacementRule::TriggerSuppress {
                source_filter,
                event,
            } if (event == event_kind || event == baylee_cards_dsl::TriggerEventKind::Any)
                && eval::matches(
                    source_filter,
                    state,
                    source_obj,
                    entry.controller,
                    entry.source,
                ) =>
            {
                #[cfg(any(test, feature = "test-support"))]
                crate::ability_log::replaced(entry);
                return 0;
            }
            _ => {}
        }
    }
    let entry =
        journal_entry.filter(|_| look_back || state.rules_revision < super::ended_grants::REVISION);
    count + crate::static_rules::triggers_again(state, source_obj, entry)
}

fn departed_cause_matches(
    filter: &baylee_cards_dsl::Filter,
    state: &GameState,
    journal_entry: &crate::event::JournalEntry,
    object: ObjectId,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    departed_matches(filter, state, Some(journal_entry), object, you, context)
}

fn event_targets_matching(
    event: &GameEvent,
    state: &GameState,
    filter: &baylee_cards_dsl::Filter,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    let fits = |target: ObjectId| {
        state.object(target).is_some_and(|o| {
            o.zone == Zone::Battlefield
                && eval::matches_with_context(filter, state, o, you, context)
        })
    };
    match *event {
        GameEvent::BecameTarget { target, .. } => fits(target),
        GameEvent::SpellCast { object, .. } | GameEvent::AbilityTriggered { object, .. } => {
            let Some(obj) = state.object(object) else {
                return false;
            };
            obj.targets
                .iter()
                .chain(obj.second_targets())
                .chain(
                    obj.extra_target_instances()
                        .iter()
                        .flat_map(|inst| inst.targets.iter()),
                )
                .copied()
                .any(|t| state.targets_current_object(object, t) && fits(t))
        }
        _ => false,
    }
}

fn zone_cause_matches(
    cause: baylee_cards_dsl::TriggerCause,
    state: &GameState,
    journal_entry: &crate::event::JournalEntry,
    you: PlayerId,
    rule_source: ObjectId,
    context: RuleContext,
) -> Option<bool> {
    use baylee_cards_dsl::TriggerCause;
    match (cause, &journal_entry.event) {
        (
            TriggerCause::EntersBattlefield(filter),
            GameEvent::ZoneChanged {
                object,
                to: Zone::Battlefield,
                ..
            },
        ) => Some(
            state
                .object_or_departed(*object)
                .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context)),
        ),
        (
            TriggerCause::Dies(filter),
            GameEvent::ZoneChanged {
                object,
                from: Zone::Battlefield,
                to: Zone::Graveyard,
                ..
            },
        ) => Some(departed_cause_matches(
            filter,
            state,
            journal_entry,
            *object,
            you,
            context,
        )),
        (
            TriggerCause::LeavesBattlefield(filter),
            GameEvent::ZoneChanged {
                object,
                from: Zone::Battlefield,
                to,
                ..
            },
        ) => Some(
            *to != Zone::Battlefield
                && departed_cause_matches(filter, state, journal_entry, *object, you, context),
        ),
        (
            TriggerCause::Sacrificed { filter, who },
            GameEvent::ZoneChanged {
                object,
                from: Zone::Battlefield,
                to,
                ..
            },
        ) => Some(
            *to != Zone::Battlefield
                && journal_entry.departure.as_ref().is_some_and(|dep| {
                    dep.sacrificed
                        && eval::players_for_source(who, state, you, Some(rule_source))
                            .is_some_and(|seats| seats.contains(&dep.controller))
                })
                && departed_cause_matches(filter, state, journal_entry, *object, you, context),
        ),
        _ => None,
    }
}

fn trigger_cause_matches(
    cause: baylee_cards_dsl::TriggerCause,
    state: &GameState,
    journal_entry: Option<&crate::event::JournalEntry>,
    you: PlayerId,
    rule_source: ObjectId,
) -> bool {
    use baylee_cards_dsl::TriggerCause;
    if matches!(cause, TriggerCause::Any) {
        return true;
    }
    let Some(journal_entry) = journal_entry else {
        return false;
    };
    let context = eval::live_context(state, rule_source);
    if let Some(hit) = zone_cause_matches(cause, state, journal_entry, you, rule_source, context) {
        return hit;
    }
    match (cause, &journal_entry.event) {
        (TriggerCause::Attack(filter), GameEvent::BecameAttacker { object, .. }) => state
            .object_or_departed(*object)
            .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context)),
        (
            TriggerCause::SpellCastOrCopy { filter, who, .. },
            GameEvent::SpellCast { object, player, .. },
        ) => {
            eval::players_for_source(who, state, you, Some(rule_source))
                .is_some_and(|seats| seats.contains(player))
                && state
                    .object_or_departed(*object)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        (
            TriggerCause::SpellCastOrCopy {
                filter,
                who,
                allow_copy: true,
            },
            GameEvent::SpellCopied { object, player },
        ) => {
            eval::players_for_source(who, state, you, Some(rule_source))
                .is_some_and(|seats| seats.contains(player))
                && state
                    .object_or_departed(*object)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        (
            TriggerCause::LifeGained(who),
            GameEvent::LifeChanged {
                player, old, new, ..
            },
        ) => {
            *new > *old
                && eval::players_for_source(who, state, you, Some(rule_source))
                    .is_some_and(|seats| seats.contains(player))
        }
        (TriggerCause::CardDrawn(who), GameEvent::CardsDrawn { player, .. }) => {
            eval::players_for_source(who, state, you, Some(rule_source))
                .is_some_and(|seats| seats.contains(player))
        }
        (
            TriggerCause::DealsCombatDamageToPlayer(filter),
            GameEvent::DamageDealt {
                source: Some(dealer),
                target: crate::event::DamageTarget::Player(_),
                is_combat: true,
                amount,
            },
        ) => {
            *amount > 0
                && damage_source_at_event(state, Some(journal_entry), &[], *dealer).is_some_and(
                    |o| eval::matches_damage_source_with_context(filter, state, o, you, context),
                )
        }
        (
            TriggerCause::DealtDamage(filter),
            GameEvent::DamageDealt {
                target: crate::event::DamageTarget::Object(dealt),
                amount,
                ..
            },
        ) => {
            *amount > 0
                && state
                    .object_or_departed(*dealt)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        (TriggerCause::TurnedFaceUp(filter), GameEvent::TurnedFaceUp { object }) => state
            .object_or_departed(*object)
            .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context)),
        (TriggerCause::BecomesTarget(filter), event) => {
            event_targets_matching(event, state, filter, you, context)
        }
        _ => false,
    }
}

/// Whether `trigger` stays silent about a creature that was put onto the
/// battlefield blocking: it never "blocked" (CR 509.3a, 509.3b), and an
/// attacker that was blocked before it came doesn't become blocked again
/// (CR 509.3c). "Becomes blocked by a creature" hears it (CR 509.3d).
fn unheard_of_entered_blocker(
    trigger: &Trigger,
    state: &GameState,
    source: ObjectId,
    blocker: ObjectId,
    attacker: ObjectId,
    batch: &[crate::event::JournalEntry],
) -> bool {
    match trigger {
        Trigger::Blocks(_) | Trigger::BlocksCreature(_) => true,
        Trigger::BlocksOrBecomesBlockedBy(_) | Trigger::BlocksOrBecomesBlockedByOneOrMore(_) => {
            blocker == source
        }
        Trigger::AttachedBlocksOrBecomesBlockedBy(_)
        | Trigger::AttachedBlocksOrBecomesBlockedByOneOrMore(_) => state
            .object(source)
            .is_some_and(|object| object.attached_to == Some(blocker)),
        Trigger::BecomesBlocked | Trigger::ControlledBecomesBlocked(_) => {
            !batch.iter().any(|entry| {
                matches!(entry.event, GameEvent::AttackerBlocked { object } if object == attacker)
            })
        }
        _ => false,
    }
}

#[allow(clippy::too_many_lines)] // the trigger×event matrix is naturally one flat table
fn matches(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[crate::event::JournalEntry],
    state: &GameState,
    context: RuleContext,
    you: PlayerId,
) -> bool {
    let source = context.source;
    let came_from = |origin: baylee_cards_dsl::ZoneRef, from: Zone| match origin {
        baylee_cards_dsl::ZoneRef::Battlefield => from == Zone::Battlefield,
        baylee_cards_dsl::ZoneRef::Graveyard => from == Zone::Graveyard,
        baylee_cards_dsl::ZoneRef::Hand => from == Zone::Hand,
        baylee_cards_dsl::ZoneRef::Library => from == Zone::Library,
        baylee_cards_dsl::ZoneRef::Exile => from == Zone::Exile,
        baylee_cards_dsl::ZoneRef::Stack => from == Zone::Stack,
        baylee_cards_dsl::ZoneRef::Command => from == Zone::Command,
        baylee_cards_dsl::ZoneRef::BattlefieldOrCommand => {
            matches!(from, Zone::Battlefield | Zone::Command)
        }
        baylee_cards_dsl::ZoneRef::NotBattlefield => from != Zone::Battlefield,
    };
    if let GameEvent::BecameBlocker { object, attacker } = event
        && state
            .source_identity(*object)
            .is_some_and(|blocker| state.combat.entered_blocking(blocker))
        && unheard_of_entered_blocker(trigger, state, source, *object, *attacker, batch)
    {
        return false;
    }
    match (trigger, event) {
        // CR 701.27f for the second: the ability is read off the face the
        // permanent shows right after it turned over, which is the face that
        // prints it. CR 702.29c for the third: the card cycled is the
        // source, wherever it wound up.
        (Trigger::TurnedFaceUp, GameEvent::TurnedFaceUp { object })
        | (Trigger::TransformsIntoThis, GameEvent::Transformed { object, .. })
        | (Trigger::CycledThis, GameEvent::Cycled { object, .. })
        | (Trigger::Rampage, GameEvent::AttackerBlocked { object })
        | (Trigger::Mutates, GameEvent::CreatureMutated { object })
        | (Trigger::BecomesMonstrous, GameEvent::BecameMonstrous { object, .. }) => {
            *object == source
        }
        (Trigger::TurnedFaceUpMatching(filter), GameEvent::TurnedFaceUp { object }) => state
            .object(*object)
            .is_some_and(|obj| eval::matches_with_context(filter, state, obj, you, context)),
        (Trigger::BecomesAttached { what, to }, GameEvent::BecameAttached { object, host }) => {
            let is = |id, filter| {
                state
                    .object(id)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
            };
            is(*object, what) && is(*host, to)
        }
        (
            Trigger::ClassLevelGained(wanted),
            GameEvent::ClassLevelChanged {
                object,
                version,
                level,
                ..
            },
        ) => {
            *object == source
                && wanted == level
                && state.object(source).is_some_and(|o| o.version == *version)
        }
        // CR 709.5h: the designation, however it was given.
        (Trigger::UnlockThisDoor(door), GameEvent::DoorUnlocked { object, half }) => {
            *object == source && door == half
        }
        (
            Trigger::EntersBattlefield(filter),
            GameEvent::ZoneChanged {
                object,
                to: Zone::Battlefield,
                ..
            },
        ) => state
            .object(*object)
            .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context)),
        (
            Trigger::EntersBattlefieldFromGraveyardOrCast(filter),
            GameEvent::ZoneChanged {
                object,
                from,
                to: Zone::Battlefield,
                ..
            },
        ) => state.object(*object).is_some_and(|o| {
            eval::matches_with_context(filter, state, o, you, context)
                && (*from == Zone::Graveyard || o.cast_history.was_from_graveyard())
        }),
        (
            Trigger::EnteredThisFrom(origin),
            GameEvent::ZoneChanged {
                object,
                from,
                to: Zone::Battlefield,
                ..
            },
        ) => *object == source && came_from(*origin, *from),
        (
            Trigger::EntersFrom {
                from: origin,
                filter,
            },
            GameEvent::ZoneChanged {
                object,
                from,
                to: Zone::Battlefield,
                ..
            },
        ) => {
            came_from(*origin, *from)
                && state
                    .object(*object)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        (
            Trigger::RingBearerChosen(filter),
            GameEvent::RingTempted {
                ring_bearer: Some(bearer),
                player,
                ..
            },
        ) => state.object(*bearer).is_some_and(|o| {
            // Where nobody was chosen the event names an earlier bearer, which
            // is no creature of that player on the battlefield now.
            o.zone == Zone::Battlefield
                && o.controller == *player
                && o.characteristics()
                    .types
                    .contains(baylee_core::types::TypeSet::CREATURE)
                && eval::matches_with_context(filter, state, o, you, context)
        }),
        (
            Trigger::GetsPlayerCounters { who, kind },
            GameEvent::PlayerCountersChanged {
                player,
                kind: changed,
                old,
                new,
            },
        ) => {
            new > old
                && kind == changed
                && eval::players_for_source(*who, state, you, Some(source))
                    .is_some_and(|seats| seats.contains(player))
        }
        (Trigger::ShufflesLibrary(who), GameEvent::Shuffled { player, zone }) => {
            *zone == Zone::Library
                && eval::players_for_source(*who, state, you, Some(source))
                    .is_some_and(|seats| seats.contains(player))
        }
        // "Whenever a [filter] card leaves your graveyard", once per card. The
        // card is read as it is now, which off the battlefield are the printed
        // characteristics it had in the graveyard; one that became a permanent
        // is read as that permanent, which differs from the look-back of
        // CR 603.10a only under an effect that changes it on the battlefield.
        (
            Trigger::LeavesGraveyard(filter),
            GameEvent::ZoneChanged {
                object,
                from: Zone::Graveyard,
                ..
            },
        ) => state.object_or_departed(*object).is_some_and(|card| {
            card.is_card() && eval::matches_with_context(filter, state, card, you, context)
        }),
        // "Is put into a graveyard from anywhere" is no
        // leaves-the-battlefield ability (CR 603.6c): the card is read as it
        // is right after this move, whatever moved it on since.
        (
            Trigger::PutIntoGraveyard { origin, filter },
            GameEvent::ZoneChanged {
                object,
                from,
                to: Zone::Graveyard,
                ..
            },
        ) => {
            origin.is_none_or(|want| event_groups::zone_ref_matches(want, *from))
                && event_groups::object_after_move(state, batch, event, *object).is_some_and(
                    |card| {
                        (card.is_card() || matches!(filter, baylee_cards_dsl::Filter::This))
                            && eval::matches_with_context(filter, state, card, you, context)
                    },
                )
        }
        // The three leaves-the-battlefield triggers look back (CR 603.10a).
        (
            Trigger::LeavesBattlefield(filter),
            GameEvent::ZoneChanged {
                object,
                from: Zone::Battlefield,
                ..
            },
        )
        | (
            Trigger::PhasesOutOrLeavesBattlefield(filter),
            GameEvent::ZoneChanged {
                object,
                from: Zone::Battlefield,
                ..
            },
        )
        | (
            Trigger::ExiledFromBattlefield(filter),
            GameEvent::ZoneChanged {
                object,
                from: Zone::Battlefield,
                to: Zone::Exile,
                ..
            },
        )
        | (
            Trigger::DiesOrExiled(filter),
            GameEvent::ZoneChanged {
                object,
                from: Zone::Battlefield,
                to: Zone::Graveyard | Zone::Exile,
                ..
            },
        )
        | (
            Trigger::Dies(filter),
            GameEvent::ZoneChanged {
                object,
                from: Zone::Battlefield,
                to: Zone::Graveyard,
                ..
            },
        ) => {
            let entry = event_groups::index_of_event(event, batch).and_then(|i| batch.get(i));
            departed_matches(filter, state, entry, *object, you, context)
        }
        (
            Trigger::LeavesBattlefieldTo { to, filter },
            GameEvent::ZoneChanged {
                object,
                from: Zone::Battlefield,
                to: went,
                ..
            },
        ) => {
            let entry = event_groups::index_of_event(event, batch).and_then(|i| batch.get(i));
            to.iter()
                .any(|zone| event_groups::zone_ref_matches(*zone, *went))
                && departed_matches(filter, state, entry, *object, you, context)
        }
        (
            Trigger::PhasesIn(filter),
            GameEvent::PhaseChanged {
                object,
                phased_out: false,
            },
        ) => state
            .object(*object)
            .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context)),
        // CR 603.10b: abilities that trigger when a permanent phases out look
        // back in time to the game state immediately before it phased out.
        (
            Trigger::PhasesOut(filter) | Trigger::PhasesOutOrLeavesBattlefield(filter),
            GameEvent::PhaseChanged {
                object,
                phased_out: true,
            },
        ) => phased_out_matches(filter, state, *object, you, context),
        (
            Trigger::DiesNotSacrificed(filter),
            GameEvent::ZoneChanged {
                object,
                from: Zone::Battlefield,
                to: Zone::Graveyard,
                ..
            },
        ) => event_groups::index_of_event(event, batch)
            .and_then(|index| batch.get(index))
            .is_some_and(|entry| {
                entry
                    .departure
                    .as_ref()
                    .is_some_and(|departure| !departure.sacrificed)
                    && departed_matches(filter, state, Some(entry), *object, you, context)
            }),
        (
            Trigger::OneOrMoreDealCombatDamageToPlayer(filter)
            | Trigger::GroupDealsCombatDamageToPlayer(filter),
            GameEvent::DamageDealt {
                target: crate::event::DamageTarget::Player(_),
                is_combat: true,
                amount: 1..,
                ..
            },
        ) => event_groups::first_matching_damage(event, batch, state, you, context, filter),
        (
            Trigger::DealsCombatDamageToPlayer(filter),
            GameEvent::DamageDealt {
                source: Some(damage_source),
                target: crate::event::DamageTarget::Player(_),
                is_combat: true,
                ..
            },
        ) => {
            let entry = event_groups::index_of_event(event, batch).and_then(|i| batch.get(i));
            damage_source_at_event(state, entry, batch, *damage_source).is_some_and(|o| {
                eval::matches_damage_source_with_context(filter, state, o, you, context)
            })
        }
        // Contested War Zone: each source's own combat damage to the
        // ability's controller; the source is the event object.
        (
            Trigger::DealsCombatDamageToYou(filter),
            GameEvent::DamageDealt {
                source: Some(damage_source),
                target: crate::event::DamageTarget::Player(player),
                is_combat: true,
                amount,
            },
        ) => {
            let entry = event_groups::index_of_event(event, batch).and_then(|i| batch.get(i));
            *player == you
                && *amount > 0
                && damage_source_at_event(state, entry, batch, *damage_source).is_some_and(|o| {
                    eval::matches_damage_source_with_context(filter, state, o, you, context)
                })
        }
        (
            Trigger::DealsCombatDamageToOpponent(filter),
            GameEvent::DamageDealt {
                source: Some(damage_source),
                target: crate::event::DamageTarget::Player(player),
                is_combat: true,
                ..
            },
        ) => {
            let entry = event_groups::index_of_event(event, batch).and_then(|i| batch.get(i));
            state.is_opponent(*player, you)
                && damage_source_at_event(state, entry, batch, *damage_source).is_some_and(|o| {
                    eval::matches_damage_source_with_context(filter, state, o, you, context)
                })
        }
        (
            Trigger::DealsDamageToPlayer {
                source: filter,
                player: who,
            }
            | Trigger::DealsNoncombatDamageToPlayer {
                source: filter,
                player: who,
            },
            GameEvent::DamageDealt {
                source: Some(damage_source),
                target: crate::event::DamageTarget::Player(player),
                amount,
                is_combat,
            },
        ) => {
            let entry = event_groups::index_of_event(event, batch).and_then(|i| batch.get(i));
            *amount > 0
                && !(*is_combat && matches!(trigger, Trigger::DealsNoncombatDamageToPlayer { .. }))
                && eval::players_for_source(*who, state, you, Some(source))
                    .is_some_and(|players| players.contains(player))
                && damage_source_at_event(state, entry, batch, *damage_source).is_some_and(
                    |object| {
                        eval::matches_damage_source_with_context(
                            filter, state, object, you, context,
                        )
                    },
                )
        }
        (
            Trigger::DealsDamageToOpponent(filter),
            GameEvent::DamageDealt {
                source: Some(damage_source),
                target: crate::event::DamageTarget::Player(player),
                amount,
                ..
            },
        ) => {
            let entry = event_groups::index_of_event(event, batch).and_then(|i| batch.get(i));
            *amount > 0
                && state.is_opponent(*player, you)
                && damage_source_at_event(state, entry, batch, *damage_source).is_some_and(|o| {
                    eval::matches_damage_source_with_context(filter, state, o, you, context)
                })
        }
        // "Whenever [this] deals damage" (El-Hajjâj): every damage event
        // the source deals, to anything, and a step's combat damage once
        // (CR 510.2, 603.2c).
        (
            Trigger::DealsDamage(filter),
            GameEvent::DamageDealt {
                source: Some(damage_source),
                amount,
                ..
            },
        ) => {
            let entry = event_groups::index_of_event(event, batch).and_then(|i| batch.get(i));
            *amount > 0
                && damage_events::first_by(event, batch, *damage_source)
                && damage_source_at_event(state, entry, batch, *damage_source).is_some_and(|o| {
                    eval::matches_damage_source_with_context(filter, state, o, you, context)
                })
        }
        (
            Trigger::DealsExactDamageToPlayer {
                source: filter,
                player: who,
                amount: exactly,
            },
            GameEvent::DamageDealt {
                source: Some(damage_source),
                target: crate::event::DamageTarget::Player(player),
                amount,
                ..
            },
        ) => {
            let entry = event_groups::index_of_event(event, batch).and_then(|i| batch.get(i));
            amount == exactly
                && eval::players_for_source(*who, state, you, Some(source))
                    .is_some_and(|players| players.contains(player))
                && damage_source_at_event(state, entry, batch, *damage_source).is_some_and(|o| {
                    eval::matches_damage_source_with_context(filter, state, o, you, context)
                })
        }
        (
            Trigger::LosesExactLifeTo {
                who,
                by,
                amount: exactly,
            },
            GameEvent::LifeLostTo {
                player,
                amount,
                whose,
            },
        ) => {
            let is = |rel, seat| {
                eval::players_for_source(rel, state, you, Some(source))
                    .is_some_and(|seats| seats.contains(seat))
            };
            amount == exactly && is(*who, player) && is(*by, whose)
        }
        (
            Trigger::DealsDamageOfExactly { source, amount },
            GameEvent::DamageDealt {
                source: Some(damage_source),
                amount: dealt,
                ..
            },
        ) => {
            let entry = event_groups::index_of_event(event, batch).and_then(|i| batch.get(i));
            dealt == amount
                && damage_events::first_of_its_amount(event, batch)
                && damage_source_at_event(state, entry, batch, *damage_source).is_some_and(|o| {
                    eval::matches_damage_source_with_context(source, state, o, you, context)
                })
        }
        (
            Trigger::DealtDamage(filter) | Trigger::DealtDamageFirstTimeEachTurn(filter),
            GameEvent::DamageDealt {
                target: crate::event::DamageTarget::Object(dealt),
                amount,
                ..
            },
        ) => {
            *amount > 0
                && (!matches!(trigger, Trigger::DealtDamageFirstTimeEachTurn(_))
                    || event_groups::first_damage_this_turn(event, batch, state, *dealt))
                && damage_events::first_to(event, batch, crate::event::DamageTarget::Object(*dealt))
                && state
                    .object(*dealt)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        (
            Trigger::DealtCombatDamage(filter),
            GameEvent::DamageDealt {
                target: crate::event::DamageTarget::Object(dealt),
                amount,
                is_combat: true,
                ..
            },
        ) => {
            *amount > 0
                && first_combat_damage_to(event, batch, crate::event::DamageTarget::Object(*dealt))
                && state
                    .object(*dealt)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        // The player's side of the arm above: once for a step's combat
        // damage to that player, once for every other damage event. The
        // noncombat form hears only the second kind.
        (
            Trigger::PlayerDealtDamage(rel) | Trigger::PlayerDealtNoncombatDamage(rel),
            GameEvent::DamageDealt {
                target: target @ crate::event::DamageTarget::Player(player),
                amount,
                is_combat,
                ..
            },
        ) => {
            *amount > 0
                && eval::players_for_source(*rel, state, you, Some(source))
                    .is_some_and(|seats| seats.contains(player))
                && (!*is_combat || matches!(trigger, Trigger::PlayerDealtDamage(_)))
                && damage_events::first_to(event, batch, *target)
        }
        (
            Trigger::CountersPlaced {
                filter,
                kind,
                by,
                first_this_turn,
            },
            GameEvent::CounterChanged {
                object,
                version,
                kind: changed,
                old,
                new,
                by: Some(placer),
                first_this_turn: first,
            },
        ) => {
            new > old
                && changed == kind
                && (!first_this_turn || *first)
                && eval::players_for_source(*by, state, you, Some(source))
                    .is_some_and(|players| players.contains(placer))
                && state
                    .source_object(baylee_core::ids::DamageSourceRef {
                        object: *object,
                        version: *version,
                    })
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        // CR 715.2b's window, "was less than N and became at least N",
        // asked of the source's own counters.
        (
            Trigger::CountersReach { kind, n },
            GameEvent::CounterChanged {
                object,
                kind: changed,
                old,
                new,
                ..
            },
        ) => *object == source && changed == kind && *old < u16::from(*n) && u16::from(*n) <= *new,
        // "When [you remove / the] last [kind] counter [is removed] from this":
        // `by: Some(rel)` restricts whose removal counts (Divine Intervention);
        // `by: None` matches any player, effect, cost, or SBA (Vanishing, CR 702.63a).
        (
            Trigger::LastCounterRemoved { kind, by },
            GameEvent::CounterChanged {
                object,
                kind: changed,
                old,
                new,
                by: remover,
                ..
            },
        ) => {
            *object == source
                && changed == kind
                && *old > 0
                && *new == 0
                && match by {
                    None => true,
                    Some(rel) => remover.is_some_and(|player| {
                        eval::players_for_source(*rel, state, you, Some(source))
                            .is_some_and(|seats| seats.contains(&player))
                    }),
                }
        }
        (
            Trigger::TappedForMana { by, filter },
            GameEvent::ManaProduced {
                player,
                source: Some(tapped),
                ..
            },
        ) => {
            // Who tapped it: the mana is the activating player's, and the
            // relation is asked of the state and source (`You`, `EachPlayer`,
            // `EachOpponent`, `EnchantedPlayer`; a relation that needs a
            // resolution names nobody here).
            eval::players_for_source(*by, state, you, Some(source))
                .is_some_and(|seats| seats.contains(player))
                && first_mana_of_a_tap(event, state.journal.entries(), *tapped)
                && state
                    .object(*tapped)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        (
            Trigger::TappedForManaOf { by, filter, mana },
            GameEvent::ManaProduced {
                player,
                source: Some(tapped),
                color,
                ..
            },
        ) => {
            let wanted = match mana {
                baylee_cards_dsl::TappedMana::Of(wanted) => Some(*wanted),
                baylee_cards_dsl::TappedMana::Chosen => {
                    state.object(source).and_then(|object| object.chosen_color)
                }
            };
            wanted == Some(*color)
                && eval::players_for_source(*by, state, you, Some(source))
                    .is_some_and(|seats| seats.contains(player))
                && first_of_this_mana(event, state.journal.entries(), *tapped, *color)
                && state
                    .object(*tapped)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        // Any permanent the filter matches: City of Brass's `Filter::This`
        // is its source, Lifetap's is a Forest an opponent controls, and
        // Psychic Venom's the land it enchants.
        (
            Trigger::AbilityActivated {
                filter,
                who,
                tap_cost,
                mana_ability,
            },
            GameEvent::AbilityActivated {
                source: activated,
                player,
                tap_cost: tapped,
                mana_ability: mana,
                ..
            },
        ) => {
            tap_cost.is_none_or(|required| required == *tapped)
                && mana_ability.is_none_or(|required| required == *mana)
                && eval::players_for_source(*who, state, you, Some(source))
                    .is_some_and(|players| players.contains(player))
                && state.source_object(*activated).is_some_and(|object| {
                    activations::source_matches(filter, state, object, you, context)
                })
        }
        (
            Trigger::LoyaltyAbilityActivated { filter, who },
            GameEvent::AbilityActivated {
                source: activated,
                player,
                loyalty: true,
                ..
            },
        ) => {
            eval::players_for_source(*who, state, you, Some(source))
                .is_some_and(|players| players.contains(player))
                && state.source_object(*activated).is_some_and(|object| {
                    activations::source_matches(filter, state, object, you, context)
                })
        }
        (
            Trigger::LoyaltyAbilityActivatedFor {
                filter,
                who,
                removed,
            },
            GameEvent::AbilityActivated {
                source: activated,
                player,
                loyalty: true,
                ..
            },
        ) => {
            activations::loyalty_removed(event, batch) >= *removed
                && eval::players_for_source(*who, state, you, Some(source))
                    .is_some_and(|players| players.contains(player))
                && state.source_object(*activated).is_some_and(|object| {
                    activations::source_matches(filter, state, object, you, context)
                })
        }
        (
            Trigger::DealsDamageToObject { source, recipient },
            GameEvent::DamageDealt {
                source: Some(dealer),
                target: crate::event::DamageTarget::Object(dealt),
                amount,
                ..
            },
        ) => {
            let entry = event_groups::index_of_event(event, batch).and_then(|i| batch.get(i));
            *amount > 0
                && damage_source_at_event(state, entry, batch, *dealer).is_some_and(|object| {
                    eval::matches_damage_source_with_context(source, state, object, you, context)
                })
                && state.object(*dealt).is_some_and(|object| {
                    eval::matches_with_context(recipient, state, object, you, context)
                })
        }
        (
            Trigger::DealsCombatDamageToCreature(filter),
            GameEvent::DamageDealt {
                source: Some(dealer),
                target: crate::event::DamageTarget::Object(recipient),
                amount,
                is_combat: true,
            },
        ) => {
            let entry = event_groups::index_of_event(event, batch).and_then(|i| batch.get(i));
            *amount > 0
                && damage_source_at_event(state, entry, batch, *dealer).is_some_and(|object| {
                    eval::matches_with_context(filter, state, object, you, context)
                })
                && state.object(*recipient).is_some_and(|object| {
                    object
                        .characteristics()
                        .types
                        .contains(baylee_core::types::TypeSet::CREATURE)
                })
        }
        (Trigger::ExiledFromLibraryBy { by, whose }, GameEvent::ZoneChanged { .. }) => {
            super::lane_effects2::exiled_from_library(event, batch, state, you, source, *by, *whose)
                .is_some()
        }
        (Trigger::BecomesTappedFirstTimeEachTurn(_), GameEvent::ObjectTapped { .. })
            if !event_groups::index_of_event(event, batch)
                .is_some_and(|index| super::first_tap::is_first(state, batch, index)) =>
        {
            false
        }
        (
            Trigger::BecomesTapped(filter) | Trigger::BecomesTappedFirstTimeEachTurn(filter),
            GameEvent::ObjectTapped { .. },
        )
        | (Trigger::BecomesUntapped(filter), GameEvent::ObjectUntapped { .. })
        | (Trigger::TappedForTeamwork(filter), GameEvent::TappedForTeamwork { .. }) => {
            becomes_tapped_matches(filter, event, batch, state, context, you)
        }
        (Trigger::OneOrMoreBecomeTapped(filter), GameEvent::ObjectTapped { .. }) => {
            super::compound::first_tapped_together(filter, event, batch, state, context, you)
        }
        (
            Trigger::SpellCast(filter) | Trigger::SpellCastOrCopied(filter),
            GameEvent::SpellCast { object, .. },
        )
        | (
            Trigger::SpellCastOrCopied(filter) | Trigger::SpellCopied(filter),
            GameEvent::SpellCopied { object, .. },
        ) => state
            .object(*object)
            .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context)),
        (
            Trigger::InstantCastAfterFirst { who },
            GameEvent::SpellCast {
                player,
                instant_number,
                ..
            },
        ) => {
            *instant_number > 1
                && match who {
                    PlayerRel::Opponent | PlayerRel::EachOpponent => {
                        state.is_opponent(*player, you)
                    }
                    _ => eval::players_for_source(*who, state, you, Some(source))
                        .is_some_and(|seats| seats.contains(player)),
                }
        }
        (Trigger::NthSpellCast { n, filter }, GameEvent::SpellCast { object, number, .. }) => {
            *number == u32::from(*n)
                && state
                    .object(*object)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        (Trigger::SpellCastWithHelp(filter), GameEvent::SpellCast { object, .. }) => {
            state.object(*object).is_some_and(|spell| {
                spell
                    .paid
                    .as_ref()
                    .is_some_and(|paid| paid.helped_by.is_some())
                    && eval::matches_with_context(filter, state, spell, you, context)
            })
        }
        (Trigger::SpellCastUsingSourceMana(filter), GameEvent::SpellCast { object, .. }) => {
            state.object(*object).is_some_and(|spell| {
                eval::matches_with_context(filter, state, spell, you, context)
                    && spell.paid.as_ref().is_some_and(|paid| {
                        let version = state.object(source).map(|object| object.version);
                        paid.mana_paid
                            .restricted()
                            .iter()
                            .chain(paid.mana_paid.ridden())
                            .any(|mana| {
                                mana.amount > 0
                                    && state.restriction_info.get(&mana.restriction.0).is_some_and(
                                        |provenance| {
                                            provenance.context.source == source
                                                && provenance.source_version == version
                                        },
                                    )
                            })
                    })
            })
        }
        (
            Trigger::OneOrMoreCardsDiscarded {
                who,
                filter,
                first_this_turn,
                per_player,
            },
            GameEvent::Discarded { .. },
        ) => event_groups::discard_batch_group(
            event,
            batch,
            state,
            you,
            context,
            *who,
            filter,
            *first_this_turn,
            *per_player,
        )
        .is_some(),
        (
            Trigger::Discarded { who, filter },
            GameEvent::Discarded {
                object,
                version,
                player,
                known,
                ..
            },
        ) => {
            eval::players_for_source(*who, state, you, Some(source))
                .is_some_and(|players| players.contains(player))
                && (matches!(filter, baylee_cards_dsl::Filter::Any)
                    || (*known
                        && state
                            .source_object(baylee_core::ids::DamageSourceRef {
                                object: *object,
                                version: *version,
                            })
                            .is_some_and(|card| {
                                eval::matches_with_context(filter, state, card, you, context)
                            })))
        }
        (Trigger::Cycled { by, filter }, GameEvent::Cycled { object, player }) => {
            eval::players_for_source(*by, state, you, Some(source))
                .is_some_and(|players| players.contains(player))
                && (matches!(filter, baylee_cards_dsl::Filter::Any)
                    || state.object_or_departed(*object).is_some_and(|card| {
                        eval::matches_with_context(filter, state, card, you, context)
                    }))
        }
        (Trigger::BecomesTarget, _) => targeting(event, state, source).is_some(),
        (Trigger::EnchantedBecomesTarget, _) => state
            .object(source)
            .and_then(|o| o.attached_to)
            .and_then(|host| targeting(event, state, host))
            .is_some(),
        (Trigger::Ward, _) => {
            targeting(event, state, source)
                .is_some_and(|(_, controller)| state.is_opponent(controller, you))
                && !state
                    .object(source)
                    .is_some_and(|object| ward_suppressed(state, object))
        }
        (
            Trigger::EntersBattlefieldEvoked,
            GameEvent::ZoneChanged {
                object,
                to: Zone::Battlefield,
                ..
            },
        ) => *object == source && state.object(*object).is_some_and(|o| o.alt_cast),
        (Trigger::PlaysAnotherLand, GameEvent::LandPlayed { player, object }) => {
            *player == you && *object != source
        }
        (Trigger::Draws(rel), GameEvent::CardsDrawn { player, .. })
        | (Trigger::PlaysLand(rel), GameEvent::LandPlayed { player, .. }) => match rel {
            PlayerRel::You => *player == you,
            PlayerRel::Opponent | PlayerRel::EachOpponent => state.is_opponent(*player, you),
            PlayerRel::EnchantedPlayer | PlayerRel::ControllerOfAttached => {
                eval::players_for_source(*rel, state, you, Some(source))
                    .is_some_and(|seats| seats.contains(player))
            }
            _ => true,
        },
        (Trigger::PlaysLandFrom { who, from }, GameEvent::LandPlayed { player, object }) => {
            let theirs = match who {
                PlayerRel::You => *player == you,
                PlayerRel::Opponent | PlayerRel::EachOpponent => state.is_opponent(*player, you),
                _ => true,
            };
            theirs && land_was_played_from(state, batch, event, *object, *player, *from)
        }
        (Trigger::AttackWithAtLeast(minimum), GameEvent::BecameAttacker { .. }) => {
            event_groups::attack_threshold(event, batch, state, you, *minimum, None)
        }
        (Trigger::AttackWithExactly(n), GameEvent::BecameAttacker { .. }) => {
            event_groups::exact_attackers(event, batch, state, you, *n).is_some()
        }
        (Trigger::AttackWithAtLeastMatching { n, filter }, GameEvent::BecameAttacker { .. }) => {
            event_groups::attack_threshold(event, batch, state, you, *n, Some((filter, context)))
        }
        (Trigger::FirstAttackWithTotalPower(least), GameEvent::BecameAttacker { .. }) => {
            event_groups::attack_threshold(event, batch, state, you, 1, None)
                && state.first_attack_of_power(you, *least)
        }
        (Trigger::Attacks(filter), GameEvent::BecameAttacker { object, .. }) => state
            .object(*object)
            .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context)),
        // "Whenever one or more … attack": on the first matching attacker of
        // the declaration and on no other (CR 603.2c), which is one batch.
        (Trigger::OneOrMoreAttack(filter), GameEvent::BecameAttacker { object, .. }) => {
            let hit = |id: ObjectId| {
                state
                    .object(id)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
            };
            let Some(at) = event_groups::index_of_event(event, batch) else {
                return false;
            };
            hit(*object)
                && !batch[..at].iter().any(|entry| {
                    matches!(entry.event, GameEvent::BecameAttacker { object, .. } if hit(object))
                })
        }
        // CR 509.3b and 509.3d: one event per blocker–attacker pair, so the
        // ability triggers once for each creature this one blocks and once
        // for each creature that blocks it. The filter is asked of the other
        // creature as it is now, when it has just blocked or been blocked
        // (CR 509.3f).
        (
            Trigger::BlocksOrBecomesBlockedBy(filter),
            GameEvent::BecameBlocker {
                object: blocker,
                attacker,
            },
        ) => {
            let other = if *blocker == source {
                *attacker
            } else if *attacker == source {
                *blocker
            } else {
                return false;
            };
            state
                .object(other)
                .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        (
            Trigger::BlocksOrBecomesBlockedByOneOrMore(filter),
            GameEvent::BecameBlocker {
                object: blocker,
                attacker,
            },
        ) => {
            let hit = |b: ObjectId, a: ObjectId| -> bool {
                let other = if b == source {
                    a
                } else if a == source {
                    b
                } else {
                    return false;
                };
                state
                    .object(other)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
            };
            let Some(at) = event_groups::index_of_event(event, batch) else {
                return false;
            };
            hit(*blocker, *attacker)
                && !batch[..at].iter().any(|entry| {
                    matches!(
                        entry.event,
                        GameEvent::BecameBlocker {
                            object: b,
                            attacker: a,
                        } if (b == source) == (*blocker == source) && hit(b, a)
                    )
                })
        }
        // The same pair, seen from the creature this source is attached to:
        // the source's own ability (CR 603.3a), either once per pair or once
        // per side of the declaration (CR 509.3a–d).
        (
            trigger @ (Trigger::AttachedBlocksOrBecomesBlockedBy(filter)
            | Trigger::AttachedBlocksOrBecomesBlockedByOneOrMore(filter)),
            GameEvent::BecameBlocker {
                object: blocker,
                attacker,
            },
        ) => {
            let Some(host) = state.object(source).and_then(|o| o.attached_to) else {
                return false;
            };
            let hit = |b: ObjectId, a: ObjectId| {
                let other = if b == host {
                    a
                } else if a == host {
                    b
                } else {
                    return false;
                };
                state
                    .object(other)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
            };
            if !hit(*blocker, *attacker) {
                return false;
            }
            if matches!(trigger, Trigger::AttachedBlocksOrBecomesBlockedBy(_)) {
                return true;
            }
            let Some(at) = event_groups::index_of_event(event, batch) else {
                return false;
            };
            !batch[..at].iter().any(|entry| {
                matches!(
                    entry.event,
                    GameEvent::BecameBlocker {
                        object: b,
                        attacker: a,
                    } if (b == host) == (*blocker == host) && hit(b, a)
                )
            })
        }
        // CR 509.3d: one event per blocker of this creature.
        (
            Trigger::BecomesBlockedBy(filter),
            GameEvent::BecameBlocker {
                object: blocker,
                attacker,
            },
        ) => {
            *attacker == source
                && state
                    .object(*blocker)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        (Trigger::ControlledBecomesBlocked(filter), GameEvent::BecameBlocker { attacker, .. }) => {
            let hit = |attacker: ObjectId| {
                state.object(attacker).is_some_and(|object| {
                    eval::matches_with_context(filter, state, object, you, context)
                })
            };
            if !hit(*attacker) {
                return false;
            }
            let Some(at) = event_groups::index_of_event(event, batch) else {
                return false;
            };
            !state.combat.blockers_of(*attacker).is_empty()
                && !batch[..at].iter().any(|entry| {
                    matches!(entry.event, GameEvent::BecameBlocker { attacker: earlier, .. } if earlier == *attacker)
                })
        }
        // CR 509.3c: once, on the first blocker declared for it.
        (Trigger::BecomesBlocked, GameEvent::BecameBlocker { attacker, .. }) => {
            if *attacker != source {
                return false;
            }
            let Some(at) = event_groups::index_of_event(event, batch) else {
                return false;
            };
            !state.combat.blockers_of(source).is_empty()
                && !batch[..at].iter().any(|entry| {
                    matches!(entry.event, GameEvent::BecameBlocker { attacker: earlier, .. } if earlier == source)
                })
        }
        // CR 509.3a: once per blocker, on the first of its pairs in the
        // declaration, however many attackers it blocks.
        (Trigger::BlocksCreature(filter), GameEvent::BecameBlocker { object, attacker }) => {
            *object == source
                && state.object(*attacker).is_some_and(|other| {
                    eval::matches_with_context(filter, state, other, you, context)
                })
        }
        (Trigger::Blocks(filter), GameEvent::BecameBlocker { object, .. }) => {
            let Some(at) = event_groups::index_of_event(event, batch) else {
                return false;
            };
            !batch[..at].iter().any(|entry| {
                matches!(entry.event, GameEvent::BecameBlocker { object: earlier, .. } if earlier == *object)
            }) && state
                .object(*object)
                .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        (Trigger::AttacksAndIsntBlocked(filter), GameEvent::AttackerUnblocked { object }) => state
            .object(*object)
            .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context)),
        (Trigger::AttacksAlone(filter), GameEvent::BecameAttacker { object, .. }) => {
            batch
                .iter()
                .filter(|entry| matches!(entry.event, GameEvent::BecameAttacker { .. }))
                .count()
                == 1
                && state
                    .object(*object)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        (Trigger::FirstNoncreatureSpellCast(rel), GameEvent::SpellCast { object, player, .. }) => {
            let player_matches = match rel {
                PlayerRel::You => *player == you,
                PlayerRel::Opponent | PlayerRel::EachOpponent => state.is_opponent(*player, you),
                _ => true,
            };
            if !player_matches {
                return false;
            }
            let is_noncreature = state.object(*object).is_some_and(|o| {
                !o.characteristics()
                    .types
                    .contains(baylee_core::types::TypeSet::CREATURE)
            });
            let count = state
                .per_turn
                .noncreature_spells
                .get(player.get() as usize)
                .copied()
                .unwrap_or(0);
            is_noncreature && count == 1
        }
        (
            Trigger::StepBeginChosenOpponent { step },
            GameEvent::StepChanged {
                step: began_step,
                active,
                ..
            },
        ) => {
            begins_step(state, *began_step, *step)
                && state
                    .object(source)
                    .and_then(crate::object::GameObject::chosen_opponent_for_rules)
                    .is_some_and(|p| state.turn_member(p, *active))
        }
        (
            Trigger::StepBegin { step, whose },
            GameEvent::StepChanged {
                step: began_step,
                active,
                ..
            },
        ) => {
            if !begins_step(state, *began_step, *step) {
                return false;
            }
            match whose {
                PlayerRel::You => state.turn_member(you, *active),
                PlayerRel::EachOtherPlayer => *active != you || state.shared_turns(),
                // "Each opponent's upkeep" is the upkeep of whichever
                // opponent is active, which is what "an opponent's" says.
                PlayerRel::Opponent | PlayerRel::EachOpponent => state.is_opponent(*active, you),
                // "At the beginning of the upkeep of enchanted land's
                // controller" (Cursed Land): that controller's step only.
                PlayerRel::ControllerOfAttached => {
                    crate::eval::controller_of_attached(state, source)
                        .is_some_and(|p| state.turn_member(p, *active))
                }
                PlayerRel::EnchantedPlayer => crate::eval::enchanted_player(state, source)
                    .is_some_and(|p| state.turn_member(p, *active)),
                PlayerRel::EachPlayer | PlayerRel::ActivePlayer => true,
                // Every other relation names no step's player. This was a
                // `_ => true`, and Miser's Cage's "each opponent's upkeep"
                // fired in its controller's own upkeep too;
                // `every_step_trigger_names_a_player_the_matcher_reads`
                // keeps the pool off this arm.
                _ => false,
            }
        }
        (
            Trigger::SearchesLibrary(rel),
            GameEvent::LibrarySearched { player } | GameEvent::OtherLibrarySearched { player },
        )
        | (Trigger::SearchesOwnLibrary(rel), GameEvent::LibrarySearched { player }) => {
            eval::players_for_source(*rel, state, you, Some(source))
                .is_some_and(|seats| seats.contains(player))
        }
        (
            Trigger::GainsLife(rel) | Trigger::LosesLife(rel),
            GameEvent::LifeChanged {
                player, old, new, ..
            },
        ) => {
            (if matches!(trigger, Trigger::LosesLife(_)) {
                // COMPAT(rules_revision 6): below it the damage of every
                // source took life in an event of its own.
                new < old && (state.rules_revision < 6 || damage_events::life_lost(event, batch).1)
            } else {
                new > old
            }) && eval::players_for_source(*rel, state, you, Some(source))
                .is_some_and(|seats| seats.contains(player))
        }
        (
            Trigger::LifeFirstTimeEachTurn { who, loses },
            GameEvent::LifeChanged {
                player, old, new, ..
            },
        ) => {
            (if *loses { new < old } else { new > old })
                && eval::players_for_source(*who, state, you, Some(source))
                    .is_some_and(|seats| seats.contains(player))
                && event_groups::first_life_change_this_turn(event, batch, state, *player, *loses)
        }
        (
            Trigger::DealsCombatDamage(filter),
            GameEvent::DamageDealt {
                source: Some(damage_source),
                amount: 1..,
                is_combat: true,
                ..
            },
        ) => {
            let entry = event_groups::index_of_event(event, batch).and_then(|i| batch.get(i));
            first_combat_damage_by(event, batch, *damage_source)
                && damage_source_at_event(state, entry, batch, *damage_source).is_some_and(|o| {
                    eval::matches_damage_source_with_context(filter, state, o, you, context)
                })
        }
        (
            Trigger::DealsCombatDamageToPlayerOrPlaneswalker(filter)
            | Trigger::DealsCombatDamageToPlayerOrBattle(filter),
            GameEvent::DamageDealt {
                source: Some(damage_source),
                target,
                amount: 1..,
                is_combat: true,
            },
        ) => {
            let entry = event_groups::index_of_event(event, batch).and_then(|i| batch.get(i));
            let other_recipient =
                if matches!(trigger, Trigger::DealsCombatDamageToPlayerOrBattle(_)) {
                    baylee_core::types::TypeSet::BATTLE
                } else {
                    baylee_core::types::TypeSet::PLANESWALKER
                };
            let valid_target = match target {
                crate::event::DamageTarget::Player(_) => true,
                crate::event::DamageTarget::Object(id) => state
                    .object_or_departed(*id)
                    .is_some_and(|o| o.characteristics().types.contains(other_recipient)),
            };
            valid_target
                && damage_source_at_event(state, entry, batch, *damage_source).is_some_and(|o| {
                    eval::matches_damage_source_with_context(filter, state, o, you, context)
                })
        }
        (Trigger::CoinFlipped { who, outcome }, GameEvent::CoinFlipped { player, won }) => {
            outcome.is_none_or(|want| want == *won)
                && eval::players_for_source(*who, state, you, Some(source))
                    .is_some_and(|seats| seats.contains(player))
        }
        // The die was rolled, but has no numerical result (CR 901.9d).
        (
            Trigger::DieRolled {
                who,
                min_result: None,
            }
            | Trigger::DiceRolledOnce { who, .. },
            GameEvent::PlanarDieRolled { player, .. },
        ) => eval::players_for_source(*who, state, you, Some(source))
            .is_some_and(|seats| seats.contains(player)),
        (Trigger::DieRolled { who, min_result }, GameEvent::DiceRolled { player, result, .. }) => {
            min_result.is_none_or(|min| *result >= u32::from(min))
                && eval::players_for_source(*who, state, you, Some(source))
                    .is_some_and(|seats| seats.contains(player))
        }
        (Trigger::DiceRolledOnce { who, .. }, GameEvent::DiceBatchRolled { player, .. }) => {
            eval::players_for_source(*who, state, you, Some(source))
                .is_some_and(|seats| seats.contains(player))
        }
        (
            Trigger::DieRolledInRange {
                who,
                min,
                max,
                sides,
                ..
            },
            GameEvent::DiceRolled {
                player,
                sides: rolled_sides,
                result,
            },
        ) => {
            sides.is_none_or(|want| *rolled_sides == u32::from(want))
                && *result >= u32::from(*min)
                && *result <= u32::from(*max)
                && eval::players_for_source(*who, state, you, Some(source))
                    .is_some_and(|seats| seats.contains(player))
        }
        (
            Trigger::DieRolledHighestNatural { who },
            GameEvent::DiceRolled {
                player,
                sides,
                result,
            },
        ) => {
            *sides > 0
                && *result == *sides
                && eval::players_for_source(*who, state, you, Some(source))
                    .is_some_and(|seats| seats.contains(player))
        }
        (
            Trigger::ChangesZoneAll {
                origin,
                destination,
                filter,
                exclude_self,
            },
            GameEvent::ZoneChanged { .. },
        ) => {
            event_groups::zone_batch_count(
                event,
                batch,
                state,
                you,
                context,
                *origin,
                *destination,
                filter,
                *exclude_self,
            ) > 0
        }
        (
            Trigger::Sacrificed { who, filter },
            GameEvent::ZoneChanged {
                object,
                from: Zone::Battlefield,
                to,
                ..
            },
        ) => {
            *to != Zone::Battlefield
                && event_groups::index_of_event(event, batch)
                    .and_then(|index| batch.get(index))
                    .is_some_and(|entry| {
                        entry.departure.as_ref().is_some_and(|departure| {
                            departure.sacrificed
                                && eval::players_for_source(*who, state, you, Some(source))
                                    .is_some_and(|seats| seats.contains(&departure.controller))
                                && departed_matches(
                                    filter,
                                    state,
                                    Some(entry),
                                    *object,
                                    you,
                                    context,
                                )
                        })
                    })
        }
        (
            Trigger::PlayerAttacked(who),
            GameEvent::BecameAttacker {
                defending: baylee_core::ids::Defender::Player(attacked),
                ..
            },
        ) => {
            eval::players_for_source(*who, state, you, Some(source))
                .is_some_and(|seats| seats.contains(attacked))
                && event_groups::player_attacked_count(event, batch, *attacked) > 0
        }
        (
            Trigger::AttackersDeclaredAtTarget {
                attackers,
                attacked,
                exact_count,
            },
            GameEvent::BecameAttacker { .. },
        ) => event_groups::attackers_at_target(
            event,
            batch,
            state,
            you,
            context,
            attackers,
            *attacked,
            *exact_count,
        )
        .is_some(),
        (
            Trigger::AttackersDeclaredAgainst { attacker, attacked },
            GameEvent::BecameAttacker { .. },
        ) => event_groups::attackers_declared_against(
            event,
            batch,
            state,
            you,
            context.source,
            *attacker,
            *attacked,
        )
        .is_some(),
        (Trigger::Exerted(filter), GameEvent::PermanentExerted { object, .. }) => state
            .object(*object)
            .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context)),
        (
            Trigger::SpellCastTargeting {
                who,
                spell,
                target,
                targets_you,
                only,
            },
            GameEvent::SpellCast {
                object: spell_id,
                player: caster,
                ..
            },
        ) => spell_cast_targeting_matches(
            state,
            *spell_id,
            *caster,
            *who,
            spell,
            *target,
            *targets_you,
            *only,
            you,
            context,
        ),
        (Trigger::Enlisted(filter), GameEvent::CreatureEnlisted { attacker, .. }) => state
            .object(*attacker)
            .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context)),
        (Trigger::Plotted { who, filter }, GameEvent::CardPlotted { object, player })
        | (Trigger::SpellWarped { who, filter }, GameEvent::SpellWarped { object, player }) => {
            eval::players_for_source(*who, state, you, Some(source))
                .is_some_and(|seats| seats.contains(player))
                && state
                    .object_or_departed(*object)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        (Trigger::GaveGift(who), GameEvent::GiftGiven { giver, .. }) => {
            eval::players_for_source(*who, state, you, Some(source))
                .is_some_and(|seats| seats.contains(giver))
        }
        (Trigger::CommittedCrime { who, .. }, GameEvent::CommittedCrime { player }) => {
            eval::players_for_source(*who, state, you, Some(source))
                .is_some_and(|seats| seats.contains(player))
        }
        (
            Trigger::Expended { who, threshold },
            GameEvent::ManaExpended {
                player,
                previous,
                total,
            },
        ) => {
            *previous < *threshold
                && *total >= *threshold
                && eval::players_for_source(*who, state, you, Some(source))
                    .is_some_and(|seats| seats.contains(player))
        }
        // "This way" is this source's own reveal, not another Keranos's.
        (
            Trigger::DrawRevealed(filter),
            GameEvent::DrawRevealed {
                source: by, object, ..
            },
        ) => {
            *by == source
                && state
                    .object(*object)
                    .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        }
        (Trigger::Clashed { who, won_only }, GameEvent::Clashed { player, won }) => {
            (!*won_only || *won)
                && eval::players_for_source(*who, state, you, Some(source))
                    .is_some_and(|seats| seats.contains(player))
        }
        (
            Trigger::Exploited {
                exploiter: exploiter_filter,
                exploited: exploited_filter,
            },
            GameEvent::CreatureExploited {
                exploiter,
                exploited,
                ..
            },
        ) => exploit_matches(
            state,
            event,
            batch,
            source,
            you,
            context,
            (exploiter_filter, *exploiter),
            (exploited_filter, *exploited),
        ),
        // A scry that looked at nothing is one all the same (CR 701.22d).
        (Trigger::Scried { who }, GameEvent::PlayerScried { player, .. }) => {
            eval::players_for_source(*who, state, you, Some(source))
                .is_some_and(|seats| seats.contains(player))
        }
        (
            Trigger::Surveilled {
                who,
                first_this_turn,
            },
            GameEvent::PlayerSurveilled {
                player,
                count,
                first_this_turn: event_first,
            },
        ) => {
            *count > 0
                && (!*first_this_turn || *event_first)
                && eval::players_for_source(*who, state, you, Some(source))
                    .is_some_and(|seats| seats.contains(player))
        }
        (Trigger::RoomFullyUnlocked { who }, GameEvent::RoomFullyUnlocked { player, .. }) => {
            eval::players_for_source(*who, state, you, Some(source))
                .is_some_and(|seats| seats.contains(player))
        }
        (Trigger::RingTemptsYou { who }, GameEvent::RingTempted { player, .. }) => {
            eval::players_for_source(*who, state, you, Some(source))
                .is_some_and(|seats| seats.contains(player))
        }
        (Trigger::Firebends(who), GameEvent::PlayerFirebent { player, amount, .. }) => {
            *amount > 0
                && eval::players_for_source(*who, state, you, Some(source))
                    .is_some_and(|seats| seats.contains(player))
        }
        (Trigger::DayNightChanges, GameEvent::DayNightChanged { previous, .. }) => {
            previous.is_some()
        }
        (Trigger::CountersPutTogether { .. }, GameEvent::CounterChanged { .. }) => {
            super::compound::counters_put_together(trigger, event, batch, state, context, you)
                .is_some()
        }
        (
            Trigger::Performs { .. }
            | Trigger::CountersPut { .. }
            | Trigger::EachCounterPut { .. }
            | Trigger::DamageAtOnce { .. }
            | Trigger::AttackersNumber { .. }
            | Trigger::DealsCombatDamageToPlayerWithout { .. }
            | Trigger::SpellCastAt { .. }
            | Trigger::SpellOrAbility { .. },
            _,
        ) => super::lane_triggers::matches(trigger, event, batch, state, you, context),
        (Trigger::AtOnce { .. } | Trigger::ManaAbilityResolves(_), _) => {
            super::at_once::matches(trigger, event, batch, state, you, context)
        }
        (
            Trigger::ChaosEnsues,
            GameEvent::PlanarDieRolled {
                face: baylee_core::planar::PlanarFace::Chaos,
                ..
            },
        ) => true,
        // Turning up the starting plane leaves no plane behind (CR 901.5).
        (
            Trigger::PlaneswalkedTo,
            GameEvent::Planeswalked {
                from: Some(_), to, ..
            },
        ) => *to == source,
        (
            Trigger::PlaneswalkedAway,
            GameEvent::Planeswalked {
                from: Some(old), ..
            },
        ) => *old == source,
        _ => false,
    }
}

#[allow(clippy::too_many_arguments)]
fn exploit_matches(
    state: &GameState,
    event: &GameEvent,
    batch: &[crate::event::JournalEntry],
    source: ObjectId,
    you: PlayerId,
    context: RuleContext,
    (exploiter_filter, exploiter): (&baylee_cards_dsl::Filter, baylee_core::ids::DamageSourceRef),
    (exploited_filter, exploited): (&baylee_cards_dsl::Filter, ObjectId),
) -> bool {
    let Some(entry) = event_groups::index_of_event(event, batch).and_then(|i| batch.get(i)) else {
        return false;
    };
    let observer_alive = state
        .object(source)
        .is_some_and(|o| o.zone == Zone::Battlefield)
        || exploited == source
        || batch.iter().any(|e| {
            e.seq > entry.seq
                && matches!(
                    e.event,
                    GameEvent::ZoneChanged {
                        object,
                        from: Zone::Battlefield,
                        ..
                    } if object == source
                )
        });
    if !observer_alive {
        return false;
    }
    let exploiter_ok = state
        .source_object(exploiter)
        .or_else(|| state.object_or_departed(exploiter.object))
        .is_some_and(|exp_obj| {
            eval::matches_with_context(exploiter_filter, state, exp_obj, you, context)
        });
    if !exploiter_ok {
        return false;
    }
    departed_matches(
        exploited_filter,
        state,
        Some(entry),
        exploited,
        you,
        context,
    )
}

#[allow(clippy::too_many_arguments)]
fn spell_cast_targeting_matches(
    state: &GameState,
    spell_id: ObjectId,
    caster: PlayerId,
    who: PlayerRel,
    spell: &baylee_cards_dsl::Filter,
    target: Option<&baylee_cards_dsl::Filter>,
    targets_you: bool,
    only: bool,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    let caster_matches = match who {
        PlayerRel::Opponent | PlayerRel::EachOpponent => state.is_opponent(caster, you),
        _ => eval::players(who, state, you).is_some_and(|seats| seats.contains(&caster)),
    };
    if !caster_matches {
        return false;
    }
    let Some(spell_obj) = state.object(spell_id) else {
        return false;
    };
    if !eval::matches_with_context(spell, state, spell_obj, you, context) {
        return false;
    }
    let mut obj_targets: smallvec::SmallVec<[ObjectId; 4]> = spell_obj
        .targets
        .iter()
        .chain(spell_obj.second_targets())
        .chain(
            spell_obj
                .extra_target_instances()
                .iter()
                .flat_map(|inst| inst.targets.iter()),
        )
        .copied()
        .filter(|&t| state.targets_current_object(spell_id, t))
        .collect();
    obj_targets.sort_unstable();
    obj_targets.dedup();

    let mut player_targets: smallvec::SmallVec<[PlayerId; 4]> = spell_obj
        .target_players
        .iter()
        .chain(spell_obj.second_target_players().iter())
        .chain(
            spell_obj
                .extra_target_instances()
                .iter()
                .flat_map(|inst| inst.players.iter()),
        )
        .collect();
    if (spell_obj.target_req().is_some() || spell_obj.second_target_req().is_some())
        && let Some(p) = spell_obj.chosen_player
    {
        player_targets.push(p);
    }
    player_targets.sort_unstable();
    player_targets.dedup();

    let any_obj = target.is_some_and(|tf| {
        obj_targets.iter().any(|&t| {
            state.object(t).is_some_and(|o| {
                o.zone == Zone::Battlefield
                    && eval::matches_with_context(tf, state, o, you, context)
            })
        })
    });
    let any_player = targets_you && player_targets.contains(&you);
    (any_obj || any_player) && (!only || obj_targets.len() + player_targets.len() == 1)
}

/// Where the land of a [`GameEvent::LandPlayed`] was: the move that brought
/// it onto the battlefield stands right before it (`play_land`).
fn land_was_played_from(
    state: &GameState,
    batch: &[crate::event::JournalEntry],
    event: &GameEvent,
    land: ObjectId,
    player: PlayerId,
    wanted: baylee_cards_dsl::LandOrigin,
) -> bool {
    use baylee_cards_dsl::LandOrigin;
    let before = event_groups::index_of_event(event, batch).unwrap_or(0);
    let Some(from) = batch[..before]
        .iter()
        .rev()
        .find_map(|entry| match entry.event {
            GameEvent::ZoneChanged {
                object,
                from,
                to: Zone::Battlefield,
                ..
            } if object == land => Some(from),
            _ => None,
        })
    else {
        return false;
    };
    match wanted {
        LandOrigin::Exile => from == Zone::Exile,
        LandOrigin::NoHand => from != Zone::Hand,
        LandOrigin::AnotherHand => {
            from == Zone::Hand && state.object(land).is_some_and(|o| o.owner != player)
        }
    }
}
