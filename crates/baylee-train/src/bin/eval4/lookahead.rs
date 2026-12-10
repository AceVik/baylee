//! `--search K,P,H`: the net's belief-consistent lookahead in evaluation
//! games (`baylee_train::netplay4::search`), and what it did.
use std::collections::BTreeMap;
use std::time::Instant;

use baylee_ai::HeuristicAgent;
use baylee_core::ids::PlayerId;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::Session;
use baylee_train::features4::SourceKind4;
use baylee_train::netplay4::search::{
    LeafCounts4, ScriptFollow4, SearchConfig4, SearchOutcome4, SearchReport4, SearchedAnswer4,
    StallMemory4, search_seed,
};
use baylee_train::netplay4::{Answer4, Script4, UnrepresentedRule};
use baylee_view::PlayerView;
use serde_json::{Value, json};

use super::EvaluationPlayer;
use super::deadline::Timed;

/// An action's kind: its variant's name (`PlayLand`, `PassPriority`, …).
pub(super) fn action_kind(action: &PlayerAction) -> String {
    match serde_json::to_value(action) {
        Ok(Value::String(kind)) => kind,
        Ok(Value::Object(fields)) => fields.keys().next().cloned().unwrap_or_default(),
        _ => String::from("unknown"),
    }
}

fn bump(counts: &mut BTreeMap<String, u64>, key: String) {
    *counts.entry(key).or_default() += 1;
}

fn merge(into: &mut BTreeMap<String, u64>, from: &BTreeMap<String, u64>) {
    for (key, n) in from {
        *into.entry(key.clone()).or_default() += n;
    }
}

/// What one game's searches did, and what a run's did together.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct SearchTally {
    /// Net decisions the search was offered.
    pub decisions: u64,
    /// Decisions answered by a search.
    pub searched: u64,
    /// Searched decisions that played another answer than the policy's.
    pub changed: u64,
    /// Searched decisions by the kind of the policy's own answer.
    pub searched_by_kind: BTreeMap<String, u64>,
    /// Changed decisions by `policy kind -> played kind`.
    pub changes: BTreeMap<String, u64>,
    /// Decisions answered without searching, by reason.
    pub skipped: BTreeMap<String, u64>,
    /// Decisions whose table refused to fork, by the engine's reason, and
    /// those whose worlds showed the net a rule its model cannot represent,
    /// by the rule (`UnrepresentedRule("…")`).
    pub refused: BTreeMap<String, u64>,
    /// Complete rounds of worlds, over every searched decision.
    pub rounds: u64,
    /// Rollouts, an incomplete round's included.
    pub rollouts: u64,
    /// Actions taken in rollouts past their candidates, every chair's.
    pub rollout_steps: u64,
    /// Decisions of the searching seat that counted toward the horizon.
    pub seat_decisions: u64,
    /// House answers played in rollouts.
    pub house_answers: u64,
    /// How the rollouts ended.
    pub leaves: LeafCounts4,
    /// Searched decisions whose rollouts ran at once, on twins of the net.
    pub parallel: u64,
    /// Searched casts whose chosen target was played at the target question
    /// that followed (`--search-targets`).
    pub followed: u64,
    /// Chosen targets the target question that followed did not offer as
    /// an answer the policy ranks: the net chose itself.
    pub follow_declined: u64,
    /// Chosen targets whose cast was followed by another question, or by
    /// one of another seat's: dropped unplayed.
    pub follow_lost: u64,
    /// Planned casts and activations chosen (`--search-macros`).
    pub scripts: u64,
    /// Of those, the ones whose taps were all made and whose action was sent.
    pub scripts_done: u64,
    /// Of those, the ones that broke at the table or were cut off.
    pub scripts_broken: u64,
    /// Answers the stall guard set aside at searched decisions: the table
    /// had taken them back from the same position (`--search-stall-guard`).
    pub taken_back: u64,
    /// Wall time of every searched decision, for the report only: no
    /// decision reads it.
    pub ms: Vec<f64>,
}

