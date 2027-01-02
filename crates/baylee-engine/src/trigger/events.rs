//! What a journal entry tells a trigger: its damage, player and objects, the targets it adds, and where a source stood.

use super::damage_events;
use crate::event::GameEvent;
use crate::state::GameState;
use baylee_cards_dsl::Trigger;
use baylee_core::ids::{ObjectId, PlayerId};

/// How much damage a damage event dealt, as `trigger` reads it: to a
/// player or permanent, or for [`Trigger::DealsDamage`] to anything.
///
/// Per entry, except where the trigger is about the player rather than the
/// source: [`Trigger::PlayerDealtDamage`] fires once for a step's combat
/// damage (CR 510.2, 603.2c), and "that many" is all of it, so its amount
/// is the batch's total to that player. A source's trigger
/// (`DealsCombatDamageToOpponent`) keeps its own share: two creatures are
/// two sources, each dealing its own damage. [`Trigger::DealsDamage`] is
/// the source's side of that: once for a step's combat damage, so "that
/// much" is all the combat damage the source dealt in the step, to
/// whatever it was dealt.
pub(super) fn event_damage_of(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[crate::event::JournalEntry],
) -> Option<u32> {
    match event {
        GameEvent::DamageDealt {
            source: Some(source),
            amount,
            is_combat,
            ..
        } if matches!(trigger, Trigger::DealsDamage(_))
            || (*is_combat && matches!(trigger, Trigger::DealsCombatDamage(_))) =>
        {
            Some(damage_events::amount_by(event, batch, *source).unwrap_or(*amount))
        }
        GameEvent::DamageDealt { amount, .. } if matches!(trigger, Trigger::DealsDamage(_)) => {
            Some(*amount)
        }
        GameEvent::DamageDealt {
            target,
            amount,
            is_combat,
            ..
        } if matches!(
            trigger,
            Trigger::PlayerDealtDamage(_)
                | Trigger::DealtDamage(_)
                | Trigger::DealtDamageFirstTimeEachTurn(_)
        ) || (*is_combat && matches!(trigger, Trigger::DealtCombatDamage(_)))
            || (!*is_combat && matches!(trigger, Trigger::PlayerDealtNoncombatDamage(_))) =>
        {
            Some(damage_events::amount_to(event, batch, *target).unwrap_or(*amount))
        }
        GameEvent::DamageDealt { amount, .. } | GameEvent::LifeLostTo { amount, .. } => {
            Some(*amount)
        }
        GameEvent::LifeChanged { old, new, .. } => Some(new.abs_diff(*old)),
        GameEvent::DiceRolled { result, .. } => Some(*result),
        GameEvent::DiceBatchRolled {
            total, max_result, ..
        } => Some(
            if matches!(
                trigger,
                Trigger::DiceRolledOnce {
                    capture_max: true,
                    ..
                }
            ) {
                *max_result
            } else {
                *total
            },
        ),
        GameEvent::PlayerScried { count, .. }
        | GameEvent::PlayerSurveilled { count, .. }
        | GameEvent::RingTempted { count, .. } => Some(u32::from(*count)),
        GameEvent::PlayerFirebent { amount, .. } => Some(u32::from(*amount)),
        GameEvent::BecameMonstrous { count, .. } => Some(*count),
        GameEvent::ManaExpended { total, .. } => Some(*total),
        GameEvent::BecameAttacker {
            defending: baylee_core::ids::Defender::Player(attacked),
            ..
        } if matches!(trigger, Trigger::PlayerAttacked(_)) => Some(
            super::event_groups::player_attacked_count(event, batch, *attacked),
        ),
        _ => None,
    }
}

