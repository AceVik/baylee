//! Which weights run: the file built into the binary, or one handed in, each
//! taken only when its checksum is the one that came with it.
//!
//! **Swapping the model needs no code change here.** The shipped model is named in
//! one place, `shipped!`: replace that file and its sidecar (`<file>.sum`;
//! the bench binary's `sum` subcommand writes it: `mana_bench sum <file>`), or
//! point the macro at another file. Width and rounds are read from the file;
//! every buffer is sized from them. What a new file may *not* change without
//! code is the row ([`crate::shape2`], [`crate::shape3`]): its columns and
//! scales are the net's inputs. What a new file *does* need is a new house
//! generation: the house pays with this net, so `baylee_ai::mana::house`
//! pins each generation to its net, and its test fails until the new net
//! has its row.
//!
//! **Two formats.** The magic says which: `BMN2` (the v2 net) and `BMN3` (the
//! v3 net, [`crate::net3`]); [`Model`] holds either and the engine feeds each
//! the inputs it was trained on. A `BMN3` file trained on the labeler's
//! resolved answers (`FLAG_CENSUS_INPUTS`) is **refused**: the client cannot
//! compute those inputs, so such a net would read something it never saw.
//!
//! The checksum is FNV-1a over the whole file, 64 bits. It tells a truncated
//! or mixed-up file from the right one; it is no signature. A file that
//! arrives over the network is to be trusted by the channel it came through
//! (the client's sealed update channel), not by this number.
//!
//! [`ModelId`] names the weights in telemetry: a sample that says which
//! model picked can be re-scored and re-labelled later.

use crate::fast::PackedNet;
use crate::fast::v3::PackedNet3;
use crate::net2::{self, Net};
use crate::net3;

/// The path of the shipped model, relative to this file, with `$ext` appended
/// (`""` for the weights, `".sum"` for the sidecar). **The one place to change
/// when the shipped net changes.**
#[cfg(feature = "embedded-model")]
macro_rules! shipped {
    ($ext:literal) => {
        concat!("../models/mana-v3-p7.bmn", $ext)
    };
}

/// The weights built into the binary.
#[cfg(feature = "embedded-model")]
pub const EMBEDDED: &[u8] = include_bytes!(shipped!(""));
/// Their checksum, as the sidecar file says it.
#[cfg(feature = "embedded-model")]
pub const EMBEDDED_SUM: &str = include_str!(shipped!(".sum"));

/// The v2 net the client shipped before the v3 one: kept for the fallback
/// and for the tests of the v2 path, which is still read.
#[cfg(feature = "embedded-model")]
pub const FALLBACK_V2: &[u8] = include_bytes!("../models/mana-v2.bmn");
/// Its checksum, as the sidecar file says it.
#[cfg(feature = "embedded-model")]
pub const FALLBACK_V2_SUM: &str = include_str!("../models/mana-v2.bmn.sum");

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
    /// The format: 2 for `BMN2`, 3 for `BMN3`.
    pub version: u8,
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
        write!(
            f,
            "bmn{}-w{}r{}-{:016x}",
            self.version, self.width, self.rounds, self.sum
        )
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
    /// A `BMN3` net trained on the labeler's resolved answers: the client
    /// cannot compute the inputs it reads, so it is not run.
    CensusInputs,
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
            Self::CensusInputs => write!(f, "a net trained on census inputs, not serve inputs"),
            Self::NoneEmbedded => write!(f, "no model is built in"),
        }
    }
}

/// The weights of one format: packed for the kernels, and the definition
/// beside them.
enum Weights {
    V2 {
        packed: PackedNet,
        reference: Net,
    },
    V3 {
        packed: PackedNet3,
        reference: net3::Net,
    },
}