impl SearchTally {
    /// Counts one decision answered without a search, for `reason`.
    fn skip(&mut self, reason: &str) {
        self.decisions += 1;
        bump(&mut self.skipped, reason.into());
    }

    /// Counts one searched decision: what was played, and the rest of its
    /// planned cast.
    fn searched(
        &mut self,
        report: &SearchReport4,
        played: &PlayerAction,
        script: Option<&Script4>,
    ) {
        let own = report.actions.first().map_or_default(action_kind);
        if report.changed {
            // The policy's own answer at another target.
            let played = if report.actions.first() == Some(played) {
                String::from("retarget")
            } else if let Some(script) = script {
                // A planned cast is named by what its taps pay for.
                format!("Planned{}", action_kind(script.then()))
            } else {
                action_kind(played)
            };
            bump(&mut self.changes, format!("{own}->{played}"));
        }
        bump(&mut self.searched_by_kind, own);
        self.taken_back += report.taken_back.len() as u64;
        self.scripts += u64::from(script.is_some());
        self.searched += 1;
        self.changed += u64::from(report.changed);
        self.rounds += report.rounds as u64;
        self.rollouts += report.rollouts;
        self.rollout_steps += report.rollout_steps;
        self.seat_decisions += report.seat_decisions;
        self.house_answers += report.house_answers;
        self.leaves.add(&report.leaves);
        self.parallel += u64::from(report.parallel);
    }

    /// Adds `other`'s counts to these.
    pub fn add(&mut self, other: &Self) {
        self.decisions += other.decisions;
        self.searched += other.searched;
        self.changed += other.changed;
        merge(&mut self.searched_by_kind, &other.searched_by_kind);
        merge(&mut self.changes, &other.changes);
        merge(&mut self.skipped, &other.skipped);
        merge(&mut self.refused, &other.refused);
        self.rounds += other.rounds;
        self.rollouts += other.rollouts;
        self.rollout_steps += other.rollout_steps;
        self.seat_decisions += other.seat_decisions;
        self.house_answers += other.house_answers;
        self.leaves.add(&other.leaves);
        self.parallel += other.parallel;
        self.followed += other.followed;
        self.follow_declined += other.follow_declined;
        self.follow_lost += other.follow_lost;
        self.scripts += other.scripts;
        self.scripts_done += other.scripts_done;
        self.scripts_broken += other.scripts_broken;
        self.taken_back += other.taken_back;
        self.ms.extend_from_slice(&other.ms);
    }

    /// The counts, and the searched decisions' wall time.
    #[allow(
        clippy::cast_precision_loss,
        reason = "Report statistics over at most millions of decisions"
    )]
    pub fn report(&self) -> Value {
        let mut ms = self.ms.clone();
        ms.sort_by(f64::total_cmp);
        let at = |q: f64| -> f64 {
            ms.get(((ms.len().saturating_sub(1)) as f64 * q).round() as usize)
                .copied()
                .unwrap_or(0.0)
        };
        let total: f64 = ms.iter().sum();
        json!({
            "decisions": self.decisions,
            "searched": self.searched,
            "changed": self.changed,
            "searched_by_kind": self.searched_by_kind,
            "changes": self.changes,
            "skipped": self.skipped,
            "refused": self.refused,
            "rounds": self.rounds,
            "rollouts": self.rollouts,
            "rollout_steps": self.rollout_steps,
            "seat_decisions": self.seat_decisions,
            "house_answers": self.house_answers,
            "leaves": self.leaves,
            "terminal_leaves": self.leaves.terminal,
            "value_leaves": self.leaves.value(),
            "parallel": self.parallel,
            "followed": self.followed,
            "follow_declined": self.follow_declined,
            "follow_lost": self.follow_lost,
            "scripts": self.scripts,
            "scripts_done": self.scripts_done,
            "scripts_broken": self.scripts_broken,
            "taken_back": self.taken_back,
            "searched_ms": {
                "total": total,
                "mean": if ms.is_empty() { 0.0 } else { total / ms.len() as f64 },
                "p50": at(0.5),
                "p95": at(0.95),
                "max": ms.last().copied().unwrap_or(0.0),
            },
        })
    }
}

