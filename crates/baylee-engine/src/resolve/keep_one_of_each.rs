//! Keep one controlled permanent per listed kind, then sacrifice the rest.
//!
//! Choices are public and happen in APNAP order. Nothing moves between those
//! choices and the single simultaneous sacrifice (Cataclysm).

use baylee_cards_dsl::Filter;
use baylee_core::ids::{ObjectId, PlayerId};

use super::{AwaitingOp, Resolution, players_of};
use crate::choice::{ChoicePrompt, Pending};
use crate::event::GameEvent;
use crate::state::GameState;
use crate::zone::Zone;

/// One player, what of theirs is kept or sacrificed, and what they keep.
#[derive(Clone, Debug, Hash)]
pub(super) struct Group {
    pub(super) player: PlayerId,
    pub(super) cards: Vec<ObjectId>,
    pub(super) kept: Vec<ObjectId>,
}

/// Every player and the permanents of theirs that match, in turn order.
pub(super) fn groups(state: &GameState, res: &Resolution, rest: &Filter) -> Vec<Group> {
    let mut players = players_of(
        baylee_cards_dsl::PlayerRel::EachPlayer,
        state,
        res.controller,
        res,
    );
    players.sort_by_key(|player| state.apnap_distance(*player));
    players
        .into_iter()
        .map(|player| Group {
            player,
            cards: crate::eval::controlled_matching_with_context(
                state,
                player,
                rest,
                res.controller,
                res.rule_context(),
            ),
            kept: Vec::new(),
        })
        .collect()
}

/// What the players of `done`, who have chosen, are about to sacrifice (CR
/// 101.4b).
pub(super) fn doomed(done: &[Group], state: &GameState) -> Vec<super::HeldChoice> {
    done.iter()
        .filter(|group| !state.has_left(group.player))
        .flat_map(|group| {
            group.cards.iter().filter_map(move |&card| {
                let doomed = !group.kept.contains(&card)
                    && state.object(card).is_some_and(|object| {
                        object.zone == Zone::Battlefield
                            && object.controller == group.player
                            && !object.status.contains(crate::object::Status::PHASED_OUT)
                    });
                doomed.then_some(super::HeldChoice {
                    player: group.player,
                    object: Some(card),
                    action: crate::event::ChosenAction::Sacrifice,
                })
            })
        })
        .collect()
}

/// A suspended set of per-kind choices. Every selected object remains in place.
#[derive(Clone, Debug, Hash)]
pub struct Selection {
    filters: &'static [&'static Filter],
    groups: Vec<Group>,
    current: usize,
    category: usize,
}

impl Selection {
    /// Permanents already slated for simultaneous sacrifice by earlier APNAP
    /// players who have finished choosing what they keep (CR 101.4b).
    #[must_use]
    pub(crate) fn held_choices(&self, state: &GameState) -> Vec<super::HeldChoice> {
        doomed(&self.groups[..self.current.min(self.groups.len())], state)
    }
}

pub(super) fn start(
    state: &mut GameState,
    res: &mut Resolution,
    filters: &'static [&'static Filter],
    rest: &'static Filter,
) -> Option<Pending> {
    if filters.is_empty() {
        return None;
    }
    let groups = groups(state, res, rest);
    advance(
        state,
        res,
        Selection {
            filters,
            groups,
            current: 0,
            category: 0,
        },
    )
}

pub(super) fn resume(
    state: &mut GameState,
    res: &mut Resolution,
    mut selection: Selection,
    chosen: &[ObjectId],
) -> Option<Pending> {
    let group = selection.groups.get(selection.current)?;
    if state.has_left(group.player) {
        selection.current += 1;
        selection.category = 0;
        return advance(state, res, selection);
    }

    // An empty answer is how the departure path declines the old question.
    // It must not choose an arbitrary permanent on the player's behalf.
    if chosen.len() == 1
        && options(state, res, &selection).contains(&chosen[0])
        && let Some(group) = selection.groups.get_mut(selection.current)
        && !group.kept.contains(&chosen[0])
    {
        group.kept.push(chosen[0]);
    }
    selection.category += 1;
    advance(state, res, selection)
}

fn options(state: &GameState, res: &Resolution, selection: &Selection) -> Vec<ObjectId> {
    let Some(group) = selection.groups.get(selection.current) else {
        return Vec::new();
    };
    let Some(filter) = selection.filters.get(selection.category) else {
        return Vec::new();
    };
    group
        .cards
        .iter()
        .copied()
        .filter(|&card| {
            state.object(card).is_some_and(|object| {
                object.zone == Zone::Battlefield
                    && object.controller == group.player
                    && !object.status.contains(crate::object::Status::PHASED_OUT)
                    && crate::eval::matches_with_context(
                        filter,
                        state,
                        object,
                        res.controller,
                        res.rule_context(),
                    )
            })
        })
        .collect()
}

fn advance(
    state: &mut GameState,
    res: &mut Resolution,
    mut selection: Selection,
) -> Option<Pending> {
    while selection.current < selection.groups.len() {
        let player = selection.groups[selection.current].player;
        if state.has_left(player) {
            selection.current += 1;
            selection.category = 0;
            continue;
        }
        if selection.category < selection.filters.len() {
            let options = options(state, res, &selection);
            match options.len() {
                0 => selection.category += 1,
                1 => {
                    let kept = options[0];
                    let group = &mut selection.groups[selection.current];
                    if !group.kept.contains(&kept) {
                        group.kept.push(kept);
                    }
                    selection.category += 1;
                }
                _ => {
                    let pending = Pending::ChooseCards {
                        player,
                        options,
                        min: 1,
                        max: 1,
                        prompt: ChoicePrompt::KeepPermanents,
                        total: None,
                    };
                    res.awaiting = Some(AwaitingOp::KeepOneOfEach(Box::new(selection)));
                    return Some(pending);
                }
            }
            continue;
        }

        let group = &selection.groups[selection.current];
        if !group.kept.is_empty() {
            state.journal.record(GameEvent::CardsKept {
                player,
                cards: group.kept.clone(),
            });
        }
        selection.current += 1;
        selection.category = 0;
    }

    sacrifice_the_rest(state, res, selection.groups);
    None
}

/// Everything nobody kept, at one time.
pub(super) fn sacrifice_the_rest(state: &mut GameState, res: &mut Resolution, groups: Vec<Group>) {
    // Departures can end continuous control changes. Sacrifice only objects
    // still controlled by the player whose original group contains them.
    let current: &GameState = state;
    let victims: Vec<_> = groups
        .into_iter()
        .filter(|group| !current.has_left(group.player))
        .flat_map(|group| {
            group.cards.into_iter().filter(move |card| {
                !group.kept.contains(card)
                    && current.object(*card).is_some_and(|object| {
                        object.zone == Zone::Battlefield
                            && object.controller == group.player
                            && !object.status.contains(crate::object::Status::PHASED_OUT)
                    })
            })
        })
        .collect();
    let _ = super::sacrifice_in_resolution(state, res, &victims, Some(res.controller));
}
