//! Decision positions for a critic's sanity tests, read from recorded games
//! with the same replay a critic's data is converted by (`convert4
//! --value-only`: Encoder 11, complete passive history), so that a row's
//! candidate indices, seat and cursor are the dataset frame's own.
//!
//! Two kinds of position:
//!
//! * [`HARMFUL`]: a priority candidate whose Encoder 11 columns say the view
//!   could be read (`READ_COLUMN`), the effect wants the other side of the
//!   table (`SIDE_COLUMN` +1: harmful), no legal target is on an opponent's
//!   side (`OPPONENT_COLUMN` 0) and some are on the seat's own (`OWN_COLUMN` >
//!   0). A critic should rate such a cast below passing. Where the columns
//!   are not read (`READ_COLUMN` 0) the zeros mean nothing, and nothing is
//!   reported.
//! * [`REPEATED_VIEW`]: the decision at which a repeated-view loop guard
//!   fired (`fallback_events` of an eval4 row, `reason: "outer_repeated_view"`
//!   or `diagnostic.reason: "repeated_view"`): the same view had been
//!   answered over and over, and the guard put the house's answer in the
//!   net's place. The view is the loop's own (the same view hash), so the
//!   candidates are the ones the net looped over; the row names the net's
//!   previous answer at the seat if it is one of them (`looped_input_n`), and
//!   otherwise every candidate but passing. A critic should rate passing at
//!   least as high as what looped.

use std::cell::RefCell;

use baylee_engine::choice::{Pending, PlayerAction};
use serde::Serialize;
use serde_json::{Value, json};

use crate::convert4::RolloutStepSidecar4;
use crate::convert4::{DecisionProbe, ReplayCheck, TeamHands};
use crate::features4::{EncodedCandidates4, MAX_SEATS, SourceKind4};
use crate::features11::{
    CAND_FEAT_WIDTH11, OPPONENT_COLUMN, OWN_COLUMN, READ_COLUMN, SIDE_COLUMN, TEAMMATE_COLUMN,
};

/// Kind of a position whose candidates cast a harmful effect where only the
/// seat's own side has a legal target.
pub const HARMFUL: &str = "harmful_no_opponent_target";
/// Kind of a position at which a repeated-view loop guard fired.
pub const REPEATED_VIEW: &str = "repeated_view";

/// A loop guard of an eval4 row, bound to the input that answered it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guard {
    /// The record's number of the input the guard's answer became (`record_input_n`).
    pub input_n: u64,
    /// The seat the guard answered for.
    pub seat: u8,
    /// `outer_repeated_view` (the runner's guard) or `repeated_view` (the net's own).
    pub reason: String,
    /// How often the view had been seen, where the guard says.
    pub visits: Option<u64>,
    /// The view's digest, where the guard says.
    pub view_hash: Option<String>,
}

/// The loop guards among an eval4 row's `fallback_events`, and how many
/// could not be bound to an input (`accepted: false`, or no `record_input_n`).
#[must_use]
pub fn guards_of(events: &[Value]) -> (Vec<Guard>, usize) {
    let mut guards = Vec::new();
    let mut unbound = 0;
    for event in events {
        let reason = if event["reason"] == "outer_repeated_view" {
            "outer_repeated_view"
        } else if event["diagnostic"]["reason"] == "repeated_view" {
            "repeated_view"
        } else {
            continue;
        };
        let (Some(input_n), Some(seat)) = (
            event["record_input_n"].as_u64(),
            event["seat"].as_u64().and_then(|s| u8::try_from(s).ok()),
        ) else {
            unbound += 1;
            continue;
        };
        let detail = if reason == "repeated_view" {
            &event["diagnostic"]
        } else {
            event
        };
        guards.push(Guard {
            input_n,
            seat,
            reason: reason.to_owned(),
            visits: detail["visits"].as_u64(),
            view_hash: detail["view_hash"].as_str().map(str::to_owned),
        });
    }
    (guards, unbound)
}

/// What Encoder 11 shows of a candidate's targets.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Reading {
    /// The candidate's index in the frame's list.
    pub index: usize,
    /// The side the effect wants: `1` the other side (harmful), `-1` the seat's own, `0` not said.
    pub side: i8,
    /// Legal targets on the seat's own side, counted up to 8.
    pub own: u8,
    /// Legal targets on teammates' side, counted up to 8.
    pub teammate: u8,
    /// Legal targets on opponents' side, counted up to 8.
    pub opponent: u8,
}

