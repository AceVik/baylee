//! On-disk game records shared by the renderer, local engine and servers.
use baylee_core::preset::GamePreset;
use baylee_engine::choice::PlayerAction;
use baylee_protocol::v1;
use serde::{Deserialize, Serialize};

mod summary;
mod winning;
pub use summary::{Controller, SeatSummary, Summary, deck_colours, summary};
pub use winning::winning_inputs;

/// The shape of a record; a reader refuses one it does not know.
pub const RECORD_VERSION: u32 = 1;

/// Who produced an input.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// The seat's own socket: a player, or a developer driving an AI chair.
    Seat,
    /// The decision clock ran out and the house answered for the seat.
    Clock,
    /// The house AI playing its own chair.
    House,
    /// The house holding an absent player's chair.
    StandIn,
}

/// What changed about who answers a chair.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChairChange {
    /// A socket took an AI chair's controls.
    TakenOver,
    /// A driven chair went back to the house AI.
    Released,
    /// The house sat down for an absent player.
    StoodIn,
    /// The player came back.
    HandedBack,
}

/// What happened to a player's connection while the chair stayed theirs
/// ([`Line::Connection`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionChange {
    /// It was lost; the table waits `wait_secs` before the house sits down,
    /// or, with `None`, holds the game paused until the player is back.
    Lost {
        /// As [`baylee_view::LogEvent::ConnectionLost`] says it.
        wait_secs: Option<u32>,
    },
    /// The player is back before the house took the chair.
    Back,
}

/// What kind of mind a seat's client declared.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MindKind {
    /// A person at a client.
    Human,
    /// The house heuristic, played by a seat bridge.
    House,
    /// A script giving the least answer to every question.
    Scripted,
    /// A language model behind an API.
    LlmApi,
    /// A language model behind an agent CLI. No seat declares it since
    /// 08.12.2026; it stays so old records still read.
    LlmCli,
    /// A new socket answered the seat without saying what it is, after an
    /// earlier one had: what was declared before no longer holds.
    Undeclared,
    /// A controller paired through a game seat MCP companion.
    Mcp,
}

/// What answers a seat, as the seat's own client declared it
/// (`v1::SeatMind`): unverified, checked for its shape only
/// ([`baylee_protocol::mind::fault`]). An empty field is left out.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Mind {
    /// The kind.
    pub kind: MindKind,
    /// An API's protocol (`anthropic`, `openai`); an old record's CLI tool (`claude`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub provider: String,
    /// The exact model id asked for; empty for a CLI's own default.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub model: String,
    /// The effort asked for, as the provider spells it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub effort: String,
    /// The house's level.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub level: String,
}

impl Mind {
    /// A socket that said nothing (see [`MindKind::Undeclared`]).
    #[must_use]
    pub const fn undeclared() -> Self {
        Self {
            kind: MindKind::Undeclared,
            provider: String::new(),
            model: String::new(),
            effort: String::new(),
            level: String::new(),
        }
    }

    /// A declaration as it came over a seat socket, once its shape passes.
    ///
    /// # Errors
    /// The sentence [`baylee_protocol::mind::fault`] refuses it with.
    pub fn from_wire(said: &v1::SeatMind) -> Result<Self, &'static str> {
        if let Some(fault) = baylee_protocol::mind::fault(said) {
            return Err(fault);
        }
        let kind = match v1::seat_mind::Kind::try_from(said.kind) {
            Ok(v1::seat_mind::Kind::Human) => MindKind::Human,
            Ok(v1::seat_mind::Kind::House) => MindKind::House,
            Ok(v1::seat_mind::Kind::Scripted) => MindKind::Scripted,
            Ok(v1::seat_mind::Kind::LlmApi) => MindKind::LlmApi,
            Ok(v1::seat_mind::Kind::LlmCli) => MindKind::LlmCli,
            Ok(v1::seat_mind::Kind::Mcp) => MindKind::Mcp,
            // `fault` refuses both.
            Ok(v1::seat_mind::Kind::Unspecified) | Err(_) => {
                return Err("a declared mind says what kind it is");
            }
        };
        Ok(Self {
            kind,
            provider: said.provider.clone(),
            model: said.model.clone(),
            effort: said.effort.clone(),
            level: said.level.clone(),
        })
    }
}