/// A searched decision's event for `games.jsonl`: where its answer is in the
/// record, the candidates in order (the policy's first), each one's score
/// and end in every world, what the policy's bare tap was for in each,
/// their means, paired improvements and standard errors, priors, selection
/// scores, the choice and what the stall guard set aside.
fn event(table: &Session, view: &PlayerView, answer: &Answer4, report: &SearchReport4) -> Value {
    let mut event = json!({
        "decision_seq": table.decision_seq(),
        "record_byte_offset": table.record_pending(),
        "seat": view.seat.get(),
        "turn": view.turn,
        "action": answer.action,
        "accepted": true,
        "root_value": answer.value,
        "candidates": report.actions,
        "targets": report.targets,
        "scripts": report.scripts,
        "means": report.means,
        "diffs": report.diffs,
        "ses": report.ses,
        "priors": report.priors,
        "scores": report.scores,
        "worlds": report.worlds,
        "house_answers": report.house_answers,
        "chosen": report.chosen,
        "rounds": report.rounds,
        "leaves": report.leaves,
        "ends": report.ends,
        "own_intents": report.own_intents,
        "taken_back": report.taken_back,
    });
    if let Some(plans) = &report.planned_actions {
        event["planned_actions"] = json!(plans);
    }
    event
}

/// A question of the net's at the table, and when the table offered it.
#[derive(Clone, Copy)]
pub(super) struct Question<'a> {
    pub table: &'a Session,
    pub view: &'a PlayerView,
    pub pending: &'a Pending,
    pub teams: &'a [Option<u8>],
    pub offered: Instant,
}

/// One game's search: its budgets, its seed, its counts and what each
/// searched decision compared.
pub(super) struct GameSearch {
    /// Earliest public turn on which to measure a root; zero includes all.
    pub min_turn: u32,
    config: SearchConfig4,
    pub deadline: Option<super::deadline::Probe>,
    /// Searched decisions a game may have (`0`: no limit).
    max_searched: u64,
    seed: u64,
    /// The target the last searched cast was chosen with, and its seat,
    /// until the target question that follows it answers it.
    follow: Option<(PlayerId, PlayerAction)>,
    /// The rest of the planned cast or activation the last search chose, and
    /// its seat, until its action is sent or it breaks.
    script: Option<(PlayerId, Script4)>,
    /// Whether the last answer given was a chosen target or a scripted
    /// step, not a searched decision of its own.
    answered_follow: bool,
    /// Whether the last question was searched, whoever's answer was played
    /// ([`Self::searched_last`]).
    searched_last: bool,
    /// The rule the last question's search was refused for, its worlds
    /// showing the net a rule its model cannot represent
    /// ([`Self::unrepresented_last`]).
    unrepresented_last: Option<UnrepresentedRule>,
    /// What the search gave from the last position it answered at
    /// (`--search-stall-guard`).
    given: StallMemory4,
    pub tally: SearchTally,
    /// Per searched decision: where its answer is in the record, the
    /// candidates in order (the policy's first), their means, paired
    /// improvements and standard errors, priors, selection scores and the
    /// choice. Bound to the record's inputs like a fallback event
    /// (`diagnostics::bind_fallback_events`).
    pub events: Vec<Value>,
}

impl GameSearch {
    pub fn new(config: SearchConfig4, max_searched: u64) -> Self {
        Self {
            config,
            deadline: None,
            max_searched,
            min_turn: 0,
            seed: 0,
            follow: None,
            script: None,
            answered_follow: false,
            searched_last: false,
            unrepresented_last: None,
            given: StallMemory4::default(),
            tally: SearchTally::default(),
            events: Vec::new(),
        }
    }

    /// Starts the game whose net plays on `policy_seed` (the deal's policy
    /// seed, never its shuffle seed): every world of the game is derived
    /// from it.
    pub fn begin(&mut self, policy_seed: u64) {
        self.seed = search_seed(policy_seed);
        self.follow = None;
        self.script = None;
        self.answered_follow = false;
        self.searched_last = false;
        self.unrepresented_last = None;
        self.given = StallMemory4::default();
        self.tally = SearchTally::default();
        self.events.clear();
    }

