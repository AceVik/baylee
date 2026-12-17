//! Native collation of recurrent training batches, bit for bit those of
//! `dataset4.collate_trajectories` over `TrajectoryDataset4.__getitem__`.
//!
//! The Python path decodes every BST4 frame into some forty arrays, gathers
//! the card DSL rows of its entities and candidates, pads each segment to the
//! unroll, pads the batch to its widest frame and trims it again: about 2 ms
//! of one core a frame, and a 128-lane batch of an E10 collection is 1.5 GB.
//! Here a batch is decoded on threads and written once, as one file of
//! little-endian arrays (`[lanes, unroll, ...]`, 64-byte aligned) that the
//! trainer maps without a copy (`trajectory_store4.collation`).
//!
//! The arrays keep every rule of the Python path: zeros pad every axis (so a
//! menu's `cand_entity_idx` is 0 past its end, -1 only in an empty menu's one
//! slot); a segment's tail is zero frames with the first candidate and pair
//! slot set; an exhausted lane (-1) is zero with those slots set, and the
//! rule-column, seat and global widths it adds are segment 0's, whose frames
//! the Python path pads that lane like; the entity, edge, candidate and pair
//! axes are trimmed to the widest frame. A frame the Python path refuses is
//! refused. Frames it reads but this does not (JSON rows, search-advantage
//! twins) are refused by name: the Python collation reads them.
use anyhow::{Context, Result, ensure};
use flate2::read::ZlibDecoder;
use rustix::mm::{MapFlags, ProtFlags};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, VecDeque},
    fs::{File, OpenOptions},
    io::{BufRead, Read, Write},
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// BST4 header length (`trajectory_store4.BST4_HDR`).
const HEADER: usize = super::packing::HEADER_SIZE;
/// An explored decision: the header's reserved word holds ln μ (`dataset4.MIXTURE_FLAG`).
const MIXTURE_FLAG: u32 = 1 << 3;
/// An explored decision without a behaviour probability (`dataset4.NO_PROBABILITY_FLAG`).
const NO_PROBABILITY_FLAG: u32 = 1 << 16;
/// Array offsets in a batch file are multiples of this.
const ALIGN: u64 = 64;

/// The dataset constants the Python encoder reads, sent by the trainer so one
/// definition (`model4.config`, the dataset's caps) serves both paths.
#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Frames a segment is padded to (`TrajectoryDataset4.unroll_len`).
    pub unroll: usize,
    /// Whether the dataset declares exploration records (`meta['behavior_mixture']`).
    pub mixture: bool,
    /// The dataset's caps (`max_entities`, `max_edges`, `max_cands`, `max_pairs`).
    pub max_entities: usize,
    /// See `max_entities`.
    pub max_edges: usize,
    /// See `max_entities`.
    pub max_cands: usize,
    /// See `max_entities`.
    pub max_pairs: usize,
    /// `model4.RECURRENT_SLOTS`: edge endpoints below this plus the entities are kept.
    pub recurrent_slots: usize,
    /// `model4.ENTITY_FEAT_WIDTH`.
    pub entity_width: usize,
    /// `model4.CAND_FEAT_WIDTH`.
    pub cand_width: usize,
    /// `model4.CARD_DSL_WIDTH`.
    pub dsl_width: usize,
    /// `model4.UNKNOWN_CARD`.
    pub unknown_card: u32,
    /// Where segment 0's frames lie (`[offset, length]` in part 0's frame
    /// file): an exhausted lane is padded like it.
    pub segment0: Vec<[u64; 2]>,
    /// The datasets the lanes read, each lane naming one (`Lane::part`): the
    /// segments of several datasets collate together (`critic5.data.Mixture`).
    pub parts: Vec<Part>,
    /// Write the wide row arrays without their padding ([`Field::rows`]).
    #[serde(default)]
    pub compact: bool,
}

/// One dataset of a service: its tables and its frames.
#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Part {
    /// The dataset directory (its card DSL tables and card list).
    pub data_dir: PathBuf,
    /// The verified frame file, usually inherited as `/dev/fd/N`.
    pub frames: PathBuf,
    /// The frame file's own path, which a recording names in place of
    /// `frames` (an inherited descriptor means nothing to a replay).
    #[serde(default)]
    pub source: Option<PathBuf>,
}

/// One lane of a requested batch: a segment of one history.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lane {
    /// Which of the service's datasets holds the segment ([`Config::parts`]).
    #[serde(default)]
    pub part: usize,
    /// The segment's index in its dataset (`segment_index`).
    pub index: i64,
    /// Whether it starts its history (`is_new_traj`).
    pub new: bool,
    /// Where its frames lie, in order: `[offset, length]` of each compressed frame.
    pub frames: Vec<[u64; 2]>,
}

/// One batch: a lane per segment, `None` where the lane is exhausted (index -1).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// The caller's number for it; names the file.
    pub batch: u64,
    /// The lanes.
    pub lanes: Vec<Option<Lane>>,
}

/// The card DSL tables a frame's entities and candidates are looked up in
/// (`card_dsl.bin`, `card_dsl_back.bin`, `token_dsl.bin`, `meta['cards']`).
pub struct Tables {
    front: Vec<u8>,
    back: Option<Vec<u8>>,
    tokens: Option<Vec<u8>>,
    rows: HashMap<u64, usize>,
    row_bytes: usize,
}

impl Tables {
    /// Read the tables as `TrajectoryDataset4` does: the back faces default
    /// to the front table, the tokens to none.
    ///
    /// # Errors
    /// A table whose size is no whole number of rows, or no card list.
    pub fn load(root: &Path, width: usize) -> Result<Self> {
        let meta = crate::files::read_json(&root.join("meta.json"))?;
        let cards = meta["cards"]
            .as_array()
            .context("meta.json lists no cards")?;
        let mut rows = HashMap::with_capacity(cards.len());
        for (row, card) in cards.iter().enumerate() {
            // A later entry of the same card wins, as in the Python dict.
            rows.insert(card.as_u64().context("card id is no integer")?, row);
        }
        let row_bytes = width * 4;
        let table = |name: &str, expected: Option<usize>| -> Result<Option<Vec<u8>>> {
            let path = root.join(name);
            if !path.exists() {
                return Ok(None);
            }
            let bytes = std::fs::read(&path)?;
            ensure!(
                bytes.len() % row_bytes == 0
                    && expected.is_none_or(|count| bytes.len() == count * row_bytes),
                "{name} is no table of {width}-wide rows for the card list"
            );
            Ok(Some(bytes))
        };
        Ok(Self {
            front: table("card_dsl.bin", Some(cards.len()))?.context("card_dsl.bin is missing")?,
            back: table("card_dsl_back.bin", Some(cards.len()))?,
            tokens: table("token_dsl.bin", None)?,
            rows,
            row_bytes,
        })
    }

    fn card(&self, card: u32, back: bool) -> Result<&[u8]> {
        let row = *self
            .rows
            .get(&u64::from(card))
            .with_context(|| format!("card {card} is not in the dataset's card list"))?;
        let table = if back {
            self.back.as_deref().unwrap_or(&self.front)
        } else {
            &self.front
        };
        Ok(&table[row * self.row_bytes..(row + 1) * self.row_bytes])
    }

