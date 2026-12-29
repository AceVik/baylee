//! Playernet v4 ONNX runtime player (`NetPlayer4`), supporting:
//!
//! - Persistent per-seat recurrent hidden state (`h_state`, `9 x d_model`) and
//!   [`SeatKnowledge4`] across an entire match;
//! - Legacy latent thinking or G3 deliberation at 3, 5, 7 or 11 steps;
//! - Temperature-controlled sampling (`tau`) with exact conditional
//!   `behavior_logprob` for recurrent PPO (`league.rs`);
//! - View-only stall/loop guard ([`view_only_state_hash`]) that never reads
//!   hidden engine state (`Session::snapshot_hash`);
//! - Explicit [`CoverageMatrix4`] and [`StepProvenance4`] tracking.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::Context as _;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::preset::GamePreset;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_view::PlayerView;
use ort::session::Session;
use ort::session::builder::GraphOptimizationLevel;

use crate::deckgen::Rng;
use crate::features4::{
    CoverageMatrix4, EncodedCandidates4, HeadKind4, MAX_SEATS, PendingKind4, SeatKnowledge4,
    SourceKind4, StepProvenance4, TeacherTarget4, decode_action4, denormalize_scalar_choice,
    encode_candidates4, encode_state4, normalize_scalar_choice, view_only_state_hash,
};
use crate::features7::{encode_candidates7_grouped, encode_state7};
mod batch;
#[cfg(test)]
mod batch_tests;
pub mod capture;
pub use batch::{
    BatchLimits4, BatchedNet4, LaneStats4, MAX_INTRA_THREADS, MAX_SERVERS, SizeSummary4,
};
mod choices;
mod critic;
pub use critic::CriticSemantics4;
mod decision;
mod diagnostic;
mod explore;
pub use diagnostic::{FallbackDiagnostic4, FallbackReason4};
pub use explore::RuleExplorer4;
pub use structure::UnrepresentedRule;
mod abi;
mod fallback;
mod grouped;
pub use grouped::{GROUPED_DECODE_CONTRACT, GroupedUse4, Grouping4};
#[cfg(test)]
mod fallback_tests;
mod fixed_g3;
mod identity;
mod inference;
use inference::StepRow;
mod live_init;
#[cfg(feature = "live-seat")]
mod live_memory;
mod lockstep;
pub(crate) mod member_choice;
mod memory;
#[cfg(feature = "live-seat")]
pub use live_memory::LiveMemory4;
#[cfg(test)]
mod memory_tests;
mod migraphx;
pub use memory::MemoryReset4;
mod menu;
mod owned;
pub use identity::{ModelIdentity, inspect_model_identity};
pub use menu::{MenuStats4, PayableMenu4, planned_cast};
mod policy;
mod shadow;
use policy::sample_categorical;
pub use policy::{PolicyMode4, valid_raw_temperature};
mod ranked;
pub use ranked::{Ranked4, RootDecision4, rank_single_choice};
mod script;
pub use script::{Script4, ScriptAnswer4};
pub mod search;
mod snapshot;
pub use snapshot::{ColdMeta4, PlayerSnapshot4};
pub(crate) mod strict;
mod structure;
pub use structure::{CatalogBinding4, CatalogPolicy4, CatalogRead4, DriftedRule4};
pub mod distill;
pub mod student;
pub mod tactician;
mod tactics;
mod thinking;
#[cfg(test)]
mod thinking_tests;
pub(crate) mod trigger_order;
pub use crate::features4::{sample_pairs_constrained, sample_subset_constrained};
use fallback::fallback_action;
pub use tactics::guard::{ChoiceGuard4, GuardArm, TacticalParts};
pub use tactics::reading;
pub use tactics::rules::{RuleGroup, TacticRules4};
pub use thinking::{AdaptiveThinking4, THINKING_CONTRACT, ThinkingUse4};
pub use trigger_order::strict_orderings11;

/// Number of recurrent memory tokens per seat (`1` Global + `8` Relative Seats).
pub const RECURRENT_SLOTS: usize = 9;

/// What a graph exported with `--embeddings` (`export_onnx4.py`) adds to a
/// step: what a tactician head reads, contract `tactician_embeddings_v1`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StepEmbeddings4 {
    /// The thought-through global slot, `[d]`.
    pub state: Vec<f32>,
    /// Each candidate's last hidden layer of the candidate head, `[C × d]`.
    pub candidates: Vec<f32>,
    /// Each pair's last hidden layer of the pair head, `[P × d]`.
    pub pairs: Vec<f32>,
}

/// One step's outputs.
pub(super) struct StepOutputs {
    /// The recurrent memory after the step.
    pub(super) h_out: Vec<f32>,
    /// One logit per candidate.
    pub(super) cand_logits: Vec<f32>,
    /// One logit per blocker-attacker pair.
    pub(super) pair_logits: Vec<f32>,
    /// The scalar head's prediction.
    pub(super) scalar_pred: f32,
    /// The side's utility.
    pub(super) value: f32,
    /// Present when the graph outputs them.
    pub(super) embeddings: Option<StepEmbeddings4>,
    /// The net's probability that its top answer is right, when the graph
    /// states one (`think_confidence`, the deliberation block).
    pub(super) confidence: Option<f32>,
}

