//! A price of several parts, paid while a spell or an ability resolves
//! ([`Effect::PlayerMayPayTogether`]): "sacrifice this unless you return two
//! Forests", "you may pay {1} and discard a card. If you do, …".
//!
//! All of it is paid or nothing of it (CR 118.3): a player who cannot pay the
//! whole price is not asked, and pays nothing. The objects are named first,
//! then the mana is asked for, which the player may still make (CR 605.3a),
//! and only then is anything paid, so that what is sacrificed together leaves
//! together.
//!
//! [`Effect::PlayerMayPayTogether`]: baylee_cards_dsl::Effect::PlayerMayPayTogether

use super::answers::run_fallback;
use super::resume::{commander_first_moves, payment_zone, replaceable_payment};
use super::{
    AwaitingOp, Flow, ManaPaymentOutcome, Resolution, next_choice, players_of, run_nested,
};
use crate::choice::{CardTotal, Measure, Pending, YesNoPrompt};
use crate::engine::{cost_deeds, cost_wizard};
use crate::event::Cause;
use crate::state::GameState;
use baylee_cards_dsl::{Cost, CostPart, PriceTogether};
use baylee_core::ids::{ObjectId, PlayerId};

/// One question of a price. Equal parts side by side are one: "sacrifice two
/// lands" names both at once.
struct Question {
    part: &'static CostPart,
    /// How many objects answer it.
    count: u8,
}

fn questions(cost: &Cost) -> Vec<Question> {
    let mut out: Vec<Question> = Vec::new();
    for part in cost.parts {
        if !cost_wizard::needs_an_answer(part) {
            continue;
        }
        let count = match part {
            CostPart::TapN { count, .. } => u8::try_from(*count).unwrap_or(u8::MAX),
            _ => 1,
        };
        match out.last_mut() {
            Some(last) if last.part == part => last.count = last.count.saturating_add(count),
            _ => out.push(Question { part, count }),
        }
    }
    out
}

/// What may answer the question at `at`, given what answers the others: one
/// object pays once.
fn options(
    state: &GameState,
    res: &Resolution,
    player: PlayerId,
    question: &Question,
    at: usize,
    chosen: &[Vec<ObjectId>],
) -> Vec<ObjectId> {
    let mut options = super::choices::resolution_cost_options(state, res, player, question.part);
    if matches!(question.part, CostPart::Sacrifice(_)) {
        // The ability causes the sacrifice, whoever pays: "spells and
        // abilities your opponents control can't cause you to sacrifice".
        options.retain(|&id| state.can_be_sacrificed(id, Some(res.controller)));
    }
    options.retain(|id| {
        !chosen
            .iter()
            .enumerate()
            .any(|(other, cards)| other != at && cards.contains(id))
    });
    options
}

/// "Collect evidence 4": the total mana value of what is exiled
/// (CR 701.59a), whatever its number.
fn evidence(state: &GameState, question: &Question, options: &[ObjectId]) -> Option<CardTotal> {
    let CostPart::CollectEvidence(at_least) = question.part else {
        return None;
    };
    Some(CardTotal {
        of: Measure::ManaValue,
        weights: options
            .iter()
            .map(|&id| {
                state.object(id).map_or(0, |o| {
                    i32::try_from(o.characteristics().mana_value()).unwrap_or(i32::MAX)
                })
            })
            .collect(),
        at_least: Some(i32::from(*at_least)),
        at_most: None,
    })
}

/// Whether `cards` are enough for `question`.
fn suffice(state: &GameState, question: &Question, cards: &[ObjectId]) -> bool {
    match evidence(state, question, cards) {
        Some(total) => {
            let sum = total
                .weights
                .iter()
                .fold(0_i32, |sum, weight| sum.saturating_add(*weight));
            total.at_least.is_none_or(|at_least| sum >= at_least)
        }
        None => cards.len() >= usize::from(question.count),
    }
}

fn life(cost: &Cost) -> i32 {
    cost.parts
        .iter()
        .map(|part| match part {
            CostPart::PayLife(n) => i32::from(*n),
            _ => 0,
        })
        .sum()
}

/// Whether `player` can pay everything but the mana. An object two questions
/// could take is counted for both, as [`cost_wizard`] does; the second
/// question then finds too little and the price is not paid.
fn payable(state: &GameState, res: &Resolution, player: PlayerId, price: &PriceTogether) -> bool {
    let life = life(&price.cost);
    (life == 0 || state.can_pay_life(player, life))
        && cost_deeds::payable(state, player, res.source, price.cost.parts)
        && super::may_clause_possible(state, res, price.paid)
        && super::milling::can_be_offered(state, res, player, price.paid)
        && questions(&price.cost)
            .iter()
            .all(|asked| suffice(state, asked, &options(state, res, player, asked, 0, &[])))
}

/// Whether the objects named are still there to pay, asked again once the
/// player had the chance to make mana with them.
pub(crate) fn still_payable(
    state: &GameState,
    res: &Resolution,
    player: PlayerId,
    price: &PriceTogether,
    chosen: &[Vec<ObjectId>],
) -> bool {
    payable(state, res, player, price)
        && questions(&price.cost)
            .iter()
            .zip(chosen)
            .enumerate()
            .all(|(at, (asked, cards))| {
                let options = options(state, res, player, asked, at, chosen);
                suffice(state, asked, cards) && cards.iter().all(|card| options.contains(card))
            })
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
    if !payable(state, res, player, price) {
        return run_nested(state, res, price.unpaid);
    }
    if questions(&price.cost).is_empty() && !price.cost.mana.is_empty() {
        return Some(ask_for_mana(state, res, player, price, Vec::new()));
    }
    res.awaiting = Some(AwaitingOp::ConfirmPriceTogether { player, price });
    Some(Pending::YesNo {
        player,
        prompt: YesNoPrompt::MayDo,
        source: super::resolving_ability(state, res),
    })
}