    fn token(&self, token: u16) -> Option<&[u8]> {
        let table = self.tokens.as_deref()?;
        let row = usize::from(token);
        (row > 0 && row < table.len() / self.row_bytes)
            .then(|| &table[row * self.row_bytes..(row + 1) * self.row_bytes])
    }
}

/// Where each payload section of a BST4 frame starts.
#[derive(Default)]
struct Sections {
    entity_feat: usize,
    cards: usize,
    faces: usize,
    tokens: usize,
    entity_rules: usize,
    seats: usize,
    global: usize,
    edges: usize,
    cand_feat: usize,
    cand_entity: usize,
    cand_seat: usize,
    cand_card: usize,
    cand_face: usize,
    cand_rules: usize,
    pairs: usize,
    multi: usize,
    free: usize,
}

/// One decoded BST4 frame and what the Python encoder derives from its header.
struct Frame {
    raw: Vec<u8>,
    flags: u32,
    head: u32,
    source: u32,
    thinking: i32,
    single: i64,
    /// Raw `f32` bits: loss weight, scalar target, outcome, four aux targets,
    /// behaviour log-probability, temperature.
    floats: [u32; 9],
    entities: usize,
    entity_rule_cols: usize,
    seat_width: usize,
    global_width: usize,
    edges: usize,
    cands: usize,
    cand_rule_cols: usize,
    pairs: usize,
    multi: usize,
    free: usize,
    at: Sections,
    /// `E_max` of the frame: entities, at least one.
    entity_slots: usize,
    kept_edges: usize,
    kept_pairs: usize,
    /// ln μ where the frame carries one (raw bits), else the behaviour log-probability.
    mixture: Option<u32>,
}

fn word(raw: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(raw[at..at + 4].try_into().expect("four bytes"))
}
fn half(raw: &[u8], at: usize) -> i16 {
    i16::from_le_bytes(raw[at..at + 2].try_into().expect("two bytes"))
}

impl Frame {
    /// Decode and check one frame as `TrajectoryDataset4._encode_bst4` does.
    #[allow(clippy::too_many_lines)] // The header and payload sections in wire order.
    fn parse(raw: Vec<u8>, config: &Config) -> Result<Self> {
        ensure!(
            raw.len() >= 4 && &raw[..4] == b"BST4",
            "native collation reads BST4 frames only; this dataset holds JSON rows (use the Python collation)"
        );
        ensure!(raw.len() >= HEADER, "truncated BST4 header");
        let dims: Vec<usize> = (0..12).map(|i| word(&raw, 88 + 4 * i) as usize).collect();
        let [
            entities,
            entity_width,
            entity_rule_cols,
            seat_width,
            global_width,
            edges,
            cands,
            cand_width,
            cand_rule_cols,
            pairs,
            multi,
            free,
        ]: [usize; 12] = dims.try_into().expect("twelve dimensions");
        // `E_max` and `C_max` of the Python encoder: at least one slot.
        let entity_slots = entities.min(config.max_entities).max(1);
        ensure!(
            entities <= entity_slots && cands <= cands.min(config.max_cands).max(1),
            "Semantic references would be truncated"
        );
        let sizes = [
            entities
                .checked_mul(entity_width)
                .and_then(|n| n.checked_mul(4)),
            Some(entities * 4),
            Some(entities),
            Some(entities * 2),
            entities
                .checked_mul(entity_rule_cols)
                .and_then(|n| n.checked_mul(8)),
            seat_width.checked_mul(32),
            global_width.checked_mul(4),
            edges.checked_mul(12),
            cands.checked_mul(cand_width).and_then(|n| n.checked_mul(4)),
            Some(cands * 2),
            Some(cands),
            Some(cands * 4),
            Some(cands),
            cands
                .checked_mul(cand_rule_cols)
                .and_then(|n| n.checked_mul(8)),
            pairs.checked_mul(4),
            Some(multi),
            Some(free),
        ];
        let mut starts = [0usize; 17];
        let mut end = HEADER;
        for (start, size) in starts.iter_mut().zip(sizes) {
            *start = end;
            end = end
                .checked_add(size.context("BST4 dimensions overflow")?)
                .context("BST4 dimensions overflow")?;
        }
        ensure!(end <= raw.len(), "BST4 payload shape/length mismatch");
        ensure!(
            !raw[end..].starts_with(b"BSA1"),
            "native collation reads no search-advantage twins (BSA1); use the Python collation"
        );
        let [
            entity_feat,
            cards,
            faces,
            tokens,
            entity_rules,
            seats,
            global,
            edge_at,
            cand_feat,
            cand_entity,
            cand_seat,
            cand_card,
            cand_face,
            cand_rules,
            pair_at,
            multi_at,
            free_at,
        ] = starts;
        ensure!(
            entities == 0 || entity_width == config.entity_width,
            "entity features {entity_width} wide, the model reads {}",
            config.entity_width
        );
        ensure!(
            cands == 0 || cand_width == config.cand_width,
            "candidate features {cand_width} wide, the model reads {}",
            config.cand_width
        );
        let tokens_cap = config.recurrent_slots + entity_slots;
        let kept_edges = if edges == 0 {
            0
        } else {
            let cap = edges.min(config.max_edges).max(1);
            (0..edges)
                .filter(|&i| {
                    let at = edge_at + 12 * i;
                    let (from, to) = (word(&raw, at) as i32, word(&raw, at + 4) as i32);
                    usize::try_from(from).is_ok_and(|n| n < tokens_cap)
                        && usize::try_from(to).is_ok_and(|n| n < tokens_cap)
                })
                .take(cap)
                .count()
        };
        let kept_pairs = if pairs == 0 {
            0
        } else {
            let cap = pairs.min(config.max_pairs).max(1);
            (0..pairs)
                .filter(|&i| pair_valid(&raw, pair_at + 4 * i, entity_slots))
                .take(cap)
                .count()
        };
        let flags = word(&raw, 24);
        let head = word(&raw, 28);
        let reserved = word(&raw, 40);
        let logprob = word(&raw, 80);
        // `dataset4.frame_mixture`, then `_with_mixture`.
        let mixture = if flags & MIXTURE_FLAG == 0 {
            ensure!(
                reserved == 0 && flags & NO_PROBABILITY_FLAG == 0,
                "BST4 reserved word set without the mixture flag"
            );
            None
        } else if flags & NO_PROBABILITY_FLAG != 0 {
            ensure!(
                reserved == 0 && flags & 4 == 0,
                "BST4 frame without a behaviour probability carries one"
            );
            None
        } else {
            Some(reserved)
        };
        ensure!(
            config.mixture || mixture.is_none(),
            "A behaviour mixture in a dataset that declares none"
        );
        let single = i64::from(word(&raw, 48) as i32);
        if flags & 1 != 0 && head == 0 {
            ensure!(
                usize::try_from(single).is_ok_and(|n| n < cands),
                "Decision target is outside the represented candidate set"
            );
        }
        let mut floats = [0u32; 9];
        for (i, value) in floats.iter_mut().enumerate() {
            *value = word(&raw, 52 + 4 * i);
        }
        Ok(Self {
            flags,
            head,
            source: word(&raw, 36),
            thinking: word(&raw, 44) as i32,
            single: single.clamp(0, cands.saturating_sub(1) as i64),
            floats,
            entities,
            entity_rule_cols,
            seat_width,
            global_width,
            edges,
            cands,
            cand_rule_cols,
            pairs,
            multi,
            free,
            at: Sections {
                entity_feat,
                cards,
                faces,
                tokens,
                entity_rules,
                seats,
                global,
                edges: edge_at,
                cand_feat,
                cand_entity,
                cand_seat,
                cand_card,
                cand_face,
                cand_rules,
                pairs: pair_at,
                multi: multi_at,
                free: free_at,
            },
            entity_slots,
            kept_edges,
            kept_pairs,
            mixture: config.mixture.then_some(mixture.unwrap_or(logprob)),
            raw,
        })
    }
}

