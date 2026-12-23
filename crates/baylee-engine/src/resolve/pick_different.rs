//! Any number of cards no two of which are alike in one respect
//! (`Effect::PickDifferent`): "put any number of creature cards with different
//! powers from among them into your hand".
//!
//! A question states how many cards an answer may name and what they may add
//! up to, not which of them exclude each other. While two on offer do, one is
//! asked for at a time, so that no answer can hold both; naming none ends it.

use baylee_cards_dsl::{CardPick, ChooseMove, Effect, PickFrom, SearchDistinct};
use baylee_core::ids::ObjectId;

use super::{AwaitingOp, Resolution, pick_each, search_revealed};
use crate::choice::Pending;
use crate::state::GameState;

/// The cards on offer and those picked so far.
#[derive(Clone, Debug, Hash)]
pub struct Picking {
    picks: pick_each::Picking,
    differ: SearchDistinct,
    /// Whether the answer awaited is about one card of several.
    one_by_one: bool,
}

impl Picking {
    /// Cards only the picking player may see while they are asked.
    pub(crate) fn looked(&self) -> &[ObjectId] {
        self.picks.looked()
    }
}

pub(super) fn start(
    state: &mut GameState,
    res: &mut Resolution,
    from: PickFrom,
    pick: &'static CardPick,
    differ: SearchDistinct,
    rest: ChooseMove,
    op: Effect,
) -> Option<Pending> {
    let pick = core::slice::from_ref(pick);
    let picks = pick_each::on_offer(state, res, from, pick, rest, op);
    let one_by_one = false;
    ask(
        state,
        res,
        Picking {
            picks,
            differ,
            one_by_one,
        },
    )
}

pub(super) fn resume(
    state: &mut GameState,
    res: &mut Resolution,
    mut picking: Picking,
    chosen: &[ObjectId],
) -> Option<Pending> {
    for &card in chosen {
        picking.picks.take(card);
    }
    if picking.one_by_one && !chosen.is_empty() {
        return ask(state, res, picking);
    }
    pick_each::done(state, res, picking.picks)
}

fn ask(state: &mut GameState, res: &mut Resolution, mut picking: Picking) -> Option<Pending> {
    let kind = |card| search_revealed::trait_of(state, picking.differ, card);
    // CR 201.2c: objects have different names only if each of them has one.
    let nameless = |card| {
        picking.differ == SearchDistinct::Names
            && state
                .object(card)
                .is_some_and(|o| state.names.get(o.characteristics().name).is_empty())
    };
    let taken: Vec<_> = picking.picks.taken().map(kind).collect();
    let mut kinds = Vec::new();
    let mut options = picking.picks.options(state, res);
    if picking.picks.taken().any(nameless) {
        options.clear();
    }
    let mut alone = false;
    options.retain(|&card| {
        let kind = kind(card);
        if taken.contains(&kind) || (nameless(card) && !taken.is_empty()) {
            return false;
        }
        alone |= nameless(card);
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
        true
    });
    if options.is_empty() {
        return pick_each::done(state, res, picking.picks);
    }
    picking.one_by_one = alone || kinds.len() < options.len();
    let max = if picking.one_by_one { 1 } else { options.len() };
    let prompt = picking.picks.prompt();
    let player = res.controller;
    res.awaiting = Some(AwaitingOp::PickDifferent(Box::new(picking)));
    Some(Pending::ChooseCards {
        player,
        options,
        min: 0,
        max: u8::try_from(max).unwrap_or(u8::MAX),
        prompt,
        total: None,
    })
}
