//! Private worker messages for separately controlled offline chairs. Only the
//! client-side grant holder chooses a seat. The worker checks it on every move.
use baylee_core::{
    ids::{PlayerId, SeatSet},
    preset::{GamePreset, SeatCapabilities, SeatController},
};
use baylee_engine::{choice::Pending, win::GameResult};
use serde::{Deserialize, Serialize};

/// One external controller installed for the lifetime of a game process.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ExternalSeat {
    /// Assigned chair, distinct from the renderer.
    pub seat: PlayerId,
    /// Nonzero grant generation. Replacing the controller increases it.
    pub generation: u64,
}

/// Validate before allocating any per-seat readers or accepting commands.
///
/// # Errors
/// An external chair is duplicated, privileged, automated or outside the table.
pub fn validate(
    preset: &GamePreset,
    renderer: PlayerId,
    seats: &[ExternalSeat],
) -> Result<(), String> {
    if seats.len() > usize::from(SeatSet::MAX_SEAT) {
        return Err("too many external seats".into());
    }
    let mut seen = SeatSet::default();
    for controller in seats {
        let seat = controller.seat;
        if controller.generation == 0
            || seat == renderer
            || seat.get() > SeatSet::MAX_SEAT
            || seen.contains(seat)
            || !preset
                .seats
                .get(usize::from(seat.get()))
                .is_some_and(|spec| {
                    matches!(
                        spec.controller,
                        SeatController::Human { .. } | SeatController::Open
                    ) && spec.capabilities == SeatCapabilities::default()
                })
        {
            return Err("invalid external seat assignment".into());
        }
        seen.insert(seat);
    }
    Ok(())
}

/// Disposition of a particular attempted move, resolved at the authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ExternalStatus {
    /// The engine applied the move.
    Accepted,
    /// The engine or seat contract refused the move.
    Illegal,
    /// The seat no longer owes this decision.
    Stale,
    /// No current controller matches the binding.
    Expired,
    /// This request number already identifies a different move.
    Conflict,
    /// The bounded receipt history no longer covers this request number.
    OutcomeUnknown,
}

/// Internal routing only. The public agent adapter projects events from its
/// own binding into the public schema and never serializes a worker event.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ExternalEvent {
    /// Roster and authorized printing table, before the state that uses them.
    Static {
        /// Receiving seat.
        seat: PlayerId,
        /// Current binding generation.
        generation: u64,
        /// Private local roster. Public presentation must alias player names.
        statics: Box<baylee_view::GameStatic>,
    },
    /// Latest seat view and the precise open offer, if this seat owes one.
    State {
        /// Receiving seat.
        seat: PlayerId,
        /// Current binding generation.
        generation: u64,
        /// Reconstructed exclusively from this seat's routed frames.
        #[serde(
            serialize_with = "baylee_view::ViewFrame::serialize_snapshot",
            deserialize_with = "baylee_view::ViewFrame::deserialize_snapshot"
        )]
        view: Box<baylee_view::PlayerView>,
        /// Per-seat decision anchor and the engine's offer.
        decision: Option<(u64, Box<Pending>)>,
    },
    /// Result of a submitted move (also returned on a matching retry).
    Receipt {
        /// Sending seat.
        seat: PlayerId,
        /// Generation that submitted this move.
        generation: u64,
        /// Monotonic request number within the binding.
        request: u64,
        /// Authoritative disposition.
        status: ExternalStatus,
    },
    /// The game ended normally.
    Terminal {
        /// Receiving seat.
        seat: PlayerId,
        /// Current generation.
        generation: u64,
        /// Engine result shared with this seat.
        result: GameResult,
    },
    /// What the table told this seat since the last of these, sent before
    /// the state it led to. A search that reveals a card is told here alone:
    /// no view names a card that went to a hand.
    Log {
        /// Receiving seat.
        seat: PlayerId,
        /// Current generation.
        generation: u64,
        /// This seat's own lines, in the order they were written.
        tail: baylee_view::LogTail,
    },
}
