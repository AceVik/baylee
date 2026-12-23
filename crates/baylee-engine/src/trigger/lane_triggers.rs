//! Triggers about one thing a player or several objects did at once: a
//! keyword action, counters put on a permanent, damage dealt at one time, a
//! number of attackers, and what a player casts or activates.

use crate::event::{DamageTarget, GameEvent, JournalEntry};
use crate::state::GameState;
use crate::text_changes::RuleContext;
use baylee_cards_dsl::{
    AbilityDef, ActivatedUse, CounterKind, DealtTo, Filter, KeywordAction, OncePer, PlayerRel,
    Trigger,
};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

/// Whether `event` sets off one of this module's triggers. An event of
/// several journal rows answers on its first matching one.
pub(super) fn matches(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    match (trigger, event) {
        (
            Trigger::Performs {
                action,
                who,
                filter,
            },
            _,
        ) => performed(event).is_some_and(|(done, player, object)| {
            done == *action
                && names(*who, player, state, you, context)
                && (matches!(filter, Filter::Any)
                    || object
                        .and_then(|object| state.source_object(object))
                        .is_some_and(|o| {
                            crate::eval::matches_with_context(filter, state, o, you, context)
                        }))
        }),
        (
            Trigger::CountersPut { by, filter },
            GameEvent::CounterChanged {
                object,
                version,
                by: Some(placer),
                ..
            },
        ) => {
            counters_put(event, batch).is_some()
                && names(*by, *placer, state, you, context)
                && state
                    .source_object(DamageSourceRef {
                        object: *object,
                        version: *version,
                    })
                    .is_some_and(|o| {
                        crate::eval::matches_with_context(filter, state, o, you, context)
                    })
        }
        (Trigger::DamageAtOnce { .. }, GameEvent::DamageDealt { .. }) => {
            damage_at_once(trigger, event, batch, state, you, context).is_some()
        }
        (
            Trigger::AttackersNumber {
                attackers,
                min,
                max,
            },
            GameEvent::BecameAttacker { .. },
        ) => attackers_number(attackers, event, batch, state, you, context)
            .is_some_and(|n| n >= u32::from(*min) && max.is_none_or(|max| n <= u32::from(max))),
        (
            Trigger::DealsCombatDamageToPlayerWithout { source, counter },
            GameEvent::DamageDealt {
                source: Some(dealer),
                target: DamageTarget::Player(player),
                is_combat: true,
                amount,
            },
        ) => {
            let entry = super::event_groups::index_of_event(event, batch);
            *amount > 0
                && crate::eval::player_counter_count(state, *player, *counter) == 0
                && super::matching::damage_source_at_event(
                    state,
                    entry.and_then(|at| batch.get(at)),
                    batch,
                    *dealer,
                )
                .is_some_and(|o| {
                    crate::eval::matches_damage_source_with_context(source, state, o, you, context)
                })
        }
        _ => cast_or_activated(trigger, event, batch, state, you, context),
    }
}

/// The triggers of this module about what a player cast or activated.
fn cast_or_activated(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    match (trigger, event) {
        (
            Trigger::LoyaltyCountersPaid {
                who,
                filter,
                at_least,
            },
            GameEvent::AbilityActivated {
                source,
                player,
                loyalty: true,
                ..
            },
        ) => {
            names(*who, *player, state, you, context)
                && loyalty_counters_paid(event, *source, batch) >= u32::from(*at_least)
                && activated_of(filter, *source, state, you, context)
        }
        (
            Trigger::SpellCastAt {
                who,
                spell,
                player: at_player,
                only,
                ..
            },
            GameEvent::SpellCast { object, player, .. },
        ) => {
            names(*who, *player, state, you, context)
                && state.object(*object).is_some_and(|cast| {
                    let (objects, players) = targets_of(state, cast);
                    let aimed_at = at_player.is_some_and(|rel| {
                        players
                            .iter()
                            .any(|&target| names(rel, target, state, you, context))
                    });
                    (aimed_at
                        || !permanents_cast_at(trigger, event, state, you, context).is_empty())
                        && (!only || objects.len() + players.len() == 1)
                        && crate::eval::matches_with_context(spell, state, cast, you, context)
                })
        }
        (
            Trigger::SpellOrAbility { who, spell, .. },
            GameEvent::SpellCast { object, player, .. },
        ) => spell.is_some_and(|filter| {
            names(*who, *player, state, you, context)
                && state.object(*object).is_some_and(|cast| {
                    crate::eval::matches_with_context(filter, state, cast, you, context)
                })
        }),
        (
            Trigger::SpellOrAbility { who, ability, .. },
            GameEvent::AbilityActivated {
                ability: on_stack,
                source,
                player,
                mana_ability,
                loyalty,
                ..
            },
        ) => ability.is_some_and(|used: ActivatedUse| {
            used.loyalty.is_none_or(|wanted| wanted == *loyalty)
                && used.mana.is_none_or(|wanted| wanted == *mana_ability)
                && names(*who, *player, state, you, context)
                && (!used.with_x && used.kind.is_none()
                    || on_stack
                        .and_then(|it| definition(state, it.object))
                        .is_some_and(|def| {
                            (!used.with_x || costs_x(def))
                                && used.kind.is_none_or(|kind| kind.names(def))
                        }))
                && activated_of(used.source, *source, state, you, context)
        }),
        _ => false,
    }
}

