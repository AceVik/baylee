//! A situation's payments played out in engine forks, the house in every
//! chair, in several worlds: the paired outcome of an alternative against
//! the planner's payment.
//!
//! A world is one seed: every card the seat cannot see is dealt again from
//! it (`DeckKnowledge::Known`), the same for every payment. The house plays
//! every chair from the cast on, the seat's own too, so what a payment
//! leaves open is worth what the house makes of it, and the house rarely
//! holds mana for the other side's turn.
use std::time::Instant;

use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::engine::DeckKnowledge;
use baylee_gamehost::Session;

use super::stats::Stats;

/// House answers one playout may take.
const ANSWER_CAP: usize = 60_000;

/// Where a payment is made: the table, the seat and the spell.
pub(super) struct At<'a> {
    pub session: &'a Session,
    pub player: PlayerId,
    pub card: ObjectId,
}

/// Whether the seat won the game `actions` and the cast lead to in the world
/// of `seed`; `None` when the table refused an answer or the game did not end.
fn play(at: &At<'_>, actions: &[PlayerAction], seed: u64, stats: &mut Stats) -> Option<bool> {
    let started = Instant::now();
    let Ok(mut fork) = at.session.fork_for(at.player, DeckKnowledge::Known, seed) else {
        stats.bump("fork_refused");
        return None;
    };
    for action in actions
        .iter()
        .cloned()
        .chain([PlayerAction::CastSpell { card: at.card }])
    {
        if fork.act_slice(at.player, action, 0).is_err() {
            stats.bump("payment_refused_in_world");
            return None;
        }
    }
    let seats = u8::try_from(at.session.state().players.len()).unwrap_or(u8::MAX);
    for seat in 0..seats {
        fork.release(PlayerId::new(seat));
    }
    let mut answers = 0;
    let mut won = None;
    while answers < ANSWER_CAP {
        if let Pending::GameOver(result) = fork.pending() {
            won = Some(fork.winning_seats(*result).contains(&at.player));
            break;
        }
        let mut answered = fork.pump_at_most(64);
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
    stats.bump("playouts");
    stats.sum("playout_seconds", started.elapsed().as_secs_f64());
    stats.sum_count("playout_answers", answers);
    won
}

/// Plays the planner's payment and each of `alternatives` (with whether it
/// dominates the planner's) in `worlds` worlds, and tallies the pairs into
/// the game's cluster.
pub(super) fn paired(
    at: &At<'_>,
    planner: &[PlayerAction],
    alternatives: &[(&[PlayerAction], bool)],
    worlds: usize,
    stats: &mut Stats,
) {
    stats.bump("rolled_situations");
    for world in 0..worlds as u64 {
        let seed = (at.session.snapshot_hash() ^ 0x6d61_6e61_5f77_3130)
            .wrapping_add(world.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let Some(base) = play(at, planner, seed, stats) else {
            continue;
        };
        for &(actions, dominating) in alternatives {
            let Some(other) = play(at, actions, seed, stats) else {
                continue;
            };
            let difference = f64::from(i8::from(other) - i8::from(base));
            stats.pair("alternative_minus_planner", difference);
            if dominating {
                stats.pair("dominating_minus_planner", difference);
            } else {
                stats.pair("front_minus_planner", difference);
            }
        }
    }
}