/// Output tensor names produced by the Playernet v4 ONNX graph.
pub const OUTPUT_NAMES: &[&str] = &[
    "h_out",
    "cand_logits",
    "pair_logits",
    "scalar_pred",
    "value",
];

/// Detailed decision output returned by [`NetPlayer4::act_detailed`].
#[derive(Clone, Debug)]
pub struct Answer4 {
    /// Selected legal [`PlayerAction`].
    pub action: PlayerAction,
    /// Predicted utility in `[0.0, 1.0]`; meaning is bound by the model's critic semantics.
    pub value: f32,
    /// Provenance (`Net | House | Forced | Search`, `temperature`, `K`, `behavior_logprob`).
    pub provenance: StepProvenance4,
    /// Chosen target representation (for recording RL rollouts).
    pub target: TeacherTarget4,
}

/// Canonical display name of the trained neural player (`BayleeKI`; `NET-BayleeKI` on the gateway wire).
pub const BAYLEE_KI_NAME: &str = "BayleeKI";

/// Canonical alias for the trained Playernet v4 agent ([`NetPlayer4`]).
pub type BayleeKI = NetPlayer4;

/// Where a player's steps run.
enum Backend {
    /// Its own session per depth graph, one step per call: the reference path.
    Owned(BTreeMap<u8, Session>),
    /// A process-wide server that batches the steps of many players.
    Shared(Arc<BatchedNet4>),
    /// A seat in a lockstep group of rollouts on such a server
    /// ([`lockstep`]).
    Lockstep(lockstep::LockstepSeat4),
}

/// A Playernet v4 (`BayleeKI`) agent driving one or more seats via ONNX Runtime.
pub struct NetPlayer4 {
    backend: Backend,
    model_dir: PathBuf,
    rule_roots: Option<Arc<structure::RuleRoots>>,
    encoder_version: u32,
    model_identity: ModelIdentity,
    d_model: usize,
    thinking_steps: u8,
    temperature: f32,
    policy_mode: PolicyMode4,
    rng: Rng,
    /// Per-seat team assignments cached from `init_game` (`[Option<u8>; N]`).
    teams: Vec<Option<u8>>,
    /// Per-seat recurrent hidden state `9 * d_model` indexed by `PlayerId::get()`.
    h_states: BTreeMap<u8, Vec<f32>>,
    /// Per-seat persistent [`SeatKnowledge4`] indexed by `PlayerId::get()`.
    knowledge: BTreeMap<u8, SeatKnowledge4>,
    /// View-only state visit counts `(seat, view_hash) -> count` for loop guarding.
    seen_hashes: BTreeMap<(u8, u64), u8>,
    /// Per-seat most recently announced `CastSpell` or `ActivateAbility` `(object_id, ability_index)`
    /// for target-intent and scalar choice disambiguation before `Pending::Priority` resumes.
    last_announced_source: BTreeMap<u8, (ObjectId, Option<u32>)>,
    /// Per seat, the value head's output on its latest knowledge-changing
    /// observation ([`NetPlayer4::observed_value`]).
    observed_values: BTreeMap<u8, f32>,
    /// Accumulated coverage matrix across decisions.
    pub coverage: CoverageMatrix4,
    last_fallback: Option<FallbackDiagnostic4>,
    /// Rule references left out of this player's steps because the model's
    /// catalog does not know them ([`CatalogPolicy4`]).
    rule_refs_left_out: u64,
    /// `eval4 --choice-guard`: a measuring instrument, off unless a run asks.
    choice_guard: ChoiceGuard4,
    /// `eval4 --menu-payable`: the same, for what is offered rather than taken.
    payable_menu: Option<PayableMenu4>,
    /// The rule groups over the tactical layer ([`TacticRules4`]).
    tactic_rules: TacticRules4,
    /// A journal's copy of the last menu with its logits; `None` keeps none.
    pub(crate) last_menu: Option<serde_json::Value>,
    /// Per-seat bitmask (`1 << seat`) tracking which seats' `h_states` were modified
    /// since the last [`Self::swap_in_hot`], avoiding redundant `FP16` re-quantization
    /// in [`Self::swap_out_hot`].
    dirty_h_seats: u8,
    /// `eval4 --tactician`: answers the attack, block and target questions
    /// it names; `None` everywhere else, live play included.
    tactician: Option<tactician::Tactician4>,
    /// `--search-student`: a head that plays another answer at a macro root
    /// where it scores it clearly above the seat's own ([`student`]).
    search_student: Option<student::SearchStudent4>,
    /// `--grouped-decode`: priority answers decided between pass and act by
    /// summed probability ([`grouped`]); off unless asked.
    grouped_decode: bool,
    /// How often the grouping decided.
    grouped_use: GroupedUse4,
    /// The grouping of the latest answer, when it was a grouped priority
    /// question; cleared before every decision step.
    last_grouping: Option<Grouping4>,
    /// Whether the model's graphs state a confidence in their answer.
    states_confidence: bool,
    /// A second, deeper pass for answers the net is unsure of; off unless asked.
    adaptive: Option<AdaptiveThinking4>,
    /// How often the second pass ran.
    thinking_use: ThinkingUse4,
    /// Deliberation steps behind the latest answer: the provenance's depth.
    last_depth: u8,
    /// `eval4 --distill-labels`: the whole net's distillation labels, kept per
    /// answer; `None` everywhere else, live play included.
    distill: Option<distill::Distill4>,
    /// `eval4 --memory-reset`: when the recurrent memory H is forgotten; off,
    /// as trained, everywhere else.
    memory_reset: MemoryReset4,
    /// The turn each seat last observed, for [`MemoryReset4::Turn`].
    memory_turns: BTreeMap<u8, u32>,
    /// `eval4 --explore-rules`: the learner's rule proposals as recorded
    /// exploration in on-policy collection; `None` everywhere else.
    explorer: Option<explore::RuleExplorer4>,
    /// `hw_capture4`: every graph call written to a row dump; `None`
    /// everywhere else.
    capture: Option<capture::RowCapture4>,
}

