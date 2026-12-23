//! What an attacked player, planeswalker or battle is
//! ([`baylee_cards_dsl::DefenderIs`]): the words of "whenever a creature
//! attacks the monarch" and of "if that player is the monarch".
use baylee_cards_dsl::{ComparedWith, DefenderIs, PlayerMeasure, PlayerRel};
use baylee_core::ids::{Defender, ObjectId, PlayerId};

use crate::state::GameState;
use crate::text_changes::RuleContext;
use crate::zone::ZoneLocation;

/// Whether `creature` is attacking what `what` describes. An attack on a
/// planeswalker or a battle is no attack on its controller or protector
/// (CR 508.1b, CR 508.3a).
pub(super) fn attacks(
    what: DefenderIs,
    state: &GameState,
    creature: ObjectId,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    state.combat.attackers().iter().any(|attacker| {
        attacker.creature == creature && fits(what, state, attacker.defending, you, context)
    })
}

/// Whether `defender` is what `what` describes.
pub(super) fn fits(
    what: DefenderIs,
    state: &GameState,
    defender: Defender,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    match (what, defender) {
        (DefenderIs::Battle, Defender::Battle(_)) => true,
        (DefenderIs::PlaneswalkerOf(rel), Defender::Planeswalker(walker)) => state
            .last_known_controller(walker)
            .is_some_and(|player| names(rel, state, player, you, context)),
        // CR 508.5: the attacked player, the planeswalker's controller, or
        // the battle's protector.
        (DefenderIs::DefendingPlayer(what), defender) => match defender {
            Defender::Player(player) => Some(player),
            Defender::Planeswalker(walker) => state.last_known_controller(walker),
            Defender::Battle(battle) => crate::battle::protector(state, battle),
        }
        .is_some_and(|player| player_is(*what, state, player, you, context)),
        (_, Defender::Player(player)) => player_is(what, state, player, you, context),
        _ => false,
    }
}

/// [`fits`] in the words of a continuous effect on `creature`.
pub(crate) fn defender_fits_effect(
    what: DefenderIs,
    state: &GameState,
    defender: Defender,
    fx: &crate::effects::ContinuousEffect,
    creature: ObjectId,
) -> bool {
    let context = RuleContext {
        source: fx.source.unwrap_or(creature),
        text: state.effect_text(fx),
        resolved_name: None,
        resolved_subtype: None,
        reference: None,
        event_mana_value: None,
    };
    fits(what, state, defender, fx.controller, context)
}

/// Whether `player` is what `what` says of a player.
pub(crate) fn player_is(
    what: DefenderIs,
    state: &GameState,
    player: PlayerId,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    let life = |seat: PlayerId| state.players.get(usize::from(seat.get())).map(|p| p.life);
    match what {
        DefenderIs::Player(rel) => names(rel, state, player, you, context),
        DefenderIs::Monarch => state.monarch == Some(player),
        DefenderIs::DealtCombatDamageBySourceThisTurn => {
            super::deeds::source_hit(state, context.source, player)
        }
        DefenderIs::PlayerWithMoreLifeThanYou => life(player) > life(you),
        DefenderIs::PlayerNoOpponentTops => !state.players.iter().any(|other| {
            !other.has_lost() && state.is_opponent(other.id, you) && Some(other.life) > life(player)
        }),
        DefenderIs::PlayerControlling(filter, least) => {
            state
                .battlefield_seen()
                .filter(|&id| {
                    state.object(id).is_some_and(|object| {
                        object.controller == player
                            && super::matches_with_context(filter, state, object, you, context)
                    })
                })
                .take(usize::from(least))
                .count()
                == usize::from(least)
        }
        DefenderIs::Compared { what, op, with } => {
            let of = |seat| measured(what, state, seat, you, context);
            let mine = of(player);
            let against = |seat| op.holds_ordering(mine.cmp(&of(seat)));
            let others = |only_opponents: bool| {
                state
                    .players
                    .iter()
                    .filter(|other| other.id != player && !other.has_lost())
                    .filter(|other| !only_opponents || state.is_opponent(other.id, player))
                    .all(|other| against(other.id))
            };
            match with {
                ComparedWith::Number(n) => op.holds_ordering(mine.cmp(&i64::from(n))),
                ComparedWith::You => against(you),
                ComparedWith::EachOtherPlayer => others(false),
                ComparedWith::EachOpponentOfThatPlayer => others(true),
            }
        }
        DefenderIs::Not(what) => !player_is(*what, state, player, you, context),
        DefenderIs::DefendingPlayer(what) => player_is(*what, state, player, you, context),
        DefenderIs::PlaneswalkerOf(_) | DefenderIs::Battle => false,
    }
}

/// The number [`PlayerMeasure`] names, read off `player` now.
fn measured(
    what: PlayerMeasure,
    state: &GameState,
    player: PlayerId,
    you: PlayerId,
    context: RuleContext,
) -> i64 {
    let cards =
        |zone: ZoneLocation| i64::try_from(state.zones.list(zone).len()).unwrap_or(i64::MAX);
    match what {
        PlayerMeasure::Life => state
            .players
            .get(usize::from(player.get()))
            .map_or(0, |seat| i64::from(seat.life)),
        PlayerMeasure::CardsInHand => cards(ZoneLocation::Hand(player)),
        PlayerMeasure::CardsInGraveyard => cards(ZoneLocation::Graveyard(player)),
        PlayerMeasure::Counters(kind) => {
            i64::from(super::amounts::player_counter_count(state, player, kind))
        }
        PlayerMeasure::Controls(filter) => state
            .battlefield_seen()
            .filter(|&id| {
                state.object(id).is_some_and(|object| {
                    object.controller == player
                        && super::matches_with_context(filter, state, object, you, context)
                })
            })
            .fold(0, |n, _| n + 1),
        PlayerMeasure::LifeLostThisTurn => state
            .per_turn
            .life_lost_amount
            .get(usize::from(player.get()))
            .map_or(0, |&lost| i64::from(lost)),
        PlayerMeasure::CreaturesSharingAType => i64::from(
            super::conditions::most_creatures_sharing_a_type(state, player),
        ),
    }
}

/// Whether the relation names `player`. "That player" of an attacking source
/// is the player it attacks (CR 508.5), which no other table of relations
/// answers without an event.
pub(super) fn names(
    rel: PlayerRel,
    state: &GameState,
    player: PlayerId,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    if rel == PlayerRel::DefendingPlayer {
        return super::defending_player_of(state, context.source, you) == Some(player);
    }
    super::players_for_source(rel, state, you, Some(context.source))
        .is_some_and(|seats| seats.contains(&player))
}
