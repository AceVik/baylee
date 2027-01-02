//! Triggers about one thing a player or several objects did at once: a
//! keyword action, counters put on a permanent, damage dealt at one time, a
//! number of attackers, and what a player casts or activates.

use crate::event::{DamageTarget, GameEvent, JournalEntry};
use crate::state::GameState;
use crate::text_changes::RuleContext;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::{
    AbilityDef, ActivatedUse, CounterDonor, CounterKind, DealtTo, Effect, Filter, KeywordAction,
    OncePer, PlayerRel, Trigger,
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
        (
            Trigger::EachCounterPut { filter, kind, by },
            GameEvent::CounterChanged {
                object,
                version,
                kind: changed,
                old,
                new,
                by: Some(placer),
                ..
            },
        ) => {
            new > old
                && kind.is_none_or(|kind| kind == *changed)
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
        _ => cast_or_activated(trigger, event, state, you, context),
    }
}

/// The triggers of this module about what a player cast or activated.
fn cast_or_activated(
    trigger: &Trigger,
    event: &GameEvent,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    match (trigger, event) {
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
                            (!used.with_x || costs_x(&def))
                                && used.kind.is_none_or(|kind| kind.names(&def))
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
        GameEvent::BecameMonarch { player } => Some((KeywordAction::BecomeMonarch, player, None)),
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
        Trigger::CycledThis => x_it_was_cycled_for(event, state),
        _ => None,
    }
}

/// The X of the cycling ability, which is still on the stack (CR 107.3e).
/// There is none where the cost has no {X}.
fn x_it_was_cycled_for(event: &GameEvent, state: &GameState) -> Option<u32> {
    let GameEvent::Cycled { object, .. } = event else {
        return None;
    };
    let on_stack = state
        .zones
        .list(ZoneLocation::Stack)
        .iter()
        .rev()
        .filter_map(|&id| state.object(id))
        .find(|held| held.ability.is_some_and(|at| at.source == *object))?;
    definition(state, on_stack.id)
        .filter(costs_x)
        .map(|_| on_stack.x_value)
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
/// on about them: only its row on the stack says which they are.
pub(super) fn counters_just_put(
    ability: &AbilityDef,
    event: &GameEvent,
    batch: &[JournalEntry],
) -> Option<std::sync::Arc<Vec<(CounterKind, u16)>>> {
    goes_on_about_the_counters(ability)
        .then(|| placement(event, batch))
        .flatten()
        .map(|kinds| std::sync::Arc::new(kinds.into_vec()))
}

fn goes_on_about_the_counters(ability: &AbilityDef) -> bool {
    let reads = |effects: &'static [Effect]| {
        let mut found = false;
        Effect::walk(effects, &mut 0, &mut |effect| {
            found |= matches!(
                effect,
                Effect::PutAllCountersFrom {
                    donor: CounterDonor::JustPut { .. },
                    ..
                } | Effect::PutAllCountersFromIntoFound {
                    donor: CounterDonor::JustPut { .. },
                }
            );
        });
        found
    };
    match ability {
        AbilityDef::Triggered {
            trigger: Trigger::CountersPut { .. },
            effects,
            ..
        } => reads(effects),
        AbilityDef::ModalTriggered {
            trigger: Trigger::CountersPut { .. },
            modes,
            ..
        } => modes.iter().any(|mode| reads(mode.effects)),
        _ => false,
    }
}

/// Whose permanent entered, for a trigger that says it was an opponent's:
/// "that player" is that opponent, whoever controls the permanent by the time
/// the ability resolves. The event named a player (CR 603.2); only a card that
/// said "its controller" would ask the permanent as it resolves (CR 608.2h).
pub(super) fn entered_under(
    trigger: &Trigger,
    entry: &JournalEntry,
    state: &GameState,
) -> Option<PlayerId> {
    let (
        Trigger::EntersBattlefield(filter),
        GameEvent::ZoneChanged {
            object,
            to: crate::zone::Zone::Battlefield,
            ..
        },
    ) = (trigger, &entry.event)
    else {
        return None;
    };
    // COMPAT(rules_revision 6): below it the ability kept no such player, and
    // "that player" was who controlled the permanent as it resolved.
    if state.rules_revision < 6 || !is_an_opponents(filter) {
        return None;
    }
    let (version, _) = state.event_object_identity(*object, entry.seq)?;
    state
        .damage_source(*object, Some(version))
        .map(|entered| entered.controller)
}

/// Whether only an opponent's permanent matches `filter`.
fn is_an_opponents(filter: &Filter) -> bool {
    match filter {
        Filter::ControlledByOpponent
        | Filter::ControlledBy(PlayerRel::Opponent | PlayerRel::EachOpponent) => true,
        Filter::And(all) => all.iter().any(is_an_opponents),
        _ => false,
    }
}

/// The player [`entered_under`] kept for the ability `on_stack`, where its
/// event's object is still what the instruction is about.
pub(crate) fn keeps_entered_under(
    state: &GameState,
    on_stack: ObjectId,
    about: Option<ObjectId>,
) -> Option<PlayerId> {
    let ability = state.object(on_stack)?;
    if ability.event_object != about
        || !matches!(
            definition(state, on_stack)?,
            AbilityDef::Triggered {
                trigger: Trigger::EntersBattlefield(_),
                ..
            } | AbilityDef::ModalTriggered {
                trigger: Trigger::EntersBattlefield(_),
                ..
            }
        )
    {
        return None;
    }
    ability.riders.iter().find_map(|rider| match rider {
        crate::object::Rider::EventPlayer(player) => Some(*player),
        _ => None,
    })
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
/// with, or the granted one it was announced as.
fn definition(state: &GameState, on_stack: ObjectId) -> Option<AbilityDef> {
    let object = state.object(on_stack)?;
    let at = object.ability?;
    if crate::choice::granted_slot(at.index).is_some() {
        // COMPAT(rules_revision 6): below it a granted ability had no kind.
        return (state.rules_revision >= 6)
            .then(|| crate::effects::granted_definition(state, at.index))
            .flatten()
            .map(|granted| granted.definition);
    }
    object
        .own_abilities
        .as_ref()?
        .get(at.index as usize)
        .copied()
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
    // Not `chosen_player` as it stands: whose graveyard all the targets are
    // in is chosen there too, and that player is no target.
    let mut players: Vec<PlayerId> = crate::eval::first_target_players(cast)
        .iter()
        .chain(cast.second_target_players().iter())
        .chain(
            cast.extra_target_instances()
                .iter()
                .flat_map(|instance| instance.players.iter()),
        )
        .collect();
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