fn ort_error(e: impl std::fmt::Display) -> anyhow::Error {
    anyhow::anyhow!("{e}")
}

fn load_session(path: &Path) -> anyhow::Result<Session> {
    load_session_threads(path, IntraOp4::SINGLE)
}

/// How one call of a session uses the CPU: its intra-op threads, and whether
/// they spin between the graph's operators or sleep. One thread (the
/// default) is the reference path every owned session takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct IntraOp4 {
    /// Threads one call runs its operators on.
    threads: usize,
    /// Whether idle threads spin (ONNX Runtime's default) instead of
    /// sleeping until the next operator; only meaningful above one thread.
    spinning: bool,
}

impl IntraOp4 {
    /// One thread per call: the reference path.
    const SINGLE: Self = Self {
        threads: 1,
        spinning: true,
    };
}

fn load_session_threads(path: &Path, intra: IntraOp4) -> anyhow::Result<Session> {
    #[cfg(not(feature = "onnx-cuda"))]
    anyhow::ensure!(
        std::env::var("BAYLEE_EP").as_deref() != Ok("cuda"),
        "BAYLEE_EP=cuda requires a binary built with --features onnx-cuda"
    );
    let builder =
        Session::builder(crate::onnx::environment().map_err(ort_error)?).map_err(ort_error)?;
    #[cfg(feature = "onnx-cuda")]
    let builder = if std::env::var("BAYLEE_EP").as_deref() == Ok("cuda") {
        builder
            // Rollout probabilities must agree with the FP32 behavior-policy
            // audit. TF32 changes the policy before PPO has taken any step.
            .with_execution_providers([ort::ep::CUDA::default()
                .with_tf32(false)
                .build()
                .error_on_failure()])
            .map_err(ort_error)?
    } else {
        builder
    };
    let builder = builder
        .with_optimization_level(GraphOptimizationLevel::Level3)
        .map_err(ort_error)?
        .with_intra_threads(intra.threads.max(1))
        .map_err(ort_error)?;
    let mut builder = if intra.threads > 1 && !intra.spinning {
        builder.with_intra_op_spinning(false).map_err(ort_error)?
    } else {
        builder
    };
    builder
        .commit_from_file(path)
        .with_context(|| format!("loading {}", path.display()))
}

fn load_session_with_hardware(
    path: &Path,
    hw: &baylee_driver::HardwareConfig,
    worker_slots: usize,
) -> anyhow::Result<Session> {
    baylee_driver::ort_env::build_session(path, hw, worker_slots)
}

/// The legacy depth graph that runs `k` thinking steps: `0` for an observation,
/// otherwise the next exported power of two.
const fn depth_graph(k: u8) -> u8 {
    if k == 0 {
        0
    } else if k.next_power_of_two() < 8 {
        k.next_power_of_two()
    } else {
        8
    }
}

/// A verified model directory: everything a player needs besides sessions.
#[derive(Clone)]
struct ModelFiles {
    model_dir: PathBuf,
    rule_roots: Option<Arc<structure::RuleRoots>>,
    encoder_version: u32,
    identity: ModelIdentity,
    d_model: usize,
    thinking_steps: u8,
    /// The graphs state a confidence ([`thinking::states_confidence`]).
    states_confidence: bool,
}

impl ModelFiles {
    /// Opens a supported V4/V5 ONNX directory (`model.onnx` and
    /// `model.onnx.json`) or a graph with companion metadata, with the
    /// session of its default graph and that graph's depth. Its card catalog
    /// is bound to this build's under `catalog`.
    fn open(path: &Path, catalog: CatalogRead4) -> anyhow::Result<(Self, u8, Session)> {
        Self::open_internal(path, catalog, None)
    }

    fn open_with_hardware(
        path: &Path,
        catalog: CatalogRead4,
        hw: &baylee_driver::HardwareConfig,
        worker_slots: usize,
    ) -> anyhow::Result<(Self, u8, Session)> {
        let resolved = hw.resolve_model_dir(path);
        Self::open_internal(&resolved, catalog, Some((hw, worker_slots)))
    }

