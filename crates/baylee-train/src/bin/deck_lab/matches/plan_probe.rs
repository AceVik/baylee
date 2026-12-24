//! Shadow inputs for observations and neural decisions. Never pass the evaluator's
//! session, game state, opponent deck or shuffle seed to the projection.

use super::exposure::{self, Sighting};
use crate::design::plan::Plan;
use baylee_cards::decks::LoadedDeck;
use baylee_view::{CardIdentity, ObjectStatus, PlayerView, PublicObject};
use serde::Serialize;

#[cfg(any(feature = "onnx", test))]
mod alignment;
#[cfg(all(test, feature = "onnx"))]
mod frozen;
#[cfg(feature = "onnx")]
pub(super) use alignment::project;
#[cfg(any(feature = "onnx", test))]
pub(super) mod trace;

pub(crate) struct Plans {
    pub trace: Option<(std::path::PathBuf, crate::ProbeMode)>,
    pub base: Plan,
    pub challenger: Plan,
    pub control: Option<Plan>,
}

impl Plans {
    pub(super) fn check_registrations(
        &self,
        base: &LoadedDeck,
        challenger: &LoadedDeck,
        control: Option<&LoadedDeck>,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.base.matches_registration(base),
            "base plan differs from registration"
        );
        anyhow::ensure!(
            self.challenger.matches_registration(challenger),
            "challenger plan differs from registration"
        );
        match (&self.control, control) {
            (None, None) => Ok(()),
            (Some(plan), Some(deck)) if plan.matches_registration(deck) => Ok(()),
            _ => anyhow::bail!("control list and plan disagree"),
        }
    }

    pub(crate) fn report(&self) -> serde_json::Value {
        serde_json::json!({
            "affects_policy":false,"base":self.base.report(),"challenger":self.challenger.report(),
            "control":self.control.as_ref().map(Plan::report),
            "trace_requested":self.trace.is_some(),
        })
    }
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
pub(super) struct EntityFrame {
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
    pub neural_decisions: u32,
    with_entity_input: u32,
    first_entity_match: Option<EntityFrame>,
    #[cfg(feature = "onnx")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace: Option<trace::Receipt>,
}

impl Coverage {
    #[cfg(any(feature = "onnx", test))]
    pub(super) fn note_decision(&mut self, frame: EntityFrame) {
        self.neural_decisions += 1;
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
    #[cfg(test)]
    pub(super) record_house: bool,
    #[cfg(feature = "onnx")]
    pub trace: Option<trace::Writer>,
}

impl<'a> Observations<'a> {
    pub fn new(names: &[Sighting], plan: Option<&'a Plan>) -> Self {
        Self {
            #[cfg(test)]
            record_house: false,
            #[cfg(feature = "onnx")]
            trace: None,
            names: names.to_vec(),
            probe: plan.map(|p| (p, Coverage::default())),
        }
    }

    pub fn active(&self) -> bool {
        !self.names.is_empty() || self.probe.is_some()
    }

