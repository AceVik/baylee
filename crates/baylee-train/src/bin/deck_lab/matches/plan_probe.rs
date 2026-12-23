//! Shadow inputs at the pilot's observation clock. Never pass the evaluator's
//! session, game state, opponent deck or shuffle seed to the projection.

use super::exposure::{self, Sighting};
use crate::design::plan::Plan;
use baylee_view::PlayerView;
use serde::Serialize;

pub(crate) struct Plans {
    pub base: Plan,
    pub challenger: Plan,
    pub control: Option<Plan>,
}

/// One optional vector per view slot. A missing entry is a mask, distinct
/// from a known spell whose four features happen to be zero.
#[derive(Serialize)]
struct Inputs {
    turn: u32,
    hand: Vec<Option<[f32; 4]>>,
    battlefield: Vec<Option<[f32; 4]>>,
}

impl Inputs {
    fn project(plan: &Plan, view: &PlayerView) -> Self {
        let hand = view
            .hand
            .iter()
            .map(|c| plan.features(c.card.index))
            .collect();
        let battlefield = view
            .battlefield
            .iter()
            .map(|obj| {
                if obj.owner != view.seat || obj.controller != view.seat {
                    return None;
                }
                plan.features(obj.card?.index)
            })
            .collect();
        Self {
            turn: view.turn,
            hand,
            battlefield,
        }
    }
}

/// Keep bounded evidence per game even for long episodes. Repeated views
/// count as observations, not independent samples or decision labels.
#[derive(Default, Serialize)]
pub(super) struct Coverage {
    observations: u32,
    with_hand_spell: u32,
    with_battlefield_spell: u32,
    first_match: Option<Inputs>,
}

impl Coverage {
    fn note(&mut self, frame: Inputs) {
        self.observations += 1;
        let hand = frame.hand.iter().any(Option::is_some);
        let board = frame.battlefield.iter().any(Option::is_some);
        self.with_hand_spell += u32::from(hand);
        self.with_battlefield_spell += u32::from(board);
        if hand || board {
            self.first_match.get_or_insert(frame);
        }
    }
}

pub(super) struct Observations<'a> {
    pub names: Vec<Sighting>,
    pub probe: Option<(&'a Plan, Coverage)>,
}

impl<'a> Observations<'a> {
    pub fn new(names: &[Sighting], plan: Option<&'a Plan>) -> Self {
        Self {
            names: names.to_vec(),
            probe: plan.map(|p| (p, Coverage::default())),
        }
    }

    pub fn active(&self) -> bool {
        !self.names.is_empty() || self.probe.is_some()
    }

    pub fn note(&mut self, view: &PlayerView) {
        exposure::note(&mut self.names, view);
        if let Some((plan, coverage)) = &mut self.probe {
            coverage.note(Inputs::project(plan, view));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Checker, Designer, Format, List, Pool, synergy::Model, tests::test_facts};
    use baylee_cards::{decks::preset_for, ranked::registration};
    use baylee_core::generated::index::{FOREST, GRIZZLY_BEARS};
    use baylee_core::ids::PlayerId;
    use baylee_core::preset::{AIProfile, SeatController};
    use baylee_gamehost::Session;
    use std::collections::BTreeSet;

    #[test]
    fn only_our_visible_spells_get_features_even_in_a_mirror() {
        let deck = registration(
            "standard",
            &["24 Forest".into(), "36 Grizzly Bears".into()],
            &[],
            &[],
        )
        .unwrap()
        .deck;
        let facts = test_facts();
        let pool = Pool::from_cards([GRIZZLY_BEARS, FOREST], &BTreeSet::new());
        let d = Designer {
            checker: &Checker::new(&facts),
            format: Format::Standard,
            now: &facts.fetched,
            model: &Model::default(),
            pool: &pool,
            cards: pool.entries.iter().map(|e| (e.card, &e.profile)).collect(),
        };
        let plan = Plan::build(
            &d,
            &List {
                name: "Bears".into(),
                main: deck.main.iter().map(|c| c.index).collect(),
                leaders: vec![],
            },
        );
        let mut preset = preset_for(17, &deck, &deck);
        for seat in &mut preset.seats {
            seat.controller = SeatController::Ai(AIProfile::EXPERT);
        }
        let mut session = Session::new(&preset).unwrap();
        let me = PlayerId::new(0);
        let mut coverage = Coverage::default();
        for _ in 0..500 {
            let mut view = session.observe_view(me);
            let frame = Inputs::project(&plan, &view);
            for (slot, card) in frame.hand.iter().zip(&view.hand) {
                assert_eq!(slot.is_some(), card.card.index == GRIZZLY_BEARS);
            }
            coverage.note(frame);
            if let Some(i) = view
                .battlefield
                .iter()
                .position(|o| o.owner == me && o.card.is_some_and(|c| c.index == GRIZZLY_BEARS))
            {
                assert!(coverage.with_hand_spell > 0 && coverage.with_battlefield_spell > 0);
                assert!(Inputs::project(&plan, &view).battlefield[i].is_some());
                view.battlefield[i].owner = PlayerId::new(1);
                assert!(Inputs::project(&plan, &view).battlefield[i].is_none());
                view.battlefield[i].owner = me;
                view.battlefield[i].controller = PlayerId::new(1);
                assert!(Inputs::project(&plan, &view).battlefield[i].is_none());
                view.battlefield[i].controller = me;
                view.battlefield[i].card = None;
                assert!(Inputs::project(&plan, &view).battlefield[i].is_none());
                return;
            }
            session.pump_at_most(1);
        }
        panic!("no bear entered the battlefield");
    }
}