fn pair_valid(raw: &[u8], at: usize, entity_slots: usize) -> bool {
    let (blocker, attacker) = (half(raw, at), half(raw, at + 2));
    usize::try_from(blocker).is_ok_and(|n| n < entity_slots)
        && usize::try_from(attacker).is_ok_and(|n| n < entity_slots)
}

/// A batch's widths: the trimmed axes (entities, edges, candidates, pairs; at
/// least one) and the untrimmed ones (rule columns, seat and global widths).
#[derive(Clone, Copy)]
struct Dims {
    entities: usize,
    edges: usize,
    cands: usize,
    pairs: usize,
    entity_rule_cols: usize,
    cand_rule_cols: usize,
    seat_width: usize,
    global_width: usize,
}

impl Dims {
    const EMPTY: Self = Self {
        entities: 1,
        edges: 1,
        cands: 1,
        pairs: 1,
        entity_rule_cols: 0,
        cand_rule_cols: 0,
        seat_width: 0,
        global_width: 0,
    };

    fn widen(&mut self, frame: &Frame) {
        self.entities = self.entities.max(frame.entities);
        self.edges = self.edges.max(frame.kept_edges);
        self.cands = self.cands.max(frame.cands);
        self.pairs = self.pairs.max(frame.kept_pairs);
        self.widen_untrimmed(frame);
    }

    fn widen_untrimmed(&mut self, frame: &Frame) {
        self.entity_rule_cols = self.entity_rule_cols.max(frame.entity_rule_cols);
        self.cand_rule_cols = self.cand_rule_cols.max(frame.cand_rule_cols);
        self.seat_width = self.seat_width.max(frame.seat_width);
        self.global_width = self.global_width.max(frame.global_width);
    }

    fn merge_untrimmed(&mut self, other: &Self) {
        self.entity_rule_cols = self.entity_rule_cols.max(other.entity_rule_cols);
        self.cand_rule_cols = self.cand_rule_cols.max(other.cand_rule_cols);
        self.seat_width = self.seat_width.max(other.seat_width);
        self.global_width = self.global_width.max(other.global_width);
    }
}

#[derive(Clone, Copy)]
enum Dtype {
    F32,
    I64,
    Bool,
}

impl Dtype {
    fn width(self) -> usize {
        match self {
            Self::F32 => 4,
            Self::I64 => 8,
            Self::Bool => 1,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::F32 => "float32",
            Self::I64 => "int64",
            Self::Bool => "bool",
        }
    }
}

/// The batch's arrays, in the order of `collate_trajectories`' keys.
#[derive(Clone, Copy)]
enum Field {
    EntityFeat,
    EntityDsl,
    EntityRules,
    CandRules,
    EntityMask,
    SeatFeat,
    GlobalFeat,
    EdgeIndex,
    EdgeType,
    EdgeMask,
    CandFeat,
    CandDsl,
    CandEntityIdx,
    CandSeatIdx,
    CandMask,
    PairIndex,
    PairMask,
    IsDecision,
    LossWeight,
    IsTerminal,
    Head,
    SingleIdx,
    CandTargetMask,
    CandFreeMask,
    PairTargetMask,
    PairFreeMask,
    ScalarTarget,
    Outcome,
    AuxTarget,
    BehaviorLogprob,
    HasLogprob,
    SourceKind,
    Temperature,
    ThinkingSteps,
    MixtureLogprob,
    HasMixture,
    StepValid,
    IsNewTraj,
    SegmentIndex,
    EntityCount,
    CandCount,
}

/// What a row array's rows are: a frame's entities or its menu.
#[derive(Clone, Copy)]
enum Axis {
    Entity,
    Cand,
}

const FIELDS: [Field; 41] = [
    Field::EntityFeat,
    Field::EntityDsl,
    Field::EntityRules,
    Field::CandRules,
    Field::EntityMask,
    Field::SeatFeat,
    Field::GlobalFeat,
    Field::EdgeIndex,
    Field::EdgeType,
    Field::EdgeMask,
    Field::CandFeat,
    Field::CandDsl,
    Field::CandEntityIdx,
    Field::CandSeatIdx,
    Field::CandMask,
    Field::PairIndex,
    Field::PairMask,
    Field::IsDecision,
    Field::LossWeight,
    Field::IsTerminal,
    Field::Head,
    Field::SingleIdx,
    Field::CandTargetMask,
    Field::CandFreeMask,
    Field::PairTargetMask,
    Field::PairFreeMask,
    Field::ScalarTarget,
    Field::Outcome,
    Field::AuxTarget,
    Field::BehaviorLogprob,
    Field::HasLogprob,
    Field::SourceKind,
    Field::Temperature,
    Field::ThinkingSteps,
    Field::MixtureLogprob,
    Field::HasMixture,
    Field::StepValid,
    Field::IsNewTraj,
    Field::SegmentIndex,
    Field::EntityCount,
    Field::CandCount,
];

