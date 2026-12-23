//! Shadow inputs for observations and neural decisions. Never pass the evaluator's
//! session, game state, opponent deck or shuffle seed to the projection.

use super::exposure::{self, Sighting};
use crate::design::plan::Plan;
use baylee_view::{CardIdentity, ObjectStatus, PlayerView, PublicObject};
use serde::Serialize;

#[cfg(any(feature = "onnx", test))]
mod alignment;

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

fn own_card(view: &PlayerView, obj: &PublicObject) -> Option<CardIdentity> {
    if obj.owner != view.seat
        || obj.controller != view.seat
        || obj.token.is_some()
        || obj.status.contains(ObjectStatus::TOKEN)
    {
        return None;
    }
    obj.card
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
            .map(|obj| plan.features(own_card(view, obj)?.index))
            .collect();
        Self {
            turn: view.turn,
            hand,
            battlefield,
        }
    }
}

#[derive(Serialize)]
struct EntityFrame {
    turn: u32,
    entities: Vec<Option<[f32; 4]>>,
}

/// Keep bounded evidence per game even for long episodes. Repeated views
/// count as observations, not independent samples or decision labels.
#[derive(Default, Serialize)]
pub(super) struct Coverage {
    observations: u32,
    with_hand_spell: u32,
    with_battlefield_spell: u32,
    first_match: Option<Inputs>,
    neural_decisions: u32,
    with_entity_input: u32,
    first_entity_match: Option<EntityFrame>,
}

impl Coverage {
    #[cfg(any(feature = "onnx", test))]
    pub(super) fn note_decision(
        &mut self,
        plan: &Plan,
        view: &PlayerView,
        state: &baylee_train::features4::EncodedState4,
    ) {
        self.neural_decisions += 1;
        let frame = alignment::project(plan, view, state);
        if frame.entities.iter().any(Option::is_some) {
            self.with_entity_input += 1;
            self.first_entity_match.get_or_insert(frame);
        }
    }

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
    use baylee_core::ids::{ObjectId, PlayerId};
    use baylee_core::preset::{AIProfile, SeatController};
    use baylee_gamehost::Session;
    use baylee_train::features4::{EncodedState4, encode_state4};
    use baylee_train::features11::encode_state11;
    use std::collections::BTreeSet;

    fn bear_mirror() -> (Plan, Session) {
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
        (plan, Session::new(&preset).unwrap())
    }

    #[test]
    fn only_our_visible_spells_get_features_even_in_a_mirror() {
        let (plan, mut session) = bear_mirror();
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

    #[test]
    fn hand_follows_object_ids_and_empty_input_has_one_masked_row() {
        let (plan, session) = bear_mirror();
        let mut view = session.observe_view(PlayerId::new(0));
        let mut coverage = Coverage::default();
        let empty = EncodedState4::default();
        coverage.note_decision(&plan, &view, &empty);
        assert!(coverage.first_entity_match.is_none());
        assert_eq!(
            alignment::project(&plan, &view, &empty).entities,
            vec![None]
        );
        let state = encode_state4(&view, None, None, &[]);
        view.hand.reverse();
        coverage.note_decision(&plan, &view, &state);
        assert_eq!(coverage.neural_decisions, 2);
        assert_eq!(coverage.with_entity_input, 1);
        let rows = coverage.first_entity_match.unwrap().entities;
        assert_eq!(rows.len(), state.entity_feat.len());
        for card in &view.hand {
            let i = state.find_entity(card.id).unwrap();
            assert_eq!(rows[i].is_some(), card.card.index == GRIZZLY_BEARS);
        }
    }

    #[test]
    fn e11_has_one_row_for_the_whole_group_or_none_if_ambiguous() {
        let (plan, mut session) = bear_mirror();
        let me = PlayerId::new(0);
        for _ in 0..500 {
            let mut view = session.observe_view(me);
            let Some(bear) = view
                .battlefield
                .iter()
                .find(|o| o.owner == me && o.card.is_some_and(|c| c.index == GRIZZLY_BEARS))
                .cloned()
            else {
                session.pump_at_most(1);
                continue;
            };
            let a = ObjectId::new(90_001, 0);
            let b = ObjectId::new(90_002, 0);
            view.battlefield = vec![
                PublicObject {
                    id: a,
                    ..bear.clone()
                },
                PublicObject { id: b, ..bear },
            ];
            let mut state = encode_state11(&view, None, None, &[]);
            let i = state.find_entity(a).unwrap();
            assert_eq!(state.find_entity(b), Some(i));
            let frame = alignment::project(&plan, &view, &state);
            assert_eq!(frame.entities.len(), state.entity_feat.len());
            assert!(frame.entities[i].is_some());
            view.battlefield[1].owner = PlayerId::new(1);
            assert!(alignment::project(&plan, &view, &state).entities[i].is_none());
            view.battlefield[1].owner = me;
            state.entity_card_ids[i] = FOREST.get();
            assert!(alignment::project(&plan, &view, &state).entities[i].is_none());
            return;
        }
        panic!("no bear entered the battlefield");
    }
}
