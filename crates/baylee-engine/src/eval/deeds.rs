//! What an object did, or had done to it, read off the event journal
//! ([`baylee_cards_dsl::Deed`]). The journal keeps the whole game, so nothing
//! has to be recorded for a card that asks.

use baylee_cards_dsl::{Deed, Filter, Since};
use baylee_core::ids::{ObjectId, PlayerId};

use crate::event::{DamageTarget, GameEvent, JournalEntry};
use crate::object::GameObject;
use crate::state::GameState;
use crate::text_changes::RuleContext;
use crate::turn::{Phase, Step};
use crate::zone::Zone;

/// The journal's entries after `after` that happened while `id` was the
/// incarnation `version`, newest first; the last is its arrival, if that is
/// not older.
fn lifetime(
    state: &GameState,
    id: ObjectId,
    version: u32,
    after: u64,
) -> impl Iterator<Item = &JournalEntry> {
    let mut present = state
        .object(id)
        .is_some_and(|object| object.version == version);
    let mut over = false;
    state
        .journal
        .entries()
        .iter()
        .rev()
        .take_while(move |entry| entry.seq > after)
        .filter(move |entry| {
            if over {
                return false;
            }
            let moved =
                matches!(entry.event, GameEvent::ZoneChanged { object, .. } if object == id);
            if !present {
                // The move that ended it; the entry says nothing of what it did.
                present = moved
                    && entry
                        .departure
                        .as_ref()
                        .is_some_and(|departure| departure.version == version);
                return false;
            }
            over = moved;
            true
        })
}

/// The entry the stretch of the game begins with: what counts came after it.
/// `None` for a combat outside of one.
fn beginning(state: &GameState, since: Since, you: PlayerId) -> Option<u64> {
    let entries = state.journal.entries();
    let started = |found: Option<&JournalEntry>| found.map_or(0, |entry| entry.seq);
    let of_your_turn = |entry: &&JournalEntry| matches!(entry.event, GameEvent::TurnStarted { active, .. } if active == you);
    match since {
        Since::ThisTurn => {
            Some(started(entries.iter().rev().find(|entry| {
                matches!(entry.event, GameEvent::TurnStarted { .. })
            })))
        }
        Since::ThisCombat => (state.turn.phase == Phase::Combat).then(|| {
            started(entries.iter().rev().find(|entry| {
                matches!(
                    entry.event,
                    GameEvent::StepChanged {
                        step: Step::CombatBegin,
                        ..
                    }
                )
            }))
        }),
        Since::YourLastUpkeep => {
            let this_one = state.turn.active == you && state.turn.step == Step::Upkeep;
            Some(started(
                entries
                    .iter()
                    .rev()
                    .filter(|entry| {
                        matches!(entry.event, GameEvent::StepChanged {
                            active,
                            step: Step::Upkeep,
                            ..
                        } if active == you)
                    })
                    .nth(usize::from(this_one)),
            ))
        }
        Since::YourLastTurnEnded => {
            let yours = entries
                .iter()
                .rev()
                .filter(of_your_turn)
                .nth(usize::from(state.turn.active == you))
                .map(|entry| entry.seq);
            Some(yours.map_or(0, |yours| {
                started(entries.iter().find(|entry| {
                    entry.seq > yours && matches!(entry.event, GameEvent::TurnStarted { .. })
                }))
            }))
        }
    }
}

/// Who controlled `id`, the incarnation `obj` is, right after the entry
/// `seq`: whoever lost control of it first since then, else whoever had it as
/// it left, else its controller.
fn controller_after(state: &GameState, obj: &GameObject, seq: u64) -> PlayerId {
    let first = lifetime(state, obj.id, obj.version, seq)
        .filter_map(|entry| match entry.event {
            GameEvent::ControllerChanged { object, old, .. } if object == obj.id => Some(old),
            _ => None,
        })
        .last();
    first.unwrap_or(obj.controller)
}

