//! The Mana-AI's comparison channel: how often the client's net and the
//! heuristic planner parted in a payment, and a few of the situations they
//! parted in (contract [`CONTRACT`], a sibling of the mana stream,
//! [`crate::mana`]).
//!
//! The payment stream's contract is closed (an unknown line kind is
//! refused, and a refusal makes its sender give up for the game), so these
//! batches have a contract and a route of their own
//! (`POST /games/{game}/mana/compare`) and never travel with it. A batch
//! carries the model's identity, the player's switch and the game's format,
//! the counts since the last batch, and at most [`MAX_SAMPLES`] samples, each
//! the opaque bytes `baylee_ai::mana::Sample` writes (model, both picks, the
//! scores and the net's row inputs), as standard base64. This crate does not
//! read inside a sample: it holds one to its size and its four-byte magic.
//!
//! The gateway attaches who played exactly as it does to the mana stream (a
//! pseudonymous key, never the account); a batch names no player.

use std::collections::BTreeMap;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};

use crate::mana::Client;

/// The contract a batch is written to: the name the training side reads it
/// by. A change to the shape is a new name.
pub const CONTRACT: &str = "mana_compare_v1";

/// The route a batch is posted to, for game `game`.
#[must_use]
pub fn path(game: &str) -> String {
    format!("/games/{game}/mana/compare")
}

/// The route's pattern, as the gateway's router names it.
pub const ROUTE: &str = "/games/{game}/mana/compare";

/// The most samples one batch holds.
pub const MAX_SAMPLES: usize = 8;

/// The most bytes one decoded sample has (`baylee_ai::mana::SAMPLE_MOST` is
/// about 2.9 kB).
pub const MAX_SAMPLE_BYTES: usize = 3072;

/// The most bytes of the samples of one batch, decoded: what a sender takes
/// from its ledger.
pub const MAX_SAMPLES_BYTES: usize = 24 * 1024;

/// The most bytes a batch's body has.
pub const MAX_BATCH_BYTES: usize = 48 * 1024;

/// The most characters of the model's name.
pub const MAX_MODEL: usize = 64;

/// The most batches the gateway keeps of one seat of one game.
pub const MAX_BATCHES_PER_SEAT: u32 = 40;

/// The most samples the gateway keeps of one seat of one game.
pub const MAX_SAMPLES_PER_SEAT: u32 = 200;

/// The four bytes every sample begins with.
const MAGIC: &[u8; 4] = b"MCS1";

/// What the player's switch can say.
pub const MODES: [&str; 2] = ["net", "heuristic"];

/// A batch of comparison data, as a client sends it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Batch {
    /// [`CONTRACT`].
    pub contract: String,
    /// The client that wrote it (the mana stream's description).
    pub client: Client,
    /// The model's identity (`baylee_ai::mana::ModelId`'s text), or why
    /// there is none.
    pub model: String,
    /// The player's switch: `net` or `heuristic` (see [`MODES`]).
    pub mode: String,
    /// The game's format, `FormatId as u8`, where the client knew it.
    pub format: Option<u8>,
    /// The seat the batch is of: the sender's own.
    pub seat: u8,
    /// How many seats the game has.
    pub seats: u8,
    /// What was counted since the last batch.
    pub counts: Counts,
    /// The samples, each as standard base64 of its bytes.
    pub samples: Vec<String>,
}

/// What was counted since the last batch.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Counts {
    /// Payments asked for.
    pub decisions: u32,
    /// Of them, those the net scored beside the heuristic.
    pub compared: u32,
    /// Compared, and the net picked another payment than the heuristic.
    pub disagreements: u32,
    /// Decisions the net's pick was played in.
    pub played_net: u32,
    /// Decisions the heuristic's was played in while the net was on.
    pub fallbacks: u32,
    /// Samples the client dropped because too many were waiting.
    pub samples_dropped: u32,
    /// Why a decision was not compared, by the reason's name; only reasons
    /// that happened.
    pub outside: BTreeMap<String, u32>,
}

/// Why a batch is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unfit {
    /// Another [`CONTRACT`].
    Contract,
    /// More samples than [`MAX_SAMPLES`], or none and no decisions.
    Samples,
    /// A sample that is not base64, over [`MAX_SAMPLE_BYTES`] or without its
    /// magic.
    Sample,
    /// A text over its bound or outside the printable ASCII, or a mode that
    /// is none of [`MODES`].
    Text,
    /// A seat out of range for the game's seats.
    Seat,
}

impl Unfit {
    /// The sentence a refusal says.
    #[must_use]
    pub const fn says(self) -> &'static str {
        match self {
            Self::Contract => "unknown contract",
            Self::Samples => "a batch lists too much or says nothing",
            Self::Sample => "a sample that is malformed or too large",
            Self::Text => "a text over its bound or a mode of none",
            Self::Seat => "a seat out of range",
        }
    }
}

/// Whether `text` is a short printable name.
fn name(text: &str, max: usize) -> bool {
    text.len() <= max && text.bytes().all(|b| (32..=126).contains(&b))
}

impl Counts {
    /// Whether nothing was counted.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl Batch {
    /// Whether the batch keeps to its contract, shape and bounds. Checks
    /// the base64 of each sample and its length and magic, not what is
    /// inside it.
    ///
    /// # Errors
    ///
    /// The first [`Unfit`] found.
    pub fn check(&self) -> Result<(), &'static str> {
        self.fit().map_err(Unfit::says)
    }

    /// [`Self::check`], with the reason as a value.
    ///
    /// # Errors
    ///
    /// The first [`Unfit`] found.
    pub fn fit(&self) -> Result<(), Unfit> {
        if self.contract != CONTRACT {
            return Err(Unfit::Contract);
        }
        if self.samples.len() > MAX_SAMPLES || (self.samples.is_empty() && self.counts.is_empty())
        {
            return Err(Unfit::Samples);
        }
        if self.seats == 0 || self.seats > 16 || self.seat >= self.seats {
            return Err(Unfit::Seat);
        }
        self.client.check().map_err(|_| Unfit::Text)?;
        if self.model.is_empty()
            || !name(&self.model, MAX_MODEL)
            || !MODES.contains(&self.mode.as_str())
            || self.counts.outside.len() > 32
            || self
                .counts
                .outside
                .keys()
                .any(|k| k.is_empty() || !name(k, 32))
        {
            return Err(Unfit::Text);
        }
        for sample in &self.samples {
            // A sample of at most 3072 bytes is at most 4096 characters.
            if sample.len() > MAX_SAMPLE_BYTES.div_ceil(3) * 4 {
                return Err(Unfit::Sample);
            }
            let bytes = STANDARD.decode(sample).map_err(|_| Unfit::Sample)?;
            if bytes.len() > MAX_SAMPLE_BYTES || !bytes.starts_with(MAGIC) {
                return Err(Unfit::Sample);
            }
        }
        Ok(())
    }
}

/// A sample's bytes as a batch carries them.
#[must_use]
pub fn encode(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}
