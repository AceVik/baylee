//! Private line protocol between the Ranked runner and its MCP seat worker.
pub use baylee_account::ranked::replica::relay::ModelHandoff;
use baylee_engine::win::GameResult;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
mod pilot;
pub use pilot::McpPilot;

/// Initial control frame. Only the handoff ticket crosses the private pipe.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Bootstrap {
    /// Origin verified by the runner's native Central session.
    pub central_origin: String,
    /// Loopback endpoint for the approved external controller.
    pub bind: SocketAddr,
    /// The digest of this worker's one-time client enrollment bearer.
    pub enrollment_sha256: String,
    /// UNIX timestamp when the seat's MCP credential retires.
    pub expires_unix: u64,
    /// The first single-use Central ranked socket ticket and its scope.
    pub handoff: ModelHandoff,
}

/// What the private worker can measure without the controller's model data.
#[derive(Default, Deserialize, Serialize)]
pub struct Counts {
    /// The last turn observed in the seat's projected view.
    pub turns: u32,
    /// Distinct authoritative decisions delivered to the worker.
    pub decisions: u32,
    /// Submissions accepted by the engine.
    pub accepted: u32,
    /// Submissions explicitly refused by the engine.
    pub refused: u32,
}

/// A reportable worker failure. The control pipe carries only fixed diagnoses.
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Failure {
    /// The local listener stopped unexpectedly.
    Listener,
    /// Central's relay closed or gave no replacement ticket.
    Relay,
    /// The engine refused this client's protocol.
    Compatibility,
    /// The engine closed the seat before giving a result.
    Closed,
    /// The engine asked a question without a guarded decision ID.
    Decision,
    /// The worker lost its supervisor or was retired.
    Supervision,
    /// The engine's terminal message could not be recorded.
    Result,
}

impl Failure {
    /// A fixed diagnostic safe for the runner's transcript.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::Listener => "the local HTTP listener ended unexpectedly",
            Self::Relay => "the Central relay disconnected",
            Self::Compatibility => "the engine build is incompatible",
            Self::Closed => "the engine closed the seat",
            Self::Decision => "the engine omitted a guarded decision ID",
            Self::Supervision => "the worker's control pipe, enrollment or lifetime ended",
            Self::Result => "the worker could not record the terminal result",
        }
    }
}

/// Worker messages. None include a token or a game view.
#[derive(Deserialize, Serialize)]
#[serde(tag = "event", rename_all = "snake_case", deny_unknown_fields)]
pub enum Event {
    /// The private HTTP listener is ready for one-time client enrollment.
    Ready {
        /// Port selected by the listener.
        port: u16,
    },
    /// The socket needs a fresh ticket for the same game and generation.
    TicketNeeded,
    /// The worker stopped before delivering a result.
    Failed {
        /// A static worker diagnosis.
        reason: Failure,
    },
    /// The engine delivered the game's authoritative terminal result.
    Ended {
        /// The game engine's result.
        result: GameResult,
        /// Number of Central relay connections opened.
        dials: u32,
        /// Measurements taken at the worker's engine boundary.
        counts: Counts,
    },
}