impl Field {
    fn name(self) -> &'static str {
        match self {
            Self::EntityFeat => "entity_feat",
            Self::EntityDsl => "entity_dsl",
            Self::EntityRules => "entity_rules",
            Self::CandRules => "cand_rules",
            Self::EntityMask => "entity_mask",
            Self::SeatFeat => "seat_feat",
            Self::GlobalFeat => "global_feat",
            Self::EdgeIndex => "edge_index",
            Self::EdgeType => "edge_type",
            Self::EdgeMask => "edge_mask",
            Self::CandFeat => "cand_feat",
            Self::CandDsl => "cand_dsl",
            Self::CandEntityIdx => "cand_entity_idx",
            Self::CandSeatIdx => "cand_seat_idx",
            Self::CandMask => "cand_mask",
            Self::PairIndex => "pair_index",
            Self::PairMask => "pair_mask",
            Self::IsDecision => "is_decision",
            Self::LossWeight => "loss_weight",
            Self::IsTerminal => "is_terminal",
            Self::Head => "head",
            Self::SingleIdx => "single_idx",
            Self::CandTargetMask => "cand_target_mask",
            Self::CandFreeMask => "cand_free_mask",
            Self::PairTargetMask => "pair_target_mask",
            Self::PairFreeMask => "pair_free_mask",
            Self::ScalarTarget => "scalar_target",
            Self::Outcome => "outcome",
            Self::AuxTarget => "aux_target",
            Self::BehaviorLogprob => "behavior_logprob",
            Self::HasLogprob => "has_logprob",
            Self::SourceKind => "source_kind",
            Self::Temperature => "temperature",
            Self::ThinkingSteps => "thinking_steps",
            Self::MixtureLogprob => "behavior_mixture_logprob",
            Self::HasMixture => "has_behavior_mixture",
            Self::StepValid => "step_valid",
            Self::IsNewTraj => "is_new_traj",
            Self::SegmentIndex => "segment_index",
            Self::EntityCount => "entity_count",
            Self::CandCount => "cand_count",
        }
    }

    fn dtype(self) -> Dtype {
        match self {
            Self::EntityFeat
            | Self::EntityDsl
            | Self::SeatFeat
            | Self::GlobalFeat
            | Self::CandFeat
            | Self::CandDsl
            | Self::LossWeight
            | Self::CandTargetMask
            | Self::CandFreeMask
            | Self::PairTargetMask
            | Self::PairFreeMask
            | Self::ScalarTarget
            | Self::Outcome
            | Self::AuxTarget
            | Self::BehaviorLogprob
            | Self::Temperature
            | Self::MixtureLogprob => Dtype::F32,
            Self::EntityRules
            | Self::CandRules
            | Self::EdgeIndex
            | Self::EdgeType
            | Self::CandEntityIdx
            | Self::CandSeatIdx
            | Self::PairIndex
            | Self::Head
            | Self::SingleIdx
            | Self::SourceKind
            | Self::ThinkingSteps
            | Self::SegmentIndex
            | Self::EntityCount
            | Self::CandCount => Dtype::I64,
            Self::EntityMask
            | Self::EdgeMask
            | Self::CandMask
            | Self::PairMask
            | Self::IsDecision
            | Self::IsTerminal
            | Self::HasLogprob
            | Self::HasMixture
            | Self::StepValid
            | Self::IsNewTraj => Dtype::Bool,
        }
    }

    /// The array's shape after the lane axis.
    fn inner(self, d: &Dims, unroll: usize, config: &Config) -> Vec<usize> {
        let u = unroll;
        match self {
            Self::EntityFeat => vec![u, d.entities, config.entity_width],
            Self::EntityDsl => vec![u, d.entities, config.dsl_width],
            Self::EntityRules => vec![u, d.entities, d.entity_rule_cols, 2],
            Self::CandRules => vec![u, d.cands, d.cand_rule_cols, 2],
            Self::EntityMask => vec![u, d.entities],
            Self::SeatFeat => vec![u, 8, d.seat_width],
            Self::GlobalFeat => vec![u, d.global_width],
            Self::EdgeIndex => vec![u, d.edges, 2],
            Self::EdgeType | Self::EdgeMask => vec![u, d.edges],
            Self::CandFeat => vec![u, d.cands, config.cand_width],
            Self::CandDsl => vec![u, d.cands, config.dsl_width],
            Self::CandEntityIdx
            | Self::CandSeatIdx
            | Self::CandMask
            | Self::CandTargetMask
            | Self::CandFreeMask => vec![u, d.cands],
            Self::PairIndex => vec![u, d.pairs, 2],
            Self::PairMask | Self::PairTargetMask | Self::PairFreeMask => vec![u, d.pairs],
            Self::AuxTarget => vec![u, 4],
            Self::IsNewTraj | Self::SegmentIndex => vec![],
            _ => vec![u],
        }
    }

    fn present(self, config: &Config) -> bool {
        match self {
            Self::MixtureLogprob | Self::HasMixture => config.mixture,
            Self::EntityCount | Self::CandCount => config.compact,
            _ => true,
        }
    }

    /// The wide arrays, which a compact batch writes as their rows alone, one
    /// after another in lane, frame and slot order: a frame's entities or its
    /// menu (`entity_count` and `cand_count` say how many each frame has),
    /// not the slots every frame is padded to. The trainer pads them on the
    /// device. Masks, references and scalars stay as they are.
    fn rows(self) -> Option<Axis> {
        match self {
            Self::EntityFeat | Self::EntityDsl | Self::EntityRules => Some(Axis::Entity),
            Self::CandFeat | Self::CandDsl | Self::CandRules => Some(Axis::Cand),
            _ => None,
        }
    }
}

/// One array of a batch file.
struct Array {
    field: Field,
    /// Its whole shape: `[lanes, ...]`, or `[rows, ...]` for the rows of a compact batch.
    shape: Vec<usize>,
    offset: u64,
    /// Bytes of one lane, or of one row where `axis` is set.
    unit: usize,
    /// Set where the array holds rows only ([`Field::rows`] in a compact batch).
    axis: Option<Axis>,
}

impl Array {
    /// The bytes one lane fills, given its `[entities, candidates]`.
    fn lane_bytes(&self, rows: [usize; 2]) -> usize {
        match self.axis {
            Some(Axis::Entity) => rows[0] * self.unit,
            Some(Axis::Cand) => rows[1] * self.unit,
            None => self.unit,
        }
    }
}

/// Where each array lies in the batch file.
struct Layout {
    /// The arrays, absent fields skipped.
    arrays: Vec<Array>,
    bytes: u64,
}

impl Layout {
    /// The arrays of the lanes one after another, each at an aligned offset;
    /// `rows` are each lane's `[entities, candidates]` over its frames.
    fn new(dims: &Dims, config: &Config, rows: &[[usize; 2]]) -> Self {
        let mut arrays = Vec::new();
        let mut offset = 0u64;
        for field in FIELDS.into_iter().filter(|f| f.present(config)) {
            let inner = field.inner(dims, config.unroll, config);
            let axis = field.rows().filter(|_| config.compact);
            let (shape, unit, bytes) = if let Some(axis) = axis {
                // `[unroll, slots, ...]` becomes `[rows, ...]`.
                let total: usize = rows.iter().map(|lane| lane[axis as usize]).sum();
                let unit = inner[2..].iter().product::<usize>() * field.dtype().width();
                let mut shape = vec![total];
                shape.extend(&inner[2..]);
                (shape, unit, total * unit)
            } else {
                let unit = inner.iter().product::<usize>() * field.dtype().width();
                let mut shape = vec![rows.len()];
                shape.extend(&inner);
                (shape, unit, unit * rows.len())
            };
            offset = offset.div_ceil(ALIGN) * ALIGN;
            arrays.push(Array {
                field,
                shape,
                offset,
                unit,
                axis,
            });
            offset += bytes as u64;
        }
        Self {
            arrays,
            bytes: offset.max(1),
        }
    }
}

/// One lane's bytes of every array, written to the file at once.
struct LaneBuffers {
    buffers: Vec<Vec<u8>>,
    slots: [usize; 41],
}

impl LaneBuffers {
    fn new(layout: &Layout) -> Self {
        let mut slots = [usize::MAX; 41];
        for (slot, array) in layout.arrays.iter().enumerate() {
            slots[array.field as usize] = slot;
        }
        Self {
            buffers: layout.arrays.iter().map(|_| Vec::new()).collect(),
            slots,
        }
    }
    /// Zeroed buffers for a lane of `rows` (`[entities, candidates]`).
    fn clear(&mut self, layout: &Layout, rows: [usize; 2]) {
        for (buffer, array) in self.buffers.iter_mut().zip(&layout.arrays) {
            buffer.clear();
            buffer.resize(array.lane_bytes(rows), 0);
        }
    }
    fn of(&mut self, field: Field) -> &mut [u8] {
        &mut self.buffers[self.slots[field as usize]]
    }
    fn i64(&mut self, field: Field, index: usize, value: i64) {
        self.of(field)[index * 8..index * 8 + 8].copy_from_slice(&value.to_le_bytes());
    }
    fn f32_bits(&mut self, field: Field, index: usize, bits: u32) {
        self.of(field)[index * 4..index * 4 + 4].copy_from_slice(&bits.to_le_bytes());
    }
    fn f32(&mut self, field: Field, index: usize, value: f32) {
        self.f32_bits(field, index, value.to_bits());
    }
    fn flag(&mut self, field: Field, index: usize, value: bool) {
        self.of(field)[index] = u8::from(value);
    }
    fn bytes(&mut self, field: Field, at: usize, source: &[u8]) {
        self.of(field)[at..at + source.len()].copy_from_slice(source);
    }
}