    /// Bind the whole export without opening its default graph. A fixed
    /// provider can then compile just the graphs it will actually use.
    fn read(path: &Path, catalog: CatalogRead4) -> anyhow::Result<(Self, PathBuf)> {
        let (onnx_path, meta, identity) = identity::read_model(path)?;
        let encoder_version = identity.encoder_version;
        let d_model = meta["d_model"].as_u64().context("missing d_model")? as usize;
        let thinking_steps = u8::try_from(
            meta["thinking_steps"]
                .as_u64()
                .context("missing thinking_steps")?,
        )?;
        identity.validate_thinking_steps(thinking_steps)?;
        let rule_roots = rule_roots(&onnx_path, &meta, &identity, catalog)?.map(Arc::new);
        let files = Self {
            model_dir: onnx_path.parent().context("model parent")?.to_path_buf(),
            rule_roots,
            encoder_version,
            identity,
            d_model,
            thinking_steps,
            states_confidence: thinking::states_confidence(&meta),
        };
        Ok((files, onnx_path))
    }

    fn open_internal(
        path: &Path,
        catalog: CatalogRead4,
        hw: Option<(&baylee_driver::HardwareConfig, usize)>,
    ) -> anyhow::Result<(Self, u8, Session)> {
        let (files, onnx_path) = Self::read(path, catalog)?;
        let session = match hw {
            Some((cfg, slots)) => load_session_with_hardware(&onnx_path, cfg, slots)?,
            None => load_session(&onnx_path)?,
        };
        abi::validate(&session, files.encoder_version)?;
        anyhow::ensure!(
            identity::read_model(path)?.2 == files.identity,
            "model files changed while opening the ONNX session"
        );
        let depth = files.thinking_steps;
        Ok((files, depth, session))
    }
}

/// A structured model's rule roots, bound to this build's catalog.
fn rule_roots(
    onnx_path: &Path,
    meta: &serde_json::Value,
    identity: &ModelIdentity,
    catalog: CatalogRead4,
) -> anyhow::Result<Option<structure::RuleRoots>> {
    if !matches!(identity.model_version, 3 | 5) {
        return Ok(None);
    }
    structure::load(
        &onnx_path.with_file_name("card_structure.json"),
        meta["structure_sha256"]
            .as_str()
            .context("missing structure hash")?,
        catalog,
        meta.get("rule_table_ablation").cloned(),
    )
    .map(Some)
}

/// How a model directory's card catalog binds to this build's under
/// `catalog`, without opening a session: what a run records before it
/// starts. `None` for a model without a rule catalog.
///
/// # Errors
/// When the model cannot be read or the catalogs do not bind.
pub fn inspect_catalog(
    path: &Path,
    catalog: impl Into<CatalogRead4>,
) -> anyhow::Result<Option<CatalogBinding4>> {
    let (onnx_path, meta, identity) = identity::read_model(path)?;
    Ok(rule_roots(&onnx_path, &meta, &identity, catalog.into())?.map(|roots| roots.binding))
}

