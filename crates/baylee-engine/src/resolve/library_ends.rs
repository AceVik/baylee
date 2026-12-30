//! Each owner puts each of several permanents on either end of their
//! library. Owners choose in APNAP order and order their own piles in
//! private (CR 101.4, 401.4). No permanent moves during the choices.

use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

use super::{AwaitingOp, Resolution, ask_commander_replace, subjects, wave3_ops::RepeatStep};
use crate::choice::{ArrangePile, ArrangePlace, ArrangePrompt, Pending};
use crate::event::Cause;
use crate::object::ObjectKind;
use crate::state::GameState;
use crate::zone::{ZoneLocation, ZonePosition};

#[derive(Clone, Debug, Hash)]
pub struct Ends {
    remaining: Vec<(PlayerId, DamageSourceRef)>,
    ordered: Vec<(PlayerId, DamageSourceRef, bool)>,
    redirects: Vec<(ObjectId, bool)>,
}

pub(super) fn begin(
    state: &mut GameState,
    res: &mut Resolution,
    steps: &[RepeatStep],
) -> Option<Pending> {
    let mut remaining = Vec::new();
    for step in steps {
        if let RepeatStep::Remembered(card) = step
            && subjects::on_battlefield(state, card.reference)
            && let Some(obj) = state.object(card.reference.object)
            && !state.has_left(obj.owner)
        {
            remaining.push((obj.owner, card.reference));
        }
    }
    remaining.sort_by_key(|(owner, _)| state.apnap_distance(*owner));
    let moves: Vec<_> = remaining
        .iter()
        .map(|(owner, r)| (r.object, ZoneLocation::Library(*owner)))
        .collect();
    if let Some(question) = ask_commander_replace(state, res, &moves) {
        return Some(question);
    }
    let redirects = std::mem::take(&mut state.commander_redirect);
    let mut ordered = Vec::new();
    remaining.retain(|&(owner, r)| {
        if redirects.contains(&(r.object, true)) {
            ordered.push((owner, r, true));
            false
        } else {
            true
        }
    });
    Ends {
        remaining,
        ordered,
        redirects,
    }
    .advance(state, res)
}

impl Ends {
    pub(super) fn resume(
        mut self,
        state: &mut GameState,
        res: &mut Resolution,
        top: &[ObjectId],
        bottom: &[ObjectId],
    ) -> Option<Pending> {
        let owner = self.remaining.first()?.0;
        for (pile, on_top) in [(top, true), (bottom, false)] {
            for id in pile {
                if let Some(&(_, r)) = self
                    .remaining
                    .iter()
                    .find(|(p, r)| *p == owner && r.object == *id)
                {
                    self.ordered.push((owner, r, on_top));
                }
            }
        }
        self.remaining.retain(|(p, _)| *p != owner);
        self.advance(state, res)
    }

    fn advance(mut self, state: &mut GameState, res: &mut Resolution) -> Option<Pending> {
        self.remaining
            .retain(|&(p, r)| !state.has_left(p) && subjects::on_battlefield(state, r));
        if let Some(&(player, _)) = self.remaining.first() {
            let cards: Vec<_> = self
                .remaining
                .iter()
                .take_while(|(p, _)| *p == player)
                .map(|(_, r)| r.object)
                .collect();
            let count = u32::try_from(cards.len()).unwrap_or(u32::MAX);
            res.awaiting = Some(AwaitingOp::LibraryEnds(Box::new(self)));
            return Some(Pending::Arrange {
                player,
                cards,
                piles: vec![
                    ArrangePile::up_to(ArrangePlace::LibraryTop, count),
                    ArrangePile::up_to(ArrangePlace::LibraryBottom, count),
                ],
                prompt: ArrangePrompt::Order,
            });
        }
        state.commander_redirect = self.redirects;
        // The first listed top card is the last one put on top.
        for (player, r, top) in self
            .ordered
            .iter()
            .rev()
            .filter(|item| item.2)
            .chain(self.ordered.iter().filter(|item| !item.2))
            .copied()
        {
            if state.has_left(player) || !subjects::on_battlefield(state, r) {
                continue;
            }
            if let Some(object) = state.object_mut(r.object)
                && object.is_card()
            {
                object.kind = ObjectKind::Card;
            }
            let position = if top {
                ZonePosition::Top
            } else {
                ZonePosition::Bottom
            };
            let _ = state.move_object(
                r.object,
                ZoneLocation::Library(player),
                position,
                Cause::Effect,
            );
        }
        None
    }
}