/// Fill frame `t` of a lane, as `_encode_bst4` and the batch padding leave it.
/// `base` is where the frame's entity and candidate rows start in the row
/// arrays: its padded slots (`t` times the batch's widths), or in a compact
/// batch the lane's rows before it.
#[allow(clippy::too_many_lines)] // One frame, field by field, in the Python encoder's order.
fn fill(
    lane: &mut LaneBuffers,
    t: usize,
    base: [usize; 2],
    frame: &Frame,
    d: &Dims,
    tables: &Tables,
    config: &Config,
) -> Result<()> {
    let [entity_base, cand_base] = base;
    if config.compact {
        lane.i64(Field::EntityCount, t, frame.entities as i64);
        lane.i64(Field::CandCount, t, frame.cands as i64);
    }
    let raw = &frame.raw;
    let at = &frame.at;
    let dsl = config.dsl_width * 4;
    // Entities: features, DSL rows (card front or back face, else token), rule pairs, mask.
    let ew = config.entity_width * 4;
    lane.bytes(
        Field::EntityFeat,
        entity_base * ew,
        &raw[at.entity_feat..at.entity_feat + frame.entities * ew],
    );
    let mut entity_rows: Vec<Option<&[u8]>> = Vec::with_capacity(frame.entities);
    for i in 0..frame.entities {
        let card = word(raw, at.cards + 4 * i);
        let row = if card == config.unknown_card {
            tables.token(u16::from_le_bytes([
                raw[at.tokens + 2 * i],
                raw[at.tokens + 2 * i + 1],
            ]))
        } else {
            Some(tables.card(card, raw[at.faces + i] == 1)?)
        };
        if let Some(row) = row {
            lane.bytes(Field::EntityDsl, (entity_base + i) * dsl, row);
        }
        entity_rows.push(row);
        for column in 0..frame.entity_rule_cols {
            for part in 0..2 {
                let value = word(
                    raw,
                    at.entity_rules + 8 * (i * frame.entity_rule_cols + column) + 4 * part,
                );
                lane.i64(
                    Field::EntityRules,
                    ((entity_base + i) * d.entity_rule_cols + column) * 2 + part,
                    i64::from(value),
                );
            }
        }
        lane.flag(Field::EntityMask, t * d.entities + i, true);
    }
    // Seats (eight rows) and the global features.
    let seat = frame.seat_width * 4;
    for row in 0..8 {
        lane.bytes(
            Field::SeatFeat,
            (t * 8 + row) * d.seat_width * 4,
            &raw[at.seats + row * seat..at.seats + (row + 1) * seat],
        );
    }
    lane.bytes(
        Field::GlobalFeat,
        t * d.global_width * 4,
        &raw[at.global..at.global + frame.global_width * 4],
    );
    // Edges between represented tokens, the first `max_edges` of them.
    let tokens_cap = config.recurrent_slots + frame.entity_slots;
    let mut kept = 0;
    for i in 0..frame.edges {
        if kept == frame.kept_edges {
            break;
        }
        let at = at.edges + 12 * i;
        let (from, to, kind) = (
            word(raw, at) as i32,
            word(raw, at + 4) as i32,
            word(raw, at + 8) as i32,
        );
        if usize::try_from(from).is_ok_and(|n| n < tokens_cap)
            && usize::try_from(to).is_ok_and(|n| n < tokens_cap)
        {
            let slot = t * d.edges + kept;
            lane.i64(Field::EdgeIndex, slot * 2, i64::from(from));
            lane.i64(Field::EdgeIndex, slot * 2 + 1, i64::from(to));
            lane.i64(Field::EdgeType, slot, i64::from(kind));
            lane.flag(Field::EdgeMask, slot, true);
            kept += 1;
        }
    }
    // Candidates: features, DSL rows (a named face's card, else the entity's
    // row, else the card's front), entity and seat references, rule pairs, mask.
    let cw = config.cand_width * 4;
    lane.bytes(
        Field::CandFeat,
        cand_base * cw,
        &raw[at.cand_feat..at.cand_feat + frame.cands * cw],
    );
    for i in 0..frame.cands {
        let slot = t * d.cands + i;
        let entity = i64::from(half(raw, at.cand_entity + 2 * i));
        let card = word(raw, at.cand_card + 4 * i);
        let face = raw[at.cand_face + i];
        let named = face != 255;
        let from_entity = !named && usize::try_from(entity).is_ok_and(|n| n < frame.entities);
        let row = if from_entity {
            entity_rows[entity as usize]
        } else if card != config.unknown_card {
            Some(tables.card(card, named && face == 1)?)
        } else {
            None
        };
        if let Some(row) = row {
            lane.bytes(Field::CandDsl, (cand_base + i) * dsl, row);
        }
        lane.i64(
            Field::CandEntityIdx,
            slot,
            if entity < frame.entity_slots as i64 {
                entity
            } else {
                -1
            },
        );
        lane.i64(
            Field::CandSeatIdx,
            slot,
            i64::from(raw[at.cand_seat + i] as i8),
        );
        lane.flag(Field::CandMask, slot, true);
        for column in 0..frame.cand_rule_cols {
            for part in 0..2 {
                let value = word(
                    raw,
                    at.cand_rules + 8 * (i * frame.cand_rule_cols + column) + 4 * part,
                );
                lane.i64(
                    Field::CandRules,
                    ((cand_base + i) * d.cand_rule_cols + column) * 2 + part,
                    i64::from(value),
                );
            }
        }
    }
    if frame.cands == 0 {
        lane.i64(Field::CandEntityIdx, t * d.cands, -1);
        lane.i64(Field::CandSeatIdx, t * d.cands, -1);
        lane.flag(Field::CandMask, t * d.cands, true);
    }
    // A subset's chosen and free entries (a free mask shorter than the menu frees all).
    if frame.head == 1 {
        let k = frame.multi.min(frame.cands);
        for i in 0..k {
            let slot = t * d.cands + i;
            lane.f32(Field::CandTargetMask, slot, f32::from(raw[at.multi + i]));
            let free = if frame.free >= k {
                f32::from(raw[at.free + i])
            } else {
                1.0
            };
            lane.f32(Field::CandFreeMask, slot, free);
        }
    }
    // Pairs on represented entities, the first `max_pairs`; a pair answer's
    // masks follow the pairs it keeps.
    let mut kept = 0;
    for i in 0..frame.pairs {
        if kept == frame.kept_pairs {
            break;
        }
        let at_pair = at.pairs + 4 * i;
        if !pair_valid(raw, at_pair, frame.entity_slots) {
            continue;
        }
        let slot = t * d.pairs + kept;
        lane.i64(Field::PairIndex, slot * 2, i64::from(half(raw, at_pair)));
        lane.i64(
            Field::PairIndex,
            slot * 2 + 1,
            i64::from(half(raw, at_pair + 2)),
        );
        lane.flag(Field::PairMask, slot, true);
        if frame.head == 2 {
            if i < frame.multi {
                lane.f32(Field::PairTargetMask, slot, f32::from(raw[at.multi + i]));
            }
            let free = if i < frame.free {
                f32::from(raw[at.free + i])
            } else {
                1.0
            };
            lane.f32(Field::PairFreeMask, slot, free);
        }
        kept += 1;
    }
    if frame.kept_pairs == 0 {
        lane.flag(Field::PairMask, t * d.pairs, true);
    }
    // The frame's scalars.
    let [
        loss_weight,
        scalar,
        outcome,
        aux0,
        aux1,
        aux2,
        aux3,
        logprob,
        temperature,
    ] = frame.floats;
    lane.flag(Field::IsDecision, t, frame.flags & 1 != 0);
    lane.f32_bits(Field::LossWeight, t, loss_weight);
    lane.flag(Field::IsTerminal, t, frame.flags & 2 != 0);
    lane.i64(Field::Head, t, i64::from(frame.head));
    lane.i64(Field::SingleIdx, t, frame.single);
    lane.f32_bits(Field::ScalarTarget, t, scalar);
    lane.f32_bits(Field::Outcome, t, outcome);
    for (i, value) in [aux0, aux1, aux2, aux3].into_iter().enumerate() {
        lane.f32_bits(Field::AuxTarget, t * 4 + i, value);
    }
    lane.f32_bits(Field::BehaviorLogprob, t, logprob);
    lane.flag(Field::HasLogprob, t, frame.flags & 4 != 0);
    lane.i64(Field::SourceKind, t, i64::from(frame.source));
    lane.f32_bits(Field::Temperature, t, temperature);
    lane.i64(Field::ThinkingSteps, t, i64::from(frame.thinking));
    if let Some(bits) = frame.mixture {
        lane.f32_bits(Field::MixtureLogprob, t, bits);
        lane.flag(
            Field::HasMixture,
            t,
            frame.flags & MIXTURE_FLAG != 0 && frame.flags & NO_PROBABILITY_FLAG == 0,
        );
    }
    lane.flag(Field::StepValid, t, true);
    Ok(())
}

