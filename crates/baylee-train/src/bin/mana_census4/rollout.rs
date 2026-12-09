//! A situation's payments played out in engine forks, the house in every
//! chair: what a fork costs, whether two payments' forks merge by snapshot
//! hash at the seat's next turn, and the paired outcome.
//!
//! The forks see the real hidden cards (`DeckKnowledge::Known`) re-dealt from
//! one seed per situation, the same for every payment. That is a measurement
//! of the engine and of effect size, not a fair label.
use std::time::Instant;

use baylee_client_core::manaplan::Plan;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::engine::DeckKnowledge;
use baylee_gamehost::Session;
use baylee_train::netplay4::{Script4, ScriptAnswer4};
use baylee_view::PlayerView;

use super::stats::Stats;

/// House answers one playout may take.
const ANSWER_CAP: usize = 40_000;

/// Where a payment is made: the table, the seat's view of it and the spell.
pub(super) struct At<'a> {
    pub session: &'a Session,
    pub view: &'a PlayerView,
    pub player: PlayerId,
    pub card: ObjectId,
}

struct Played {
    /// The snapshot hash when the seat's next turn began.
    next_turn: Option<u64>,
    /// The snapshot hash and whether the seat won, at the game's end.
    end: Option<(u64, bool)>,
}

fn play(at: &At<'_>, plan: &Plan, seed: u64, stats: &mut Stats) -> Option<Played> {
    let At {
        session,
        view,
        player,
        card,
    } = *at;
    let started = Instant::now();
    let Ok(mut fork) = session.fork_for(player, DeckKnowledge::Known, seed) else {
        stats.bump("fork_refused");
        return None;
    };
    stats.sum("fork_seconds", started.elapsed().as_secs_f64());
    stats.bump("forks");
    let (first, mut script) = Script4::begin(view, plan, PlayerAction::CastSpell { card })?;
    if fork.act_slice(player, first, 0).is_err() {
        stats.bump("script_first_tap_refused");
        return None;
    }
    let mut cast = false;
    for _ in 0..128 {
        let Some((pending, seen)) = fork.view_for_with_context(player) else {
            break;
        };
        let answer = script.next(&seen, &pending);
        let done = matches!(answer, ScriptAnswer4::Then(_));
        let Some(action) = answer.action().cloned() else {
            break;
        };
        if fork.act_slice(player, action, 0).is_err() {
            break;
        }
        if done {
            cast = true;
            break;
        }
    }
    if !cast {
        stats.bump("script_did_not_cast");
        return None;
    }
    stats.bump("scripts_cast");
    stats.sum("script_seconds", started.elapsed().as_secs_f64());
    let seats = u8::try_from(session.state().players.len()).unwrap_or(u8::MAX);
    for seat in 0..seats {
        fork.release(PlayerId::new(seat));
    }
    let turn = fork.state().turn.number;
    let mut played = Played {
        next_turn: None,
        end: None,
    };
    let mut answers = 0;
    while answers < ANSWER_CAP {
        if let Pending::GameOver(result) = fork.pending() {
            let won = fork.winning_seats(*result).contains(&player);
            played.end = Some((fork.snapshot_hash(), won));
            break;
        }
        let state = fork.state();
        if played.next_turn.is_none() && state.turn.number > turn && state.turn.active == player {
            played.next_turn = Some(fork.snapshot_hash());
            stats.sum("to_next_turn_seconds", started.elapsed().as_secs_f64());
            stats.sum_count("to_next_turn_answers", answers);
            stats.bump("reached_next_turn");
        }
        let mut answered = fork.pump_at_most(1);
        if answered == 0 {
            // A chair answered from outside (a net's or a person's in the
            // record) has no agent to release: the house answers for it.
            let asked = fork.awaited().iter().next();
            let moved = asked
                .and_then(|seat| Some((seat, fork.house_action(seat)?)))
                .is_some_and(|(seat, action)| fork.act_slice(seat, action, 0).is_ok());
            if !moved {
                stats.bump("playout_stuck");
                break;
            }
            answered = 1;
        }
        answers += answered;
    }
    stats.sum("playout_seconds", started.elapsed().as_secs_f64());
    stats.sum_count("playout_answers", answers);
    if played.end.is_some() {
        stats.bump("playouts_finished");
    }
    Some(played)
}

/// Plays `planner`'s payment and each of `alternatives` (with whether it
/// dominates the planner's) in the same world, and tallies the pairs.
pub(super) fn paired(
    at: &At<'_>,
    planner: &Plan,
    alternatives: &[(&Plan, bool)],
    twin: Option<&Plan>,
    stats: &mut Stats,
) {
    stats.bump("rolled_situations");
    let session = at.session;
    let seed = session.snapshot_hash() ^ 0x6d61_6e61_5f6d_3030;
    let Some(base) = play(at, planner, seed, stats) else {
        return;
    };
    // The same payment in the same world twice: is a fork deterministic?
    if let Some(again) = play(at, planner, seed, stats) {
        stats.bump("determinism_checks");
        if again.end.map(|end| end.0) != base.end.map(|end| end.0) {
            stats.bump("determinism_broken");
        }
    }
    if let Some(other) = twin.and_then(|plan| play(at, plan, seed, stats)) {
        stats.bump("twin_pairs");
        if base.next_turn.is_some() && base.next_turn == other.next_turn {
            stats.bump("twin_merged_at_next_turn");
        }
        if base.end.is_some() && base.end.map(|end| end.0) == other.end.map(|end| end.0) {
            stats.bump("twin_same_final_state");
        }
        if base.end.map(|end| end.1) != other.end.map(|end| end.1) {
            stats.bump("twin_outcome_differs");
        }
    }
    for &(plan, dominating) in alternatives {
        let Some(other) = play(at, plan, seed, stats) else {
            continue;
        };
        stats.bump("pairs");
        if let (Some(a), Some(b)) = (base.next_turn, other.next_turn) {
            stats.bump("pairs_at_next_turn");
            if a == b {
                stats.bump("pairs_merged_at_next_turn");
                if let (Some(x), Some(y)) = (base.end, other.end)
                    && x.0 != y.0
                {
                    stats.bump("merge_unsound");
                }
            }
        }
        if let (Some(x), Some(y)) = (base.end, other.end) {
            stats.bump("pairs_finished");
            if x.0 == y.0 {
                stats.bump("pairs_same_final_state");
            }
            let difference = f64::from(i8::from(y.1) - i8::from(x.1));
            if x.1 != y.1 {
                stats.bump("pairs_outcome_differs");
            }
            stats.sum("alternative_minus_planner", difference);
            if dominating {
                stats.bump("dominating_pairs_finished");
                stats.sum("dominating_minus_planner", difference);
            }
        }
    }
}