    pub fn deal(
        &self,
        preset: &baylee_core::preset::GamePreset,
    ) -> Option<baylee_gamehost::Session> {
        #[cfg(test)]
        if self.record_house {
            return baylee_gamehost::Session::new_recorded(preset, baylee_build::short());
        }
        #[cfg(feature = "onnx")]
        if self.trace.is_some() {
            return baylee_gamehost::Session::new_recorded(preset, baylee_build::short());
        }
        baylee_gamehost::Session::new(preset)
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

    pub(super) fn bear_preset() -> (Plan, baylee_core::preset::GamePreset) {
        opening_preset(&["24 Forest".into(), "36 Grizzly Bears".into()])
    }

    pub(super) fn opening_preset(main: &[String]) -> (Plan, baylee_core::preset::GamePreset) {
        let deck = registration("standard", main, &[], &[]).unwrap().deck;
        let mut preset = preset_for(17, &deck, &deck);
        for seat in &mut preset.seats {
            seat.controller = SeatController::Ai(AIProfile::EXPERT);
        }
        (opening_plan(&deck), preset)
    }

    pub(super) fn opening_plan(deck: &baylee_cards::decks::LoadedDeck) -> Plan {
        let facts = test_facts();
        let ids = deck.main.iter().map(|c| c.index).collect::<BTreeSet<_>>();
        let pool = Pool::from_cards(ids, &BTreeSet::new());
        let d = Designer {
            checker: &Checker::new(&facts),
            format: Format::Standard,
            now: &facts.fetched,
            model: &Model::default(),
            pool: &pool,
            cards: pool.entries.iter().map(|e| (e.card, &e.profile)).collect(),
        };
        Plan::build(
            &d,
            &List {
                name: "Bears".into(),
                main: deck.main.iter().map(|c| c.index).collect(),
                leaders: vec![],
            },
        )
    }

    fn bear_mirror() -> (Plan, Session) {
        let (plan, preset) = bear_preset();
        (plan, Session::new(&preset).unwrap())
    }

    #[test]
    fn refuses_swapped_plans_before_loading_a_pilot() {
        let deck = |forests, bears| {
            let rows = [
                format!("{forests} Forest"),
                format!("{bears} Grizzly Bears"),
            ];
            let (plan, _) = opening_preset(&rows);
            (
                plan,
                registration("standard", &rows, &[], &[]).unwrap().deck,
            )
        };
        let (base, a) = deck(24, 36);
        let (challenger, b) = deck(23, 37);
        let (control, c) = deck(25, 35);
        let plans = Plans {
            trace: None,
            base,
            challenger,
            control: Some(control),
        };
        assert!(plans.check_registrations(&a, &b, Some(&c)).is_ok());
        assert!(plans.check_registrations(&b, &a, Some(&c)).is_err());
        assert!(plans.check_registrations(&a, &c, Some(&b)).is_err());
        assert!(plans.check_registrations(&a, &b, Some(&a)).is_err());
        assert!(plans.check_registrations(&a, &b, None).is_err());
    }

    #[test]
    fn changing_the_unseen_hand_preserves_the_full_decision_input() -> anyhow::Result<()> {
        use baylee_train::features11::encode_candidates11;
        let (plan, mut preset) = bear_preset();
        let original = Session::new(&preset).unwrap();
        let me = [PlayerId::new(0), PlayerId::new(1)]
            .into_iter()
            .find(|&seat| original.view_for_with_announcement_context(seat).is_some())
            .expect("an opening decision");
        let other = PlayerId::new(1 - me.get());
        let hidden_hand = |s: &Session| {
            s.observe_view(other)
                .hand
                .iter()
                .map(|card| card.card.index)
                .collect::<Vec<_>>()
        };
        let inputs = |s: &Session| -> anyhow::Result<_> {
            let (pending, view) = s.view_for_with_announcement_context(me).unwrap();
            let state = encode_state11(&view, Some(&pending), None, &[None, None]);
            let menu = encode_candidates11(&state, &view, &pending);
            let frame = alignment::project(&plan, &view, &state);
            assert!(frame.entities.iter().any(Option::is_some));
            trace::fingerprint(&(pending, state, menu, frame, Inputs::project(&plan, &view)))
        };
        let before = inputs(&original)?;
        let mut changed = 0;
        for _ in 0..12 {
            preset.seats[usize::from(other.get())].deck.rotate_left(5);
            let variant = Session::new(&preset).unwrap();
            if hidden_hand(&variant) != hidden_hand(&original) {
                changed += 1;
                assert_eq!(before, inputs(&variant)?);
            }
        }
        assert!(changed > 0, "test must change the opponent's hidden hand");
        Ok(())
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
        coverage.note_decision(alignment::project(&plan, &view, &empty));
        assert!(coverage.first_entity_match.is_none());
        assert_eq!(
            alignment::project(&plan, &view, &empty).entities,
            vec![None]
        );
        let state = encode_state4(&view, None, None, &[]);
        view.hand.reverse();
        coverage.note_decision(alignment::project(&plan, &view, &state));
        assert_eq!(coverage.neural_decisions, 2);
        assert_eq!(coverage.with_entity_input, 1);
        let rows = coverage.first_entity_match.unwrap().entities;
        assert_eq!(rows.len(), state.entity_feat.len());
        for card in &view.hand {
            let i = state.find_entity(card.id).unwrap();
            assert_eq!(rows[i].is_some(), card.card.index == GRIZZLY_BEARS);
        }
    }

    pub(super) fn finished_record() -> Vec<u8> {
        let (_, preset) = bear_preset();
        let mut session = Session::new_recorded(&preset, baylee_build::short()).unwrap();
        session.discard_frames();
        session.pump_at_most(5000);
        session.take_record()
    }

    #[test]
    fn exact_replay_requires_the_terminal_line() {
        let bytes = finished_record();
        assert!(trace::exact_record(&bytes).is_ok());
        let end = bytes[..bytes.len() - 1]
            .iter()
            .rposition(|b| *b == b'\n')
            .unwrap();
        assert!(trace::exact_record(&bytes[..=end]).is_err());
        assert!(trace::exact_record(&[]).is_err());
    }

    #[test]
    fn trace_binds_the_accepted_order_and_full_entity_axis() -> anyhow::Result<()> {
        use baylee_train::failure_terminal::sha;
        use baylee_train::features4::encode_candidates4;
        use std::fs;

        let (plan, session) = bear_mirror();
        let pending = session.pending();
        let view = session.observe_view(PlayerId::new(0));
        let mut state = encode_state4(&view, Some(pending), None, &[]);
        let menu = encode_candidates4(&state, &view, pending);
        let dir = tempfile::tempdir()?;
        let header = trace::Header {
            arm: "base",
            table: 0,
            seat: 0,
            format: "standard",
            rules_revision: 6,
            deck_digest: [4; 32],
            plan_sha256: trace::fingerprint(&plan.report())?,
            export_sha256: "example",
        };
        let mut writer = trace::Writer::open(dir.path(), &header, false)?;
        assert!(trace::Writer::open(dir.path(), &header, false).is_err());
        let frame = alignment::project(&plan, &view, &state);
        writer.record(2, &view, pending, &state, &menu, &frame)?;
        assert!(
            writer
                .record(2, &view, pending, &state, &menu, &frame)
                .is_err()
        );
        let first = trace::fingerprint(&state)?;
        state.entity_object_ids.swap(0, 1);
        assert_ne!(first, trace::fingerprint(&state)?);
        let second = alignment::project(&plan, &view, &state);
        writer.record(8, &view, pending, &state, &menu, &second)?;
        let record = finished_record();
        let receipt = serde_json::to_value(writer.finish(2, &record, &plan)?)?;
        assert_eq!(receipt["exact_record_sha256"], sha(&record));
        assert!(receipt.get("e11_cast_coverage").is_none());
        let data = fs::read_to_string(dir.path().join("plan-0-base-0.jsonl"))?;
        assert_eq!(receipt["sha256"], sha(data.as_bytes()));
        let lines: Vec<_> = data.lines().collect();
        assert_eq!(lines.len(), 3);
        let row: serde_json::Value = serde_json::from_str(lines[1])?;
        assert_eq!(row["encoded_state_sha256"], first);
        assert_eq!(row["ordinal"], 0);
        assert_eq!(row["decision_seq"], 2);
        assert_eq!(row["candidates_sha256"], trace::fingerprint(&menu)?);
        assert_eq!(row["frame"], serde_json::to_value(frame)?);
        let swapped = format!("{}\n{}\n{}\n", lines[0], lines[2], lines[1]);
        assert_ne!(receipt["sha256"], sha(swapped.as_bytes()));
        Ok(())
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
