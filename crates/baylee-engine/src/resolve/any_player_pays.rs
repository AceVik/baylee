//! "Any player may [do this]" (`Effect::AnyPlayerMayPayCost`), with every
//! player asked.
//!
//! The active player chooses first, then each other player in turn order,
//! knowing what was chosen before (CR 101.4), and a yes does not end the
//! asking: the rulings on Argothian Wurm, Dash Hopes and Clackbridge Troll
//! all say that the remaining players still get the option. What they chose
//! happens at once after the last answer, and what the ability does "if a
//! player does" happens one time, however many did.

use super::{AwaitingOp, Flow, GameState, PlayerId, Resolution, wave18c};
use crate::choice::{ChoicePrompt, Pending, YesNoPrompt};
use crate::event::Cause;
use crate::zone::{ZoneLocation, ZonePosition};
use baylee_cards_dsl::Effect;
use baylee_cards_dsl::effect::AnyPlayerCost;
use baylee_core::ids::ObjectId;

/// The offer while it is being made.
#[derive(Clone, Debug, Hash)]
pub struct Offer {
    /// Who is asked now, and whether the question is what they do it with.
    asked: PlayerId,
    choosing: bool,
    remaining: Vec<PlayerId>,
    cost: AnyPlayerCost,
    on_payment: bool,
    effects: &'static [Effect],
    /// Who does it, and with which objects.
    takers: Vec<(PlayerId, Vec<ObjectId>)>,
}

/// Begins the offer. `None` where nobody can take it and nothing follows.
pub(super) fn start(
    state: &mut GameState,
    res: &mut Resolution,
    cost: AnyPlayerCost,
    on_payment: bool,
    effects: &'static [Effect],
) -> Option<Pending> {
    let mut remaining = crate::eval::living_players_in_turn_order(state);
    let cost = if let AnyPlayerCost::OfOpponents(&cost) = cost {
        remaining.retain(|&player| state.is_opponent(res.controller, player));
        cost
    } else {
        cost
    };
    let offer = Offer {
        asked: res.controller,
        choosing: false,
        remaining,
        cost,
        on_payment,
        effects,
        takers: Vec::new(),
    };
    match ask_next(state, res, offer) {
        Ok(pending) => Some(pending),
        // Nobody could, so nobody did.
        Err(_) if on_payment => None,
        Err(_) => super::run_nested(state, res, effects),
    }
}

/// How many objects one player does it with.
fn count(cost: AnyPlayerCost) -> u8 {
    match cost {
        AnyPlayerCost::Sacrifice { count, .. }
        | AnyPlayerCost::ExileFromGraveyard { count, .. }
        | AnyPlayerCost::Tap { count, .. }
        | AnyPlayerCost::Discard(count) => count,
        AnyPlayerCost::DamageToYou(_)
        | AnyPlayerCost::PayLife(_)
        | AnyPlayerCost::OfOpponents(_) => 0,
    }
}

fn can(state: &GameState, res: &Resolution, player: PlayerId, cost: AnyPlayerCost) -> bool {
    match cost {
        AnyPlayerCost::PayLife(life) => state.can_pay_life(player, i32::from(life)),
        _ => {
            wave18c::any_player_cost_options(state, res, player, cost).len()
                >= usize::from(count(cost))
        }
    }
}

/// Asks the next player who can, or gives the offer back once all were.
fn ask_next(
    state: &mut GameState,
    res: &mut Resolution,
    mut offer: Offer,
) -> Result<Pending, Offer> {
    while !offer.remaining.is_empty() {
        let player = offer.remaining.remove(0);
        if state.has_left(player) || !can(state, res, player, offer.cost) {
            continue;
        }
        offer.asked = player;
        offer.choosing = false;
        res.awaiting = Some(AwaitingOp::AnyPlayersPay(Box::new(offer)));
        return Ok(Pending::YesNo {
            player,
            prompt: YesNoPrompt::Generic,
            source: super::resolving_ability(state, res),
        });
    }
    Err(offer)
}