    /// Whether the last question was searched. The answer played does not
    /// say so under [`Selection4::Measure`], which plays the policy's own
    /// under its own provenance.
    ///
    /// [`Selection4::Measure`]: baylee_train::netplay4::search::Selection4::Measure
    pub const fn searched_last(&self) -> bool {
        self.searched_last
    }

    /// The rule the last question's search was refused for, when its worlds
    /// showed the net a rule its model cannot represent: the policy's own
    /// answer was given, and `--strict-raw-policy` stops the game there.
    pub const fn unrepresented_last(&self) -> Option<&UnrepresentedRule> {
        self.unrepresented_last.as_ref()
    }

    /// The table refused the answer, of `source`, to its question
    /// `sequence`: the event of that question's search, if it was searched,
    /// names no recorded input. A refused answer of the search's ends what
    /// it chose beside it: a target without a question to answer, the rest
    /// of a planned cast.
    pub fn refused(&mut self, sequence: u64, source: SourceKind4) {
        if let Some(event) = self.events.last_mut()
            && event["decision_seq"] == sequence
        {
            event["accepted"] = json!(false);
        }
        if source != SourceKind4::Search {
            return;
        }
        if self.script.take().is_some() {
            self.tally.scripts_broken += 1;
        }
        if std::mem::take(&mut self.answered_follow) {
            return;
        }
        if self.follow.take().is_some() {
            self.tally.follow_lost += 1;
        }
    }

    /// The seat's target question answered with the target its last
    /// searched cast was chosen with, when one waits for it and `pending`
    /// is that seat's target question; `None` otherwise (a waiting target
    /// is then dropped, as its cast was followed by something else).
    fn follow(
        &mut self,
        net: &mut dyn EvaluationPlayer,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
    ) -> anyhow::Result<Option<Answer4>> {
        let Some((seat, target)) = self.follow.take() else {
            return Ok(None);
        };
        if seat != view.seat || !matches!(pending, Pending::ChooseTargets { .. }) {
            self.tally.follow_lost += 1;
            return Ok(None);
        }
        let (answer, followed) = net
            .follow(view, pending, teams, &target)
            .ok_or_else(|| anyhow::anyhow!("this player cannot search"))?;
        if followed {
            self.tally.followed += 1;
        } else {
            self.tally.follow_declined += 1;
        }
        Ok(Some(answer))
    }

    /// The seat's question answered from the planned cast or activation its
    /// last search chose, while one stands and the question is its own;
    /// `None` otherwise. A script that breaks, or another seat's question
    /// while it stands, ends it.
    fn script(
        &mut self,
        net: &mut dyn EvaluationPlayer,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
    ) -> anyhow::Result<Option<Answer4>> {
        let Some((seat, mut script)) = self.script.take() else {
            return Ok(None);
        };
        if seat != view.seat {
            self.tally.scripts_broken += 1;
            return Ok(None);
        }
        let followed = net
            .follow_script(view, pending, teams, &mut script)
            .ok_or_else(|| anyhow::anyhow!("this player cannot search"))?;
        match followed {
            ScriptFollow4::Answered { answer, ends } => {
                if ends {
                    self.tally.scripts_done += 1;
                } else {
                    self.script = Some((seat, script));
                }
                Ok(Some(answer))
            }
            ScriptFollow4::Over => {
                self.tally.scripts_broken += 1;
                Ok(None)
            }
            ScriptFollow4::Other => {
                self.script = Some((seat, script));
                Ok(None)
            }
        }
    }