/// One line of a record.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Line {
    /// The first line: how the game was built.
    Header {
        /// [`RECORD_VERSION`].
        record: u32,
        /// The build that played the game, as `baylee_build::short` says it.
        build: String,
        /// The preset the engine was built from.
        preset: Box<GamePreset>,
        /// The engine's hash before any input.
        hash: String,
        /// Public table digest before any input; `None` in a record from before it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        seen: Option<String>,
        /// Frozen native artifact, absent only in legacy/local records.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        execution: Option<baylee_protocol::execution::Identity>,
    },
    /// One action the engine applied.
    Input {
        /// Position among the record's lines after the header, from 0.
        n: u64,
        /// The host's time as it was last told, milliseconds since the Unix
        /// epoch; 0 when nobody told it.
        at: u64,
        /// The seat the action was applied for.
        seat: u8,
        /// Who produced it.
        by: Source,
        /// The action.
        action: PlayerAction,
        /// The engine's hash after it.
        hash: String,
        /// Public table digest after it; `None` in a record from before it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        seen: Option<String>,
        /// How many lines of the game's log had been sent when this line was
        /// written: a resumed session seals as many before it applies the
        /// line, so the log folds exactly as it did. `None` in a record from
        /// before it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sealed: Option<u32>,
    },
    /// Who answers a chair changed. Not an input: replay passes over it,
    /// resume applies it.
    Chair {
        /// As on [`Line::Input`].
        n: u64,
        /// As on [`Line::Input`].
        at: u64,
        /// The chair.
        seat: u8,
        /// What changed.
        change: ChairChange,
        /// As on [`Line::Input`].
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sealed: Option<u32>,
    },
    /// A player's connection was lost, or came back, while the chair stayed
    /// theirs: what every seat's log says (`Session::connection_lost`,
    /// `Session::connection_back`). Not an input: replay passes over it,
    /// resume says it again.
    Connection {
        /// As on [`Line::Input`].
        n: u64,
        /// As on [`Line::Input`].
        at: u64,
        /// The player's seat.
        seat: u8,
        /// What happened.
        change: ConnectionChange,
        /// As on [`Line::Input`].
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sealed: Option<u32>,
    },
    /// What a seat said about its own hand and its teammates' (#265), as
    /// the session took it (`Session::seat_setting`). The engine never sees
    /// it: replay passes over it, resume says it again, so a teammate is
    /// shown what they were shown.
    Setting {
        /// As on [`Line::Input`].
        n: u64,
        /// As on [`Line::Input`].
        at: u64,
        /// The seat that said it.
        seat: u8,
        /// What it said.
        setting: baylee_view::SeatSetting,
        /// As on [`Line::Input`].
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sealed: Option<u32>,
    },
    /// What a seat's own client says answers it, self-declared and
    /// unverified: written when a socket first says it, and again whenever
    /// that changes. It holds for the seat's [`Source::Seat`] inputs from
    /// here until the seat's next one; a seat with none before an input is
    /// not known. Not an input: replay passes over it.
    DeclaredMind {
        /// As on [`Line::Input`].
        n: u64,
        /// As on [`Line::Input`].
        at: u64,
        /// The seat.
        seat: u8,
        /// What it said.
        mind: Mind,
    },
    /// The game is over. Written once, after the input that ended it.
    End {
        /// As on [`Line::Input`].
        n: u64,
        /// As on [`Line::Input`].
        at: u64,
        /// The winning seats; empty for a draw.
        winners: Vec<u8>,
        /// Why it ended, as the engine names the reason.
        reason: String,
        /// The turn it ended on; `None` in a record from before it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        turn: Option<u32>,
        /// What the game's log adds up to, for statistics: nothing reads it
        /// to play the game again. `None` in a record from before it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        acts: Option<Box<Acts>>,
    },
}

/// What a finished game's log adds up to: who began, and which cards did
/// something, in counts over the whole table.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Acts {
    /// The seat whose turn was the first; `None` for a game that ended before
    /// a turn began.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub began: Option<u8>,
    /// Each card that was cast or played as a land, and how often, in the order
    /// of its index. Pairs and not a map: a tagged line cannot read a map's
    /// numbers back.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cast: Vec<(u32, u32)>,
    /// Each card an ability of which went on the stack, and how often.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub used: Vec<(u32, u32)>,
}

/// Why a replay stopped.
#[derive(Debug, PartialEq, Eq)]
pub enum ReplayError {
    /// A complete line did not parse; `line` counts from 1, header included.
    Unreadable {
        /// The line.
        line: usize,
        /// What the parser said.
        why: String,
    },
    /// The record does not open with a header this build reads.
    NoHeader,
    /// The preset did not build an engine.
    Unbuildable,
    /// The engine refused input `n`.
    Refused {
        /// The input's line number.
        n: u64,
    },
    /// After input `n` (or before any, for `None`) the replay's engine hash
    /// was not the one recorded, and, on a record of another build, its
    /// public table was not the one recorded either during replay.
    Diverged {
        /// The input's line number.
        n: Option<u64>,
        /// The hash the record holds.
        recorded: String,
        /// The hash the replay reached.
        replayed: String,
    },
    /// The record says the game ended at line `n` and the replayed game has
    /// not.
    NotOver {
        /// The end line's number.
        n: u64,
    },
    /// A replay was asked for a seat the table does not have.
    NoSuchSeat {
        /// The seat asked for.
        seat: u8,
    },
}

/// The record's whole lines, parsed: a trailing line without its newline is
/// a record cut off mid-write and is left out.
pub fn lines_of(record: &[u8]) -> impl Iterator<Item = Result<Line, ReplayError>> + '_ {
    let complete = match record.iter().rposition(|&b| b == b'\n') {
        Some(end) => &record[..=end],
        None => &[][..],
    };
    complete
        .split(|&b| b == b'\n')
        .filter(|l| !l.is_empty())
        .enumerate()
        .map(|(i, l)| {
            serde_json::from_slice::<Line>(l).map_err(|e| ReplayError::Unreadable {
                line: i + 1,
                why: e.to_string(),
            })
        })
}
