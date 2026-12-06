//! What a conversion asks of a replay beside its frames.

use super::search_roots::Roots4;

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
    /// With live BC (`--live-bc-model`): the one declared model id whose seats
    /// the loss reads; every other seat's frames weigh nothing.
    pub live_model: Option<&'a str>,
}

/// The sampler draws above this temperature and takes the best answer, or the
/// house's mask, at or below it (`netplay4`'s `valid_raw_temperature`).
pub(super) const STOCHASTIC_ABOVE: f32 = 0.35;
