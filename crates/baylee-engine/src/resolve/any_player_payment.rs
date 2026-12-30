//! APNAP payment offers stop after the first complete payment.
use super::{
    AwaitingOp, Effect, GameState, ManaPaymentOutcome, Pending, Resolution, YesNoPrompt,
    resolving_ability, run_nested,
};
use baylee_core::mana::ManaCost;

/// "Unless an opponent pays" (Scarwood Bandits). The price is offered
/// even without floating mana, as the player may activate mana abilities.
pub(super) fn opponent(
    state: &mut GameState,
    res: &mut Resolution,
    mana: u16,
    unpaid: &'static Effect,
    next: usize,
) -> Option<Pending> {
    if res.targeted && super::this_to_affect(state, res).is_none() {
        return None;
    }
    for offset in next..state.players.len() {
        let player = state.apnap_player(offset);
        if state.has_left(player) || !state.is_opponent(player, res.controller) {
            continue;
        }
        res.awaiting = Some(AwaitingOp::PlayerMayPay {
            player,
            cost: ManaCost::from_symbol_generic(u32::from(mana)),
            outcome: ManaPaymentOutcome::AnyOpponent {
                mana,
                unpaid,
                next: offset + 1,
            },
        });
        return Some(Pending::YesNo {
            player,
            prompt: YesNoPrompt::PayTax { mana },
            source: resolving_ability(state, res),
        });
    }
    run_nested(state, res, std::slice::from_ref(unpaid))
}

pub(super) fn offer(
    state: &mut GameState,
    res: &mut Resolution,
    cost: ManaCost,
    life: u32,
    unpaid: &'static [Effect],
    next: usize,
) -> Option<Pending> {
    let seats = state.players.len();
    for offset in next..seats {
        let player = state.apnap_player(offset);
        if state.has_left(player)
            || (life != 0 && !super::mana_life_payment::life_payable(state, player, life))
        {
            continue;
        }
        res.awaiting = Some(AwaitingOp::PlayerMayPay {
            player,
            cost,
            outcome: ManaPaymentOutcome::AnyPlayer {
                life,
                unpaid,
                next: offset + 1,
            },
        });
        let prompt = if life == 0 {
            YesNoPrompt::PayMana { cost }
        } else {
            YesNoPrompt::PayLife {
                amount: life,
                permanent: None,
            }
        };
        return Some(Pending::YesNo {
            player,
            prompt,
            source: resolving_ability(state, res),
        });
    }
    run_nested(state, res, unpaid)
}
