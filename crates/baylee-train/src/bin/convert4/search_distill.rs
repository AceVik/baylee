//! Search distillation (`--search-targets`): the answers a lookahead search
//! played become the policy targets, so the net learns what its search
//! found. Only the net seat's searched decisions keep their weight (its
//! unsearched ones at `--search-unsearched-weight`, and searched decisions
//! that kept the policy's own move at `--search-unchanged-weight`); a house
//! opponent's, forced answers and every other step keep their frame for
//! memory and value but no policy weight.

use std::collections::BTreeMap;

use anyhow::{Context as _, bail, ensure};
use baylee_train::convert4::Step4;
use baylee_train::features4::{MAX_SEATS, SourceKind4};
use serde_json::{Value, json};

const CONTRACT: &str = "search_distillation_v1";

/// The runs a search-distillation dataset is made of, and its weighting.
pub(super) struct Targets {
    weighting: Weighting,
    searches: Vec<Value>,
}

/// The policy weight and target mode each step keeps; copied into every
/// conversion worker.
#[derive(Clone, Copy, Debug)]
pub(super) struct Weighting {
    unsearched_net_weight: f32,
    unchanged_search_weight: f32,
    turn_value_target: bool,
}

/// One accepted searched decision recorded in `games.jsonl`: a root.
#[derive(Clone, Debug)]
struct SearchedEvent {
    turn: u16,
    changed: bool,
    rejected: bool,
    root_value: Option<f32>,
    diff: f32,
    /// For a changed root, `"own->played"`: the kind of the policy's own
    /// answer and of what was played (`Planned<Kind>` for a planned cast or
    /// activation, `retarget` for the own answer at another target), as
    /// `eval4`'s search tally names its changes.
    change: Option<String>,
}

fn action_kind(action: &Value) -> &str {
    match action {
        Value::String(kind) => kind.as_str(),
        Value::Object(fields) => fields.keys().next().map_or("", String::as_str),
        _ => "",
    }
}

fn is_rejected_override(own_kind: &str, played_kind: &str) -> bool {
    own_kind == "ActivateManaAbility"
        || played_kind == "ActivateManaAbility"
        || played_kind == "CancelCast"
        || (matches!(own_kind, "PlayLand" | "CastSpell" | "ActivateAbility")
            && played_kind == "PassPriority")
}

/// How `eval4`'s search tally names a changed root's answer: `retarget` for
/// the policy's own answer at another target, `Planned<Kind>` (of what the
/// taps pay for) where the candidate is a planned cast or activation, else
/// the kind of the answer.
fn change_name(event: &Value, chosen: usize, own_kind: &str, played_kind: &str) -> String {
    let own = event
        .get("candidates")
        .and_then(Value::as_array)
        .and_then(|c| c.first());
    let played = if own.is_some() && own == event.get("action") {
        String::from("retarget")
    } else if let Some(script) = event
        .get("scripts")
        .and_then(Value::as_array)
        .and_then(|s| s.get(chosen))
        .filter(|script| !script.is_null())
    {
        format!("Planned{}", action_kind(script))
    } else {
        played_kind.to_owned()
    };
    format!("{own_kind}->{played}")
}

/// What a conversion found of the roots of its games' search events.
#[derive(Clone, Debug, Default)]
pub(super) struct Counts {
    /// Accepted events (roots) of the games.
    accepted: u64,
    /// Roots a decision step of the replay answered.
    matched: u64,
    /// Matched roots whose search changed the policy's answer.
    changed: u64,
    /// Matched roots set aside (no policy weight; `is_rejected_override`).
    rejected: u64,
    /// Search-source decision steps that are no root: a planned cast's taps
    /// and paid action, a target question.
    followers: u64,
    /// Changed roots by `"own->played"`.
    changes: BTreeMap<String, u64>,
    /// The same, of the changed roots that keep their weight.
    kept_changes: BTreeMap<String, u64>,
}

impl Counts {
    /// Adds the counts of another game.
    pub(super) fn add(&mut self, other: &Self) {
        self.accepted += other.accepted;
        self.matched += other.matched;
        self.changed += other.changed;
        self.rejected += other.rejected;
        self.followers += other.followers;
        for (into, from) in [
            (&mut self.changes, &other.changes),
            (&mut self.kept_changes, &other.kept_changes),
        ] {
            for (key, count) in from {
                *into.entry(key.clone()).or_default() += count;
            }
        }
    }