/// What `event` says was done, by whom, and by which permanent.
pub(super) const fn performed(
    event: &GameEvent,
) -> Option<(KeywordAction, PlayerId, Option<DamageSourceRef>)> {
    match *event {
        GameEvent::Performed {
            action,
            player,
            object,
        } => Some((action, player, object)),
        GameEvent::Connived { object, player } => {
            Some((KeywordAction::Connive, player, Some(object)))
        }
        _ => None,
    }
}

/// "That many" and "that much" of this module's triggers.
pub(super) fn amount(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<u32> {
    match trigger {
        Trigger::CountersPut { .. } => counters_put(event, batch),
        Trigger::DamageAtOnce { .. } => {
            damage_at_once(trigger, event, batch, state, you, context).map(|(sum, _)| sum)
        }
        Trigger::AttackersNumber { attackers, .. } => {
            attackers_number(attackers, event, batch, state, you, context)
        }
        _ => None,
    }
}

/// The sources of the damage, or the permanents a spell was cast at: "those
/// creatures".
pub(super) fn found(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<std::sync::Arc<Vec<DamageSourceRef>>> {
    if let Trigger::SpellCastAt { .. } = trigger {
        let permanents = permanents_cast_at(trigger, event, state, you, context);
        return (!permanents.is_empty()).then(|| std::sync::Arc::new(permanents));
    }
    damage_at_once(trigger, event, batch, state, you, context)
        .map(|(_, sources)| std::sync::Arc::new(sources))
}

fn names(
    who: PlayerRel,
    player: PlayerId,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    crate::eval::players_for_source(who, state, you, Some(context.source))
        .is_some_and(|seats| seats.contains(&player))
}

/// The counters of [`Trigger::CountersPut`] by kind, for an ability that goes
/// on about them.
pub(super) fn counters_just_put(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
) -> Option<std::sync::Arc<Vec<(CounterKind, u16)>>> {
    matches!(trigger, Trigger::CountersPut { .. })
        .then(|| placement(event, batch))
        .flatten()
        .map(|kinds| std::sync::Arc::new(kinds.into_vec()))
}

/// How many counters the placement `event` begins puts on its permanent, or
/// nothing where `event` is a later row of it.
fn counters_put(event: &GameEvent, batch: &[JournalEntry]) -> Option<u32> {
    let kinds = placement(event, batch)?;
    Some(kinds.iter().map(|(_, n)| u32::from(*n)).sum())
}

/// The counters the placement `event` begins puts on its permanent, by kind,
/// or nothing where `event` is a later row of it. One instruction that puts
/// counters of several kinds on a permanent writes a row for each kind, all
/// but the first marked as going on with the placement
/// ([`JournalEntry::same_damage`]); a kind that comes a second time and
/// another player's counters are placements of their own.
fn placement(
    event: &GameEvent,
    batch: &[JournalEntry],
) -> Option<smallvec::SmallVec<[(CounterKind, u16); 4]>> {
    let GameEvent::CounterChanged {
        object,
        version,
        by: placer @ Some(_),
        ..
    } = *event
    else {
        return None;
    };
    let is_counters =
        |entry: &JournalEntry| matches!(entry.event, GameEvent::CounterChanged { .. });
    let at = super::event_groups::index_of_event(event, batch)?;
    let start = batch[..=at]
        .iter()
        .rposition(|entry| is_counters(entry) && !entry.same_damage)
        .unwrap_or(0);
    let end = batch[at + 1..]
        .iter()
        .position(|entry| is_counters(entry) && !entry.same_damage)
        .map_or(batch.len(), |next| at + 1 + next);
    let mut kinds: smallvec::SmallVec<[(CounterKind, u16); 4]> = smallvec::SmallVec::new();
    let mut first = start;
    for (index, entry) in batch.iter().enumerate().take(end).skip(start) {
        let GameEvent::CounterChanged {
            object: other,
            version: incarnation,
            by,
            kind,
            old,
            new,
            ..
        } = entry.event
        else {
            continue;
        };
        if (other, incarnation, by) != (object, version, placer) || new <= old {
            continue;
        }
        if kinds.is_empty() || kinds.iter().any(|(had, _)| *had == kind) {
            if index > at {
                break;
            }
            kinds.clear();
            first = index;
        }
        kinds.push((kind, new - old));
    }
    (first == at && !kinds.is_empty()).then_some(kinds)
}

/// The damage dealt at one time that `event` is the first matching row of:
/// its sum and its sources (CR 510.2, 120.3).
fn damage_at_once(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<(u32, Vec<DamageSourceRef>)> {
    let Trigger::DamageAtOnce {
        source: filter,
        to,
        combat,
        once,
    } = trigger
    else {
        return None;
    };
    let GameEvent::DamageDealt {
        source: here_source,
        target: here_target,
        is_combat,
        ..
    } = *event
    else {
        return None;
    };
    if combat.is_some_and(|wanted| wanted != is_combat) {
        return None;
    }
    let seats = match to {
        DealtTo::Player(who) => {
            crate::eval::players_for_source(*who, state, you, Some(context.source))?
        }
        DealtTo::Anything | DealtTo::Permanent(_) => Vec::new(),
    };
    let counts = |index: usize, target: DamageTarget| match (to, target) {
        (DealtTo::Anything, _) => true,
        (DealtTo::Player(_), DamageTarget::Player(player)) => seats.contains(&player),
        (DealtTo::Permanent(filter), DamageTarget::Object(object)) => {
            damaged_matches(filter, state, &batch[index + 1..], object, you, context)
        }
        _ => false,
    };
    let at = super::event_groups::index_of_event(event, batch)?;
    if !counts(at, here_target) {
        return None;
    }
    let mut first = None;
    let mut sum = 0_u32;
    let mut sources = Vec::new();
    for index in dealt_together(batch, at, is_combat) {
        let entry = &batch[index];
        let GameEvent::DamageDealt {
            source: Some(source),
            target,
            amount,
            ..
        } = entry.event
        else {
            continue;
        };
        let same_group = match once {
            OncePer::Time => true,
            OncePer::Recipient => target == here_target,
            OncePer::Source => Some(source) == here_source,
        };
        if amount == 0 || !same_group || !counts(index, target) {
            continue;
        }
        let Some(dealer) =
            super::matching::damage_source_at_event(state, Some(entry), batch, source).filter(
                |object| {
                    matches!(filter, Filter::Any)
                        || crate::eval::matches_damage_source_with_context(
                            filter, state, object, you, context,
                        )
                },
            )
        else {
            continue;
        };
        if *first.get_or_insert(index) != at {
            return None;
        }
        sum = sum.saturating_add(amount);
        let dealer = DamageSourceRef {
            object: source,
            version: dealer.version,
        };
        if !sources.contains(&dealer) {
            sources.push(dealer);
        }
    }
    first.map(|_| (sum, sources))
}

/// Whether the permanent that was dealt damage was `filter` then: as it last
/// was on the battlefield where it left in one of the rows `after` the damage
/// (CR 603.10a), the creature a land had become or a token among them.
fn damaged_matches(
    filter: &Filter,
    state: &GameState,
    after: &[JournalEntry],
    object: ObjectId,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    let left = after.iter().find(|entry| {
        matches!(entry.event, GameEvent::ZoneChanged { object: moved, .. } if moved == object)
    });
    if left.is_some() {
        return super::matching::departed_matches(filter, state, left, object, you, context);
    }
    state
        .object(object)
        .is_some_and(|o| crate::eval::matches_with_context(filter, state, o, you, context))
}

/// The rows of the damage dealt at the same time as the one at `at`: a
/// step's combat damage (CR 510.2), or what one instruction dealt.
fn dealt_together(batch: &[JournalEntry], at: usize, combat: bool) -> Vec<usize> {
    let rows: Vec<usize> = batch
        .iter()
        .enumerate()
        .filter(|(_, entry)| {
            matches!(entry.event, GameEvent::DamageDealt { is_combat, .. } if is_combat == combat)
        })
        .map(|(index, _)| index)
        .collect();
    if combat {
        return rows;
    }
    let here = rows.iter().position(|&index| index == at).unwrap_or(0);
    let start = (0..=here)
        .rev()
        .find(|&row| !batch[rows[row]].same_damage)
        .unwrap_or(0);
    let end = (here + 1..rows.len())
        .find(|&row| !batch[rows[row]].same_damage)
        .unwrap_or(rows.len());
    rows[start..end].to_vec()
}

/// How many creatures matching `filter` are declared as attackers with the
/// one `event` is about, or nothing where another of them is the first.
fn attackers_number(
    filter: &Filter,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<u32> {
    let mut matching = batch.iter().filter(|entry| {
        matches!(entry.event, GameEvent::BecameAttacker { object, .. } if state
            .object(object)
            .is_some_and(|o| crate::eval::matches_with_context(filter, state, o, you, context)))
    });
    let first = matching.next()?;
    std::ptr::eq(&raw const first.event, event).then(|| {
        u32::try_from(matching.count())
            .unwrap_or(u32::MAX)
            .saturating_add(1)
    })
}

/// How many loyalty counters were removed from `source` to activate the
/// ability `event` is about (CR 606.4). The payment comes before it, and the
/// batch begins with the activation.
fn loyalty_counters_paid(
    event: &GameEvent,
    source: DamageSourceRef,
    batch: &[JournalEntry],
) -> u32 {
    let Some(at) = super::event_groups::index_of_event(event, batch) else {
        return 0;
    };
    batch[..at]
        .iter()
        .map(|entry| match entry.event {
            GameEvent::CounterChanged {
                object,
                version,
                kind: CounterKind::Loyalty,
                old,
                new,
                ..
            } if (object, version) == (source.object, source.version) => {
                u32::from(old.saturating_sub(new))
            }
            _ => 0,
        })
        .sum()
}

/// Whether the activated ability is one of a source matching `filter`, as it
/// last existed where a cost has moved it.
fn activated_of(
    filter: &Filter,
    source: DamageSourceRef,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    matches!(filter, Filter::Any)
        || state.source_object(source).is_some_and(|object| {
            super::activations::source_matches(filter, state, object, you, context)
        })
}

/// The activated ability `on_stack`, out of the list it was put on the stack
/// with.
fn definition(state: &GameState, on_stack: ObjectId) -> Option<&AbilityDef> {
    let object = state.object(on_stack)?;
    let at = object.ability?;
    object.own_abilities.as_ref()?.get(at.index as usize)
}

/// Whether the ability has {X} in its activation cost.
fn costs_x(ability: &AbilityDef) -> bool {
    match ability {
        AbilityDef::Activated { cost, .. }
        | AbilityDef::ActivatedConditional { cost, .. }
        | AbilityDef::ModalActivated { cost, .. } => cost.mana.with_x(1) != cost.mana,
        _ => false,
    }
}

/// Everything a spell was cast at, each once: the objects and the players of
/// all its targets.
fn targets_of(
    state: &GameState,
    cast: &crate::object::GameObject,
) -> (Vec<ObjectId>, Vec<PlayerId>) {
    let mut objects: Vec<ObjectId> = cast
        .targets
        .iter()
        .chain(cast.second_targets())
        .chain(
            cast.extra_target_instances()
                .iter()
                .flat_map(|instance| instance.targets.iter()),
        )
        .copied()
        .filter(|&target| state.targets_current_object(cast.id, target))
        .collect();
    objects.sort_unstable();
    objects.dedup();
    let mut players: Vec<PlayerId> = cast
        .target_players
        .iter()
        .chain(cast.second_target_players().iter())
        .chain(
            cast.extra_target_instances()
                .iter()
                .flat_map(|instance| instance.players.iter()),
        )
        .collect();
    if cast.target_req.is_some() || cast.second_target_req().is_some() {
        players.extend(cast.chosen_player);
    }
    players.sort_unstable();
    players.dedup();
    (objects, players)
}

/// The permanents that make a [`Trigger::SpellCastAt`] trigger: those the
/// spell of `event` was cast at.
fn permanents_cast_at(
    trigger: &Trigger,
    event: &GameEvent,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Vec<DamageSourceRef> {
    let (
        Trigger::SpellCastAt {
            permanent: Some(filter),
            ..
        },
        GameEvent::SpellCast { object, .. },
    ) = (trigger, event)
    else {
        return Vec::new();
    };
    let Some(cast) = state.object(*object) else {
        return Vec::new();
    };
    targets_of(state, cast)
        .0
        .into_iter()
        .filter(|&target| {
            state.object(target).is_some_and(|o| {
                o.zone == crate::zone::Zone::Battlefield
                    && crate::eval::matches_with_context(filter, state, o, you, context)
            })
        })
        .filter_map(|target| state.source_identity(target))
        .collect()
}
