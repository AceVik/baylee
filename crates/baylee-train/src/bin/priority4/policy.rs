//! A small, abstaining imitation policy. Fit on actual decisions only. A
//! shortcut is a prediction, never proof that an answer is forced.
use std::collections::{BTreeMap, BTreeSet};

use baylee_core::ids::{AbilityRef, ObjectId};
use baylee_engine::choice::{LegalActions, Pending, PlayerAction, YesNoPrompt};
use baylee_view::{PlayerView, PublicObject, StackItem};
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub(super) enum Question {
    Stack {
        own_turn: bool,
        own_item: bool,
        targeted: bool,
        ability: bool,
        // Never transfer a willingness to ignore an actual response
        // opportunity between different spells or printed abilities.
        with_response: Option<AbilityRef>,
    },
    May {
        own_turn: bool,
        ability: AbilityRef,
    },
}

fn can_respond(view: &PlayerView, legal: &LegalActions) -> bool {
    // nothing_but_passing alone can miss a counterspell whose lands
    // have not been tapped. Also keep every unpaid activation visible.
    !legal.lands.is_empty()
        || !legal.castable.is_empty()
        || !legal.suspendable.is_empty()
        || !legal.foretellable.is_empty()
        || !legal.granted_actions.is_empty()
        || legal
            .abilities
            .iter()
            .any(|&(object, index)| !baylee_ai::only_makes_mana(view, object, index))
        || !legal.payable.is_empty()
        || !legal.unpaid_abilities.is_empty()
        || !legal.unpaid_foretell.is_empty()
        || !legal.unpaid_suspend.is_empty()
}

pub(super) fn interrupt(view: &PlayerView) -> bool {
    view.priority_held
        || view.casting.is_some()
        || view.announced_cast.is_some()
        || view.owed.is_some()
        || view
            .seat(view.seat)
            .is_none_or(|me| !me.mana_pool.is_empty())
}

fn item(view: &PlayerView, object: &PublicObject, response: bool) -> Option<Question> {
    let (ability, handle) = match &object.stack_item {
        Some(StackItem::Spell) => (
            false,
            object
                .card
                .as_ref()
                .map(|card| AbilityRef::new(card.index, AbilityRef::SPELL)),
        ),
        Some(StackItem::Ability { ability, .. }) => (true, *ability),
        None => return None,
    };
    Some(Question::Stack {
        own_turn: view.is_active(view.seat),
        own_item: object.controller == view.seat,
        targeted: !object.targets.is_empty(),
        ability,
        with_response: if response { Some(handle?) } else { None },
    })
}

pub(super) fn question(view: &PlayerView, pending: &Pending) -> Option<Question> {
    // On a passive observation decision_player usually names the opponent.
    // Only interpret it as control of another player on our own question.
    if interrupt(view)
        || pending.asked() != Some(view.seat)
        || view.decision_player.is_some_and(|p| p != view.seat)
    {
        return None;
    }
    match pending {
        Pending::Priority { legal, .. } if legal.can_pass => {
            item(view, view.top_of_stack()?, can_respond(view, legal))
        }
        Pending::YesNo {
            source: Some(ability),
            prompt,
            ..
        } if prompt.automatable() && *prompt == YesNoPrompt::MayDo => Some(Question::May {
            own_turn: view.is_active(view.seat),
            ability: *ability,
        }),
        _ => None,
    }
}

#[derive(Default, Serialize)]
pub(super) struct Evidence {
    seeds: BTreeSet<u64>,
    pass: usize,
    yes: usize,
    no: usize,
    act: usize,
}

#[derive(Default)]
pub(super) struct Policy(pub BTreeMap<Question, Evidence>);

impl Policy {
    pub fn teach(&mut self, seed: u64, key: Question, action: &PlayerAction) {
        let row = self.0.entry(key).or_default();
        row.seeds.insert(seed);
        match action {
            PlayerAction::PassPriority => row.pass += 1,
            PlayerAction::YesNo(true) => row.yes += 1,
            PlayerAction::YesNo(false) => row.no += 1,
            _ => row.act += 1,
        }
    }

    // A mirror or one long chain cannot, by itself, earn an order.
    pub fn predict(&self, key: Question) -> Option<PlayerAction> {
        let row = self.0.get(&key)?;
        if row.seeds.len() < 2 || row.act != 0 {
            return None;
        }
        match key {
            Question::Stack { .. } if row.pass >= 4 => Some(PlayerAction::PassPriority),
            Question::May { .. } if row.yes >= 4 && row.no == 0 => Some(PlayerAction::YesNo(true)),
            Question::May { .. } if row.no >= 4 && row.yes == 0 => Some(PlayerAction::YesNo(false)),
            _ => None,
        }
    }

    pub fn plan(&self, view: &PlayerView, legal: &LegalActions) -> Option<Plan> {
        let response = can_respond(view, legal);
        Plan::new(view.stack.iter().map(|o| o.id), |index| {
            item(view, &view.stack[index], response).and_then(|key| self.predict(key))
                == Some(PlayerAction::PassPriority)
        })
    }
}

/// Bottom first. A mark is the first object the seat wants to think
/// about, so the object at the mark is never yielded to.
pub(super) struct Plan {
    remaining: Vec<ObjectId>,
    pub mark: Option<ObjectId>,
}

impl Plan {
    fn new(ids: impl Iterator<Item = ObjectId>, pass: impl Fn(usize) -> bool) -> Option<Self> {
        let remaining: Vec<_> = ids.collect();
        let top = remaining.len().checked_sub(1)?;
        if !pass(top) {
            return None;
        }
        let mark = (0..top).rev().find(|&i| !pass(i)).map(|i| remaining[i]);
        Some(Self { remaining, mark })
    }

    /// Also watch other seats' frames. A new response, a replacement at
    /// equal depth, the mark, and its disappearance all return control.
    pub fn advance(&mut self, ids: impl ExactSizeIterator<Item = ObjectId>) -> bool {
        let length = ids.len();
        if length == 0 || length > self.remaining.len() {
            return false;
        }
        self.remaining.truncate(length);
        self.remaining.iter().copied().eq(ids)
            && self
                .mark
                .is_none_or(|id| self.remaining.contains(&id) && self.remaining.last() != Some(&id))
    }
}

#[cfg(test)]
mod tests;