    /// The counts for `meta.json` (`search_distillation.roots`).
    pub(super) fn metadata(&self) -> Value {
        json!({"accepted_events": self.accepted, "matched_roots": self.matched,
            "changed_roots": self.changed, "rejected_roots": self.rejected,
            "follower_steps": self.followers,
            "changes": self.changes, "changes_kept": self.kept_changes})
    }
}

/// Per-seat accepted search events for a single recorded game.
#[derive(Clone, Debug, Default)]
pub(super) struct GameSearchEvents {
    seats: [Vec<SearchedEvent>; MAX_SEATS],
    /// Each seat's events by the record input number of their root.
    by_input: [BTreeMap<u64, usize>; MAX_SEATS],
    /// Accepted events that cannot be matched to a step (no seat, no
    /// `record_input_n`, a second event of one input): the game's conversion
    /// fails with them ([`GameCursor::finish`]).
    defects: Vec<String>,
}

/// Stateful per-game cursor matching emitted [`Step4`] frames to [`GameSearchEvents`].
pub(super) struct GameCursor<'a> {
    events: Option<&'a GameSearchEvents>,
    weighting: Weighting,
    /// Each seat's events a root step answered.
    matched: [Vec<bool>; MAX_SEATS],
    /// The seat's latest root: its event, which its followers inherit.
    last_idx: [usize; MAX_SEATS],
    last_changed: [bool; MAX_SEATS],
    last_rejected: [bool; MAX_SEATS],
    last_diff: [f32; MAX_SEATS],
    last_root_value: [Option<f32>; MAX_SEATS],
    counts: Counts,
}

impl Targets {
    /// Checks the weights of the net's unsearched and unchanged-search decisions.
    #[cfg(test)]
    pub(super) fn new(unsearched_net_weight: f32) -> anyhow::Result<Self> {
        Self::with_options(unsearched_net_weight, 1.0, false)
    }

    /// Checks all search-distillation weighting options.
    pub(super) fn with_options(
        unsearched_net_weight: f32,
        unchanged_search_weight: f32,
        turn_value_target: bool,
    ) -> anyhow::Result<Self> {
        ensure!(
            unsearched_net_weight.is_finite() && (0.0..=1.0).contains(&unsearched_net_weight),
            "--search-unsearched-weight {unsearched_net_weight} outside [0, 1]"
        );
        ensure!(
            unchanged_search_weight.is_finite() && (0.0..=1.0).contains(&unchanged_search_weight),
            "--search-unchanged-weight {unchanged_search_weight} outside [0, 1]"
        );
        Ok(Self {
            weighting: Weighting {
                unsearched_net_weight,
                unchanged_search_weight,
                turn_value_target,
            },
            searches: Vec::new(),
        })
    }

    /// The weighting the conversion workers apply.
    pub(super) fn weighting(&self) -> Weighting {
        self.weighting
    }

    /// Admits one run: it must have been played with a search, by the raw
    /// policy alone. A run in tactics mode (`--choice-guard`, a rule group)
    /// answers by the tactical layer, and its unchanged answers would enter
    /// as targets: tactical records stay out of training (owner, 6 November).
    /// A run for numbers only may never enter a dataset. A run that does not
    /// say how it played is refused, not assumed raw.
    pub(super) fn admit(&mut self, run_json: &Value) -> anyhow::Result<()> {
        let search = run_json
            .get("search")
            .filter(|search| !search.is_null())
            .context("--search-targets converts searched runs only; this run has no search")?;
        ensure!(
            search.get("contract").and_then(Value::as_str).is_some(),
            "the run's search names no contract"
        );
        let said = |key: &str| run_json.get(key).unwrap_or(&Value::Null).to_string();
        ensure!(
            run_json.get("policy_mode").and_then(Value::as_str) == Some("raw"),
            "--search-targets converts runs of the raw policy only; policy_mode is {}",
            said("policy_mode")
        );
        ensure!(
            run_json.get("choice_guard").and_then(Value::as_str) == Some("off"),
            "--search-targets refuses a run with a choice guard (tactical records stay out of training); choice_guard is {}",
            said("choice_guard")
        );
        ensure!(
            run_json.get("tactics_rules").and_then(Value::as_str) == Some(""),
            "--search-targets refuses a run with tactics rule groups (tactical records stay out of training); tactics_rules is {}",
            said("tactics_rules")
        );
        ensure!(
            run_json.get("numbers_only").and_then(Value::as_bool) == Some(false),
            "--search-targets refuses a run for numbers only, or one that does not say; numbers_only is {}",
            said("numbers_only")
        );
        self.searches.push(search.clone());
        Ok(())
    }

