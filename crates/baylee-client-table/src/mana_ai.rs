//! The Mana-AI at the player's own seat: the payment a click on a card arms.
//!
//! [`to_play`] is asked once, where a click commits to a payment
//! (`input::activation`); the plans that only light a card (`reach`) stay the
//! heuristic's and never reach the net. Whose payment is armed is the
//! player's setting (`Duel::mana_payment`, *Mana-Bezahlung*); the other is
//! computed beside it, and what the two said is kept for the sender
//! ([`with`], `baylee_ai::mana::Ledger`).
//!
//! The engine is one per process and made on first use, on the thread that
//! asks: packing 81 kB of weights takes less than a frame, and a decision is
//! far below one (`MANA-CLIENT-DESIGN.md`, the latency budget). A model that
//! fails its check is no error the player sees: the heuristic pays.

#[allow(clippy::wildcard_imports)] // the crate root's own vocabulary
use super::*;

use baylee_ai::mana::{Engine, Outside, Question};

mod preview;
pub use preview::Preview;
pub(crate) use preview::refresh;

static ENGINE: std::sync::Mutex<Option<Engine>> = std::sync::Mutex::new(None);

/// Runs `with` on the process's engine, making it on first use.
pub fn with<R>(with: impl FnOnce(&mut Engine) -> R) -> R {
    let mut slot = ENGINE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    with(slot.get_or_insert_with(Engine::embedded))
}

/// Puts `engine` in the process's place (a test, a model handed in).
pub fn install(engine: Engine) {
    *ENGINE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(engine);
}

/// The taps a click on `card` arms: [`mana_for`]'s, or the net's pick where
/// the setting says so and the net has one. `None` exactly when [`mana_for`]
/// has none.
#[must_use]
pub fn to_play(duel: &Duel, card: ObjectId) -> Option<baylee_client_core::manaplan::Plan> {
    with(|engine| to_play_with(engine, duel, card))
}

/// [`to_play`] asking `engine` instead of the process's own.
#[must_use]
pub fn to_play_with(
    engine: &mut Engine,
    duel: &Duel,
    card: ObjectId,
) -> Option<baylee_client_core::manaplan::Plan> {
    plan_for(engine, duel, card, true)
}

pub(super) fn plan_for(
    engine: &mut Engine,
    duel: &Duel,
    card: ObjectId,
    commit: bool,
) -> Option<baylee_client_core::manaplan::Plan> {
    let heuristic = mana_for(duel, card)?;
    let mode = duel.mana_payment;
    let (Some(view), Some(legal)) = (
        duel.view.as_ref(),
        duel.interaction.as_ref().and_then(|i| i.legal_actions()),
    ) else {
        if commit {
            engine.skip(mode, Outside::NotFromHand);
        }
        return Some(heuristic);
    };
    let Some(seat) = view.seat(baylee_client_core::decision::resource_player(view)) else {
        if commit {
            engine.skip(mode, Outside::NotFromHand);
        }
        return Some(heuristic);
    };
    // The price the heuristic planned for (`mana_run::spell_cost`: a hand card's
    // printed cost, a commander's with its tax, a graveyard or exile card's
    // cheapest way). The engine takes the question when that is the price it
    // reads for the card itself: from the hand for every net, and from the
    // command zone, the graveyard and exile for a v3 net, which says where the
    // spell is cast from (`baylee_ai::mana::spell_read`). A v2 net, or a price
    // that differs, is counted and the heuristic pays.
    let cost = heuristic.cost;
    let way = baylee_engine::choice::CastModeKind::Normal;
    // The net asks no mana for a Phyrexian symbol, so a pick of its own leaves
    // one to life that the board's mana would pay. It gets the life the
    // planner needed and no more; a pick that cannot pay with that is none.
    let life = (!legal.castable.contains(&card))
        .then_some(seat.life)
        .and_then(|life| {
            least_life(&cost, life, |life| {
                manasources::plan_for_spell_among(
                    &cost,
                    &seat.mana_pool,
                    view,
                    legal,
                    card,
                    way,
                    life,
                    &|_| true,
                )
                .is_some()
            })
        });
    let question = Question {
        view,
        legal,
        spell: card,
        way,
        cost: &cost,
        format: duel.mana_format,
    };
    let mut replan = |admit: &dyn Fn(ObjectId) -> bool| {
        manasources::plan_for_spell_among(
            &cost,
            &seat.mana_pool,
            view,
            legal,
            card,
            way,
            life,
            admit,
        )
    };
    if commit {
        engine.decide(mode, &question, Some(heuristic), &mut replan)
    } else {
        Some(engine.preview(mode, &question, heuristic, &mut replan))
    }
}

/// The least of `life` that `cost` is payable with, at 2 for each Phyrexian
/// symbol no mana pays (CR 107.4f), where `pays` says whether it is with a
/// given budget; `None` where mana alone does it. All of it where no budget
/// does, and for a cost without such a symbol, which takes none.
fn least_life(
    cost: &baylee_core::mana::ManaCost,
    life: i32,
    pays: impl Fn(Option<i32>) -> bool,
) -> Option<i32> {
    let symbols = cost.phyrexian_count();
    if symbols == 0 {
        return Some(life);
    }
    (0..=symbols)
        .map(|by_life| {
            (by_life > 0).then(|| {
                baylee_client_core::phyrexian::LIFE * i32::try_from(by_life).unwrap_or(i32::MAX / 2)
            })
        })
        .take_while(|budget| budget.is_none_or(|budget| budget <= life))
        .find(|&budget| pays(budget))
        .unwrap_or(Some(life))
}