/// A frame past a segment's end, or of an exhausted lane: zeros with the
/// first candidate and pair slot set.
fn fill_empty(lane: &mut LaneBuffers, t: usize, d: &Dims) {
    lane.flag(Field::CandMask, t * d.cands, true);
    lane.flag(Field::PairMask, t * d.pairs, true);
}

/// Read and decompress one frame from the frame file.
fn read_frame(frames: &File, [offset, length]: [u64; 2]) -> Result<Vec<u8>> {
    ensure!(
        offset != super::pack::ABSENT,
        "the pack holds no frame for this row: the run reads a history its plan did not"
    );
    let mut compressed = vec![0; usize::try_from(length)?];
    frames
        .read_exact_at(&mut compressed, offset)
        .with_context(|| format!("frame at {offset} ({length} bytes) outside the frame file"))?;
    let mut raw = Vec::with_capacity(compressed.len() * 8);
    ZlibDecoder::new(compressed.as_slice())
        .read_to_end(&mut raw)
        .with_context(|| format!("frame at {offset} is no zlib stream"))?;
    Ok(raw)
}

/// A batch file mapped shared and writable, so the fill threads copy their
/// lanes into it at once: tmpfs `pwrite` holds the file's lock, and lanes
/// written that way queue behind one another (a 128-lane E10 batch took about
/// as long on one thread as on fourteen).
struct Mapping {
    start: *mut u8,
    len: usize,
}

impl Mapping {
    fn new(file: &File, len: usize) -> Result<Self> {
        ensure!(len > 0, "an empty batch file");
        // SAFETY: a fresh shared mapping of the first `len` bytes of a file of
        // that length, which this process created (`create_new`) in its own
        // directory: no other mapping aliases it, and nothing truncates the
        // file while it is mapped (pages past the end would raise SIGBUS).
        let start = unsafe {
            rustix::mm::mmap(
                std::ptr::null_mut(),
                len,
                ProtFlags::READ | ProtFlags::WRITE,
                MapFlags::SHARED,
                file,
                0,
            )
        }
        .context("map a batch file")?;
        Ok(Self {
            start: start.cast(),
            len,
        })
    }

    fn bytes(&mut self) -> &mut [u8] {
        // SAFETY: `start` maps `len` readable and writable bytes (zero until
        // written) until `drop`; the borrow of `self` keeps the mapping alive
        // and the slice its only view.
        unsafe { std::slice::from_raw_parts_mut(self.start, self.len) }
    }
}

impl Drop for Mapping {
    fn drop(&mut self) {
        // SAFETY: the mapping `new` made; no slice of it outlives the borrow
        // `bytes` gave. Unmapping a shared file mapping keeps what was written.
        let _ = unsafe { rustix::mm::munmap(self.start.cast(), self.len) };
    }
}

/// Every array's region of a mapped batch, cut per array into the slabs of
/// `chunk` lanes one after another: per chunk of lanes, one slab per array.
/// `rows` are the lanes' `[entities, candidates]`, which size a row array's
/// part of each lane.
fn lane_slabs<'a>(
    mut rest: &'a mut [u8],
    layout: &Layout,
    rows: &[[usize; 2]],
    chunk: usize,
) -> Result<Vec<Vec<&'a mut [u8]>>> {
    let mut slabs: Vec<Vec<&mut [u8]>> = (0..rows.len().div_ceil(chunk))
        .map(|_| Vec::with_capacity(layout.arrays.len()))
        .collect();
    let mut at = 0;
    for array in &layout.arrays {
        let offset = usize::try_from(array.offset)?;
        let (_, mut tail) = std::mem::take(&mut rest).split_at_mut(offset - at);
        at = offset;
        for (part, lanes) in slabs.iter_mut().zip(rows.chunks(chunk)) {
            let bytes: usize = lanes.iter().map(|&lane| array.lane_bytes(lane)).sum();
            let (slab, after) = tail.split_at_mut(bytes);
            part.push(slab);
            tail = after;
            at += bytes;
        }
        rest = tail;
    }
    Ok(slabs)
}

/// A new batch file of the layout's size (never an existing one), mapped.
fn create(path: &Path, layout: &Layout, lanes: usize) -> Result<Mapping> {
    // Read and write: a shared writable mapping needs both.
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(path)
        .with_context(|| format!("create {}", path.display()))?;
    // A mapped page tmpfs cannot back kills the service (SIGBUS): refuse
    // a batch the file system has no room for instead.
    let space = rustix::fs::fstatvfs(&file).context("query the batch file system")?;
    let free = space.f_bavail.saturating_mul(space.f_frsize);
    ensure!(
        free >= layout.bytes,
        "a batch of {lanes} lanes needs {} bytes, the file system of {} has {free} free",
        layout.bytes,
        path.display()
    );
    file.set_len(layout.bytes)?;
    Mapping::new(&file, usize::try_from(layout.bytes)?)
}

