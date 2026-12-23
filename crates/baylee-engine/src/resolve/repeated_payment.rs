//! "You may pay {1}{W} any number of times" (`Effect::PayAnyNumberOfTimes`):
//! the same price is offered again after each payment, and what the
//! payments buy together is carried out once (CR 603.12a: "one or more
//! times" is one reflexive trigger).

use super::{
    AwaitingOp, Effect, GameState, ManaPaymentOutcome, Pending, Resolution, YesNoPrompt,
    resolving_ability,
};
use baylee_core::mana::ManaCost;

/// Offers the price once more, or nothing where it was paid as often as it
/// may be.
pub(super) fn offer(
    state: &GameState,
    res: &mut Resolution,
    cost: ManaCost,
    times: u32,
    most: Option<u8>,
    then: &'static [Effect],
) -> Option<Pending> {
    let player = res.controller;
    if most.is_some_and(|most| times >= u32::from(most)) || state.has_left(player) {
        return None;
    }
    res.awaiting = Some(AwaitingOp::PlayerMayPay {
        player,
        cost,
        outcome: ManaPaymentOutcome::Again { times, most, then },
    });
    Some(Pending::YesNo {
        player,
        prompt: YesNoPrompt::PayMana { cost },
        source: resolving_ability(state, res),
    })
}

/// Puts what `times` payments buy next in line.
pub(super) fn bought(state: &GameState, res: &mut Resolution, times: u32, then: &'static [Effect]) {
    if times == 0 {
        return;
    }
    res.subject.chosen_number = Some(times);
    let next = res.pc + 1;
    res.effects.splice(next..next, super::program(state, then));
}