/// The candidates of a menu whose targets the view was read for, with a harmful
/// effect that has no legal target on an opponent and some on the seat's own.
#[must_use]
pub fn harmful_readings(cands: &EncodedCandidates4) -> Vec<Reading> {
    cands
        .candidates
        .iter()
        .enumerate()
        .filter(|(_, candidate)| candidate.feat.len() >= CAND_FEAT_WIDTH11)
        .filter_map(|(index, candidate)| {
            let f = &candidate.feat;
            // Counts are `n / 8` capped at 1: `n` is the rounded count.
            let counted = |column: usize| (f[column] * 8.0).round() as u8;
            (f[READ_COLUMN] > 0.5
                && f[SIDE_COLUMN] > 0.5
                && f[OPPONENT_COLUMN] == 0.0
                && f[OWN_COLUMN] > 0.0)
                .then(|| Reading {
                    index,
                    side: 1,
                    own: counted(OWN_COLUMN),
                    teammate: counted(TEAMMATE_COLUMN),
                    opponent: 0,
                })
        })
        .collect()
}

/// The index of the candidate that passes priority, if the menu has one.
#[must_use]
pub fn pass_index(cands: &EncodedCandidates4) -> Option<usize> {
    cands
        .candidates
        .iter()
        .position(|candidate| candidate.action == Some(PlayerAction::PassPriority))
}

/// The candidates a loop guard's position is about: the net's previous answer
/// at the seat, if it is one of the menu's (the view is the loop's own, so
/// the menu is the one it looped over) and not passing, and the index it is
/// at; otherwise every candidate but passing.
#[must_use]
pub fn looped_candidates(
    cands: &EncodedCandidates4,
    previous: Option<&PlayerAction>,
) -> (Vec<usize>, Option<usize>) {
    let pass = pass_index(cands);
    let looped = previous.and_then(|action| {
        cands
            .candidates
            .iter()
            .position(|c| c.action.as_ref() == Some(action))
            .filter(|index| Some(*index) != pass)
    });
    let candidates = match looped {
        Some(index) => vec![index],
        None => (0..cands.candidates.len())
            .filter(|index| Some(*index) != pass)
            .collect(),
    };
    (candidates, looped)
}

/// One position of a game.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Position {
    /// [`HARMFUL`] or [`REPEATED_VIEW`].
    pub kind: &'static str,
    /// The record's number of the input that answered the question.
    pub input_n: u64,
    /// The seat that was asked.
    pub seat: u8,
    /// The seat's decision frames before this one in the conversion (0-based).
    pub decision_index: u32,
    /// The seat's frame cursor, as `Step4::step_cursor` in a `--value-only`
    /// conversion of the record with `--include-passive-obs`.
    pub step_cursor: u32,
    /// As `Step4::seat_input`: the index among the record's seat inputs.
    pub seat_input: Option<u32>,
    /// The turn.
    pub turn: u16,
    /// How many candidates the frame has.
    pub n_candidates: usize,
    /// The candidates the sanity test is about, in the frame's order.
    pub candidates: Vec<usize>,
    /// The candidate that passes priority; `None` outside priority.
    pub pass_index: Option<usize>,
    /// The candidate the record's answer is, where it is a single choice.
    pub played_index: Option<usize>,
    /// Who answered, as the frame's provenance says.
    pub source: &'static str,
    /// Why the position is one: the readings or the guard.
    pub evidence: Value,
}

/// What a game gave.
#[derive(Debug)]
pub struct Scanned {
    /// Positions, in the order the game reached them.
    pub positions: Vec<Position>,
    /// Decision frames the replay emitted for the seat filter.
    pub decisions: u64,
    /// Guards that named a decision the replay never reached as a frame.
    pub unmatched_guards: usize,
    /// How the record's hashes were checked before it was read.
    pub check: ReplayCheck,
}

const fn source_name(source: SourceKind4) -> &'static str {
    match source {
        SourceKind4::Net => "Net",
        SourceKind4::House => "House",
        SourceKind4::Forced => "Forced",
        SourceKind4::External => "External",
        SourceKind4::Search => "Search",
    }
}