/// What a service did, summed over its batches (`--discard` prints it).
#[derive(Default)]
struct Totals {
    batches: u64,
    frames: u64,
    bytes: u64,
    decode: f64,
    fill: f64,
    copy: f64,
}

/// A collator over the frame files and tables of its datasets.
pub struct Collator {
    parts: Vec<(File, Tables)>,
    config: Config,
    /// Segment 0's untrimmed widths, which an exhausted lane adds.
    exhausted: Option<Dims>,
    threads: usize,
}

impl Collator {
    /// Open the frame files and tables of `config.parts`; decode segment 0.
    ///
    /// # Errors
    /// Unreadable frames or tables, or a segment 0 the Python path would refuse.
    pub fn new(config: Config, threads: usize) -> Result<Self> {
        ensure!(!config.parts.is_empty(), "a collation of no dataset");
        let parts = config
            .parts
            .iter()
            .map(|part| {
                Ok((
                    open_frames(&part.frames)?,
                    Tables::load(&part.data_dir, config.dsl_width)
                        .with_context(|| format!("tables of {}", part.data_dir.display()))?,
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        Self::over(parts, config, threads)
    }

    fn over(parts: Vec<(File, Tables)>, config: Config, threads: usize) -> Result<Self> {
        let exhausted = if config.segment0.is_empty() {
            None
        } else {
            let mut dims = Dims::EMPTY;
            for &at in &config.segment0 {
                dims.widen_untrimmed(&Frame::parse(read_frame(&parts[0].0, at)?, &config)?);
            }
            Some(dims)
        };
        Ok(Self {
            parts,
            config,
            exhausted,
            threads: threads.max(1),
        })
    }

    /// Every frame of `lanes`, decoded on the threads: per lane its frames,
    /// `None` for an exhausted lane.
    fn decode(&self, lanes: &[Option<Lane>]) -> Result<Vec<Option<Vec<Frame>>>> {
        let config = &self.config;
        let chunk = lanes.len().div_ceil(self.threads).max(1);
        std::thread::scope(|scope| {
            let workers: Vec<_> = lanes
                .chunks(chunk)
                .map(|part| {
                    scope.spawn(move || {
                        part.iter()
                            .map(|lane| {
                                lane.as_ref()
                                    .map(|lane| {
                                        ensure!(
                                            (1..=config.unroll).contains(&lane.frames.len()),
                                            "a segment of {} frames in an unroll of {}",
                                            lane.frames.len(),
                                            config.unroll
                                        );
                                        let (frames, _) =
                                            self.parts.get(lane.part).with_context(|| {
                                                format!("segment {} names dataset {}, the service has {}",
                                                        lane.index, lane.part, self.parts.len())
                                            })?;
                                        lane.frames
                                            .iter()
                                            .map(|&at| {
                                                Frame::parse(read_frame(frames, at)?, config)
                                                    .with_context(|| {
                                                        format!(
                                                            "dataset {}, segment {}, frame at {}",
                                                            lane.part, lane.index, at[0]
                                                        )
                                                    })
                                            })
                                            .collect::<Result<Vec<_>>>()
                                    })
                                    .transpose()
                            })
                            .collect::<Result<Vec<_>>>()
                    })
                })
                .collect();
            let mut decoded = Vec::with_capacity(lanes.len());
            for worker in workers {
                decoded.extend(
                    worker
                        .join()
                        .map_err(|_| anyhow::anyhow!("decoder thread panicked"))??,
                );
            }
            Ok(decoded)
        })
    }

    /// Collate one batch into `path` (created, never overwritten); return its
    /// array descriptors and the seconds it took (`seconds`: `decode`, the
    /// threads' frames; `fill`, the threads' arrays; `copy`, the threads' time
    /// copying into the file, summed over them).
    ///
    /// # Errors
    /// A frame the Python path refuses or cannot be read, too little space for
    /// the batch, or a failed write.
    pub fn collate(&self, request: &Request, path: &Path) -> Result<Value> {
        let config = &self.config;
        ensure!(!request.lanes.is_empty(), "an empty batch");
        let started = Instant::now();
        let decoded = self.decode(&request.lanes)?;
        let decoding = started.elapsed();
        let mut dims = Dims::EMPTY;
        for frame in decoded.iter().flatten().flatten() {
            dims.widen(frame);
        }
        if decoded.iter().any(Option::is_none) {
            dims.merge_untrimmed(
                self.exhausted
                    .as_ref()
                    .context("an exhausted lane in a dataset without segment 0")?,
            );
        }
        let rows: Vec<[usize; 2]> = decoded
            .iter()
            .map(|lane| {
                lane.iter().flatten().fold([0, 0], |sum, frame| {
                    [sum[0] + frame.entities, sum[1] + frame.cands]
                })
            })
            .collect();
        let layout = Layout::new(&dims, config, &rows);
        let mut mapping = create(path, &layout, request.lanes.len())?;
        let chunk = request.lanes.len().div_ceil(self.threads).max(1);
        let slabs = lane_slabs(mapping.bytes(), &layout, &rows, chunk)?;
        let (layout_ref, dims_ref) = (&layout, &dims);
        let filling = Instant::now();
        let copying = std::thread::scope(|scope| -> Result<Duration> {
            let workers: Vec<_> = decoded
                .chunks(chunk)
                .zip(request.lanes.chunks(chunk))
                .zip(rows.chunks(chunk))
                .zip(slabs)
                .map(|(((frames, lanes), rows), mut slabs)| {
                    scope.spawn(move || -> Result<Duration> {
                        let mut buffers = LaneBuffers::new(layout_ref);
                        let mut copying = Duration::ZERO;
                        let mut at = vec![0; slabs.len()];
                        for ((frames, lane), &rows) in frames.iter().zip(lanes).zip(rows) {
                            buffers.clear(layout_ref, rows);
                            self.fill_lane(
                                &mut buffers,
                                frames.as_deref(),
                                lane.as_ref(),
                                dims_ref,
                            )?;
                            let copy = Instant::now();
                            for ((slab, buffer), at) in
                                slabs.iter_mut().zip(&buffers.buffers).zip(&mut at)
                            {
                                slab[*at..*at + buffer.len()].copy_from_slice(buffer);
                                *at += buffer.len();
                            }
                            copying += copy.elapsed();
                        }
                        Ok(copying)
                    })
                })
                .collect();
            let mut copying = Duration::ZERO;
            for worker in workers {
                copying += worker
                    .join()
                    .map_err(|_| anyhow::anyhow!("collation thread panicked"))??;
            }
            Ok(copying)
        })?;
        let filling = filling.elapsed();
        drop(mapping);
        let arrays: Vec<Value> = layout
            .arrays
            .iter()
            .map(|array| {
                json!({"name": array.field.name(), "dtype": array.field.dtype().name(),
                       "shape": array.shape, "offset": array.offset, "rows": array.axis.is_some()})
            })
            .collect();
        Ok(json!({
            "batch": request.batch,
            "path": path,
            "bytes": layout.bytes,
            "frames": decoded.iter().flatten().map(Vec::len).sum::<usize>(),
            "arrays": arrays,
            "seconds": {
                "decode": decoding.as_secs_f64(),
                "fill": filling.as_secs_f64(),
                "copy": copying.as_secs_f64(),
            },
        }))
    }

    fn fill_lane(
        &self,
        buffers: &mut LaneBuffers,
        frames: Option<&[Frame]>,
        lane: Option<&Lane>,
        dims: &Dims,
    ) -> Result<()> {
        let unroll = self.config.unroll;
        if let (Some(frames), Some(lane)) = (frames, lane) {
            let tables = &self.parts[lane.part].1;
            let mut rows = [0, 0];
            for (t, frame) in frames.iter().enumerate() {
                let base = if self.config.compact {
                    rows
                } else {
                    [t * dims.entities, t * dims.cands]
                };
                fill(buffers, t, base, frame, dims, tables, &self.config)?;
                rows = [rows[0] + frame.entities, rows[1] + frame.cands];
            }
            for t in frames.len()..unroll {
                fill_empty(buffers, t, dims);
            }
            buffers.flag(Field::IsNewTraj, 0, lane.new);
            buffers.i64(Field::SegmentIndex, 0, lane.index);
        } else {
            for t in 0..unroll {
                fill_empty(buffers, t, dims);
            }
            buffers.flag(Field::IsNewTraj, 0, true);
            buffers.i64(Field::SegmentIndex, 0, -1);
        }
        Ok(())
    }
}

/// How a service runs beside its batches.
#[derive(Default)]
pub struct Options<'a> {
    /// Threads that decode and write a batch.
    pub threads: usize,
    /// Remove each batch once it is written and print the totals at the end:
    /// a replay of recorded requests that measures the collation alone.
    pub discard: bool,
    /// Write the configuration and every request to this file as they come,
    /// each part's frames named by its `source`, for such a replay.
    pub record: Option<&'a Path>,
}

/// Serve batches: a [`Config`] line, then one [`Request`] line per batch,
/// each answered by one descriptor line once its file in `out` is complete,
/// or by `{"batch": n, "error": "..."}` when a frame of it is refused or
/// cannot be read (the service goes on with the next request).
/// Requests are answered in order; the caller sends the next ones ahead.
///
/// # Errors
/// Malformed input or a failed answer: the service stops. In a `discard`
/// replay a refused frame stops it too.
pub fn serve(
    out: &Path,
    options: &Options,
    mut input: impl BufRead,
    mut output: impl Write,
) -> Result<()> {
    let mut line = String::new();
    ensure!(
        input.read_line(&mut line)? > 0,
        "no collation configuration"
    );
    let config: Config = serde_json::from_str(&line).context("collation configuration")?;
    ensure!(config.unroll > 0, "an unroll of no frames");
    let mut record = options
        .record
        .map(|path| -> Result<_> {
            let mut file = std::io::BufWriter::new(
                File::create(path).with_context(|| format!("create {}", path.display()))?,
            );
            let mut named = config.clone();
            for part in &mut named.parts {
                if let Some(source) = part.source.take() {
                    part.frames = source;
                }
            }
            serde_json::to_writer(&mut file, &named)?;
            file.write_all(b"\n")?;
            Ok(file)
        })
        .transpose()?;
    let collator = Collator::new(config, options.threads)?;
    let started = Instant::now();
    let mut totals = Totals::default();
    // The batches a trainer that ended without reading them leaves behind.
    let mut unread = Unread {
        out,
        paths: VecDeque::new(),
    };
    loop {
        line.clear();
        if input.read_line(&mut line)? == 0 {
            break;
        }
        if let Some(file) = &mut record {
            file.write_all(line.as_bytes())?;
            file.flush()?;
        }
        let request: Request = serde_json::from_str(&line).context("collation request")?;
        let path: PathBuf = out.join(format!("batch-{:08}.bin", request.batch));
        let descriptor = match collator.collate(&request, &path) {
            Ok(descriptor) => descriptor,
            Err(error) => {
                let _ = std::fs::remove_file(&path);
                // A replay measures batches that were served; a refused one ends it.
                ensure!(!options.discard, "batch {}: {error:#}", request.batch);
                // One batch's refused or unreadable frames are its answer, not the end of the
                // service: the trainer quarantines that batch and reads on.
                serde_json::to_writer(
                    &mut output,
                    &json!({"batch": request.batch, "error": format!("{error:#}")}),
                )?;
                output.write_all(b"\n")?;
                output.flush()?;
                continue;
            }
        };
        if options.discard {
            std::fs::remove_file(&path)?;
            totals.batches += 1;
            totals.frames += descriptor["frames"].as_u64().unwrap_or(0);
            totals.bytes += descriptor["bytes"].as_u64().unwrap_or(0);
            totals.decode += descriptor["seconds"]["decode"].as_f64().unwrap_or(0.);
            totals.fill += descriptor["seconds"]["fill"].as_f64().unwrap_or(0.);
            totals.copy += descriptor["seconds"]["copy"].as_f64().unwrap_or(0.);
        } else {
            unread.keep(path);
            serde_json::to_writer(&mut output, &descriptor)?;
            output.write_all(b"\n")?;
            output.flush()?;
        }
    }
    if options.discard {
        let cpu = rustix::time::clock_gettime(rustix::time::ClockId::ProcessCPUTime);
        #[allow(clippy::cast_precision_loss)] // Seconds and counts of one run.
        let (cpu, wall, frames, bytes) = (
            cpu.tv_sec as f64 + cpu.tv_nsec as f64 * 1e-9,
            started.elapsed().as_secs_f64(),
            totals.frames as f64,
            totals.bytes as f64,
        );
        serde_json::to_writer(
            &mut output,
            &json!({
                "batches": totals.batches, "frames": totals.frames, "bytes": totals.bytes,
                "bytes_per_frame": bytes / frames.max(1.),
                "threads": collator.threads, "wall_seconds": wall, "cpu_seconds": cpu,
                "frames_per_second": frames / wall.max(1e-9),
                "frames_per_cpu_second": frames / cpu.max(1e-9),
                "wall_seconds_decode": totals.decode, "wall_seconds_fill": totals.fill,
                "thread_seconds_copy": totals.copy,
            }),
        )?;
        output.write_all(b"\n")?;
    }
    Ok(())
}

/// The newest batch files of a service. The trainer unlinks a batch as it
/// maps it and removes the directory when it stops the service; one that was
/// killed does neither, and its batches would stay in `/dev/shm` for good. So
/// a service that ends (its input closed, or an error) removes those of its
/// batches that still stand, and the directory if that empties it.
struct Unread<'a> {
    out: &'a Path,
    paths: VecDeque<PathBuf>,
}

impl Unread<'_> {
    /// More than a trainer asks for ahead of the batch it reads.
    const KEPT: usize = 64;

    fn keep(&mut self, path: PathBuf) {
        if self.paths.len() == Self::KEPT {
            self.paths.pop_front();
        }
        self.paths.push_back(path);
    }
}

impl Drop for Unread<'_> {
    fn drop(&mut self) {
        for path in &self.paths {
            let _ = std::fs::remove_file(path);
        }
        if !self.paths.is_empty() {
            let _ = std::fs::remove_dir(self.out);
        }
    }
}

/// A frame file: a path, or an inherited descriptor as `/dev/fd/N`.
///
/// # Errors
/// An unreadable file.
pub fn open_frames(path: &Path) -> Result<File> {
    File::open(path).with_context(|| format!("open frame file {}", path.display()))
}

#[cfg(test)]
mod tests;
