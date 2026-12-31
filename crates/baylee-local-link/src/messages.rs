//! Messages and checkpoints shared by local and remote duel hosts.
use baylee_core::ids::PlayerId;
use baylee_engine::choice::Pending;
use baylee_engine::engine::DecisionNote;
use baylee_view::{GameStatic, LogTail, PlayerView};

/// Something a host tells the client.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum HostMessage {
    /// The once-per-game payload: seats and the print table.
    Static(Box<GameStatic>),
    /// A fresh snapshot of the game, and the game log's lines that came
    /// with it (#262), when there were any.
    ///
    /// One message and not two because the book reads the lines against the
    /// view of their own frame, and a seat with many lines waiting is sent
    /// several frames repeating one view and `seq`, each with the next part
    /// of the log. Every frame's lines count, whatever becomes of its view.
    View(
        #[serde(
            serialize_with = "baylee_view::ViewFrame::serialize_snapshot",
            deserialize_with = "baylee_view::ViewFrame::deserialize_snapshot"
        )]
        Box<PlayerView>,
        Option<LogTail>,
    ),
    /// A choice addressed to this seat, and what it is about when the host
    /// says so (`docs/protocol/decisions.md` §"What a question is about").
    Choice(Box<Pending>, Option<Box<DecisionNote>>),
    /// Something went wrong; the string is safe to show a player.
    Failed(String),
    /// The table is open: every human seat has prepared it and the shared
    /// entrance has finished. Nothing this seat sends is read before it, which is
    /// why the client holds its outbox until then. It never comes down again
    /// in the same game.
    Curtain,
    /// What an AI seat's mind said beside an answer: a debug engine sends it
    /// to every other seat, a release engine to none
    /// (`docs/protocol/seats.md` §"An AI seat's reasoning").
    AiLog(#[serde(with = "encoded_ai_log")] baylee_protocol::v1::AiLog),
    /// How many watch this table (`docs/protocol/watching.md`
    /// §"Spectators (protocol 26)").
    Spectators(u32),
    /// An admin ended the game (`docs/protocol/administration.md`
    /// §"Acting on a game"), and why: nobody won or lost. The last thing
    /// the table says.
    Closed(String),
    /// A local engine was interrupted for a technical reason. No game result
    /// is inferred; the renderer supplies its own localized explanation.
    Interrupted,
    /// A replay moved other than one step on (`docs/client/replay.md`
    /// §"Replays"): what follows is the table at another moment, told from
    /// its first log line. The client forgets the view it holds and the log
    /// book, takes down the end, places the next board without a glide and
    /// plays no cue across it. Only a the replay host sends it.
    Jump,
    /// Human preparation progress and departure relative to receipt, clock corrected.
    Preparing {
        /// Prepared human seats.
        ready: u32,
        /// Expected human seats.
        total: u32,
        /// Seconds until the common portal departure; none also cancels it.
        starts_in: Option<f64>,
    },
    /// The record lines this seat's inputs became since it was last sent a
    /// view (`v1::SeatInputs`, #574), oldest first: what the mana stream
    /// joins the game's record on. Last, as every variant added after the
    /// others: a worker frame names a variant by its place.
    Applied(Vec<Applied>),
}

/// One record line a seat's input became, and who answered it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Applied {
    /// The record line's `n`.
    pub n: u64,
    /// Who answered for the seat.
    pub by: baylee_protocol::mana::By,
}

/// What a restart needs to rebuild a game this client hosts
/// (`baylee_client_core::resume::Game::Local`).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ResumePoint {
    /// The record's file among the kept records.
    pub record: String,
    /// The local seat.
    pub seat: PlayerId,
    /// What each seat is called.
    pub names: Vec<String>,
    /// The engine's hash now, as the record writes it.
    pub hash: String,
}

/// Protobuf's debug note travels unchanged inside a private worker frame.
mod encoded_ai_log {
    use prost::Message as _;
    use serde::{Deserialize as _, Serialize as _};

    pub(super) fn serialize<S: serde::Serializer>(
        note: &baylee_protocol::v1::AiLog,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        note.encode_to_vec().serialize(serializer)
    }

    pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<baylee_protocol::v1::AiLog, D::Error> {
        let bytes = Vec::<u8>::deserialize(deserializer)?;
        baylee_protocol::v1::AiLog::decode(bytes.as_slice()).map_err(serde::de::Error::custom)
    }
}