    /// The dataset metadata naming these targets.
    pub(super) fn metadata(&self, games: usize) -> Value {
        let mut meta = json!({"version": 1, "contract": CONTRACT, "games": games,
            "targets": "the answers searched decisions played",
            "unsearched_net_weight": self.weighting.unsearched_net_weight,
            "searches": self.searches});
        if (self.weighting.unchanged_search_weight - 1.0).abs() > f32::EPSILON {
            meta["unchanged_search_weight"] = json!(self.weighting.unchanged_search_weight);
        }
        if self.weighting.turn_value_target {
            meta["turn_value_target"] = json!(true);
        }
        meta
    }
}

impl GameSearchEvents {
    /// Parses `search_events` from a `games.jsonl` entry.
    pub(super) fn from_game(game: &Value) -> Self {
        let mut parsed = Self::default();
        let Some(events) = game.get("search_events").and_then(Value::as_array) else {
            return parsed;
        };
        for event in events {
            if event.get("accepted").and_then(Value::as_bool) != Some(true) {
                continue;
            }
            let Some(seat) = event
                .get("seat")
                .and_then(Value::as_u64)
                .and_then(|s| usize::try_from(s).ok())
                .filter(|&s| s < MAX_SEATS)
            else {
                parsed.defects.push(format!(
                    "an accepted event has no usable seat ({})",
                    event.get("seat").unwrap_or(&Value::Null)
                ));
                continue;
            };
            let chosen = event
                .get("chosen")
                .and_then(Value::as_u64)
                .and_then(|c| usize::try_from(c).ok())
                .unwrap_or(0);
            let turn = event
                .get("turn")
                .and_then(Value::as_u64)
                .map_or(0, |t| t.min(u64::from(u16::MAX)) as u16);
            #[allow(clippy::cast_possible_truncation)]
            let root_value = event
                .get("root_value")
                .and_then(Value::as_f64)
                .or_else(|| {
                    event
                        .get("means")
                        .and_then(Value::as_array)
                        .and_then(|m| m.first())
                        .and_then(Value::as_f64)
                })
                .map(|v| v as f32)
                .filter(|v| v.is_finite());
            #[allow(clippy::cast_possible_truncation)]
            let diff = event
                .get("diffs")
                .and_then(Value::as_array)
                .and_then(|d| d.get(chosen))
                .and_then(Value::as_f64)
                .map_or(0.0, |v| v as f32);
            let changed = chosen != 0;
            let cand_len = event
                .get("candidates")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            let own_kind = event
                .get("candidates")
                .and_then(Value::as_array)
                .and_then(|c| c.first())
                .map_or("", action_kind);
            let played_kind = event.get("action").map_or("", action_kind);
            let rejected = (cand_len <= 1 && own_kind == "CastSpell")
                || (changed && is_rejected_override(own_kind, played_kind));
            let Some(input_n) = event.get("record_input_n").and_then(Value::as_u64) else {
                parsed.defects.push(format!(
                    "an accepted event of seat {seat} (turn {turn}) has no record_input_n"
                ));
                continue;
            };
            let idx = parsed.seats[seat].len();
            if parsed.by_input[seat].insert(input_n, idx).is_some() {
                parsed.defects.push(format!(
                    "seat {seat} has two accepted events of record input {input_n}"
                ));
                continue;
            }
            parsed.seats[seat].push(SearchedEvent {
                turn,
                changed,
                rejected,
                root_value,
                diff: if diff.is_finite() { diff } else { 0.0 },
                change: changed.then(|| change_name(event, chosen, own_kind, played_kind)),
            });
        }
        parsed
    }

