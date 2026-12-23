//! "That player can't attack you or permanents you control during their next
//! turn" ([`Effect::CantAttackPlayer`]): a rule about two players, not about
//! the creatures that were there when it was made (CR 611.2c).
//!
//! [`Effect::CantAttackPlayer`]: baylee_cards_dsl::Effect::CantAttackPlayer

use baylee_cards_dsl::{Duration, Filter, Modifier};
use baylee_core::ids::{Defender, EffectId, ObjectId, PlayerId};

use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use crate::object::GameObject;
use crate::state::GameState;

/// Holds `attackers` to not attacking `player`. Each of them controls the
/// effect that binds them, so its duration runs by their own turns.
pub(crate) fn impose(
    state: &mut GameState,
    source: ObjectId,
    attackers: &[PlayerId],
    player: PlayerId,
    permanents: bool,
    duration: Duration,
) {
    let modifier = Modifier::CantAttackPlayer { player, permanents };
    let timestamp = state.next_timestamp();
    for &attacker in attackers.iter().filter(|attacker| **attacker != player) {
        state.effects.register(ContinuousEffect {
            id: EffectId::new(0),
            source: Some(source),
            controller: attacker,
            origin: EffectOrigin::Resolution,
            layer: modifier.layer(),
            timestamp,
            duration,
            filter: EffectFilter::Dsl(&Filter::ControlledByYou),
            modifier,
        });
    }
}

/// Whether `effect` keeps `creature` from attacking `defender`.
pub(super) fn forbids(
    state: &GameState,
    effect: &ContinuousEffect,
    creature: &GameObject,
    defender: Defender,
) -> bool {
    let Modifier::CantAttackPlayer { player, permanents } = effect.modifier else {
        return false;
    };
    // "During their next turn": the duration becomes "until end of turn" as
    // that turn begins (`Effects::begin_turn`), and nothing is forbidden
    // before.
    if effect.duration == Duration::UntilEndOfYourNextTurn
        || effect.controller != creature.controller
    {
        return false;
    }
    match defender {
        Defender::Player(attacked) => attacked == player,
        Defender::Planeswalker(id) | Defender::Battle(id) => {
            permanents
                && state
                    .object(id)
                    .is_some_and(|object| object.controller == player)
        }
    }
}