    /// The net's answer to `question`, searched where the search applies;
    /// `None` once the game's searched decisions are spent, and the net
    /// answers as it would without a search.
    ///
    /// # Errors
    /// When the player cannot search, or fails in a rollout.
    pub fn answer(
        &mut self,
        net: &mut dyn EvaluationPlayer,
        question: Question<'_>,
    ) -> anyhow::Result<Option<Answer4>> {
        let Question {
            view,
            pending,
            teams,
            ..
        } = question;
        self.searched_last = false;
        self.unrepresented_last = None;
        let scripted = self.script(net, view, pending, teams)?;
        if scripted.is_some() {
            self.answered_follow = true;
            return Ok(scripted);
        }
        // A question that is not the script's while one stands (a colour it
        // does not name, a trigger) is the policy's, unsearched.
        if self.script.is_some() {
            self.answered_follow = false;
            return Ok(None);
        }
        let followed = self.follow(net, view, pending, teams)?;
        self.answered_follow = followed.is_some();
        if followed.is_some() {
            return Ok(followed);
        }
        if view.turn < self.min_turn {
            self.tally.skip("before_min_turn");
            return Ok(None);
        }
        let used = self
            .deadline
            .as_ref()
            .map_or(self.tally.searched, |probe| probe.dispatched);
        if self.max_searched > 0 && used >= self.max_searched {
            self.tally.skip("budget");
            return Ok(None);
        }
        let started = Instant::now();
        if let Some(probe) = self.deadline.as_mut() {
            let player = net.deadline_player().ok_or_else(|| {
                anyhow::anyhow!("offline deadline needs a single native neural seat")
            })?;
            return match probe.search(player, question, self.config, self.seed)? {
                Timed::Answered(searched) => Ok(Some(self.note(net, question, searched, started))),
                Timed::Missed(answer, missed) => {
                    self.tally.skip(missed.key());
                    Ok(Some(answer))
                }
            };
        }
        // The stall guard: what the table took back from this position.
        let position = (self.config.stall_guard() && matches!(pending, Pending::Priority { .. }))
            .then(|| HeuristicAgent::position(view));
        let taken_back = position.map_or_default(|position| {
            self.given
                .taken_back(view.seat, position, view.seq)
                .to_vec()
        });
        let searched = net.search(
            question.table,
            view,
            pending,
            teams,
            self.config,
            self.seed,
            &taken_back,
        );
        let Some(searched) = searched else {
            return Ok(None);
        };
        let searched = searched?;
        if let Some(position) = position
            && matches!(searched.outcome, SearchOutcome4::Searched(_))
        {
            self.given
                .give(view.seat, position, view.seq, &searched.answer.action);
        }
        Ok(Some(self.note(net, question, searched, started)))
    }

    /// Counts `searched`, the answer of the search of `question` that
    /// `started` then, keeps its event and what it chose beside the answer,
    /// and gives the answer.
    fn note(
        &mut self,
        net: &mut dyn EvaluationPlayer,
        question: Question<'_>,
        searched: SearchedAnswer4,
        started: Instant,
    ) -> Answer4 {
        let Question { table, view, .. } = question;
        match searched.outcome {
            SearchOutcome4::Searched(report) => {
                self.searched_last = true;
                self.tally.decisions += 1;
                self.tally.ms.push(started.elapsed().as_secs_f64() * 1000.0);
                let mut recorded = event(table, view, &searched.answer, &report);
                if let Some(variants) = net.take_search_variants() {
                    recorded["variants"] = variants;
                }
                self.events.push(recorded);
                self.tally
                    .searched(&report, &searched.answer.action, searched.script.as_ref());
                self.follow = searched.follow.map(|target| (view.seat, target));
                self.script = searched.script.map(|script| (view.seat, script));
            }
            SearchOutcome4::Skipped(reason) => self.tally.skip(reason.key()),
            SearchOutcome4::Refused(refusal) => {
                self.tally.decisions += 1;
                bump(&mut self.tally.refused, format!("{refusal:?}"));
            }
            SearchOutcome4::Unrepresented(rule) => {
                self.tally.decisions += 1;
                bump(&mut self.tally.refused, format!("{rule:?}"));
                self.unrepresented_last = Some(rule);
            }
        }
        searched.answer
    }
}

#[cfg(test)]
pub(crate) mod tests;