/// The answer to whether the player asked does it.
pub(super) fn yes_or_no(state: &mut GameState, res: &mut Resolution, answer: bool) -> Flow {
    let Some(AwaitingOp::AnyPlayersPay(mut offer)) = res.awaiting.take() else {
        unreachable!("matched AnyPlayersPay");
    };
    if answer && !offer.choosing && can(state, res, offer.asked, offer.cost) {
        let count = count(offer.cost);
        if count > 0 {
            let player = offer.asked;
            let options = wave18c::any_player_cost_options(state, res, player, offer.cost);
            let prompt = match offer.cost {
                AnyPlayerCost::Sacrifice { .. } => ChoicePrompt::CostSacrifice,
                AnyPlayerCost::ExileFromGraveyard { .. } => ChoicePrompt::CostExile,
                AnyPlayerCost::Discard(_) => ChoicePrompt::CostDiscard,
                AnyPlayerCost::Tap { .. } => ChoicePrompt::CostTap,
                AnyPlayerCost::DamageToYou(_)
                | AnyPlayerCost::PayLife(_)
                | AnyPlayerCost::OfOpponents(_) => ChoicePrompt::Generic,
            };
            offer.choosing = true;
            res.awaiting = Some(AwaitingOp::AnyPlayersPay(offer));
            return Flow::Wait(Pending::ChooseCards {
                player,
                options,
                min: count,
                max: count,
                prompt,
                total: None,
            });
        }
        offer.takers.push((offer.asked, Vec::new()));
    }
    go_on(state, res, *offer)
}

/// The answer to what the player asked does it with.
pub(super) fn chosen(
    state: &mut GameState,
    res: &mut Resolution,
    mut offer: Offer,
    chosen: &[ObjectId],
) -> Flow {
    let options = wave18c::any_player_cost_options(state, res, offer.asked, offer.cost);
    let distinct = (1..chosen.len()).all(|i| !chosen[..i].contains(&chosen[i]));
    if offer.choosing
        && distinct
        && chosen.len() == usize::from(count(offer.cost))
        && chosen.iter().all(|id| options.contains(id))
    {
        offer.takers.push((offer.asked, chosen.to_vec()));
    }
    go_on(state, res, offer)
}

fn go_on(state: &mut GameState, res: &mut Resolution, offer: Offer) -> Flow {
    match ask_next(state, res, offer) {
        Ok(pending) => Flow::Wait(pending),
        Err(offer) => carry_out(state, res, offer),
    }
}

/// Everything that was chosen, at once, and then what follows from it.
fn carry_out(state: &mut GameState, res: &mut Resolution, offer: Offer) -> Flow {
    let Offer {
        cost,
        on_payment,
        effects,
        takers,
        ..
    } = offer;
    if let AnyPlayerCost::DamageToYou(damage) = cost
        && !takers.is_empty()
    {
        // Prevented or redirected, it was still what the player chose, so what
        // follows stands behind the damage and does not ask about it.
        if on_payment {
            let next = res.pc + 1;
            res.effects.splice(next..next, effects.iter().copied());
        }
        let shares: Vec<_> = takers
            .iter()
            .map(|&(player, _)| (player, u32::from(damage)))
            .collect();
        if let Some(pending) = super::life::deal_to_players(state, res, &shares) {
            return Flow::Wait(pending);
        }
        res.pc += 1;
        return super::run(state, res);
    }
    let since = state.journal.last_seq();
    let batch = crate::graveyard_order::PaymentBatch::new(state);
    let mut done = false;
    if let AnyPlayerCost::Sacrifice { .. } = cost {
        let all: Vec<ObjectId> = takers.iter().flat_map(|(_, ids)| ids.clone()).collect();
        let gone = super::sacrifice_in_resolution(state, res, &all, None);
        done = takers
            .iter()
            .any(|(_, ids)| ids.iter().all(|id| gone.contains(id)));
    } else {
        for (player, ids) in &takers {
            let mut all = true;
            for &id in ids {
                all &= one(state, *player, id, cost);
            }
            if let AnyPlayerCost::PayLife(life) = cost {
                state.change_life_for(res.controller, *player, -i32::from(life), Cause::Cost);
            }
            done |= all;
        }
    }
    batch.finish(state);
    if done == on_payment {
        return super::answers::run_fallback(state, res, effects);
    }
    super::finish_choice(state, res, since)
}

/// One object of a player who does it.
fn one(state: &mut GameState, player: PlayerId, id: ObjectId, cost: AnyPlayerCost) -> bool {
    match cost {
        AnyPlayerCost::ExileFromGraveyard { .. } => {
            let owner = state.object(id).map_or(player, |o| o.owner);
            state
                .move_object(
                    id,
                    ZoneLocation::Exile(owner),
                    ZonePosition::Top,
                    Cause::Cost,
                )
                .is_ok()
        }
        AnyPlayerCost::Discard(_) => {
            state.discard_card(id, player, Cause::Cost, None);
            true
        }
        AnyPlayerCost::Tap { .. } => {
            let tapped = state.set_tapped(id, true);
            if tapped {
                state.record_tap_event(id, true, Cause::Cost);
            }
            tapped
        }
        AnyPlayerCost::Sacrifice { .. }
        | AnyPlayerCost::DamageToYou(_)
        | AnyPlayerCost::PayLife(_)
        | AnyPlayerCost::OfOpponents(_) => false,
    }
}
