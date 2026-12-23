//! "Each player chooses any number of creatures they control with total power
//! 4 or less, then sacrifices all other creatures they control" (*Slaughter
//! the Strong*).
//!
//! The players choose in turn order, each knowing what was chosen before, and
//! everything nobody kept goes at one time (CR 101.4). Nothing moves between
//! the choices, as in [`super::keep_one_of_each`].

use baylee_cards_dsl::Filter;
use baylee_core::ids::ObjectId;

use super::keep_one_of_each::{self, Group};
use super::{AwaitingOp, HeldChoice, Resolution};
use crate::choice::{CardTotal, ChoicePrompt, Measure, Pending};
use crate::event::GameEvent;
use crate::state::GameState;

/// The players, those who have chosen first.
#[derive(Clone, Debug, Hash)]
pub struct Selection {
    groups: Vec<Group>,
    current: usize,
    at_most: i32,
}

impl Selection {
    /// What the players who have chosen are about to sacrifice (CR 101.4b).
    #[must_use]
    pub(crate) fn held_choices(&self, state: &GameState) -> Vec<HeldChoice> {
        keep_one_of_each::doomed(&self.groups[..self.current.min(self.groups.len())], state)
    }
}

pub(super) fn start(
    state: &mut GameState,
    res: &mut Resolution,
    filter: &'static Filter,
    at_most: i32,
) -> Option<Pending> {
    let groups = keep_one_of_each::groups(state, res, filter);
    ask(
        state,
        res,
        Selection {
            groups,
            current: 0,
            at_most,
        },
    )
}

pub(super) fn resume(
    state: &mut GameState,
    res: &mut Resolution,
    mut selection: Selection,
    chosen: &[ObjectId],
) -> Option<Pending> {
    let group = selection.groups.get_mut(selection.current)?;
    if !state.has_left(group.player) {
        group.kept = chosen.to_vec();
        if !group.kept.is_empty() {
            state.journal.record(GameEvent::CardsKept {
                player: group.player,
                cards: group.kept.clone(),
            });
        }
    }
    selection.current += 1;
    ask(state, res, selection)
}

/// The question to the next player who has any, or the sacrifice.
fn ask(state: &mut GameState, res: &mut Resolution, mut selection: Selection) -> Option<Pending> {
    while let Some(group) = selection.groups.get(selection.current) {
        if state.has_left(group.player) || group.cards.is_empty() {
            selection.current += 1;
            continue;
        }
        let power = |&id: &ObjectId| {
            let object = state.object(id);
            object.map_or(0, |o| i32::from(o.characteristics().power.unwrap_or(0)))
        };
        let pending = Pending::ChooseCards {
            player: group.player,
            options: group.cards.clone(),
            min: 0,
            max: u8::try_from(group.cards.len()).unwrap_or(u8::MAX),
            prompt: ChoicePrompt::KeepPermanents,
            total: Some(CardTotal {
                of: Measure::Power,
                weights: group.cards.iter().map(power).collect(),
                at_least: None,
                at_most: Some(selection.at_most),
            }),
        };
        res.awaiting = Some(AwaitingOp::KeepWithinPower(Box::new(selection)));
        return Some(pending);
    }
    keep_one_of_each::sacrifice_the_rest(state, res, selection.groups);
    None
}