impl NetPlayer4 {
    /// Loads a supported V4/V5 ONNX directory (`model.onnx` and
    /// `model.onnx.json`) or a graph with companion metadata, whose card
    /// catalog must be this build's.
    ///
    /// # Errors
    /// When the ONNX model or metadata cannot be loaded.
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        Self::load_with(path, CatalogPolicy4::Exact)
    }

    /// [`Self::load`] with the card catalog read as `catalog` says: a
    /// [`CatalogPolicy4`], or a [`CatalogRead4`] with a measurement's ablations.
    ///
    /// # Errors
    /// When the ONNX model or metadata cannot be loaded, or the catalogs do
    /// not relate as `catalog` requires.
    pub fn load_with(path: &Path, catalog: impl Into<CatalogRead4>) -> anyhow::Result<Self> {
        let (files, depth, session) = ModelFiles::open(path, catalog.into())?;
        Ok(Self::with_backend(
            files,
            Backend::Owned(BTreeMap::from([(depth, session)])),
        ))
    }

    /// How this player's card catalog was bound, for a structured model.
    #[must_use]
    pub fn catalog_binding(&self) -> Option<&CatalogBinding4> {
        self.rule_roots.as_deref().map(|roots| &roots.binding)
    }

    /// Rule references this player's steps left out because its catalog
    /// does not know them: `0` under an identical catalog.
    #[must_use]
    pub const fn rule_refs_left_out(&self) -> u64 {
        self.rule_refs_left_out
    }

    /// Sets `eval4 --memory-reset` ([`MemoryReset4`]): from the next view on,
    /// this net forgets its recurrent memory at that point. A measurement.
    pub const fn set_memory_reset(&mut self, reset: MemoryReset4) {
        self.memory_reset = reset;
    }

    /// When this net forgets its recurrent memory.
    #[must_use]
    pub const fn memory_reset(&self) -> MemoryReset4 {
        self.memory_reset
    }

    /// Keeps each neural decision's menu with its logits, for
    /// [`Self::take_menu`] (`eval4 --decision-trace`, a journal).
    pub fn keep_menus(&mut self) {
        self.last_menu = Some(serde_json::Value::Null);
    }

    /// The latest neural decision's menu with its logits, taken: `None`
    /// without [`Self::keep_menus`] or when no decision ran the net since.
    pub fn take_menu(&mut self) -> Option<serde_json::Value> {
        self.last_menu
            .as_mut()
            .map(std::mem::take)
            .filter(|menu| !menu.is_null())
    }

    /// Sets `eval4 --tactician-windows`: from the next game on, `tactician`
    /// answers its windows. Evaluation and collection harnesses only.
    pub fn set_tactician(&mut self, tactician: tactician::Tactician4) {
        self.tactician = Some(tactician);
    }

    /// Sets `eval4 --explore-rules`: from the next game on, the layer's
    /// answers are proposed as recorded exploration. On-policy collection
    /// only; never for evaluation or live play.
    pub fn set_explorer(&mut self, explorer: RuleExplorer4) {
        self.explorer = Some(explorer);
    }

    /// The latest decision's exploration record, taken: `None` without an
    /// explorer or when the decision never reached the raw sampler.
    pub fn take_exploration(&mut self) -> Option<baylee_train_ops::exploration::StepExploration> {
        self.explorer.as_mut().and_then(RuleExplorer4::take_last)
    }

    /// The current game's mixture stream, with an explorer.
    #[must_use]
    pub fn exploration_game(&self) -> Option<baylee_train_ops::exploration::GameExploration> {
        self.explorer.as_ref().map(RuleExplorer4::game)
    }

    /// The tactician's decisions kept since this was last asked.
    pub fn take_tactician_records(&mut self) -> Vec<tactician::TacticianRecord4> {
        self.tactician
            .as_mut()
            .map_or_default(tactician::Tactician4::take_records)
    }

    /// Sets `eval4 --distill-labels` or `--distill-teacher`: from the next
    /// decision on, every answer of the policy is labelled with `N` and the
    /// layer's `R` or the house's `H`.
    pub fn set_distill(&mut self, distill: distill::Distill4) {
        self.distill = Some(distill);
    }

    /// The labels of the decision this net answered last, taken.
    pub fn take_distill_label(&mut self) -> Option<distill::DistillLabel4> {
        self.distill
            .as_mut()
            .and_then(distill::Distill4::take_label)
    }

    /// The labels of the decision this net answered last, left in place.
    #[must_use]
    pub fn distill_label(&self) -> Option<&distill::DistillLabel4> {
        self.distill.as_ref().and_then(distill::Distill4::label)
    }

    /// Takes the labeller out, its last label and steps with it, while a
    /// search plays its worlds on this player ([`Self::set_distill`] puts it
    /// back): no rollout labels a decision or replaces the root's label.
    pub(super) fn take_distill(&mut self) -> Option<distill::Distill4> {
        self.distill.take()
    }

    /// Keeps a probe of the last decision's `N` against `R` with its label
    /// ([`distill::Distill4::keep_probe`]).
    pub(super) fn keep_distill_probe(&mut self, probe: distill::DistillProbe4) {
        if let Some(distill) = &mut self.distill {
            distill.keep_probe(probe);
        }
    }

    /// Records a step of this net's seat ([`distill::Distill4::step`]).
    pub fn distill_step(
        &mut self,
        seat: u8,
        decision_seq: u64,
        record_byte_offset: usize,
        answered: bool,
    ) {
        if let Some(distill) = &mut self.distill {
            distill.step(seat, decision_seq, record_byte_offset, answered);
        }
    }

    /// The game's distillation steps, taken; `None` without `--distill-labels`.
    pub fn take_distill_steps(&mut self) -> Option<Vec<distill::DistillStep4>> {
        self.distill.as_mut().map(distill::Distill4::take_steps)
    }

    /// The house's answer to the decision this net answers next, for a
    /// house-teacher label ([`distill::Distill4::give`]). Returns whether this
    /// net labels with a house teacher.
    pub fn give_distill_answer(&mut self, answer: baylee_engine::choice::PlayerAction) -> bool {
        match &mut self.distill {
            Some(distill) if distill.teacher() == distill::DistillTeacher4::House => {
                distill.give(answer);
                true
            }
            _ => false,
        }
    }

    /// Given answers this net's menus could not hold so far, its decisions
    /// left unlabelled.
    #[must_use]
    pub fn distill_unencodable(&self) -> u64 {
        self.distill
            .as_ref()
            .map_or(0, distill::Distill4::unencodable)
    }

    /// Sets `eval4 --choice-guard` (`tactics::guard`) for this net.
    pub const fn set_choice_guard(&mut self, guard: ChoiceGuard4) {
        self.choice_guard = guard;
    }

    /// Answers the guard changed since this was last asked, by arm.
    pub fn take_choice_guard_fired(&mut self) -> Vec<u64> {
        self.choice_guard.take_fired()
    }

    /// Sets the rule groups the tactical layer plays by.
    pub const fn set_tactic_rules(&mut self, rules: TacticRules4) {
        self.tactic_rules = rules;
    }

    /// Answers each group changed since this was last asked.
    pub fn take_tactic_rules_fired(&mut self) -> Vec<(&'static str, u64)> {
        self.tactic_rules.take_fired()
    }

    /// Sets `eval4 --menu-payable` ([`PayableMenu4`]) for this net.
    pub fn set_payable_menu(&mut self, menu: PayableMenu4) {
        self.payable_menu = Some(menu);
    }

    /// What the net did with the added options since this was last asked.
    pub fn take_menu_stats(&mut self) -> Option<MenuStats4> {
        self.payable_menu.as_mut().map(PayableMenu4::take_stats)
    }

    /// Decides with no thinking steps, on the graph observations run on
    /// (`eval4 --thinking-steps 0`, a measurement). No model was trained to
    /// answer there.
    ///
    /// # Errors
    /// G3 reserves depth zero for observations.
    pub fn set_no_thinking(&mut self) -> anyhow::Result<()> {
        self.model_identity.validate_thinking_steps(0)?;
        self.thinking_steps = 0;
        Ok(())
    }

    /// A player whose steps run in `net`'s batches, together with every
    /// other player built on it.
    #[must_use]
    pub fn shared(net: &Arc<BatchedNet4>) -> Self {
        let m = &net.model;
        let files = ModelFiles {
            model_dir: m.model_dir.clone(),
            rule_roots: m.rule_roots.clone(),
            encoder_version: m.encoder_version,
            identity: m.identity.clone(),
            d_model: m.d_model,
            thinking_steps: m.thinking_steps,
            states_confidence: m.states_confidence,
        };
        Self::with_backend(files, Backend::Shared(net.clone()))
    }

    fn with_backend(files: ModelFiles, backend: Backend) -> Self {
        Self {
            backend,
            model_dir: files.model_dir,
            rule_roots: files.rule_roots,
            encoder_version: files.encoder_version,
            model_identity: files.identity,
            d_model: files.d_model,
            thinking_steps: files.thinking_steps,
            temperature: 0.0,
            policy_mode: PolicyMode4::Tactical,
            rng: Rng::new(0x517c_c1b7_2722_0a95),
            teams: Vec::new(),
            h_states: BTreeMap::new(),
            knowledge: BTreeMap::new(),
            seen_hashes: BTreeMap::new(),
            last_announced_source: BTreeMap::new(),
            observed_values: BTreeMap::new(),
            coverage: CoverageMatrix4::default(),
            last_fallback: None,
            rule_refs_left_out: 0,
            choice_guard: ChoiceGuard4::default(),
            payable_menu: None,
            tactic_rules: TacticRules4::default(),
            last_menu: None,
            dirty_h_seats: 0,
            tactician: None,
            search_student: None,
            grouped_decode: false,
            grouped_use: GroupedUse4::default(),
            last_grouping: None,
            states_confidence: files.states_confidence,
            adaptive: None,
            thinking_use: ThinkingUse4::default(),
            last_depth: files.thinking_steps,
            distill: None,
            memory_reset: MemoryReset4::Off,
            memory_turns: BTreeMap::new(),
            explorer: None,
            capture: None,
        }
    }

    /// A player with no graphs, for tests of what it does around inference.
    #[cfg(test)]
    pub(crate) fn without_graphs(encoder_version: u32, d_model: usize) -> Self {
        let identity = ModelIdentity {
            model_family: "v5",
            model_version: 5,
            encoder_version,
            global_feat_width: None,
            critic_semantics: None,
            architecture: None,
            onnx_sha256: String::new(),
            depth_graph_sha256: BTreeMap::new(),
            metadata_sha256: String::new(),
            source_checkpoint_sha256: None,
            precision: None,
        };
        let files = ModelFiles {
            model_dir: PathBuf::new(),
            rule_roots: None,
            encoder_version,
            identity,
            d_model,
            thinking_steps: 2,
            states_confidence: false,
        };
        Self::with_backend(files, Backend::Owned(BTreeMap::new()))
    }

    /// Latent recurrent slot width `d_model` of the loaded model.
    #[must_use]
    pub const fn d_model(&self) -> usize {
        self.d_model
    }

    /// Recovery reason for the most recent decision; cleared before every answer.
    /// This diagnostic never grants a behavior likelihood or changes sampling.
    #[must_use]
    pub const fn last_fallback(&self) -> Option<&FallbackDiagnostic4> {
        self.last_fallback.as_ref()
    }

    /// Exact model family, architecture and graph/metadata content hashes.
    #[must_use]
    pub const fn model_identity(&self) -> &ModelIdentity {
        &self.model_identity
    }

    /// Returns `true` when this player uses the Encoder 7 state/candidate contract.
    #[must_use]
    pub const fn is_encoder7(&self) -> bool {
        self.encoder_version >= 7
    }

    /// Whether the selected model requires the opt-in payment announcement view.
    #[must_use]
    pub const fn uses_payment_context(&self) -> bool {
        self.encoder_version == 8
    }

    /// Whether this model requires authorized selected-X announcement context.
    #[must_use]
    pub const fn uses_announcement_context(&self) -> bool {
        self.encoder_version == 9
    }

    /// Sets the sampling temperature `tau` (`0.0` = greedy argmax).
    #[must_use]
    pub fn with_temperature(mut self, tau: f32) -> Self {
        self.temperature = tau.max(0.0);
        self
    }

    /// Chooses raw model decisions or the separately attributed tactical player.
    #[must_use]
    pub const fn with_policy_mode(mut self, mode: PolicyMode4) -> Self {
        self.policy_mode = mode;
        self
    }

    /// The policy responsible for non-forced successful decisions.
    #[must_use]
    pub const fn policy_mode(&self) -> PolicyMode4 {
        self.policy_mode
    }

    /// Select the fail-closed ranked raw decoder and subset sampler.
    pub fn set_strict_raw(&mut self) {
        self.choice_guard.strict_raw = true;
    }

    /// Updates the sampling temperature `tau` in place.
    pub fn set_temperature(&mut self, tau: f32) {
        self.temperature = tau.max(0.0);
    }

    /// Sets the number of thinking steps for each decision.
    ///
    /// # Errors
    /// When the requested depth does not belong to this model.
    pub fn with_thinking_steps(mut self, k: u8) -> anyhow::Result<Self> {
        self.set_thinking_steps(k)?;
        Ok(self)
    }

    /// Updates the decision depth in place.
    ///
    /// # Errors
    /// As [`Self::with_thinking_steps`].
    pub fn set_thinking_steps(&mut self, k: u8) -> anyhow::Result<()> {
        self.model_identity.validate_thinking_steps(k)?;
        if let Some(adaptive) = self.adaptive {
            AdaptiveThinking4::new(k, adaptive.deep, adaptive.threshold)?;
        }
        self.thinking_steps = k.max(1);
        Ok(())
    }

    /// Thinks a decision through again at `deep` steps when the first pass
    /// (at [`Self::with_thinking_steps`]' depth, set before this) states a
    /// confidence below `threshold`.
    ///
    /// # Errors
    /// When the model states no confidence (it has no deliberation block),
    /// or the depths and threshold are not ones [`AdaptiveThinking4::new`]
    /// accepts.
    pub fn with_adaptive_thinking(mut self, deep: u8, threshold: f32) -> anyhow::Result<Self> {
        self.set_adaptive_thinking(deep, threshold)?;
        Ok(self)
    }

    /// [`Self::with_adaptive_thinking`] in place.
    ///
    /// # Errors
    /// As [`Self::with_adaptive_thinking`].
    pub fn set_adaptive_thinking(&mut self, deep: u8, threshold: f32) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.states_confidence,
            "adaptive thinking needs a model whose graphs state a confidence \
             (thinking_outputs deliberation_v1 or deliberation_v2 in its metadata)"
        );
        self.model_identity.validate_thinking_steps(deep)?;
        let adaptive = AdaptiveThinking4::new(self.thinking_steps, deep, threshold)?;
        let graph = self.model_dir.join(format!(
            "model.k{}.onnx",
            self.model_identity.depth_graph(adaptive.deep)
        ));
        anyhow::ensure!(
            graph.is_file(),
            "the deeper pass needs {}, which the export lacks",
            graph.display()
        );
        self.adaptive = Some(adaptive);
        Ok(())
    }

    /// Turns the grouped decode at priority on or off ([`grouped`]).
    pub const fn set_grouped_decode(&mut self, on: bool) {
        self.grouped_decode = on;
    }

    /// Whether priority answers are decoded by group.
    #[must_use]
    pub const fn grouped_decode(&self) -> bool {
        self.grouped_decode
    }

    /// What the grouping found at the latest answer, when it was a priority
    /// question with both groups on its menu and `--grouped-decode` is on.
    #[must_use]
    pub const fn last_grouping(&self) -> Option<Grouping4> {
        self.last_grouping
    }

    /// How often the grouping decided so far; the counts start again.
    pub fn take_grouped_use(&mut self) -> GroupedUse4 {
        std::mem::take(&mut self.grouped_use)
    }

    /// The second pass this player may take, if any.
    #[must_use]
    pub const fn adaptive_thinking(&self) -> Option<AdaptiveThinking4> {
        self.adaptive
    }

    /// How often this player thought deeper so far; the counts start again.
    pub fn take_thinking_use(&mut self) -> ThinkingUse4 {
        std::mem::take(&mut self.thinking_use)
    }

    /// Resets per-game recurrent state, seat knowledge, and loop guards.
    pub fn reset_game(&mut self) {
        self.teams.clear();
        self.h_states.clear();
        self.memory_turns.clear();
        self.knowledge.clear();
        self.seen_hashes.clear();
        self.last_announced_source.clear();
        self.observed_values.clear();
        self.last_fallback = None;
        self.dirty_h_seats = 0xff;
        if let Some(menu) = &mut self.payable_menu {
            menu.reset();
        }
        if let Some(student) = &mut self.search_student {
            student.reset();
        }
    }

    /// Reseeds the policy sampling RNG from an independent seed (never the game
    /// shuffle seed, P0-6) and resets per-game recurrent state and loop guards.
    pub fn reseed(&mut self, policy_seed: u64) {
        self.rng = Rng::new(policy_seed ^ 0x9e37_79b9_7f4a_7c15);
        if let Some(tactician) = &mut self.tactician {
            tactician.reseed(policy_seed);
        }
        if let Some(explorer) = &mut self.explorer {
            explorer.reseed(policy_seed);
        }
        self.reset_game();
    }

    /// Initializes per-seat [`SeatKnowledge4`] and zeros `h_state` for a new
    /// game from `preset` (reading only each seat's own submitted deck).
    pub fn init_game(&mut self, preset: &GamePreset) {
        self.teams = preset.seats.iter().map(|s| s.team).collect();
        self.h_states.clear();
        self.memory_turns.clear();
        self.knowledge.clear();
        self.seen_hashes.clear();
        self.last_announced_source.clear();
        self.observed_values.clear();
        self.last_fallback = None;
        self.dirty_h_seats = 0xff;
        for s in 0..preset.seats.len() {
            let pid = PlayerId::new(s as u8);
            self.h_states
                .insert(s as u8, vec![0.0_f32; RECURRENT_SLOTS * self.d_model]);
            self.knowledge
                .insert(s as u8, SeatKnowledge4::from_preset(preset, pid));
        }
    }

    /// Updates `seat`'s [`SeatKnowledge4`] and recurrent memory `h_state` from a
    /// passive view observation (`thinking_steps = 0`, `P0-4`).
    ///
    /// Deduplicates identical views via `SeatKnowledge4::cursor`. Decisions
    /// consume the updated memory without advancing it again.
    ///
    /// # Errors
    /// If loading or executing the observation graph fails. The host must stop
    /// this trajectory instead of continuing with stale recurrent memory.
    pub fn observe(&mut self, view: &PlayerView) -> anyhow::Result<()> {
        let s = view.seat.get();
        let seat_count = view.seats.len().clamp(1, MAX_SEATS);
        let prev_cursor = self.knowledge.get(&s).map_or(0, |k| k.cursor);
        let kn = self
            .knowledge
            .entry(s)
            .or_insert_with(|| SeatKnowledge4::empty(view.seat, seat_count));
        if self.encoder_version == 9 {
            kn.observe_with_announcement_context(view);
        } else if self.encoder_version == 8 {
            kn.observe_with_payment_context(view);
        } else {
            kn.observe(view);
        }
        let new_cursor = kn.cursor;
        if new_cursor == prev_cursor {
            return Ok(());
        }
        // `--memory-reset` forgets H before this view's K=0 update, never
        // between it and the decision that reads it ([`MemoryReset4`]).
        let pre_h = if self
            .memory_reset
            .starts_fresh(&mut self.memory_turns, s, view.turn)
        {
            vec![0.0_f32; RECURRENT_SLOTS * self.d_model]
        } else {
            self.h_states
                .entry(s)
                .or_insert_with(|| vec![0.0_f32; RECURRENT_SLOTS * self.d_model])
                .clone()
        };
        let state = if self.compact_stack(view) {
            crate::features11::encode_stack11(view, None, self.knowledge.get(&s), &self.teams)?
        } else if self.encoder_version == 11 {
            crate::features11::encode_state11(view, None, self.knowledge.get(&s), &self.teams)
        } else if self.encoder_version == 9 {
            crate::features9::encode_state9(view, None, self.knowledge.get(&s), &self.teams)
        } else if self.encoder_version == 8 {
            crate::features8::encode_state8(view, None, self.knowledge.get(&s), &self.teams)
        } else if self.encoder_version >= 7 {
            encode_state7(view, None, self.knowledge.get(&s), &self.teams)
        } else {
            encode_state4(view, None, self.knowledge.get(&s), &self.teams)
        };
        let empty_cands = EncodedCandidates4 {
            head: HeadKind4::SingleChoice,
            pending_kind: PendingKind4::Priority,
            min_choices: 0,
            max_choices: 0,
            candidates: Vec::new(),
            pairs: Vec::new(),
            pair_objects: Vec::new(),
        };
        let out = self.run_onnx_step(&state, &empty_cands, &pre_h, 0)?;
        self.h_states.insert(s, out.h_out);
        self.dirty_h_seats |= 1_u8.wrapping_shl(u32::from(s));
        self.observed_values.insert(s, out.value);
        Ok(())
    }

    fn run_onnx_step(
        &mut self,
        state: &crate::features4::EncodedState4,
        cands: &crate::features4::EncodedCandidates4,
        h_in: &[f32],
        k_val: u8,
    ) -> anyhow::Result<StepOutputs> {
        let row = StepRow::pack(
            state,
            cands,
            h_in,
            k_val,
            self.encoder_version,
            self.rule_roots.as_deref(),
        )?;
        self.rule_refs_left_out += row.rules_left_out;
        if let Some(capture) = &mut self.capture {
            capture.record(
                &row,
                cands,
                self.model_identity.depth_graph(k_val),
                self.d_model,
            )?;
        }
        let sessions = match &mut self.backend {
            Backend::Shared(net) => return net.run_menu(row, state, cands),
            Backend::Lockstep(seat) => return seat.run(row),
            Backend::Owned(sessions) => sessions,
        };
        let session = owned::session(
            sessions,
            &self.model_dir,
            &self.model_identity,
            self.encoder_version,
            self.model_identity.depth_graph(k_val),
        )?;
        inference::run_rows(session, &[&row], self.d_model)?
            .pop()
            .context("the graph answered no row")
    }
}
