//! Which weights run: the file built into the binary, or one handed in, each
//! taken only when its checksum is the one that came with it.
//!
//! **Swapping the model needs no code change.** `models/mana-v2.bmn` and its
//! sidecar `models/mana-v2.bmn.sum` are the two files to replace (the bench
//! binary's `sum` subcommand writes the sidecar: `mana_bench sum <file>`).
//! Width and rounds are read from the file; every buffer is sized from them.
//! What a new file may *not* change without code is the row
//! ([`crate::shape2`]): its columns and scales are the net's inputs.
//!
//! The checksum is FNV-1a over the whole file, 64 bits. It tells a truncated
//! or mixed-up file from the right one; it is no signature. A file that
//! arrives over the network is to be trusted by the channel it came through
//! (the client's sealed update channel), not by this number.
//!
//! [`ModelId`] names the weights in telemetry: a sample that says which
//! model picked can be re-scored and re-labelled later.

use crate::fast::PackedNet;
use crate::net2::{self, Net};

/// The weights built into the binary.
#[cfg(feature = "embedded-model")]
pub const EMBEDDED: &[u8] = include_bytes!("../models/mana-v2.bmn");
/// Their checksum, as the sidecar file says it.
#[cfg(feature = "embedded-model")]
pub const EMBEDDED_SUM: &str = include_str!("../models/mana-v2.bmn.sum");

/// FNV-1a over `bytes`, 64 bits.
#[must_use]
pub fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// The checksum a sidecar file states: sixteen hex digits.
#[must_use]
pub fn parse_sum(text: &str) -> Option<u64> {
    let text = text.trim();
    (text.len() == 16)
        .then(|| u64::from_str_radix(text, 16).ok())
        .flatten()
}

/// The sidecar text of `bytes`: what [`parse_sum`] reads.
#[must_use]
pub fn sum_text(bytes: &[u8]) -> String {
    format!("{:016x}\n", checksum(bytes))
}

/// Which weights these are.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ModelId {
    /// The file's checksum.
    pub sum: u64,
    /// The net's width.
    pub width: u16,
    /// Its rounds.
    pub rounds: u8,
    /// The file's length.
    pub bytes: u32,
}

impl core::fmt::Display for ModelId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "bmn2-w{}r{}-{:016x}", self.width, self.rounds, self.sum)
    }
}

/// Why a model was not taken. Whoever asked falls back to the heuristic.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LoadError {
    /// The sidecar is not sixteen hex digits.
    SumUnreadable,
    /// The file's checksum is not the sidecar's.
    Sum {
        /// What the sidecar states.
        want: u64,
        /// What the file has.
        got: u64,
    },
    /// The file is no net of this format and shape.
    Net(net2::Error),
    /// The binary was built without a model.
    NoneEmbedded,
}

impl core::fmt::Display for LoadError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::SumUnreadable => write!(f, "the checksum file is unreadable"),
            Self::Sum { want, got } => {
                write!(f, "checksum {got:016x} where {want:016x} was stated")
            }
            Self::Net(why) => write!(f, "not a net: {why:?}"),
            Self::NoneEmbedded => write!(f, "no model is built in"),
        }
    }
}

/// Weights that passed their check, packed for the kernels, with the
/// definition beside them for a caller that wants to compare.
pub struct Model {
    id: ModelId,
    packed: PackedNet,
    reference: Net,
}

impl Model {
    /// The model of `bytes`, taken only when their checksum is `sum`'s.
    ///
    /// # Errors
    /// When the sidecar is unreadable, the checksum differs or the file is no net.
    pub fn verified(bytes: &[u8], sum: &str) -> Result<Self, LoadError> {
        let want = parse_sum(sum).ok_or(LoadError::SumUnreadable)?;
        let got = checksum(bytes);
        if want != got {
            return Err(LoadError::Sum { want, got });
        }
        Self::unverified(bytes)
    }

    /// The model of `bytes` with no checksum to hold it to: for a file a test
    /// or a bench wrote itself.
    ///
    /// # Errors
    /// When the file is no net.
    pub fn unverified(bytes: &[u8]) -> Result<Self, LoadError> {
        let reference = Net::from_bytes(bytes).map_err(LoadError::Net)?;
        Ok(Self {
            id: ModelId {
                sum: checksum(bytes),
                width: u16::try_from(reference.width()).unwrap_or(u16::MAX),
                rounds: u8::try_from(reference.rounds.len()).unwrap_or(u8::MAX),
                bytes: u32::try_from(bytes.len()).unwrap_or(u32::MAX),
            },
            packed: PackedNet::new(&reference),
            reference,
        })
    }

    /// The model built into the binary.
    ///
    /// # Errors
    /// When the build holds none, or the one it holds fails its check.
    pub fn embedded() -> Result<Self, LoadError> {
        #[cfg(feature = "embedded-model")]
        {
            Self::verified(EMBEDDED, EMBEDDED_SUM)
        }
        #[cfg(not(feature = "embedded-model"))]
        {
            Err(LoadError::NoneEmbedded)
        }
    }

    /// Which weights these are.
    #[must_use]
    pub const fn id(&self) -> ModelId {
        self.id
    }

    /// The weights as the kernels read them.
    #[must_use]
    pub const fn packed(&self) -> &PackedNet {
        &self.packed
    }

    /// The weights as the definition reads them.
    #[must_use]
    pub const fn reference(&self) -> &Net {
        &self.reference
    }
}
