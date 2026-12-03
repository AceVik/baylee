//! Launching and verifying the 24 Advent Calendar puzzles (doors `1..=24`)
//! on a real [`Session`].
//!
//! The catalogue and each door's deterministic preset live in `baylee-advent`
//! and are re-exported here, so the gateway's verifier and the desktop engine
//! start from the same preset. Every puzzle runs on real `baylee-engine` rules
//! against a frozen, zero-noise House-AI opponent, so local play
//! (`LocalHost` / `ProcessHost`) and gateway verification produce
//! bit-identical results.

use baylee_core::ids::PlayerId;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::win::Victor;

pub use baylee_advent::{
    AdventPuzzleMeta, DOORS, LocalizedText, MAX_SOLUTION_ACTIONS, PuzzleDifficulty, PuzzleError,
    catalog, meta, preset,
};

use crate::Session;

#[cfg(test)]
mod tests;

/// Launches a deterministic local [`Session`] for `door` (`1..=24`).
///
/// # Errors
/// Returns [`PuzzleError`] if the door is invalid, a card is missing, or the
/// engine refuses the preset.
pub fn launch_local(door: u8) -> Result<Session, PuzzleError> {
    let preset = preset(door)?;
    let mut session = Session::new(&preset).ok_or(PuzzleError::SessionInit(door))?;
    let meta = meta(door).ok_or(PuzzleError::InvalidDoor(door))?;
    session.describe(
        format!("advent-door-{door:02}"),
        vec!["You".to_string(), meta.opponent.en.to_string()],
    );
    Ok(session)
}

/// Replays `actions` against the real `baylee-engine` and deterministic House-AI
/// for `door` (`1..=24`), returning `Ok(true)` iff Seat 0 wins cleanly.
///
/// Seat automation (`action.is_automation_setting()`: a priority hold, an
/// ability yield or standing answer) is replayed where the trace has it, as a
/// live table applies it. A hold makes the engine pass for the seat, and those
/// passes are not in the trace: skipping the hold left the replay waiting at
/// a priority the player's own table had passed, so a real win played with
/// "let the stack resolve" failed verification.
///
/// # Errors
/// Returns [`PuzzleError::InvalidDoor`] for out-of-range doors,
/// [`PuzzleError::TooManyActions`] when `actions.len() > MAX_SOLUTION_ACTIONS`,
/// or [`PuzzleError::MissingCard`] / [`PuzzleError::SessionInit`] on setup failure.
pub fn verify_solution(door: u8, actions: &[PlayerAction]) -> Result<bool, PuzzleError> {
    if !(1..=DOORS).contains(&door) {
        return Err(PuzzleError::InvalidDoor(door));
    }
    if actions.len() > MAX_SOLUTION_ACTIONS {
        return Err(PuzzleError::TooManyActions);
    }
    let mut session = launch_local(door)?;
    session.discard_frames();
    let seat = PlayerId::new(0);
    let _ = session.pump();
    for action in actions {
        if matches!(session.pending(), Pending::GameOver(_)) {
            break;
        }
        if session.act(seat, action.clone()).is_err() {
            return Ok(false);
        }
        if session.needs_pump() {
            let _ = session.pump();
        }
    }
    if session.needs_pump() {
        let _ = session.pump();
    }
    Ok(matches!(
        session.pending(),
        Pending::GameOver(result) if result.winner == Some(Victor::Player(seat))
    ))
}
