//! The running table, record and replay of one game.

use serde::Deserialize;

/// One running game.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct RunningGame {
    /// Game id.
    pub id: String,
    /// Engine on this machine.
    pub local: bool,
    /// Ranked replicas.
    pub two_hosts: bool,
    /// Engine attached.
    pub engine: bool,
    /// Seats with a socket.
    pub sockets: Vec<usize>,
    /// Visible spectators.
    pub spectators: u32,
    /// Questions still open.
    pub waiting: Vec<WaitingSeat>,
    /// Sample times, Unix seconds.
    pub at: Vec<u64>,
    /// CPU and RSS in sample order.
    pub samples: Option<super::answers::GameSamples>,
    /// Turn number.
    pub turn: Option<u32>,
    /// Active seat.
    pub active: Option<u32>,
    /// Actions that moved the game.
    pub actions: Option<u64>,
    /// Life totals in seat order.
    pub life: Option<Vec<i32>>,
    /// First log index.
    pub first: Option<u32>,
    /// Spectator log, a JSON object per line.
    pub lines: Vec<String>,
}

/// A question the engine waits for.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WaitingSeat {
    /// Seat number.
    pub seat: usize,
    /// Age of this question.
    pub waited_ms: u64,
}

/// Lines of a finished record.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct RecordPage {
    /// The record's JSON objects in order.
    pub lines: Vec<serde_json::Value>,
    /// Offset to ask for next.
    pub next: Option<usize>,
    /// Lines in this record.
    pub total: usize,
}

/// The public replay and what happened by turn.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct GameTimeline {
    /// Last public figures of each turn.
    pub turns: Vec<TurnPoint>,
    /// How far the replay reached.
    pub stop: String,
    /// Relative path to the public tape.
    pub tape: String,
}

/// One turn.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct TurnPoint {
    /// Turn number.
    pub turn: u32,
    /// Active seat.
    pub active: u8,
    /// Figures in seat order.
    pub seats: Vec<SeatPoint>,
}

/// What a spectator knows.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct SeatPoint {
    /// Life total.
    pub life: i32,
    /// Cards in hand.
    pub cards: u32,
    /// Cards in library.
    pub library: u32,
    /// Elapsed time before this seat's inputs in the turn.
    pub used_ms: u64,
}