    fn next_turn_value(&self, seat: usize, turn: u16, after_idx: usize, terminal: f32) -> f32 {
        self.seats[seat]
            .get(after_idx..)
            .into_iter()
            .flatten()
            .find(|ev| ev.turn > turn && ev.root_value.is_some())
            .and_then(|ev| ev.root_value)
            .unwrap_or(terminal)
    }

    fn turn_baseline(&self, seat: usize, turn: u16) -> Option<(usize, f32)> {
        let events = &self.seats[seat];
        if let Some((idx, ev)) = events
            .iter()
            .enumerate()
            .find(|(_, ev)| ev.turn >= turn && ev.root_value.is_some())
        {
            return ev.root_value.map(|v| (idx, v));
        }
        events
            .iter()
            .enumerate()
            .rev()
            .find(|(_, ev)| ev.root_value.is_some())
            .and_then(|(idx, ev)| ev.root_value.map(|v| (idx, v)))
    }
}

impl Weighting {
    /// Creates a per-game cursor to weight and relabel steps in stream order.
    pub(super) fn cursor(self, events: Option<&GameSearchEvents>) -> GameCursor<'_> {
        GameCursor {
            events,
            weighting: self,
            matched: std::array::from_fn(|seat| {
                vec![false; events.map_or(0, |events| events.seats[seat].len())]
            }),
            last_idx: [0; MAX_SEATS],
            counts: Counts::default(),
            last_changed: [true; MAX_SEATS],
            last_rejected: [false; MAX_SEATS],
            last_diff: [0.0; MAX_SEATS],
            last_root_value: [None; MAX_SEATS],
        }
    }

    fn weight(self, is_decision: bool, source: SourceKind4, changed: bool, rejected: bool) -> f32 {
        match (is_decision, source) {
            (true, SourceKind4::Search) => {
                if rejected {
                    0.0
                } else if changed {
                    1.0
                } else {
                    self.unchanged_search_weight
                }
            }
            (true, SourceKind4::Net) => self.unsearched_net_weight,
            _ => 0.0,
        }
    }
}

impl GameCursor<'_> {
    /// Applies search-distillation step weighting and optional dense next-turn
    /// value targets to `step`.
    ///
    /// A searched decision is a root when an accepted event of its seat
    /// names the record input it answers; any other searched decision is a
    /// follower (a planned cast's taps and paid action, a target question)
    /// and inherits its seat's latest root.
    pub(super) fn apply(&mut self, step: &mut Step4) {
        let seat = usize::from(step.seat).min(MAX_SEATS - 1);
        let mut changed = true;
        let mut rejected = false;
        let mut search_diff = 0.0_f32;
        let mut base_value = None;
        let mut event_idx = self.last_idx[seat];

        if step.is_decision && step.provenance.source == SourceKind4::Search {
            if let Some(events) = self.events {
                let root = step
                    .record_input_n
                    .and_then(|n| events.by_input[seat].get(&n).copied());
                if let Some(idx) = root {
                    let ev = &events.seats[seat][idx];
                    event_idx = idx;
                    changed = ev.changed;
                    rejected = ev.rejected;
                    search_diff = ev.diff;
                    base_value = ev.root_value;
                    self.last_idx[seat] = idx;
                    self.last_changed[seat] = changed;
                    self.last_rejected[seat] = rejected;
                    self.last_diff[seat] = search_diff;
                    self.last_root_value[seat] = base_value;
                    self.count_root(seat, idx, ev);
                } else {
                    changed = self.last_changed[seat];
                    rejected = self.last_rejected[seat];
                    search_diff = self.last_diff[seat];
                    base_value = self.last_root_value[seat];
                    self.counts.followers += 1;
                }
            }
        } else if step.is_decision
            && step.provenance.source == SourceKind4::Net
            && let Some(events) = self.events
            && let Some((idx, v)) = events.turn_baseline(seat, step.turn)
        {
            event_idx = idx;
            base_value = Some(v);
        }

        step.loss_weight *=
            self.weighting
                .weight(step.is_decision, step.provenance.source, changed, rejected);

        let terminal = step.outcome;
        if self.weighting.turn_value_target
            && let Some(events) = self.events
            && let Some(v_base) =
                base_value.or_else(|| events.turn_baseline(seat, step.turn).map(|(_, v)| v))
        {
            let v_next = events.next_turn_value(seat, step.turn, event_idx + 1, terminal);
            let delta_v = v_next - v_base;
            let advantage =
                if step.is_decision && step.provenance.source == SourceKind4::Search && changed {
                    delta_v.max(search_diff).max(0.0)
                } else {
                    delta_v
                };
            let mut target = (0.5 + 2.0 * advantage).clamp(0.0, 1.0);
            if (terminal - (1.0 - baylee_train::features4::TEAM_WIN_ELIMINATED_PENALTY)).abs()
                < 1e-4
            {
                target = (target - 0.15).clamp(0.0, 1.0);
            }
            step.outcome = target;
        }
    }
}

