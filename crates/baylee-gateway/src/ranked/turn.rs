//! When a gateway with a newer release may restart among its ranked matches.
//!
//! A mirrored match goes on while one of its two hosts is away, and pauses
//! while both are. Both learn of a release within minutes of each other, and
//! Central notices a host that went only after most of a minute, so they take
//! turns: time is cut in windows, and for each match a window is one host's or
//! the other's, by a coin both can throw without a word between them. A host
//! goes in a window that is its own for every match it plays.

use super::Shared;
use sha2::{Digest as _, Sha256};
use std::time::Duration;
use uuid::Uuid;

/// The length of a window, in seconds.
const WINDOW: u64 = 300;
/// How far into a window a restart may still begin: it is over, the engines
/// attached, before the other host's window starts.
const BEGINS_WITHIN: u64 = 180;
/// The most a restart waits for its turn or for a match that is being set up.
/// A host of many matches would wait for ever, and a match both hosts left
/// goes on when they are back.
const PATIENCE: Duration = Duration::from_mins(30);

/// Whether the window at `now` is this host's for the match `id`.
fn mine(id: Uuid, primary: bool, now: u64) -> bool {
    let mut coin = Sha256::new();
    coin.update(b"baylee/ranked/restart-turn/v1\0");
    coin.update(id.as_bytes());
    coin.update((now / WINDOW).to_be_bytes());
    now % WINDOW < BEGINS_WITHIN && (coin.finalize()[0] & 1 == 0) == primary
}

/// What a restart for the release that waits here still waits for, beside the
/// games it would end (`keep::Restart`). Asked at the moment it is answered:
/// a word from before the release was ready would not have counted this.
pub(crate) fn restart_waits(state: &Shared) -> Option<&'static str> {
    let since = state.supervised.as_ref()?.ready_since()?;
    if since.elapsed() >= PATIENCE {
        return None;
    }
    if state.ranked.setting_up() {
        return Some("a ranked match is being set up");
    }
    let now = crate::auth::now_secs();
    let theirs = state.lobby.lock().running().any(|game| {
        game.ranked
            .and_then(|binding| Some((binding.id, binding.replica?.primary())))
            .is_some_and(|(id, primary)| !mine(id, primary, now))
    });
    theirs.then_some("the other host of a ranked match goes first")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_hosts_of_a_match_never_have_the_same_turn_and_each_has_one() {
        for id in (0..40).map(|_| Uuid::now_v7()) {
            let mut turns = [0; 2];
            for now in (1_798_000_000..1_798_000_000 + 24 * WINDOW).step_by(7) {
                let [lead, standby] = [true, false].map(|primary| mine(id, primary, now));
                assert!(!(lead && standby));
                turns[0] += u32::from(lead);
                turns[1] += u32::from(standby);
                if now % WINDOW >= BEGINS_WITHIN {
                    assert!(!lead && !standby, "too late in the window");
                }
            }
            assert!(turns.iter().all(|&count| count > 0), "{turns:?}");
        }
    }
}
