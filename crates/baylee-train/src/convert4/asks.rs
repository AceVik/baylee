//! What a conversion asks of a replay beside its frames.

use super::search_roots::Roots4;
use crate::features4::{EncodedCandidates4, SourceKind4, TeacherTarget4};
use baylee_engine::choice::Pending;

/// The asks of one game's replay; the default asks nothing.
#[derive(Clone, Copy, Default)]
pub struct Asks4<'a> {
    /// The roots whose payable menu the replay keeps beside their frame
    /// (`search_advantage_v1`).
    pub roots: Option<&'a Roots4>,
    /// Whether the game is an on-policy collection's, every one of whose
    /// draws the policy loss may read: the replay then refuses it at the
    /// first stochastic answer of a net to a menu that certifies
    /// (`supports_behavior_probability4`) whose sidecar has no probability.
    /// Such an answer would leave the loss for a reason that may depend on
    /// the answer drawn, which no later check can see.
    pub certified: bool,
    /// The contract the game's collector certified its draws under; menus
    /// certify by it (`certifies_behavior_probability4`), and a probability
    /// on a menu it does not certify is cleared. The default, the categorical
    /// contract, keeps every subset's and pair's probability out, as every
    /// conversion did before the combat contract.
    pub contract: baylee_train_ops::admission::ProbabilityContract,
    /// Where the replay counts the learner's own stochastic single choices
    /// by the reason they keep no probability (`convert4
    /// --probability-coverage`), and the learner's seat. Reads nothing back.
    pub probability_coverage: Option<(
        &'a std::sync::Mutex<crate::features4::probability_coverage::ProbabilityCoverage4>,
        u8,
    )>,
    /// With live BC (`--live-bc-model`): the declared models (`model` or `model@effort`; empty = all) whose seats
    /// the loss reads; every other seat's frames weigh nothing.
    pub live_model: &'a [String],
    /// With live BC: House seats, seats that declared no mind (Baylee nets), persons and
    /// model-less MCP seats weigh too, whatever `live_model` says of language models; the
    /// caller scales them by who played them (`pilot_weight`). Without it only a person or a
    /// language model of the filter does.
    pub live_tiers: bool,
    /// A critic's conversion (`convert4 --value-only`): the frames carry the
    /// game's outcome per seat and the answer each decision played (the
    /// target's index), and no policy: every decision weighs nothing, no
    /// behaviour probability, mixture or sampler mask is carried, and a net
    /// producer of another encoder is read (what its sidecar says of the
    /// answers does not cross encoders; what the record says does). The
    /// record's hashes are still checked, by the exact replay or, for a record
    /// of another build, by its public-table digests (`ReplayCheck`).
    pub value_only: bool,
    /// With `value_only`: a record that diverges is cut before its first
    /// diverging input and its exact prefix converts (`value_prefix`).
    pub value_prefix: bool,
    /// Called with every decision the replay turns into a frame, before the
    /// frame is emitted, with what the frame is made of. Reads nothing back.
    pub probe: Option<&'a dyn Fn(&DecisionProbe<'_>)>,
}

/// One decision frame's question and its answer, as the replay built them.
pub struct DecisionProbe<'a> {
    /// The game's id as the caller gave it.
    pub game_id: u32,
    /// The record's own number of the input that answered the question (`n`).
    pub input_n: u64,
    /// The seat that answered.
    pub seat: u8,
    /// The seat's frame cursor, as `Step4::step_cursor`.
    pub step_cursor: u32,
    /// The index among the record's inputs the seats decided, as `Step4::seat_input`.
    pub seat_input: Option<u32>,
    /// The turn.
    pub turn: u16,
    /// Who answered, as the frame's provenance says.
    pub source: SourceKind4,
    /// The question.
    pub pending: &'a Pending,
    /// The candidates the frame holds, in its order.
    pub cands: &'a EncodedCandidates4,
    /// The answer, as the frame holds it.
    pub target: &'a TeacherTarget4,
}

/// The sampler draws above this temperature and takes the best answer, or the
/// house's mask, at or below it (`netplay4`'s `valid_raw_temperature`).
pub(super) const STOCHASTIC_ABOVE: f32 = 0.35;