impl GameCursor<'_> {
    /// Counts a root the first time a step answers it.
    fn count_root(&mut self, seat: usize, idx: usize, ev: &SearchedEvent) {
        if std::mem::replace(&mut self.matched[seat][idx], true) {
            return;
        }
        self.counts.matched += 1;
        self.counts.changed += u64::from(ev.changed);
        self.counts.rejected += u64::from(ev.rejected);
        if let Some(change) = &ev.change {
            *self.counts.changes.entry(change.clone()).or_default() += 1;
            if !ev.rejected {
                *self.counts.kept_changes.entry(change.clone()).or_default() += 1;
            }
        }
    }

    /// Ends the game: its counts, or an error naming the accepted events no
    /// decision step answered (or that could not be matched at all), which
    /// would have given a later root the wrong event.
    pub(super) fn finish(self) -> anyhow::Result<Counts> {
        let Some(events) = self.events else {
            return Ok(self.counts);
        };
        let mut problems = events.defects.clone();
        for (seat, by_input) in events.by_input.iter().enumerate() {
            for (input_n, &idx) in by_input {
                if !self.matched[seat][idx] {
                    problems.push(format!(
                        "the accepted event of seat {seat}, record input {input_n} matched no searched decision"
                    ));
                }
            }
        }
        if !problems.is_empty() {
            bail!(
                "search events do not align with the replay ({} problems): {}",
                problems.len(),
                problems.iter().take(3).cloned().collect::<Vec<_>>().join("; ")
            );
        }
        let mut counts = self.counts;
        counts.accepted = events.seats.iter().map(|s| s.len() as u64).sum();
        Ok(counts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_train::features4::PendingKind4;

    #[test]
    fn only_searched_decisions_keep_full_weight() {
        let weighting = Targets::with_options(0.25, 0.5, false)
            .expect("weight in range")
            .weighting();
        let weight = |source, changed| weighting.weight(true, source, changed, false);
        assert!((weight(SourceKind4::Search, true) - 1.0).abs() < f32::EPSILON);
        assert!((weight(SourceKind4::Search, false) - 0.5).abs() < f32::EPSILON);
        assert!(
            weighting
                .weight(true, SourceKind4::Search, true, true)
                .abs()
                < f32::EPSILON
        );
        assert!((weight(SourceKind4::Net, false) - 0.25).abs() < f32::EPSILON);
        for source in [
            SourceKind4::House,
            SourceKind4::Forced,
            SourceKind4::External,
        ] {
            assert!(
                weight(source, true).abs() < f32::EPSILON,
                "{source:?} is no target"
            );
        }
    }

    #[test]
    fn an_observation_frame_is_no_target() {
        let weighting = Targets::new(1.0).expect("weight in range").weighting();
        for source in [SourceKind4::Search, SourceKind4::Net] {
            assert!(weighting.weight(false, source, true, false).abs() < f32::EPSILON);
        }
    }

    /// A searched run of the raw policy, as `eval4 --search --raw-policy`
    /// writes its `run.json`.
    fn raw_searched_run() -> Value {
        json!({"search": {"contract": "belief_lookahead_v2"}, "policy_mode": "raw",
            "choice_guard": "off", "tactics_rules": "", "numbers_only": false})
    }

    #[test]
    fn a_run_without_search_is_refused() {
        let mut targets = Targets::new(0.0).expect("weight in range");
        for search in [Value::Null, json!({})] {
            let mut run = raw_searched_run();
            run["search"] = search;
            assert!(targets.admit(&run).is_err());
        }
        let mut run = raw_searched_run();
        run.as_object_mut().expect("object").remove("search");
        assert!(targets.admit(&run).is_err());
        targets
            .admit(&raw_searched_run())
            .expect("a searched run of the raw policy");
        assert_eq!(
            targets.metadata(3)["searches"].as_array().map(Vec::len),
            Some(1)
        );
    }

    #[test]
    fn a_searched_run_in_tactics_mode_is_refused() {
        let mut targets = Targets::new(0.0).expect("weight in range");
        for (key, value) in [
            ("policy_mode", json!("tactical")),
            ("choice_guard", json!("tactical")),
            ("tactics_rules", json!("mass,react")),
            ("numbers_only", json!(true)),
        ] {
            let mut run = raw_searched_run();
            run[key] = value;
            let error = targets.admit(&run).expect_err(key).to_string();
            assert!(error.contains(key), "{key}: {error}");
        }
        assert!(
            targets.metadata(0)["searches"]
                .as_array()
                .is_some_and(Vec::is_empty)
        );
    }

    #[test]
    fn a_searched_run_that_does_not_say_how_it_played_is_refused() {
        let mut targets = Targets::new(0.0).expect("weight in range");
        for key in [
            "policy_mode",
            "choice_guard",
            "tactics_rules",
            "numbers_only",
        ] {
            let mut run = raw_searched_run();
            run.as_object_mut().expect("object").remove(key);
            assert!(targets.admit(&run).is_err(), "{key}");
        }
    }

    /// A searched decision of `kind` at `seat`, weight 1.
    fn searched(seat: u8, kind: PendingKind4) -> Step4 {
        Step4 {
            game_id: 1,
            seat,
            step_cursor: 0,
            turn: 3,
            is_decision: true,
            loss_weight: 1.0,
            is_terminal: false,
            state: baylee_train::features4::EncodedState4::default(),
            head: 0,
            pending_kind: kind as u8,
            cand_feat: vec![],
            cand_entity_idx: vec![],
            cand_rel_seat_idx: vec![],
            cand_card_id: vec![],
            cand_face_id: vec![],
            cand_ability_idx: vec![],
            cand_rule_refs: vec![],
            pairs: vec![],
            target: baylee_train::features4::TeacherTarget4::default(),
            outcome: 0.5,
            aux: baylee_train::convert4::AuxTargets4::default(),
            provenance: baylee_train::features4::StepProvenance4 {
                source: SourceKind4::Search,
                ..baylee_train::features4::StepProvenance4::default()
            },
            shadow_label: None,
            llm_label: None,
            seat_input: None,
            distill: None,
            cand_classes: None,
            behavior_mixture: None,
            search_root: None,
            record_input_n: None,
        }
    }

    /// `searched`, answering the record input `n`.
    fn searched_at(seat: u8, kind: PendingKind4, n: u64) -> Step4 {
        Step4 {
            record_input_n: Some(n),
            ..searched(seat, kind)
        }
    }

    /// An accepted event of seat 0 at record input `n` whose search chose
    /// candidate `chosen` of `candidates`, playing `action`.
    fn event_at(n: u64, chosen: u64, candidates: &Value, action: &Value) -> Value {
        json!({"accepted": true, "seat": 0, "turn": 3, "record_input_n": n,
            "chosen": chosen, "diffs": [0.0, 0.2], "candidates": candidates, "action": action})
    }

    /// Applies `steps` in order and returns each one's weight.
    fn weights_of(cursor: &mut GameCursor<'_>, steps: Vec<Step4>) -> Vec<f32> {
        steps
            .into_iter()
            .map(|mut step| {
                cursor.apply(&mut step);
                step.loss_weight
            })
            .collect()
    }

    /// A declaration searched as a root (`--search-combat`) is matched to
    /// its own event by the record input, as a priority root is; a target
    /// question still follows its cast's event.
    #[test]
    fn a_searched_declaration_takes_its_own_event() {
        let pass = json!(["PassPriority", "PassPriority"]);
        let declare = json!([{"DeclareAttackers": {"attackers": []}}, {"DeclareAttackers": {"attackers": []}}]);
        let game = json!({"search_events": [
            event_at(10, 1, &pass, &json!("PassPriority")),
            event_at(11, 0, &declare, &json!({"DeclareAttackers": {"attackers": []}})),
            event_at(12, 1, &pass, &json!("PassPriority")),
        ]});
        let events = GameSearchEvents::from_game(&game);
        let weighting = Targets::with_options(0.0, 0.25, false)
            .expect("weights in range")
            .weighting();
        let mut cursor = weighting.cursor(Some(&events));
        let weights = weights_of(
            &mut cursor,
            vec![
                searched_at(0, PendingKind4::Priority, 10),
                searched_at(0, PendingKind4::DeclareAttackers, 11),
                searched_at(0, PendingKind4::Priority, 12),
                searched_at(0, PendingKind4::ChooseTargets, 13),
            ],
        );
        // Changed, unchanged (the declaration's own event), changed, and the
        // target that follows the third root inherits its change.
        assert_eq!(weights, [1.0, 0.25, 1.0, 1.0]);
        cursor.finish().expect("every root answered");
    }

    /// The Priority frames a chosen planned cast answers (its taps and the
    /// paid action) are searched answers without an event of their own: each
    /// follows its root and must not take the event of a later root.
    #[test]
    fn a_scripted_roots_priority_frames_follow_it_and_leave_later_roots_their_events() {
        let planned = json!(["PassPriority", {"CastSpell": {"card": 7}}]);
        let pass = json!(["PassPriority", {"CastSpell": {"card": 9}}]);
        let mut scripted = event_at(10, 1, &planned, &json!({"ActivateManaAbility": {"source": 3}}));
        scripted["scripts"] = json!([null, {"CastSpell": {"card": 7}}]);
        let game = json!({"search_events": [
            scripted,
            event_at(20, 0, &pass, &json!("PassPriority")),
            event_at(21, 1, &pass, &json!({"CastSpell": {"card": 9}})),
        ]});
        let events = GameSearchEvents::from_game(&game);
        let weighting = Targets::with_options(0.0, 0.25, false)
            .expect("weights in range")
            .weighting();
        let mut cursor = weighting.cursor(Some(&events));
        let weights = weights_of(
            &mut cursor,
            vec![
                searched_at(0, PendingKind4::Priority, 10),
                searched_at(0, PendingKind4::Priority, 11),
                searched_at(0, PendingKind4::Priority, 12),
                searched_at(0, PendingKind4::Priority, 20),
                searched_at(0, PendingKind4::Priority, 21),
            ],
        );
        // The scripted root is a rejected override (a mana tap as its answer):
        // no weight for it and its followers; then the unchanged root keeps
        // the unchanged weight and the changed root the full weight.
        assert_eq!(weights, [0.0, 0.0, 0.0, 0.25, 1.0]);
        let counts = cursor.finish().expect("every root answered");
        assert_eq!(
            (counts.accepted, counts.matched, counts.changed, counts.rejected, counts.followers),
            (3, 3, 2, 1, 2)
        );
        assert_eq!(counts.changes.get("PassPriority->PlannedCastSpell"), Some(&1));
        assert_eq!(counts.changes.get("PassPriority->CastSpell"), Some(&1));
        assert_eq!(counts.kept_changes.len(), 1);
        assert_eq!(counts.kept_changes.get("PassPriority->CastSpell"), Some(&1));
    }

    /// The same, for a scripted root that keeps its weight.
    #[test]
    fn a_kept_scripted_root_gives_its_followers_its_weight() {
        let planned = json!(["PassPriority", {"CastSpell": {"card": 7}}]);
        let pass = json!(["PassPriority", {"CastSpell": {"card": 9}}]);
        let mut scripted = event_at(10, 1, &planned, &json!({"CastSpell": {"card": 7}}));
        scripted["scripts"] = json!([null, {"CastSpell": {"card": 7}}]);
        let game = json!({"search_events": [
            scripted,
            event_at(20, 0, &pass, &json!("PassPriority")),
            event_at(21, 1, &pass, &json!({"CastSpell": {"card": 9}})),
        ]});
        let events = GameSearchEvents::from_game(&game);
        let weighting = Targets::with_options(0.0, 0.25, false)
            .expect("weights in range")
            .weighting();
        let mut cursor = weighting.cursor(Some(&events));
        let weights = weights_of(
            &mut cursor,
            vec![
                searched_at(0, PendingKind4::Priority, 10),
                searched_at(0, PendingKind4::Priority, 11),
                searched_at(0, PendingKind4::Priority, 12),
                searched_at(0, PendingKind4::Priority, 20),
                searched_at(0, PendingKind4::Priority, 21),
            ],
        );
        // Read in stream order, the two followers would have taken the
        // unchanged root's event and the changed root's: [1, 0.25, 1, ...].
        assert_eq!(weights, [1.0, 1.0, 1.0, 0.25, 1.0]);
        let counts = cursor.finish().expect("every root answered");
        assert_eq!(counts.kept_changes.get("PassPriority->PlannedCastSpell"), Some(&1));
        assert_eq!(counts.kept_changes.get("PassPriority->CastSpell"), Some(&1));
    }

    /// An accepted event no step answered would silently give a later root
    /// the wrong event: the game's conversion fails, naming it.
    #[test]
    fn an_accepted_event_no_step_answers_fails_the_game() {
        let pass = json!(["PassPriority", {"CastSpell": {"card": 9}}]);
        let game = json!({"search_events": [
            event_at(10, 1, &pass, &json!("PassPriority")),
            event_at(20, 1, &pass, &json!("PassPriority")),
        ]});
        let events = GameSearchEvents::from_game(&game);
        let weighting = Targets::new(0.0).expect("weight in range").weighting();
        let mut cursor = weighting.cursor(Some(&events));
        weights_of(&mut cursor, vec![searched_at(0, PendingKind4::Priority, 10)]);
        let error = cursor.finish().expect_err("record input 20 was never answered");
        assert!(error.to_string().contains("record input 20"), "{error}");
    }

    /// An accepted event with no record input number cannot be matched; an
    /// unaccepted one is ignored whatever it says.
    #[test]
    fn an_accepted_event_without_a_record_input_fails_the_game() {
        let pass = json!(["PassPriority", {"CastSpell": {"card": 9}}]);
        let mut unbound = event_at(10, 1, &pass, &json!("PassPriority"));
        unbound.as_object_mut().expect("object").remove("record_input_n");
        let weighting = Targets::new(0.0).expect("weight in range").weighting();

        let events = GameSearchEvents::from_game(&json!({"search_events": [unbound.clone()]}));
        let error = weighting.cursor(Some(&events)).finish().expect_err("unbound");
        assert!(error.to_string().contains("no record_input_n"), "{error}");

        unbound["accepted"] = json!(false);
        let events = GameSearchEvents::from_game(&json!({"search_events": [unbound]}));
        let counts = weighting.cursor(Some(&events)).finish().expect("ignored");
        assert_eq!(counts.accepted, 0);
    }

    #[test]
    fn counts_are_published_in_the_metadata() {
        let pass = json!(["PassPriority", {"CastSpell": {"card": 9}}]);
        let events =
            GameSearchEvents::from_game(&json!({"search_events": [event_at(10, 1, &pass, &json!({"CastSpell": {"card": 9}}))]}));
        let weighting = Targets::new(0.0).expect("weight in range").weighting();
        let mut cursor = weighting.cursor(Some(&events));
        weights_of(&mut cursor, vec![searched_at(0, PendingKind4::Priority, 10)]);
        let mut total = Counts::default();
        let one = cursor.finish().expect("aligned");
        total.add(&one);
        total.add(&one);
        let meta = total.metadata();
        assert_eq!(meta["accepted_events"], 2);
        assert_eq!(meta["matched_roots"], 2);
        assert_eq!(meta["changes"]["PassPriority->CastSpell"], 2);
        assert_eq!(meta["changes_kept"]["PassPriority->CastSpell"], 2);
    }

    #[test]
    fn weights_outside_the_unit_interval_are_refused() {
        for weight in [-0.1, 1.5, f32::NAN] {
            assert!(Targets::new(weight).is_err(), "{weight}");
            assert!(
                Targets::with_options(0.25, weight, false).is_err(),
                "{weight}"
            );
        }
    }
}