pub(super) fn event_amount_for(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[crate::event::JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: crate::text_changes::RuleContext,
) -> Option<u32> {
    if let Some(amount) = super::lane_triggers::amount(trigger, event, batch, state, you, context) {
        return Some(amount);
    }
    if let Some(amount) = super::at_once::amount(trigger, event, batch, state, you, context) {
        return Some(amount);
    }
    if let Some(amount) =
        super::compound::counters_put_together(trigger, event, batch, state, context, you)
    {
        return Some(amount);
    }
    if let Trigger::ChangesZoneAll {
        origin,
        destination,
        filter,
        exclude_self,
    } = trigger
    {
        let count = super::event_groups::zone_batch_count(
            event,
            batch,
            state,
            you,
            context,
            *origin,
            *destination,
            filter,
            *exclude_self,
        );
        return (count > 0).then_some(count);
    }
    if let Trigger::AttackersDeclaredAtTarget {
        attackers,
        attacked,
        exact_count,
    } = trigger
    {
        return super::event_groups::attackers_at_target(
            event,
            batch,
            state,
            you,
            context,
            attackers,
            *attacked,
            *exact_count,
        )
        .map(|matched| u32::try_from(matched.len()).unwrap_or(u32::MAX));
    }
    if let Trigger::OneOrMoreCardsDiscarded {
        who,
        filter,
        first_this_turn,
        per_player,
    } = trigger
    {
        return super::event_groups::discard_batch_group(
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
        .map(|(count, _)| count);
    }
    if let Trigger::OneOrMoreAttack(filter) = trigger {
        let count = batch
            .iter()
            .filter(|entry| {
                matches!(entry.event, GameEvent::BecameAttacker { object, .. } if state
                    .object(object)
                    .is_some_and(|o| crate::eval::matches_with_context(filter, state, o, you, context)))
            })
            .count();
        return (count > 0).then(|| u32::try_from(count).unwrap_or(u32::MAX));
    }
    if let Trigger::AttackWithExactly(n) = trigger {
        return Some(u32::from(*n));
    }
    amount_in_event(trigger, event, batch, state, you, context)
}

/// The number the event itself carries, where no group of objects is counted:
/// counters put, life lost, damage dealt.
fn amount_in_event(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[crate::event::JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: crate::text_changes::RuleContext,
) -> Option<u32> {
    // "That many", of the counters that were put. COMPAT(rules_revision 6):
    // below it such a trigger carried no number.
    if state.rules_revision >= 6
        && let Trigger::CountersPlaced { .. } = trigger
        && let GameEvent::CounterChanged { old, new, .. } = event
    {
        return Some(u32::from(new.saturating_sub(*old)));
    }
    // COMPAT(rules_revision 6): below it the damage of every source took life
    // in an event of its own.
    if state.rules_revision >= 6
        && let Trigger::LosesLife(_) = trigger
        && let GameEvent::LifeChanged { .. } = event
    {
        return Some(damage_events::life_lost(event, batch).0);
    }
    // COMPAT(rules_revision 6): below it the amount was the damage of the
    // first of those creatures alone.
    if let Trigger::OneOrMoreDealCombatDamageToPlayer(filter) = trigger
        && state.rules_revision >= 6
    {
        return super::event_groups::matching_damage_total(
            event, batch, state, you, context, filter,
        );
    }
    event_damage_of(trigger, event, batch)
}

/// Exact object incarnations bound into `SubjectContext::found` for a
/// multi-object trigger ([`Trigger::AttackersDeclaredAtTarget`], a discard
/// batch, [`Trigger::GroupDealsCombatDamageToPlayer`]).
pub(super) fn event_found_for(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[crate::event::JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: crate::text_changes::RuleContext,
) -> Option<std::sync::Arc<Vec<baylee_core::ids::DamageSourceRef>>> {
    if let Trigger::OneOrMoreCardsDiscarded {
        who,
        filter,
        first_this_turn,
        per_player,
    } = trigger
    {
        return super::event_groups::discard_batch_group(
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
        .filter(|(_, found)| !found.is_empty())
        .map(|(_, found)| std::sync::Arc::new(found.into_vec()));
    }
    if let Trigger::AttackWithExactly(n) = trigger {
        return super::event_groups::exact_attackers(event, batch, state, you, *n)
            .map(std::sync::Arc::new);
    }
    if let Trigger::GroupDealsCombatDamageToPlayer(filter) = trigger {
        return Some(std::sync::Arc::new(super::event_groups::damage_dealers(
            event, batch, state, you, context, filter,
        )));
    }
    if let Trigger::DamageAtOnce { .. } | Trigger::SpellCastAt { .. } = trigger {
        return super::lane_triggers::found(trigger, event, batch, state, you, context);
    }
    if let Trigger::AtOnce { .. } = trigger {
        return super::at_once::group(trigger, event, batch, state, you, context)
            .map(std::sync::Arc::new);
    }
    if let Trigger::ExiledFromLibraryBy { by, whose } = trigger {
        return super::lane_effects2::exiled_from_library(
            event,
            batch,
            state,
            you,
            context.source,
            *by,
            *whose,
        )
        .map(std::sync::Arc::new);
    }
    let Trigger::AttackersDeclaredAtTarget {
        attackers,
        attacked,
        exact_count,
    } = trigger
    else {
        return None;
    };
    super::event_groups::attackers_at_target(
        event,
        batch,
        state,
        you,
        context,
        attackers,
        *attacked,
        *exact_count,
    )
    .map(std::sync::Arc::new)
}

/// The player a triggering event is about: "that player" or "they" of the
/// ability it triggers (`PlayerRel::EventPlayer`, CR 603.2).
///
/// The one who drew, cast the spell (CR 112.2: the player who put it on the
/// stack), played the land, cycled or discarded the card, whose life
/// changed, whose pool the mana went to, or who was dealt the damage. An
/// event that is no player's, or one about an object (whose controller is
/// `PlayerRel::ControllerOfEvent`), has none. Read here, as the trigger is
/// collected, because by the time the ability resolves the event is gone:
/// a draw leaves no object behind to ask.
pub(super) fn event_player_of(event: &GameEvent) -> Option<PlayerId> {
    match event {
        GameEvent::StepChanged { active: player, .. }
        | GameEvent::AbilityActivated { player, .. }
        | GameEvent::AbilityTriggered {
            controller: player, ..
        }
        | GameEvent::BecameTarget {
            controller: player, ..
        }
        | GameEvent::PlayerBecameTarget {
            controller: player, ..
        }
        | GameEvent::CardsDrawn { player, .. }
        | GameEvent::SpellCast { player, .. }
        | GameEvent::SpellCopied { player, .. }
        | GameEvent::LandPlayed { player, .. }
        | GameEvent::Cycled { player, .. }
        | GameEvent::Discarded { player, .. }
        | GameEvent::MadnessExiled { owner: player, .. }
        | GameEvent::LifeChanged { player, .. }
        | GameEvent::LifeLostTo { player, .. }
        | GameEvent::ManaProduced { player, .. }
        | GameEvent::LibrarySearched { player }
        | GameEvent::OtherLibrarySearched { player }
        | GameEvent::TappedForTeamwork { player, .. }
        | GameEvent::CoinFlipped { player, .. }
        | GameEvent::DiceRolled { player, .. }
        | GameEvent::PlanarDieRolled { player, .. }
        | GameEvent::Planeswalked { player, .. }
        | GameEvent::DiceBatchRolled { player, .. }
        | GameEvent::PermanentExerted { player, .. }
        | GameEvent::CreatureEnlisted { player, .. }
        | GameEvent::CardPlotted { player, .. }
        | GameEvent::PlayerScried { player, .. }
        | GameEvent::PlayerSurveilled { player, .. }
        | GameEvent::RoomFullyUnlocked { player, .. }
        | GameEvent::RingTempted { player, .. }
        | GameEvent::PlayerFirebent { player, .. }
        | GameEvent::GiftGiven {
            recipient: player, ..
        }
        | GameEvent::CreatureExploited { player, .. }
        | GameEvent::SpellWarped { player, .. }
        | GameEvent::CommittedCrime { player }
        | GameEvent::Performed { player, .. }
        | GameEvent::Connived { player, .. }
        | GameEvent::ManaExpended { player, .. }
        | GameEvent::Clashed { player, .. }
        | GameEvent::DrawRevealed { player, .. }
        | GameEvent::DamageDealt {
            target: crate::event::DamageTarget::Player(player),
            ..
        } => Some(*player),
        _ => None,
    }
}

pub(super) fn event_player_for(
    trigger: &Trigger,
    entry: &crate::event::JournalEntry,
    state: &GameState,
) -> Option<PlayerId> {
    if matches!(trigger, Trigger::Sacrificed { .. }) {
        return entry
            .departure
            .as_ref()
            .filter(|d| d.sacrificed)
            .map(|d| d.controller);
    }
    if let Trigger::AtOnce { .. } = trigger {
        return super::at_once::player(entry, state);
    }
    if let (
        Trigger::PlayerAttacked(_)
        | Trigger::AttackersDeclaredAgainst { .. }
        | Trigger::AttackersNumber { .. },
        GameEvent::BecameAttacker { object, .. },
    ) = (trigger, &entry.event)
    {
        return state
            .object_or_departed(*object)
            .map(|o| o.controller)
            .or(Some(state.turn.active));
    }
    if let (
        Trigger::AttackersDeclaredAtTarget { .. },
        GameEvent::BecameAttacker { defending, .. },
    ) = (trigger, &entry.event)
    {
        return crate::combat::blocking_player(state, *defending).or_else(|| match *defending {
            baylee_core::ids::Defender::Battle(id) => state.last_known_controller(id),
            _ => None,
        });
    }
    if let (Trigger::SpellCastWithHelp(_), GameEvent::SpellCast { object, .. }) =
        (trigger, &entry.event)
    {
        return state
            .object(*object)
            .and_then(|spell| spell.paid.as_ref())
            .and_then(|paid| paid.helped_by);
    }
    event_player_of(&entry.event)
        .or_else(|| super::lane_triggers::entered_under(trigger, entry, state))
}

pub(super) fn event_identity_for(
    trigger: &Trigger,
    entry: &crate::event::JournalEntry,
    id: ObjectId,
    state: &GameState,
) -> Option<(u32, i16)> {
    if matches!(trigger, Trigger::PutIntoGraveyard { .. }) {
        return graveyard_identity(state, entry.seq, id);
    }
    let base = state.event_object_identity(id, entry.seq);
    if (matches!(
        trigger,
        Trigger::Sacrificed { .. } | Trigger::Exploited { .. }
    ) || matches!(
        entry.event,
        GameEvent::ZoneChanged {
            object,
            from: crate::zone::Zone::Battlefield,
            ..
        } if object == id
    )) && let Some(departure) = &entry.departure
    {
        let version = base.map_or_else(|| departure.version.wrapping_add(1), |(v, _)| v);
        return Some((version, departure.power));
    }
    base
}

/// The card as the move at `seq` left it in the graveyard, whatever moved it
/// on before the scan (CR 400.7): each later move made it a new object.
fn graveyard_identity(state: &GameState, seq: u64, id: ObjectId) -> Option<(u32, i16)> {
    let current = state.object_or_departed(id)?;
    let later = state
        .journal
        .entries()
        .iter()
        .skip(usize::try_from(seq).ok()?)
        .filter(
            |entry| matches!(entry.event, GameEvent::ZoneChanged { object, .. } if object == id),
        )
        .count();
    let version = current.version.wrapping_sub(u32::try_from(later).ok()?);
    let there = state
        .source_object(baylee_core::ids::DamageSourceRef {
            object: id,
            version,
        })
        .unwrap_or(current);
    Some((version, there.characteristics().power.unwrap_or(0)))
}

pub(super) const fn tap_event_object(event: &GameEvent) -> Option<ObjectId> {
    match *event {
        GameEvent::ObjectTapped { object, .. }
        | GameEvent::ObjectUntapped { object, .. }
        | GameEvent::TappedForTeamwork { object, .. } => Some(object),
        _ => None,
    }
}

pub(super) struct ControlChange {
    object: ObjectId,
    seq: u64,
    old: PlayerId,
}

pub(super) fn control_changes(
    entries: &[crate::event::JournalEntry],
) -> smallvec::SmallVec<[ControlChange; 4]> {
    entries
        .iter()
        .filter_map(|entry| match entry.event {
            GameEvent::ControllerChanged { object, old, .. } => Some(ControlChange {
                object,
                seq: entry.seq,
                old,
            }),
            _ => None,
        })
        .collect()
}

/// Read the observer's controller at this tap or untap. The subject carries
/// it directly, and any other observer can only have changed within its own
/// incarnation before the first later move.
pub(super) fn tap_observer_controller(
    source: &crate::object::GameObject,
    entry: &crate::event::JournalEntry,
    changes: &[ControlChange],
    moves: &[ObjectMove],
) -> PlayerId {
    if let Some(observation) = entry.tap_observation
        && tap_event_object(&entry.event) == Some(source.id)
        && observation.version == source.version
    {
        return observation.controller;
    }
    let end = moves.iter().find(|movement| movement.seq > entry.seq);
    changes
        .iter()
        .find(|change| {
            change.object == source.id
                && change.seq > entry.seq
                && end.is_none_or(|movement| change.seq < movement.seq)
        })
        .map_or(source.controller, |change| change.old)
}

/// A controller change within this incarnation records the controller it
/// replaced. A later incarnation has its own control history.
fn controller_before_events(
    object: &crate::object::GameObject,
    later: &[crate::event::JournalEntry],
) -> PlayerId {
    for entry in later {
        match entry.event {
            GameEvent::ControllerChanged {
                object: id, old, ..
            } if id == object.id => return old,
            GameEvent::ZoneChanged { object: id, .. } if id == object.id => break,
            _ => {}
        }
    }
    object.controller
}

pub(super) fn tap_subject_at_event<'a>(
    state: &'a GameState,
    id: ObjectId,
    events: &[crate::event::JournalEntry],
    index: usize,
) -> Option<(&'a crate::object::GameObject, PlayerId)> {
    if let Some(observation) = events[index].tap_observation {
        let object = state.source_object(baylee_core::ids::DamageSourceRef {
            object: id,
            version: observation.version,
        })?;
        return Some((object, observation.controller));
    }
    let current = state.object_or_departed(id)?;
    let later = &events[index + 1..];
    let moves = object_moves(later, true, id);
    let object = source_at_event_with_moves(state, current, &moves, events[index].seq, false);
    Some((object, controller_before_events(object, later)))
}

pub(super) fn tap_event_snapshot(
    state: &GameState,
    events: &[crate::event::JournalEntry],
    entry: &crate::event::JournalEntry,
) -> Option<(PlayerId, i16)> {
    if let Some(observation) = entry.tap_observation {
        return Some((observation.controller, observation.toughness));
    }
    let id = tap_event_object(&entry.event)?;
    let index = super::event_groups::index_of_event(&entry.event, events)?;
    let (object, controller) = tap_subject_at_event(state, id, events, index)?;
    Some((controller, object.characteristics().toughness.unwrap_or(0)))
}

/// The object a trigger's event is about, as the triggered ability reads it
/// ([`TargetSpec::EventObject`](baylee_cards_dsl::TargetSpec)).
///
/// The event decides, except where one event names two objects and the
/// trigger says which it means. A blocker's declaration names the blocker
/// and the creature it blocks; "whenever this creature blocks or becomes
/// blocked by a non-Wall creature, destroy that creature" is about the one
/// that is not the source, whichever side of the block that is.
pub(super) fn event_object_for(
    trigger: &Trigger,
    event: &GameEvent,
    source: ObjectId,
    state: &GameState,
) -> Option<ObjectId> {
    match (trigger, event) {
        // A group has no one object.
        (Trigger::AtOnce { .. }, _) => None,
        // The other creature of the pair: the one that is not the creature
        // this source is attached to.
        (
            Trigger::AttachedBlocksOrBecomesBlockedBy(_)
            | Trigger::AttachedBlocksOrBecomesBlockedByOneOrMore(_),
            GameEvent::BecameBlocker {
                object: blocker,
                attacker,
            },
        ) => {
            let host = state.object(source)?.attached_to?;
            Some(if *blocker == host {
                *attacker
            } else {
                *blocker
            })
        }
        (Trigger::ControlledBecomesBlocked(_), GameEvent::BecameBlocker { attacker, .. }) => {
            Some(*attacker)
        }
        (
            Trigger::BecomesBlockedBy(_) | Trigger::BecomesBlocked,
            GameEvent::BecameBlocker {
                object: blocker, ..
            },
        ) => Some(*blocker),
        (
            Trigger::DealsCombatDamageToCreature(_)
            | Trigger::DealsDamageToObject { .. }
            | Trigger::DealtDamage(_)
            | Trigger::DealtDamageFirstTimeEachTurn(_)
            | Trigger::DealtCombatDamage(_),
            GameEvent::DamageDealt {
                target: crate::event::DamageTarget::Object(recipient),
                ..
            },
        ) => Some(*recipient),
        (
            Trigger::DealsDamageToPlayer { .. }
            | Trigger::DealsCombatDamageToPlayer(_)
            | Trigger::DealsCombatDamageToPlayerWithout { .. }
            | Trigger::DealsCombatDamageToOpponent(_)
            | Trigger::DealsDamageToOpponent(_)
            | Trigger::OneOrMoreDealCombatDamageToPlayer(_)
            | Trigger::GroupDealsCombatDamageToPlayer(_)
            | Trigger::DealsCombatDamageToYou(_)
            | Trigger::DealsCombatDamage(_)
            | Trigger::DealsCombatDamageToPlayerOrPlaneswalker(_)
            | Trigger::DealsNoncombatDamageToPlayer { .. }
            | Trigger::DealsCombatDamageToPlayerOrBattle(_)
            | Trigger::DealsDamageOfExactly { .. }
            | Trigger::DealsExactDamageToPlayer { .. },
            GameEvent::DamageDealt {
                source: damage_source,
                ..
            },
        ) => *damage_source,
        (Trigger::BlocksCreature(_), GameEvent::BecameBlocker { attacker, .. }) => Some(*attacker),
        // COMPAT(rules_revision 6): below it "that creature" of an ability
        // that watches others being turned face up named nothing.
        (Trigger::TurnedFaceUpMatching(_), GameEvent::TurnedFaceUp { object })
            if state.rules_revision >= 6 =>
        {
            Some(*object)
        }
        (Trigger::BecomesAttached { .. }, GameEvent::BecameAttached { host, .. }) => Some(*host),
        (
            Trigger::DamageAtOnce { once, .. },
            GameEvent::DamageDealt {
                source: damage_source,
                target,
                ..
            },
        ) => match (once, target) {
            (baylee_cards_dsl::OncePer::Source, _) => *damage_source,
            (
                baylee_cards_dsl::OncePer::Recipient,
                crate::event::DamageTarget::Object(recipient),
            ) => Some(*recipient),
            _ => None,
        },
        (Trigger::Performs { .. }, event) => super::lane_triggers::performed(event)?
            .2
            .map(|it| it.object),
        (
            Trigger::BlocksOrBecomesBlockedBy(_) | Trigger::BlocksOrBecomesBlockedByOneOrMore(_),
            GameEvent::BecameBlocker {
                object: blocker,
                attacker,
            },
        ) => Some(if *blocker == source {
            *attacker
        } else {
            *blocker
        }),
        _ => event_object_of(event),
    }
}

/// The creature a pair trigger about an attached creature is about
/// (`Trigger::AttachedBlocksOrBecomesBlockedBy`), as the object it is now:
/// the one of the pair this source is attached to.
pub(super) fn event_subject_for(
    trigger: &Trigger,
    event: &GameEvent,
    source: ObjectId,
    state: &GameState,
) -> Option<baylee_core::ids::DamageSourceRef> {
    let (
        Trigger::AttachedBlocksOrBecomesBlockedBy(_)
        | Trigger::AttachedBlocksOrBecomesBlockedByOneOrMore(_),
        GameEvent::BecameBlocker {
            object: blocker,
            attacker,
        },
    ) = (trigger, event)
    else {
        return None;
    };
    let host = state.object(source)?.attached_to?;
    if host != *blocker && host != *attacker {
        return None;
    }
    let version = state.object(host)?.version;
    Some(baylee_core::ids::DamageSourceRef {
        object: host,
        version,
    })
}

/// The object an event is about, if any.
pub(super) fn event_object_of(event: &GameEvent) -> Option<ObjectId> {
    match event {
        GameEvent::AbilityActivated { source, .. } => Some(source.object),
        GameEvent::ZoneChanged { object, .. }
        | GameEvent::SpellCast { object, .. }
        | GameEvent::SpellCopied { object, .. }
        | GameEvent::Cycled { object, .. }
        | GameEvent::Discarded { object, .. }
        | GameEvent::MadnessExiled { object, .. }
        | GameEvent::CounterChanged { object, .. }
        | GameEvent::AbilityTriggered { object, .. }
        | GameEvent::BecameTarget { object, .. }
        | GameEvent::PlayerBecameTarget { object, .. }
        | GameEvent::BecameAttacker { object, .. }
        | GameEvent::BecameBlocker { object, .. }
        | GameEvent::AttackerBlocked { object }
        | GameEvent::DrawRevealed { object, .. }
        | GameEvent::CreatureMutated { object }
        | GameEvent::PermanentExerted { object, .. }
        | GameEvent::CreatureEnlisted {
            enlisted: object, ..
        }
        | GameEvent::CreatureExploited {
            exploited: object, ..
        }
        | GameEvent::CardPlotted { object, .. }
        | GameEvent::SpellWarped { object, .. }
        | GameEvent::BecameMonstrous { object, .. }
        | GameEvent::RoomFullyUnlocked { object, .. }
        | GameEvent::ClassLevelChanged { object, .. }
        | GameEvent::VotedOption { source: object, .. }
        | GameEvent::PlayerFirebent { source: object, .. }
        | GameEvent::RingTempted {
            ring_bearer: Some(object),
            ..
        }
        | GameEvent::AttackerUnblocked { object }
        // The permanent that changed tap state: "that land's controller"
        // of Psychic Venom and "that permanent's controller" of Mesmeric Orb.
        | GameEvent::ObjectTapped { object, .. }
        | GameEvent::TappedForTeamwork { object, .. }
        | GameEvent::ObjectUntapped { object, .. }
        | GameEvent::PhaseChanged { object, .. }
        // The permanent tapped for mana (CR 106.12a): "its controller" and
        // "that player" of Gauntlet of Might and Manabarbs.
        | GameEvent::ManaProduced {
            source: Some(object),
            ..
        } => Some(*object),
        _ => None,
    }
}

/// The stack object that has just acquired this target, and its controller.
/// Retargeting names only newly acquired targets; retaining one never retriggers ward.
pub(super) fn targeting(
    event: &GameEvent,
    state: &GameState,
    target: ObjectId,
) -> Option<(ObjectId, PlayerId)> {
    match *event {
        GameEvent::BecameTarget {
            object,
            target: acquired,
            controller,
        } => (acquired == target).then_some((object, controller)),
        GameEvent::SpellCast {
            object,
            player: controller,
            ..
        }
        | GameEvent::AbilityTriggered {
            object, controller, ..
        } => state
            .object(object)
            .filter(|_| state.targets_current_object(object, target))
            .map(|_| (object, controller)),
        _ => None,
    }
}

pub(super) struct ObjectMove {
    seq: u64,
    from_battlefield: bool,
    battlefield_departure_version: Option<u32>,
}

pub(super) fn object_moves(
    events: &[crate::event::JournalEntry],
    batch_has_zone_changes: bool,
    id: ObjectId,
) -> smallvec::SmallVec<[ObjectMove; 2]> {
    let mut moves = smallvec::SmallVec::new();
    if !batch_has_zone_changes {
        return moves;
    }
    for entry in events {
        if let GameEvent::ZoneChanged { object, from, .. } = entry.event
            && object == id
        {
            moves.push(ObjectMove {
                seq: entry.seq,
                from_battlefield: from == crate::zone::Zone::Battlefield,
                battlefield_departure_version: (from == crate::zone::Zone::Battlefield)
                    .then(|| entry.departure.as_ref().map(|d| d.version))
                    .flatten(),
            });
        }
    }
    moves
}

/// Whether an ability that looks back is asked about an event its source wasn't
/// on the battlefield for: the source entered only after it (CR 603.10a). One
/// that left in the same batch before was there.
pub(super) fn came_after(state: &GameState, moves: &[ObjectMove], event_seq: u64) -> bool {
    // COMPAT(rules_revision 10): below it a permanent put onto the battlefield
    // by the resolution that moved the others off it saw them leave.
    state.rules_revision >= 10
        && moves
            .iter()
            .find(|m| m.seq > event_seq)
            .is_some_and(|next| !next.from_battlefield)
        && !moves
            .iter()
            .any(|m| m.seq <= event_seq && m.from_battlefield)
}

/// The source and the event object are different identities. A death's event
/// object is the card in its destination (CR 400.7e); the ability's source is
/// the permanent immediately before departure (CR 113.7a, 603.10a).
pub(super) fn source_at_event<'a>(
    state: &'a GameState,
    current: &'a crate::object::GameObject,
    events: &[crate::event::JournalEntry],
    event: &crate::event::JournalEntry,
    look_back: bool,
) -> &'a crate::object::GameObject {
    let moves = object_moves(events, true, current.id);
    source_at_event_with_moves(state, current, &moves, event.seq, look_back)
}

pub(super) fn source_at_event_with_moves<'a>(
    state: &'a GameState,
    current: &'a crate::object::GameObject,
    moves: &[ObjectMove],
    event_seq: u64,
    look_back: bool,
) -> &'a crate::object::GameObject {
    if moves.is_empty() && (!look_back || current.zone == crate::zone::Zone::Battlefield) {
        return current;
    }
    let subsequent_moves = moves.iter().filter(|m| m.seq > event_seq).count();
    let at_event = if subsequent_moves == 0 {
        current
    } else {
        let version = current
            .version
            .wrapping_sub(u32::try_from(subsequent_moves).expect("zone changes fit version"));
        state
            .source_object(baylee_core::ids::DamageSourceRef {
                object: current.id,
                version,
            })
            .unwrap_or(current)
    };
    if !look_back || at_event.zone == crate::zone::Zone::Battlefield {
        return at_event;
    }
    // Simultaneous departures have separate journal rows. The source may
    // precede another creature whose death it observes; use its own departure,
    // never the victim's version or an unrelated later incarnation.
    moves
        .iter()
        .rev()
        .filter(|m| m.seq <= event_seq)
        .find_map(|m| {
            m.battlefield_departure_version.and_then(|version| {
                state.source_object(baylee_core::ids::DamageSourceRef {
                    object: current.id,
                    version,
                })
            })
        })
        .unwrap_or(at_event)
}