/// The answer to [`offer`].
pub(super) fn answer(
    state: &mut GameState,
    res: &mut Resolution,
    player: PlayerId,
    price: &'static PriceTogether,
    yes: bool,
) -> Flow {
    if !yes || !payable(state, res, player, price) {
        return run_fallback(state, res, price.unpaid);
    }
    match next_question(state, res, player, price, Vec::new()) {
        Ok(pending) => Flow::Wait(pending),
        Err(chosen) => {
            let since = state.journal.last_seq();
            pay(state, res, player, price, &chosen, since)
        }
    }
}

/// The next thing to ask, or what was chosen when nothing is left to ask.
fn next_question(
    state: &GameState,
    res: &mut Resolution,
    player: PlayerId,
    price: &'static PriceTogether,
    chosen: Vec<Vec<ObjectId>>,
) -> Result<Pending, Vec<Vec<ObjectId>>> {
    let asked = questions(&price.cost);
    let at = chosen.len();
    let Some(question) = asked.get(at) else {
        if price.cost.mana.is_empty() {
            return Err(chosen);
        }
        return Ok(ask_for_mana(state, res, player, price, chosen));
    };
    let options = options(state, res, player, question, at, &chosen);
    let total = evidence(state, question, &options);
    let (min, max) = if total.is_some() {
        (0, u8::try_from(options.len()).unwrap_or(u8::MAX))
    } else {
        // Where an earlier answer took what this one needed, the price is
        // not paid: the answer is short ([`chose`]).
        let count = usize::from(question.count).min(options.len());
        let count = u8::try_from(count).unwrap_or(u8::MAX);
        (count, count)
    };
    res.awaiting = Some(AwaitingOp::PriceTogether {
        player,
        price,
        chosen,
    });
    Ok(Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt: cost_wizard::prompt(question.part),
        total,
    })
}

fn ask_for_mana(
    state: &GameState,
    res: &mut Resolution,
    player: PlayerId,
    price: &'static PriceTogether,
    chosen: Vec<Vec<ObjectId>>,
) -> Pending {
    let cost = price.cost.mana;
    // The life leaves with the mana, and nothing asks for it later: the
    // question names both. The cards of the price are already named.
    let prompt = match life(&price.cost) {
        0 => YesNoPrompt::PayMana { cost },
        life => YesNoPrompt::PayManaAndLife {
            cost,
            life: life.unsigned_abs(),
        },
    };
    res.awaiting = Some(AwaitingOp::PlayerMayPay {
        player,
        cost,
        outcome: ManaPaymentOutcome::Together { price, chosen },
    });
    Pending::YesNo {
        player,
        prompt,
        source: super::resolving_ability(state, res),
    }
}

/// `cards` answer the question after `chosen`; with every question answered
/// it is the commander's that came back ([`pay`]).
pub(super) fn chose(
    state: &mut GameState,
    res: &mut Resolution,
    player: PlayerId,
    price: &'static PriceTogether,
    mut chosen: Vec<Vec<ObjectId>>,
    cards: &[ObjectId],
    since: u64,
) -> Flow {
    let asked = questions(&price.cost);
    if let Some(question) = asked.get(chosen.len()) {
        if !suffice(state, question, cards) {
            return run_fallback(state, res, price.unpaid);
        }
        chosen.push(cards.to_vec());
        match next_question(state, res, player, price, chosen) {
            Ok(pending) => return next_choice(state, res, since, pending),
            Err(all) => chosen = all,
        }
    }
    pay(state, res, player, price, &chosen, since)
}

/// Pays everything but the mana, which is already paid, and goes on with
/// what the price bought.
pub(super) fn pay(
    state: &mut GameState,
    res: &mut Resolution,
    player: PlayerId,
    price: &'static PriceTogether,
    chosen: &[Vec<ObjectId>],
    since: u64,
) -> Flow {
    let asked = questions(&price.cost);
    let moves: Vec<_> = asked
        .iter()
        .zip(chosen)
        .filter(|(question, _)| replaceable_payment(question.part))
        .flat_map(|(question, cards)| cards.iter().map(|&card| (question.part, card)))
        .filter_map(|(part, card)| Some((card, payment_zone(part, state.object(card)?.owner))))
        .collect();
    if !moves.is_empty()
        && let Some(question) = commander_first_moves(
            state,
            res,
            || AwaitingOp::PriceTogether {
                player,
                price,
                chosen: chosen.to_vec(),
            },
            &chosen.concat(),
            moves,
        )
    {
        return next_choice(state, res, since, question);
    }
    let life = life(&price.cost);
    if life > 0 {
        state.change_life(player, -life, Cause::Cost);
    }
    for part in price.cost.parts {
        if let CostPart::Do(deed) = part {
            // Asked in [`payable`], and nothing above takes it away.
            let _ = cost_deeds::pay(state, player, res.source, None, *deed);
        }
    }
    for (question, cards) in asked.iter().zip(chosen) {
        if matches!(question.part, CostPart::Sacrifice(_)) {
            let by = Some(res.controller);
            let _ = super::sacrifice_in_resolution(state, res, cards, by);
            continue;
        }
        let mut batch = crate::graveyard_order::PaymentBatch::new(state);
        batch.before_part(state, question.part);
        for &card in cards {
            // Each was offered for this price and is still where it was: a
            // refusal by the payment itself is not a refusal by the player.
            let _ = cost_wizard::pay(state, player, question.part, card);
        }
        batch.finish(state);
    }
    run_fallback(state, res, price.paid)
}
