//! Independent policy instances and RNG streams for the bounded 1v1 collector.
use super::collector::Contract;
use super::{
    CatalogRead4, CoverageMatrix4, EvaluationPlayer, ModelFormat, Pending, PolicyMode4, SharedNets,
    load_player,
};
use anyhow::{Context as _, ensure};
use baylee_core::preset::GamePreset;
use baylee_train::features4::PendingKind4;
use baylee_train::netplay4::{Answer4, FallbackDiagnostic4};
use baylee_view::PlayerView;
use std::path::Path;

pub(super) struct SeatPlayers {
    learner: Box<dyn EvaluationPlayer>,
    opponent: Option<Box<dyn EvaluationPlayer>>,
    focal: usize,
    teams: Vec<Option<u8>>,
    last_was_learner: bool,
    search_opponent: bool,
    mirror_tactics: bool,
    coverage: CoverageMatrix4,
    /// `--distill-labels`: both seats' steps in the order the table took them.
    distill_steps: Option<Vec<baylee_train::netplay4::distill::DistillStep4>>,
}

impl SeatPlayers {
    pub fn load(
        path: &Path,
        contract: &Contract,
        mode: PolicyMode4,
        shared: &SharedNets,
        catalog: CatalogRead4,
    ) -> anyhow::Result<Self> {
        let learner = load_player(
            path,
            ModelFormat::Net(catalog),
            contract.depth,
            contract.temperature,
            mode,
            contract.learner_identity.as_ref(),
            shared.learner.as_ref(),
        )?;
        let mut opponent = contract
            .opponent_path
            .as_deref()
            .map(|path| {
                load_player(
                    path,
                    if contract.opponent_legacy_v3 {
                        ModelFormat::LegacyV3
                    } else {
                        ModelFormat::Net(catalog.policy.into())
                    },
                    contract.depth,
                    contract.temperature,
                    contract.opponent_mode.unwrap_or(mode),
                    contract.opponent_identity.as_ref(),
                    shared.opponent.as_ref(),
                )
            })
            .transpose()?;
        if let Some(rules) = &contract.opponent_tactics_rules {
            let rules = baylee_train::netplay4::TacticRules4::parse(rules)?;
            ensure!(
                opponent
                    .as_mut()
                    .is_some_and(|opponent| opponent.set_tactic_rules(rules)),
                "opponent did not accept its tactics rules"
            );
        }
        Ok(Self {
            learner,
            opponent,
            focal: 0,
            teams: vec![None, None],
            last_was_learner: true,
            search_opponent: contract.opponent_role == super::collector::OpponentRole::SelfPlay,
            mirror_tactics: contract.mirror_tactics,
            coverage: CoverageMatrix4::default(),
            distill_steps: None,
        })
    }

    /// Seats `player` under test in place of the loaded net (`--random-policy`).
    pub fn replace_learner(&mut self, player: Box<dyn EvaluationPlayer>) {
        self.learner = player;
    }

    fn is_learner_seat(&self, seat: usize) -> bool {
        super::is_net_seat(seat, self.focal, &self.teams)
    }

    fn player(&self, seat: usize) -> Option<&dyn EvaluationPlayer> {
        if self.is_learner_seat(seat) {
            Some(self.learner.as_ref())
        } else {
            self.opponent.as_deref()
        }
    }

    fn player_mut(&mut self, seat: usize) -> Option<&mut (dyn EvaluationPlayer + 'static)> {
        if self.is_learner_seat(seat) {
            Some(self.learner.as_mut())
        } else {
            self.opponent.as_deref_mut()
        }
    }
}