/// Weights that passed their check, packed for the kernels, with the
/// definition beside them for a caller that wants to compare.
pub struct Model {
    id: ModelId,
    weights: Weights,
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
    /// or a bench wrote itself. A `BMN3` file reads as v3, any other as v2.
    ///
    /// # Errors
    /// When the file is no net, or is a v3 net trained on census inputs.
    pub fn unverified(bytes: &[u8]) -> Result<Self, LoadError> {
        let id = |version: u8, width: usize, rounds: usize| ModelId {
            version,
            sum: checksum(bytes),
            width: u16::try_from(width).unwrap_or(u16::MAX),
            rounds: u8::try_from(rounds).unwrap_or(u8::MAX),
            bytes: u32::try_from(bytes.len()).unwrap_or(u32::MAX),
        };
        if bytes.starts_with(b"BMN3") {
            let reference = net3::Net::from_bytes(bytes).map_err(LoadError::Net)?;
            if reference.census_inputs() {
                return Err(LoadError::CensusInputs);
            }
            return Ok(Self {
                id: id(3, reference.width(), reference.rounds.len()),
                weights: Weights::V3 {
                    packed: PackedNet3::new(&reference),
                    reference,
                },
            });
        }
        let reference = Net::from_bytes(bytes).map_err(LoadError::Net)?;
        Ok(Self {
            id: id(2, reference.width(), reference.rounds.len()),
            weights: Weights::V2 {
                packed: PackedNet::new(&reference),
                reference,
            },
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

    /// The v2 net the client shipped before the v3 one (the fallback).
    ///
    /// # Errors
    /// When the build holds none, or the one it holds fails its check.
    pub fn fallback_v2() -> Result<Self, LoadError> {
        #[cfg(feature = "embedded-model")]
        {
            Self::verified(FALLBACK_V2, FALLBACK_V2_SUM)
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

    /// The net's width, whichever its format.
    #[must_use]
    pub const fn width(&self) -> usize {
        match &self.weights {
            Weights::V2 { packed, .. } => packed.width(),
            Weights::V3 { packed, .. } => packed.width(),
        }
    }

    /// The weights as the kernels read them, when the net is a v2 one.
    #[must_use]
    pub const fn packed(&self) -> Option<&PackedNet> {
        match &self.weights {
            Weights::V2 { packed, .. } => Some(packed),
            Weights::V3 { .. } => None,
        }
    }

    /// The weights as the definition reads them, when the net is a v2 one.
    #[must_use]
    pub const fn reference(&self) -> Option<&Net> {
        match &self.weights {
            Weights::V2 { reference, .. } => Some(reference),
            Weights::V3 { .. } => None,
        }
    }

    /// The weights as the kernels read them, when the net is a v3 one.
    #[must_use]
    pub const fn packed3(&self) -> Option<&PackedNet3> {
        match &self.weights {
            Weights::V3 { packed, .. } => Some(packed),
            Weights::V2 { .. } => None,
        }
    }

    /// The weights as the definition reads them, when the net is a v3 one.
    #[must_use]
    pub const fn reference3(&self) -> Option<&net3::Net> {
        match &self.weights {
            Weights::V3 { reference, .. } => Some(reference),
            Weights::V2 { .. } => None,
        }
    }
}

/// A `BMN2` file of a net that never prefers the planner's own payment: every
/// weight is zero but three, which make head F 127 for a candidate that is
/// not the planner's and 63 for the one that is. Head M is the plain sum of
/// the static fields (every weight one), so among the candidates that tie at
/// the greatest M the pick is one the planner did not make, where there is
/// one.
///
/// For tests of the switch: a model that is sure to disagree with the
/// heuristic on a board where two payments leave the same behind.
#[doc(hidden)]
#[must_use]
pub fn contrary(width: u32) -> Vec<u8> {
    contrary_of(
        *b"BMN2",
        1,
        width,
        [24, 24, 24],
        net2::F_FIELDS,
        net2::M_FIELDS,
    )
}

/// [`contrary`] as a `BMN3` file (the v3 net's shape, serve inputs): the same
/// three weights, so it too never prefers the planner's own payment.
#[doc(hidden)]
#[must_use]
pub fn contrary3(width: u32) -> Vec<u8> {
    use crate::shape3::{CLASS_FEATURES3, CONTEXT3};
    contrary_of(
        *b"BMN3",
        3,
        width,
        [CLASS_FEATURES3, 24, CONTEXT3],
        net3::F_FIELDS,
        net3::M_FIELDS,
    )
}

/// A net of `magic` and `version` whose three weights are those of
/// [`contrary`]; `inputs` are the columns of the class, demand and context
/// layers, `f_fields` and `m_fields` the extra inputs of heads F and M.
fn contrary_of(
    magic: [u8; 4],
    version: u32,
    width: u32,
    inputs: [usize; 3],
    f_fields: usize,
    m_fields: usize,
) -> Vec<u8> {
    let w = width as usize;
    let mut out = Vec::new();
    out.extend_from_slice(&magic);
    for value in [version, width, 1, 1] {
        // Version, width, one round, the flag that the planner is told.
        out.extend_from_slice(&value.to_le_bytes());
    }
    let mut layer = |rows: usize, cols: usize, weight: Option<(usize, i8)>, bias: i32| {
        for value in [rows, cols, 1] {
            out.extend_from_slice(&(value as u32).to_le_bytes());
        }
        let mut weights = vec![0_u8; rows * cols];
        if let Some((col, value)) = weight {
            weights[col] = value.to_le_bytes()[0];
        }
        out.extend_from_slice(&weights);
        out.extend_from_slice(&bias.to_le_bytes());
        out.extend(std::iter::repeat_n(0, (rows - 1) * 4));
    };
    for cols in inputs {
        layer(w, cols, None, 0);
    }
    layer(w, 3 * w, None, 0);
    layer(w, 3 * w, None, 0);
    // The candidate's first unit: 127 unless it is the planner's (the flag
    // reads 64, the shift is one: (254 - 128 + 1) >> 1 = 63).
    layer(w, 4 * w + 3, Some((4 * w + 2, -2)), 254);
    // Head F hands that unit through, and its score is the unit.
    layer(w, w + f_fields, Some((0, 2)), 0);
    layer(1, w, Some((0, 1)), 0);
    layer(2, 3 * w, None, 0);
    layer(m_fields, 2 * w, None, 0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fast::Row;
    use crate::net2::Net;
    use crate::shape2::ROW_BYTES;

    /// The contrary net loads, and on the parity rows it picks another
    /// payment than the planner's wherever one ties with it at the top of M.
    #[test]
    fn the_contrary_net_leaves_the_planners_payment_where_it_can() {
        let model = Model::unverified(&contrary(16)).expect("a net");
        let rows = include_bytes!("../tests/data/v2/rows.bin");
        let mut scratch = crate::fast::Scratch::new(model.width());
        let (mut tied, mut alone) = (0, 0);
        for row in rows.as_chunks::<ROW_BYTES>().0 {
            let row = Row::read(row).expect("a row");
            let at = row.situation();
            let scores = model.reference().expect("v2").scores(&at);
            for kernel in crate::fast::kernel::Kernel::available() {
                assert_eq!(
                    model
                        .packed()
                        .expect("v2")
                        .scores(kernel, &at, &mut scratch),
                    &scores[..]
                );
            }
            let pick = Net::pick(&scores).expect("a candidate");
            let top = scores.iter().map(|score| score.m).max().expect("one");
            let at_top = |index: usize| scores[index].m == top;
            let Some(planner) = at.candidates.iter().position(|c| c.planner) else {
                continue;
            };
            let others = (0..scores.len()).any(|index| index != planner && at_top(index));
            if at_top(planner) && others {
                tied += 1;
                assert_ne!(pick, planner, "the planner's payment was picked");
                assert_eq!((scores[planner].f, scores[pick].f), (63, 127));
            } else if at_top(planner) {
                alone += 1;
                assert_eq!(pick, planner);
            }
        }
        assert!(tied > 0 && alone > 0, "tied {tied}, alone {alone}");
    }
}