/// Whether `obj` did it.
pub(super) fn did(
    deed: Deed,
    since: Since,
    state: &GameState,
    obj: &GameObject,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    let Some(after) = beginning(state, since, you) else {
        return false;
    };
    let id = obj.id;
    let named = |rel, player| super::defender_is::names(rel, state, player, you, context);
    // What the source did is asked of the source as the object it is, or was.
    if deed == Deed::WasBlockedBySource {
        let this = context.source;
        let Some(version) = super::last_battlefield_version(state, this) else {
            return false;
        };
        let blocked: Vec<u64> = lifetime(state, this, version, after)
            .filter(|entry| {
                matches!(entry.event, GameEvent::BecameBlocker { object, attacker }
                    if object == this && attacker == id)
            })
            .map(|entry| entry.seq)
            .collect();
        return !blocked.is_empty()
            && lifetime(state, id, obj.version, after).any(|entry| blocked.contains(&entry.seq));
    }
    lifetime(state, id, obj.version, after).any(|entry| match (deed, &entry.event) {
        (
            Deed::LoyaltyActivated,
            GameEvent::AbilityActivated {
                source,
                loyalty: true,
                ..
            },
        ) => source.object == id,
        (Deed::Exerted, GameEvent::PermanentExerted { object, .. }) => *object == id,
        (Deed::Attacked(what), GameEvent::BecameAttacker { object, defending }) => {
            *object == id && super::defender_is::fits(what, state, *defending, you, context)
        }
        (
            Deed::AttackedOrBlocked,
            GameEvent::BecameAttacker { object, .. } | GameEvent::BecameBlocker { object, .. },
        ) => *object == id,
        (
            Deed::DealtCombatDamageTo(rel),
            GameEvent::DamageDealt {
                source: Some(source),
                target: DamageTarget::Player(player),
                is_combat: true,
                ..
            },
        ) => *source == id && named(rel, *player),
        (Deed::Arrived(under), GameEvent::ZoneChanged { object, to, .. }) => {
            *object == id
                && under.is_none_or(|rel| {
                    *to == Zone::Battlefield && named(rel, controller_after(state, obj, entry.seq))
                })
        }
        _ => false,
    })
}

/// Whether the source, as the object it is or last was, dealt combat damage
/// to `player` this turn.
pub(super) fn source_hit(state: &GameState, source: ObjectId, player: PlayerId) -> bool {
    let after = beginning(state, Since::ThisTurn, player).unwrap_or(0);
    super::last_battlefield_version(state, source).is_some_and(|version| {
        lifetime(state, source, version, after).any(|entry| {
            matches!(entry.event, GameEvent::DamageDealt {
                source: Some(by),
                target: DamageTarget::Player(hit),
                is_combat: true,
                ..
            } if by == source && hit == player)
        })
    })
}

/// How many creatures that match were declared as attackers in the combat
/// phase now under way, each once and as it is, or as it last was on the
/// battlefield.
pub(super) fn attackers_this_combat(
    state: &GameState,
    filter: &Filter,
    you: PlayerId,
    context: RuleContext,
) -> usize {
    let Some(after) = beginning(state, Since::ThisCombat, you) else {
        return 0;
    };
    let since = || state.journal.entries().iter().filter(|e| e.seq > after);
    let mut counted: Vec<(ObjectId, u32)> = Vec::new();
    for entry in since() {
        let GameEvent::BecameAttacker { object: id, .. } = entry.event else {
            continue;
        };
        // The incarnation that attacked: the one that left first since, else
        // the one that is there.
        let left = since()
            .filter(|later| later.seq > entry.seq)
            .find_map(|later| match later.event {
                GameEvent::ZoneChanged {
                    object,
                    from: Zone::Battlefield,
                    ..
                } if object == id => later.departure.as_ref().map(|d| d.version),
                _ => None,
            });
        let Some(object) = state.object_or_departed(id) else {
            continue;
        };
        let version = left.unwrap_or(object.version);
        if counted.contains(&(id, version)) {
            continue;
        }
        let was = state.damage_source(id, Some(version)).unwrap_or(object);
        let chars = state
            .last_known_characteristics(id)
            .filter(|_| was.zone != Zone::Battlefield)
            .unwrap_or_else(|| was.characteristics());
        if super::matches_projected_with_context(filter, state, was, chars, you, context) {
            counted.push((id, version));
        }
    }
    counted.len()
}