impl EvaluationPlayer for SeatPlayers {
    fn configure_seats(&mut self, focal: usize, teams: &[Option<u8>]) -> anyhow::Result<()> {
        let valid_1v1 = teams.len() == 2 && teams.iter().all(Option::is_none) && focal < 2;
        let valid_multi_selfplay = self.search_opponent
            && (2..=8).contains(&teams.len())
            && focal < teams.len()
            && (teams.iter().all(Option::is_none)
                || (teams.iter().all(Option::is_some) && teams.iter().any(|&t| t != teams[focal])));
        ensure!(
            valid_1v1 || valid_multi_selfplay,
            "seat collector requires 1v1 or valid multi-seat self-play teams"
        );
        self.focal = focal;
        self.teams = teams.to_vec();
        Ok(())
    }
    fn controls_seat(&self, seat: usize, _focal: usize, _teams: &[Option<u8>]) -> bool {
        self.is_learner_seat(seat) || self.opponent.is_some()
    }
    fn reseed(&mut self, seed: u64) {
        self.learner
            .reseed(seed ^ ((self.focal as u64 + 1).wrapping_mul(0xd6e8_feb8_6659_fd93)));
        let opp_seat = (0..self.teams.len().max(2))
            .find(|&s| !self.is_learner_seat(s))
            .unwrap_or(1usize.saturating_sub(self.focal));
        if let Some(opponent) = &mut self.opponent {
            opponent.reseed(seed ^ ((opp_seat as u64 + 1).wrapping_mul(0xd6e8_feb8_6659_fd93)));
        }
    }
    fn init_game(&mut self, preset: &GamePreset) {
        self.learner.init_game(preset);
        if let Some(opponent) = &mut self.opponent {
            opponent.init_game(preset);
        }
    }
    fn uses_context(&self) -> bool {
        self.learner.uses_context()
    }
    fn set_choice_guard(&mut self, guard: &baylee_train::netplay4::ChoiceGuard4) -> bool {
        let ok = self.learner.set_choice_guard(guard);
        if self.search_opponent
            && let Some(opponent) = &mut self.opponent
        {
            opponent.set_choice_guard(guard);
        }
        ok
    }
    fn take_choice_guard_fired(&mut self) -> Vec<u64> {
        self.learner.take_choice_guard_fired()
    }
    fn set_adaptive_thinking(
        &mut self,
        adaptive: baylee_train::netplay4::AdaptiveThinking4,
    ) -> anyhow::Result<bool> {
        // Only the seat under test thinks again; its opponents play as given.
        self.learner.set_adaptive_thinking(adaptive)
    }
    fn take_thinking_use(&mut self) -> baylee_train::netplay4::ThinkingUse4 {
        self.learner.take_thinking_use()
    }
    fn set_grouped_decode(&mut self) -> bool {
        // Only the seat under test decodes by group; its opponents play as given.
        self.learner.set_grouped_decode()
    }
    fn take_grouped_use(&mut self) -> baylee_train::netplay4::GroupedUse4 {
        self.learner.take_grouped_use()
    }
    fn set_tactic_rules(&mut self, rules: baylee_train::netplay4::TacticRules4) -> bool {
        let ok = self.learner.set_tactic_rules(rules);
        if (self.search_opponent || self.mirror_tactics)
            && let Some(opponent) = &mut self.opponent
        {
            opponent.set_tactic_rules(rules);
        }
        ok
    }
    fn take_tactic_rules_fired(&mut self) -> Vec<(&'static str, u64)> {
        self.learner.take_tactic_rules_fired()
    }
    /// The seat under test's tactician; a self-play copy gets its own, so an
    /// imitating collection keeps both seats' windows.
    fn set_tactician(&mut self, tactician: baylee_train::netplay4::tactician::Tactician4) -> bool {
        if self.search_opponent
            && let Some(opponent) = &mut self.opponent
        {
            opponent.set_tactician(tactician.clone());
        }
        self.learner.set_tactician(tactician)
    }
    fn take_tactician_records(
        &mut self,
    ) -> Vec<baylee_train::netplay4::tactician::TacticianRecord4> {
        let mut records = self.learner.take_tactician_records();
        if let Some(opponent) = &mut self.opponent {
            records.extend(opponent.take_tactician_records());
        }
        records
    }
    /// The seat under test labels its answers; a self-play copy labels its
    /// own, and the steps of both seats are kept here in the table's order.
    fn set_distill(&mut self, distill: &baylee_train::netplay4::distill::Distill4) -> bool {
        if self.search_opponent
            && let Some(opponent) = &mut self.opponent
        {
            opponent.set_distill(distill);
        }
        let ok = self.learner.set_distill(distill);
        if ok {
            self.distill_steps = Some(Vec::new());
        }
        ok
    }
    fn distill_step(&mut self, seat: u8, decision_seq: u64, record_offset: usize, answered: bool) {
        let label = self
            .player_mut(usize::from(seat))
            .and_then(EvaluationPlayer::take_distill_label)
            .filter(|_| answered);
        if let Some(steps) = &mut self.distill_steps {
            steps.push(baylee_train::netplay4::distill::DistillStep4 {
                seat,
                decision_seq,
                record_byte_offset: record_offset,
                label,
            });
        }
    }
    fn take_distill_steps(&mut self) -> Option<Vec<baylee_train::netplay4::distill::DistillStep4>> {
        self.distill_steps.as_mut().map(std::mem::take)
    }
    fn give_distill_answer(
        &mut self,
        seat: u8,
        answer: baylee_engine::choice::PlayerAction,
    ) -> bool {
        self.player_mut(usize::from(seat))
            .is_some_and(|player| player.give_distill_answer(seat, answer))
    }
    fn distill_net_action(&self, seat: u8) -> Option<baylee_engine::choice::PlayerAction> {
        self.player(usize::from(seat))?.distill_net_action(seat)
    }
    fn distill_unencodable(&self) -> u64 {
        self.learner.distill_unencodable()
            + self
                .opponent
                .as_deref()
                .map_or(0, EvaluationPlayer::distill_unencodable)
    }
    /// Only the seat under test forgets; a neural opponent keeps its memory.
    fn set_memory_reset(&mut self, reset: baylee_train::netplay4::MemoryReset4) -> bool {
        self.learner.set_memory_reset(reset)
    }
    fn keep_menus(&mut self) -> bool {
        self.learner.keep_menus()
    }
    fn take_menu(&mut self) -> Option<serde_json::Value> {
        if self.last_was_learner {
            self.learner.take_menu()
        } else {
            None
        }
    }
    /// Only the learner explores; its opponent, a self-play copy too, plays
    /// its own policy.
    fn set_explorer(&mut self, explorer: baylee_train::netplay4::RuleExplorer4) -> bool {
        self.learner.set_explorer(explorer)
    }
    fn take_exploration(&mut self) -> Option<baylee_train_ops::exploration::StepExploration> {
        if self.last_was_learner {
            self.learner.take_exploration()
        } else {
            None
        }
    }
    fn exploration_game(&self) -> Option<baylee_train_ops::exploration::GameExploration> {
        self.learner.exploration_game()
    }
    fn observed_value(&self, seat: baylee_core::ids::PlayerId) -> Option<f32> {
        self.player(usize::from(seat.get()))?.observed_value(seat)
    }
    fn search(
        &mut self,
        table: &baylee_gamehost::Session,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
        config: baylee_train::netplay4::search::SearchConfig4,
        seed: u64,
        taken_back: &[baylee_engine::choice::PlayerAction],
    ) -> Option<anyhow::Result<baylee_train::netplay4::search::SearchedAnswer4>> {
        let seat = usize::from(view.seat.get());
        let is_learner = self.is_learner_seat(seat);
        if !is_learner && !self.search_opponent {
            return None;
        }
        self.last_was_learner = is_learner;
        let result = self
            .player_mut(seat)?
            .search(table, view, pending, teams, config, seed, taken_back)?;
        if let Ok(searched) = &result {
            self.coverage
                .record(PendingKind4::of(pending), searched.answer.provenance.source);
        }
        Some(result)
    }
    fn follow(
        &mut self,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
        target: &baylee_engine::choice::PlayerAction,
    ) -> Option<(Answer4, bool)> {
        let seat = usize::from(view.seat.get());
        let is_learner = self.is_learner_seat(seat);
        if !is_learner && !self.search_opponent {
            return None;
        }
        self.last_was_learner = is_learner;
        let (answer, followed) = self
            .player_mut(seat)?
            .follow(view, pending, teams, target)?;
        self.coverage
            .record(PendingKind4::of(pending), answer.provenance.source);
        Some((answer, followed))
    }
    fn follow_script(
        &mut self,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
        script: &mut baylee_train::netplay4::Script4,
    ) -> Option<baylee_train::netplay4::search::ScriptFollow4> {
        let seat = usize::from(view.seat.get());
        let is_learner = self.is_learner_seat(seat);
        if !is_learner && !self.search_opponent {
            return None;
        }
        self.last_was_learner = is_learner;
        let followed = self
            .player_mut(seat)?
            .follow_script(view, pending, teams, script)?;
        if let baylee_train::netplay4::search::ScriptFollow4::Answered { answer, .. } = &followed {
            self.coverage
                .record(PendingKind4::of(pending), answer.provenance.source);
        }
        Some(followed)
    }
    fn uses_payment_context(&self) -> bool {
        self.learner.uses_payment_context()
    }
    fn uses_announcement_context(&self) -> bool {
        self.learner.uses_announcement_context()
    }
    fn observe(&mut self, view: &PlayerView) -> anyhow::Result<()> {
        self.player_mut(usize::from(view.seat.get()))
            .context("observing uncontrolled seat")?
            .observe(view)
    }
    fn answer(
        &mut self,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
    ) -> anyhow::Result<Option<Answer4>> {
        let seat = usize::from(view.seat.get());
        self.last_was_learner = self.is_learner_seat(seat);
        let answer = self
            .player_mut(seat)
            .context("answering uncontrolled seat")?
            .answer(view, pending, teams)?;
        if let Some(answer) = &answer {
            self.coverage
                .record(PendingKind4::of(pending), answer.provenance.source);
        }
        Ok(answer)
    }
    fn answer_strict_raw(
        &mut self,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
    ) -> anyhow::Result<Answer4> {
        let seat = usize::from(view.seat.get());
        self.last_was_learner = self.is_learner_seat(seat);
        let answer = self
            .player_mut(seat)
            .context("answering uncontrolled seat")?
            .answer_strict_raw(view, pending, teams)?;
        self.coverage
            .record(PendingKind4::of(pending), answer.provenance.source);
        Ok(answer)
    }
    fn coverage(&self) -> &CoverageMatrix4 {
        &self.coverage
    }
    fn rule_refs_left_out(&self) -> u64 {
        self.learner.rule_refs_left_out()
            + self
                .opponent
                .as_ref()
                .map_or(0, |opponent| opponent.rule_refs_left_out())
    }
    fn fallback_diagnostic(&self) -> Option<&FallbackDiagnostic4> {
        if self.last_was_learner {
            self.learner.fallback_diagnostic()
        } else {
            self.opponent
                .as_deref()
                .and_then(EvaluationPlayer::fallback_diagnostic)
        }
    }
    fn policy_encoding(
        &self,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
    ) -> Option<(
        baylee_train::features4::EncodedState4,
        baylee_train::features4::EncodedCandidates4,
    )> {
        self.player(usize::from(view.seat.get()))?
            .policy_encoding(view, pending, teams)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_engine::choice::PlayerAction;
    use baylee_train::features4::{SourceKind4, StepProvenance4, TeacherTarget4};
    use std::{cell::RefCell, rc::Rc};
    type Calls = Rc<RefCell<Vec<(u8, String)>>>;
    struct Fake {
        id: u8,
        calls: Calls,
        coverage: CoverageMatrix4,
    }
    impl EvaluationPlayer for Fake {
        fn reseed(&mut self, seed: u64) {
            self.calls
                .borrow_mut()
                .push((self.id, format!("seed:{seed}")));
        }
        fn init_game(&mut self, _: &GamePreset) {
            self.calls.borrow_mut().push((self.id, "reset".into()));
        }
        fn observe(&mut self, view: &PlayerView) -> anyhow::Result<()> {
            self.calls
                .borrow_mut()
                .push((self.id, format!("observe:{}", view.seat.get())));
            Ok(())
        }
        fn answer(
            &mut self,
            view: &PlayerView,
            _: &Pending,
            _: &[Option<u8>],
        ) -> anyhow::Result<Option<Answer4>> {
            self.calls
                .borrow_mut()
                .push((self.id, format!("answer:{}", view.seat.get())));
            Ok(Some(Answer4 {
                action: PlayerAction::PassPriority,
                value: 0.5,
                provenance: StepProvenance4 {
                    source: SourceKind4::Net,
                    ..StepProvenance4::default()
                },
                target: TeacherTarget4::default(),
            }))
        }
        fn answer_strict_raw(
            &mut self,
            view: &PlayerView,
            pending: &Pending,
            teams: &[Option<u8>],
        ) -> anyhow::Result<Answer4> {
            self.calls
                .borrow_mut()
                .push((self.id, format!("strict:{}", view.seat.get())));
            self.answer(view, pending, teams)?
                .context("empty fake answer")
        }
        fn coverage(&self) -> &CoverageMatrix4 {
            &self.coverage
        }
    }
    #[test]
    fn physical_seats_route_to_distinct_policies_with_independent_seeds_and_resets() {
        let calls = Calls::default();
        let fake = |id| {
            Box::new(Fake {
                id,
                calls: calls.clone(),
                coverage: CoverageMatrix4::default(),
            }) as Box<dyn EvaluationPlayer>
        };
        let mut players = SeatPlayers {
            learner: fake(0),
            opponent: Some(fake(1)),
            focal: 0,
            teams: vec![None, None],
            last_was_learner: true,
            search_opponent: false,
            mirror_tactics: false,
            coverage: CoverageMatrix4::default(),
            distill_steps: None,
        };
        let deck = baylee_train::housedeck::HouseDeck::named("victory").unwrap();
        let preset = baylee_train::selfplay::table_for(
            31,
            &[&deck, &deck],
            &[baylee_core::preset::AIProfile::STEADY; 2],
            &[],
        );
        let session = baylee_gamehost::Session::new(&preset).unwrap();
        for focal in [0, 1] {
            calls.borrow_mut().clear();
            players.configure_seats(focal, &[None, None]).unwrap();
            players.reseed(91);
            players.init_game(&preset);
            for seat in [0, 1] {
                let view = session.observe_view_with_context(baylee_core::ids::PlayerId::new(seat));
                players.observe(&view).unwrap();
                players
                    .answer(&view, session.pending(), &[None, None])
                    .unwrap();
                players
                    .answer_strict_raw(&view, session.pending(), &[None, None])
                    .unwrap();
            }
            let log = calls.borrow();
            assert_eq!(log.iter().filter(|(_, event)| event == "reset").count(), 2);
            let seeds: Vec<_> = log
                .iter()
                .filter(|(_, event)| event.starts_with("seed:"))
                .collect();
            assert_ne!(seeds[0].1, seeds[1].1);
            assert!(log.contains(&(0, format!("observe:{focal}"))));
            assert!(log.contains(&(1, format!("observe:{}", 1 - focal))));
            assert!(log.contains(&(0, format!("answer:{focal}"))));
            assert!(log.contains(&(1, format!("answer:{}", 1 - focal))));
            assert!(log.contains(&(0, format!("strict:{focal}"))));
            assert!(log.contains(&(1, format!("strict:{}", 1 - focal))));
        }
        assert!(players.configure_seats(0, &[Some(1), Some(1)]).is_err());
    }
}
