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
use baylee_cards_dsl::{CostPart, PriceTogether};
use baylee_core::ids::{ObjectId, PlayerId};

/// The part that pays one object of `price`, and how many it asks for.
fn objects(price: &'static PriceTogether) -> Option<(&'static CostPart, u8)> {
    let mut named = price
        .cost
        .parts
        .iter()
        .filter(|part| !matches!(part, CostPart::PayLife(_)));
    let part = named.next()?;
    debug_assert!(named.clone().all(|other| other == part));
    let count = u8::try_from(1 + named.count()).unwrap_or(u8::MAX);
    Some((part, count))
}

/// The life `price` asks for beside them.
fn life(price: &PriceTogether) -> i32 {
    price.cost.parts.iter().fold(0, |sum, part| match part {
        CostPart::PayLife(n) => sum + i32::from(*n),
        _ => sum,
    })
}

/// What `player` may pay the objects of `price` with, `None` when that or the
/// life does not suffice.
fn payable(
    state: &GameState,
    res: &Resolution,
    player: PlayerId,
    price: &'static PriceTogether,
) -> Option<Vec<ObjectId>> {
    let life = life(price);
    let life = life == 0 || state.can_pay_life(player, life);
    let objects = objects(price);
    let options = objects.map_or_else(Vec::new, |(part, _)| {
        super::choices::resolution_cost_options(state, res, player, part)
    });
    let count = objects.map_or(0, |(_, count)| count);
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
    let Some((part, count)) = objects(price) else {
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
    let objects = objects(price);
    if let Some((part, _)) = objects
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
    if chosen.len() != objects.map_or(0, |(_, count)| usize::from(count)) {
        return run_fallback(state, res, price.unpaid);
    }
    let life = life(price);
    if life > 0 {
        state.change_life(player, -life, Cause::Effect);
    }
    if let Some((CostPart::Sacrifice(_), _)) = objects {
        let by = Some(res.controller);
        let _ = super::sacrifice_in_resolution(state, res, chosen, by);
    } else if let Some((part, _)) = objects {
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
