//! A price of several like objects paid while a spell or an ability resolves,
//! with life beside it where the card asks for both
//! ([`Effect::PlayerMayPayTogether`]).
//!
//! All of it is paid or nothing of it (CR 118.3): a player who cannot pay the
//! whole price is not asked, and pays nothing.
//!
//! [`Effect::PlayerMayPayTogether`]: baylee_cards_dsl::Effect::PlayerMayPayTogether

use super::answers::run_fallback;
use super::resume::{commander_first, payment_zone, replaceable_payment};
use super::{AwaitingOp, Flow, Resolution, next_choice, players_of, run_nested};
use crate::choice::{Pending, YesNoPrompt};
use crate::engine::cost_wizard;
use crate::event::Cause;
use crate::state::GameState;
use baylee_cards_dsl::PriceTogether;
use baylee_core::ids::{ObjectId, PlayerId};

/// What `player` may pay the objects of `price` with, `None` when that or the
/// life does not suffice.
fn payable(
    state: &GameState,
    res: &Resolution,
    player: PlayerId,
    price: &PriceTogether,
) -> Option<Vec<ObjectId>> {
    let life = price.life == 0 || state.can_pay_life(player, i32::from(price.life));
    let options = price.objects.map_or_else(Vec::new, |(part, _)| {
        super::choices::resolution_cost_options(state, res, player, part)
    });
    let count = price.objects.map_or(0, |(_, count)| count);
    (life && options.len() >= usize::from(count)).then_some(options)
}

/// Asks whether the price is paid; `unpaid` runs unasked where it cannot be.
pub(super) fn offer(
    state: &mut GameState,
    res: &mut Resolution,
    price: &'static PriceTogether,
) -> Option<Pending> {
    let player = players_of(price.player, state, res.controller, res)
        .first()
        .copied()?;
    if payable(state, res, player, price).is_none() {
        return run_nested(state, res, price.unpaid);
    }
    res.awaiting = Some(AwaitingOp::ConfirmPriceTogether { player, price });
    Some(Pending::YesNo {
        player,
        prompt: YesNoPrompt::MayDo,
        source: super::resolving_ability(state, res),
    })
}

/// The answer to [`offer`]: yes asks for the objects, all of them at once.
pub(super) fn answer(
    state: &mut GameState,
    res: &mut Resolution,
    player: PlayerId,
    price: &'static PriceTogether,
    yes: bool,
) -> Flow {
    let options = payable(state, res, player, price).filter(|_| yes);
    let Some(options) = options else {
        return run_fallback(state, res, price.unpaid);
    };
    let Some((part, count)) = price.objects else {
        let since = state.journal.last_seq();
        return pay(state, res, player, price, &[], since);
    };
    res.awaiting = Some(AwaitingOp::PriceTogether { player, price });
    Flow::Wait(Pending::ChooseCards {
        player,
        options,
        min: count,
        max: count,
        prompt: cost_wizard::prompt(part),
        total: None,
    })
}

/// Pays the price with `chosen` and goes on with what it bought.
pub(super) fn pay(
    state: &mut GameState,
    res: &mut Resolution,
    player: PlayerId,
    price: &'static PriceTogether,
    chosen: &[ObjectId],
    since: u64,
) -> Flow {
    if let Some((part, _)) = price.objects
        && replaceable_payment(part)
        && let Some(question) = commander_first(
            state,
            res,
            || AwaitingOp::PriceTogether { player, price },
            chosen,
            |o| Some(payment_zone(part, o.owner)),
        )
    {
        return next_choice(state, res, since, question);
    }
    if chosen.len() != price.objects.map_or(0, |(_, count)| usize::from(count)) {
        return run_fallback(state, res, price.unpaid);
    }
    if price.life > 0 {
        state.change_life(player, -i32::from(price.life), Cause::Effect);
    }
    if let Some((baylee_cards_dsl::CostPart::Sacrifice(_), _)) = price.objects {
        let by = Some(res.controller);
        let _ = super::sacrifice_in_resolution(state, res, chosen, by);
    } else if let Some((part, _)) = price.objects {
        let mut batch = crate::graveyard_order::PaymentBatch::new(state);
        batch.before_part(state, part);
        for &card in chosen {
            // Each was offered for this price and is still where it was: a
            // refusal by the payment itself is not a refusal by the player.
            let _ = cost_wizard::pay(state, player, part, card);
        }
        batch.finish(state);
    }
    run_fallback(state, res, price.paid)
}
