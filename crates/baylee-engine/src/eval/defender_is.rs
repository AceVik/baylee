//! What an attacked player, planeswalker or battle is
//! ([`baylee_cards_dsl::DefenderIs`]): the words of "whenever a creature
//! attacks the monarch" and of "if that player is the monarch".
use baylee_cards_dsl::{DefenderIs, PlayerRel};
use baylee_core::ids::{Defender, ObjectId, PlayerId};

use crate::state::GameState;
use crate::text_changes::RuleContext;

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
        event_amount: None,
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
        DefenderIs::PlayerWithGraveyardOf(least) => {
            state
                .zones
                .list(crate::zone::ZoneLocation::Graveyard(player))
                .iter()
                .filter(|&&id| {
                    state
                        .object(id)
                        .is_some_and(crate::object::GameObject::is_card)
                })
                .count()
                >= usize::from(least)
        }
        DefenderIs::DealtCombatDamageBySourceThisTurn => {
            super::this_turn::source_hit(state, context.source, player)
        }
        DefenderIs::PlaneswalkerOf(_) | DefenderIs::Battle => false,
    }
}

/// How many players still in the game the relation names and `what` describes.
pub(crate) fn players_who(
    rel: PlayerRel,
    what: DefenderIs,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> usize {
    state
        .players
        .iter()
        .filter(|seat| {
            !seat.has_lost()
                && names(rel, state, seat.id, you, context)
                && player_is(what, state, seat.id, you, context)
        })
        .count()
}

/// Whether the relation names `player`. "That player" of an attacking source
/// is the player it attacks (CR 508.5), which no other table of relations
/// answers without an event.
fn names(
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