/// Scans one game with the replay a critic's data is converted by.
///
/// With `seat` only that seat's decisions are looked at (the evaluated net's).
/// `guards` are the loop guards of the game's eval4 row.
///
/// # Errors
/// A record that fails the hash check or the replay: it is named by the
/// reason, never skipped here.
pub fn scan_record(
    record: &[u8],
    game_id: u32,
    sidecar: Option<&[RolloutStepSidecar4]>,
    team_hands: TeamHands,
    seat: Option<u8>,
    guards: &[Guard],
) -> Result<Scanned, String> {
    struct State {
        positions: Vec<Position>,
        frames: u64,
        decisions: [u32; MAX_SEATS],
        /// Per seat, the last answer the net gave: its input and the action.
        last_net: [Option<(u64, PlayerAction)>; MAX_SEATS],
        guard_hits: usize,
    }
    let state = RefCell::new(State {
        positions: Vec::new(),
        frames: 0,
        decisions: [0; MAX_SEATS],
        last_net: std::array::from_fn(|_| None),
        guard_hits: 0,
    });
    let probe = |decision: &DecisionProbe<'_>| {
        let mut state = state.borrow_mut();
        let slot = usize::from(decision.seat).min(MAX_SEATS - 1);
        let index = state.decisions[slot];
        state.decisions[slot] += 1;
        let chosen = decision
            .cands
            .candidates
            .get(usize::from(decision.target.single_idx))
            .and_then(|candidate| candidate.action.clone());
        let mine = seat.is_none_or(|wanted| wanted == decision.seat);
        let single = decision.cands.head == crate::features4::HeadKind4::SingleChoice;
        let at_priority = matches!(decision.pending, Pending::Priority { .. });
        let played = (single
            && usize::from(decision.target.single_idx) < decision.cands.candidates.len())
        .then_some(usize::from(decision.target.single_idx));
        let base = |kind: &'static str, candidates: Vec<usize>, evidence: Value| Position {
            kind,
            input_n: decision.input_n,
            seat: decision.seat,
            decision_index: index,
            step_cursor: decision.step_cursor,
            seat_input: decision.seat_input,
            turn: decision.turn,
            n_candidates: decision.cands.candidates.len(),
            candidates,
            pass_index: if at_priority {
                pass_index(decision.cands)
            } else {
                None
            },
            played_index: played,
            source: source_name(decision.source),
            evidence,
        };
        if mine {
            state.frames += 1;
            if at_priority {
                let readings = harmful_readings(decision.cands);
                if !readings.is_empty() {
                    let candidates = readings.iter().map(|r| r.index).collect();
                    let position = base(HARMFUL, candidates, json!({"readings": readings}));
                    state.positions.push(position);
                }
            }
            for guard in guards
                .iter()
                .filter(|g| g.input_n == decision.input_n && g.seat == decision.seat)
            {
                state.guard_hits += 1;
                let previous = state.last_net[slot].as_ref();
                let (candidates, looped) =
                    looped_candidates(decision.cands, previous.map(|(_, action)| action));
                let evidence = json!({"guard": guard.reason, "visits": guard.visits,
                    "view_hash": guard.view_hash,
                    "looped_input_n": looped.and(previous.map(|(input_n, _)| *input_n)),
                    "looped_index": looped});
                state
                    .positions
                    .push(base(REPEATED_VIEW, candidates, evidence));
            }
        }
        if decision.source == SourceKind4::Net
            && let Some(action) = chosen
        {
            state.last_net[slot] = Some((decision.input_n, action));
        }
    };
    let check = crate::convert4::probe_decisions4(record, game_id, sidecar, team_hands, &probe)?;
    let State {
        positions,
        frames,
        guard_hits,
        ..
    } = state.into_inner();
    let unmatched_guards = guards
        .iter()
        .filter(|g| seat.is_none_or(|wanted| wanted == g.seat))
        .count()
        .saturating_sub(guard_hits);
    Ok(Scanned {
        positions,
        decisions: frames,
        unmatched_guards,
        check,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features4::{Candidate4, HeadKind4, PendingKind4};
    use crate::features11::{
        CAND_FEAT_WIDTH11, OPPONENT_COLUMN, OWN_COLUMN, READ_COLUMN, SIDE_COLUMN,
    };

    fn candidate(
        action: Option<PlayerAction>,
        read: f32,
        side: f32,
        own: f32,
        opp: f32,
    ) -> Candidate4 {
        let mut feat = vec![0.0; CAND_FEAT_WIDTH11];
        feat[READ_COLUMN] = read;
        feat[SIDE_COLUMN] = side;
        feat[OWN_COLUMN] = own;
        feat[OPPONENT_COLUMN] = opp;
        Candidate4 {
            feat,
            action,
            ..Candidate4::default()
        }
    }

    fn menu(candidates: Vec<Candidate4>) -> EncodedCandidates4 {
        EncodedCandidates4 {
            head: HeadKind4::SingleChoice,
            pending_kind: PendingKind4::Priority,
            min_choices: 1,
            max_choices: 1,
            candidates,
            pairs: Vec::new(),
            pair_objects: Vec::new(),
        }
    }

    #[test]
    fn a_harmful_effect_with_only_own_targets_is_a_position() {
        let cands = menu(vec![
            candidate(Some(PlayerAction::PassPriority), 0.0, 0.0, 0.0, 0.0),
            // Read, harmful, two own targets, none on an opponent: reported.
            candidate(None, 1.0, 1.0, 0.25, 0.0),
            // Harmful with an opponent target: fine.
            candidate(None, 1.0, 1.0, 0.25, 0.125),
            // Helpful on own targets: fine.
            candidate(None, 1.0, -1.0, 0.25, 0.0),
            // Not read: the zeros say nothing.
            candidate(None, 0.0, 1.0, 0.0, 0.0),
            // Harmful, read, but no target of its own either: nothing to hit.
            candidate(None, 1.0, 1.0, 0.0, 0.0),
            // Harmful, read, one own target.
            candidate(None, 1.0, 1.0, 0.125, 0.0),
        ]);
        let found = harmful_readings(&cands);
        assert_eq!(found.iter().map(|r| r.index).collect::<Vec<_>>(), [1, 6]);
        assert_eq!((found[0].own, found[0].opponent, found[1].own), (2, 0, 1));
        assert_eq!(pass_index(&cands), Some(0));
        assert_eq!(
            pass_index(&menu(vec![candidate(None, 0.0, 0.0, 0.0, 0.0)])),
            None
        );
    }

    /// A menu of Encoder 10 rows has no columns to read.
    #[test]
    fn narrow_rows_are_not_read() {
        let mut cands = menu(vec![candidate(None, 1.0, 1.0, 0.25, 0.0)]);
        cands.candidates[0].feat.truncate(CAND_FEAT_WIDTH11 - 1);
        assert!(harmful_readings(&cands).is_empty());
    }

    #[test]
    fn guards_are_read_from_both_diagnostics_and_unbound_ones_are_counted() {
        let events = vec![
            json!({"decision_seq": 4, "seat": 1, "reason": "outer_repeated_view",
                "view_hash": "00ab", "visits": 5, "action": "PassPriority",
                "accepted": true, "record_input_n": 42}),
            json!({"decision_seq": 9, "seat": 0, "diagnostic": {"reason": "repeated_view",
                "pending_kind": "Priority", "view_hash": "00cd", "visits": 3},
                "action": "PassPriority", "accepted": true, "record_input_n": 77}),
            // Refused by the table: no input was recorded.
            json!({"decision_seq": 11, "seat": 0, "reason": "outer_repeated_view",
                "accepted": false}),
            // Other fallbacks are no guard.
            json!({"decision_seq": 12, "seat": 0, "diagnostic": {"reason": "model_error"},
                "accepted": true, "record_input_n": 90}),
            json!({"decision_seq": 3, "seat": 0, "reason": "unrepresented_rule",
                "accepted": false}),
        ];
        let (guards, unbound) = guards_of(&events);
        assert_eq!(unbound, 1);
        assert_eq!(
            guards,
            [
                Guard {
                    input_n: 42,
                    seat: 1,
                    reason: "outer_repeated_view".into(),
                    visits: Some(5),
                    view_hash: Some("00ab".into())
                },
                Guard {
                    input_n: 77,
                    seat: 0,
                    reason: "repeated_view".into(),
                    visits: Some(3),
                    view_hash: Some("00cd".into())
                },
            ]
        );
    }

    #[test]
    fn a_guard_is_about_what_looped_or_else_everything_but_passing() {
        let cands = menu(vec![
            candidate(Some(PlayerAction::PassPriority), 0.0, 0.0, 0.0, 0.0),
            candidate(Some(PlayerAction::MulliganKeep), 0.0, 0.0, 0.0, 0.0),
            candidate(Some(PlayerAction::MulliganTake), 0.0, 0.0, 0.0, 0.0),
        ]);
        let (candidates, looped) = looped_candidates(&cands, Some(&PlayerAction::MulliganTake));
        assert_eq!((candidates, looped), (vec![2], Some(2)));
        // The net passed: nothing looped over, so every other candidate is in question.
        let (candidates, looped) = looped_candidates(&cands, Some(&PlayerAction::PassPriority));
        assert_eq!((candidates, looped), (vec![1, 2], None));
        // Its answer is not in the menu, or there is none.
        let (candidates, looped) = looped_candidates(&cands, Some(&PlayerAction::Concede));
        assert_eq!((candidates, looped), (vec![1, 2], None));
        assert_eq!(looped_candidates(&cands, None).0, vec![1, 2]);
    }

    /// A real game, scanned by the conversion's own replay: a guard bound to
    /// one of its priority decisions gives a position there, and one bound to
    /// no decision is counted, not dropped.
    #[test]
    fn a_game_is_scanned_by_the_conversions_replay() {
        use baylee_core::preset::AIProfile;
        use std::time::Duration;
        let a = crate::housedeck::HouseDeck::named("allytifact").unwrap();
        let b = crate::housedeck::HouseDeck::named("victory").unwrap();
        let preset = crate::selfplay::table(31, &a, &b, [AIProfile::SHARP, AIProfile::EXPERT]);
        let played = crate::selfplay::play_with_options(
            &preset,
            "t-sanity11",
            crate::selfplay::Caps {
                answers: 10_000,
                wall: Duration::from_secs(60),
            },
            true,
        );
        assert!(played.outcome.finished(), "{:?}", played.outcome);
        // A priority decision with a pass candidate and something else to do.
        let found = RefCell::new(None);
        crate::convert4::probe_decisions4(
            &played.record,
            1,
            None,
            TeamHands::Private,
            &|d: &DecisionProbe<'_>| {
                if found.borrow().is_none()
                    && matches!(d.pending, Pending::Priority { .. })
                    && pass_index(d.cands).is_some()
                    && d.cands.candidates.len() >= 3
                {
                    *found.borrow_mut() = Some((d.input_n, d.seat, d.cands.candidates.len()));
                }
            },
        )
        .unwrap();
        let (input_n, seat, n_candidates) = found.into_inner().expect("a priority decision");
        let guard = |input_n: u64| Guard {
            input_n,
            seat,
            reason: "outer_repeated_view".into(),
            visits: Some(5),
            view_hash: Some("00ab".into()),
        };
        let scanned = scan_record(
            &played.record,
            1,
            None,
            TeamHands::Private,
            Some(seat),
            &[guard(input_n), guard(u64::MAX)],
        )
        .unwrap();
        assert_eq!(scanned.check, ReplayCheck::Exact);
        assert!(scanned.decisions > 5);
        assert_eq!(scanned.unmatched_guards, 1);
        let looped: Vec<&Position> = scanned
            .positions
            .iter()
            .filter(|p| p.kind == REPEATED_VIEW)
            .collect();
        assert_eq!(looped.len(), 1);
        let position = looped[0];
        assert_eq!((position.input_n, position.seat), (input_n, seat));
        assert_eq!(position.n_candidates, n_candidates);
        let pass = position.pass_index.expect("a pass candidate");
        assert!(!position.candidates.is_empty() && !position.candidates.contains(&pass));
        assert!(position.played_index.is_some_and(|i| i < n_candidates));
        assert_eq!(position.evidence["guard"], "outer_repeated_view");
        assert_eq!(position.evidence["visits"], 5);
        // Every position is the seat's own, and a record that fails its hashes is no scan.
        assert!(scanned.positions.iter().all(|p| p.seat == seat));
        let mut broken = played.record.clone();
        let at = broken.iter().position(|&b| b == b'\n').unwrap() + 1;
        broken.splice(at..at, *b"{\"kind\":\"junk\"}\n");
        assert!(scan_record(&broken, 1, None, TeamHands::Private, None, &[]).is_err());
    }

    #[test]
    fn a_position_serialises_to_the_documented_row() {
        let position = Position {
            kind: HARMFUL,
            input_n: 12,
            seat: 1,
            decision_index: 3,
            step_cursor: 20,
            seat_input: Some(5),
            turn: 4,
            n_candidates: 7,
            candidates: vec![1, 6],
            pass_index: Some(0),
            played_index: Some(0),
            source: "Net",
            evidence: json!({"readings": [Reading { index: 1, side: 1, own: 2, teammate: 0, opponent: 0 }]}),
        };
        let row = serde_json::to_value(&position).unwrap();
        let keys: Vec<&str> = row
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        for key in [
            "kind",
            "input_n",
            "seat",
            "decision_index",
            "step_cursor",
            "seat_input",
            "turn",
            "n_candidates",
            "candidates",
            "pass_index",
            "played_index",
            "source",
            "evidence",
        ] {
            assert!(keys.contains(&key), "{key}");
        }
        assert_eq!(row["kind"], "harmful_no_opponent_target");
        assert_eq!(row["evidence"]["readings"][0]["own"], 2);
    }
}
