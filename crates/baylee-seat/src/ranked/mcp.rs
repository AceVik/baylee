//! Private line protocol between the Ranked runner and its MCP seat worker.
pub use baylee_account::ranked::replica::relay::ModelHandoff;
use baylee_engine::win::GameResult;
use baylee_protocol::v1::{SeatMind, seat_mind};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
pub mod controller;
mod pilot;
pub use pilot::{Cause, ENDED, Ear, GaveUp, Last, McpPilot};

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
    /// The model behind the agent CLI that drives the seat, when the runner
    /// declares it; absent, the seat declares only its MCP controller kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared: Option<Declared>,
    /// How many seconds one question may stay open before the worker gives
    /// the seat up ([`Failure::Silent`]), for a seat another way can take over;
    /// absent, the table's own clock decides.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer_secs: Option<u64>,
}

/// What an operator declares about the model an agent CLI plays the seat
/// with (issue #596). The record names it as a model behind a CLI
/// (`llm_cli`), because the protocol lets an MCP companion declare none.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Declared {
    /// The agent CLI's name, for example `codex`.
    pub provider: String,
    /// The model id the CLI runs.
    pub model: String,
    /// The reasoning effort, or empty.
    #[serde(default)]
    pub effort: String,
}

impl Declared {
    /// The seat mind this declaration stands for.
    #[must_use]
    pub fn mind(&self) -> SeatMind {
        SeatMind {
            kind: seat_mind::Kind::LlmCli.into(),
            provider: self.provider.clone(),
            model: self.model.clone(),
            effort: self.effort.clone(),
            level: String::new(),
        }
    }

    /// The declaration, or why the protocol would refuse it.
    ///
    /// # Errors
    /// The tool or model is empty, or the mind fails
    /// [`baylee_protocol::mind::fault`].
    pub fn checked(self) -> Result<Self, String> {
        if self.provider.is_empty() || self.model.is_empty() {
            return Err("A declared MCP model needs its tool and its model.".to_owned());
        }
        match baylee_protocol::mind::fault(&self.mind()) {
            Some(why) => Err(format!("The declared MCP model is refused: {why}.")),
            None => Ok(self),
        }
    }
}

/// The most one text of a [`Claim`] holds, and the most a note does.
pub const CLAIM_CHARS: usize = 1_500;
/// See [`CLAIM_CHARS`].
pub const NOTE_CHARS: usize = 300;

/// A fault the controller's model reported at a question of its own seat.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    /// The turn of the question.
    pub turn: u32,
    /// The question's kind.
    pub question: String,
    /// Where it showed, in the tool's own words.
    pub kind: Option<String>,
    /// The cards it names.
    pub cards: Vec<String>,
    /// What happened.
    pub observed: String,
    /// What should have happened.
    pub expected: String,
    /// The rule it cites.
    pub rule: Option<String>,
    /// The words of a card or a rule it quotes.
    pub citation: Option<String>,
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
    /// The model left a question open for too long.
    Silent,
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
            Self::Silent => "the model left a question open for too long",
        }
    }
}

/// Worker messages. None include a token or a game view; a note and a claim
/// are the model's own words.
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
    /// The controller's model was asked its first question.
    Playing {
        /// The turn.
        turn: u32,
    },
    /// The model noted something for whoever would play on after it.
    Note {
        /// The turn.
        turn: u32,
        /// Its own words: data.
        text: String,
    },
    /// The model noticed a fault of the program.
    Fault {
        /// What it says.
        claim: Box<Claim>,
    },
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

#[cfg(test)]
mod tests {
    use super::*;

    fn declared() -> Declared {
        Declared {
            provider: "codex".to_owned(),
            model: "gpt-6.1-terra".to_owned(),
            effort: "low".to_owned(),
        }
    }

    #[test]
    fn a_declaration_is_a_model_behind_a_cli() {
        let mind = declared().checked().unwrap().mind();
        assert_eq!(mind.kind, i32::from(seat_mind::Kind::LlmCli));
        assert_eq!(
            (&*mind.provider, &*mind.model, &*mind.effort, &*mind.level),
            ("codex", "gpt-6.1-terra", "low", "")
        );
        assert!(baylee_protocol::mind::fault(&mind).is_none());
    }

    #[test]
    fn a_declaration_the_protocol_refuses_is_refused_here() {
        for bad in ["https://example.invalid/m", "bad model", ""] {
            let mut one = declared();
            one.model = bad.to_owned();
            assert!(one.checked().is_err(), "{bad:?}");
        }
        let mut one = declared();
        one.effort = "sk-ant-abcdefghijklmnopqrstuvwxyz0123".to_owned();
        assert!(one.checked().is_err());
    }

    #[test]
    fn a_declaration_survives_the_pipe_and_may_be_absent() {
        let text = serde_json::to_string(&declared()).unwrap();
        assert_eq!(serde_json::from_str::<Declared>(&text).unwrap(), declared());
        let bare: Declared = serde_json::from_str(r#"{"provider":"codex","model":"m"}"#).unwrap();
        assert!(bare.effort.is_empty());
    }
}
