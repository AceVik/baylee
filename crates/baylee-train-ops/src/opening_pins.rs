//! Project already admitted two-action openings into the exact order of a G3 export.
//!
//! The caller owns admission and the independently pinned selection order.
//! Inputs are projections of verified records. Use the same registration scope
//! for each ID in the selection and proofs. Copy the two continuation fields
//! by name from the pinned replay. Only the replay and its file checks can
//! establish which digest belongs to which outcome.
//! This module has no file access, computes no digests and cannot grant admission.
use anyhow::{Result, ensure};
use baylee_core::preset::ScenarioStartStep;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub mod scenario;

/// Fields shared by the released registration and its final slot.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Assignment<'a> {
    /// Opaque identifier, qualified by registration when combining batches.
    pub id: &'a str,
    /// The original role, either fit or dev.
    pub role: &'a str,
    /// The schedule label, before conversion to the wire spelling.
    pub window: &'a str,
    /// Registration input digest, called `offer_sha256` on the final slot.
    pub offer_sha256: &'a str,
    /// Digest of the declared position.
    pub position_sha256: &'a str,
}

/// Observed window and the two corresponding fingerprint fields.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Observation<'a> {
    /// Observed turn phase.
    pub phase: &'a str,
    /// Observed step in that phase.
    pub step: &'a str,
    /// Digest of the seat view, distinct from the screen digest.
    pub view_sha256: &'a str,
    /// Digest of the question for the seat.
    pub pending_sha256: &'a str,
}

/// Common metadata of the accepted opening and the confirmed replay.
#[derive(Clone, Copy)]
pub struct Proof<'a> {
    /// Identifier in the proof.
    pub id: &'a str,
    /// Offer digest for an opening, final input digest for a replay.
    pub input_sha256: &'a str,
    /// Position digest, taken from `files.position_sha256` for a replay.
    pub position_sha256: &'a str,
    /// Digest of the serialized preset.
    pub preset_sha256: &'a str,
    /// Initial phase and step with the corresponding opening fingerprints.
    pub initial: Observation<'a>,
}

/// A verified final slot with its two proofs and tagged replay digests.
#[derive(Clone, Copy)]
pub struct Evidence<'a> {
    /// Final slot's copy of the registration fields.
    pub slot: Assignment<'a>,
    /// Final slot's input digest.
    pub input_sha256: &'a str,
    /// Opening proof.
    pub opening: Proof<'a>,
    /// Replay proof.
    pub replay: Proof<'a>,
    /// Replay divergence and the fingerprints at the decision.
    pub divergence: Observation<'a>,
    /// Original `files.win_sha256` from the pinned replay.
    pub win_sha256: &'a str,
    /// Original `files.loss_sha256` from the pinned replay.
    pub loss_sha256: &'a str,
}

/// One row of the ordered `puzzle4 --opening-bindings` array.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    /// Registered split.
    pub split: String,
    /// Scheduled start using the position file's wire spelling.
    #[serde(deserialize_with = "read_step")]
    pub start_step: ScenarioStartStep,
    /// Original position file.
    pub position_sha256: String,
    /// Reconstructed preset.
    pub preset_sha256: String,
    /// Initial seat view.
    pub view_sha256: String,
    /// Initial question.
    pub pending_sha256: String,
    /// Winning continuation.
    pub win_sha256: String,
    /// Losing continuation.
    pub loss_sha256: String,
}

fn read_step<'de, D: serde::Deserializer<'de>>(d: D) -> Result<ScenarioStartStep, D::Error> {
    match String::deserialize(d)?.as_str() {
        "first_main" => Ok(ScenarioStartStep::FirstMain),
        "combat_begin" => Ok(ScenarioStartStep::CombatBegin),
        _ => Err(serde::de::Error::custom("unknown opening start_step")),
    }
}

fn valid_digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

impl Binding {
    /// Check the wire fields before either writing pins or consuming them.
    ///
    /// # Errors
    /// Rejects an unknown role or a digest outside the lowercase SHA-256 format.
    pub fn validate(&self) -> Result<()> {
        ensure!(
            matches!(self.split.as_str(), "fit" | "dev"),
            "unknown opening split"
        );
        for digest in [
            &self.position_sha256,
            &self.preset_sha256,
            &self.view_sha256,
            &self.pending_sha256,
            &self.win_sha256,
            &self.loss_sha256,
        ] {
            ensure!(valid_digest(digest), "invalid opening digest");
        }
        Ok(())
    }
}

/// Project the complete selection in the approved order without sorting or filtering.
/// The two slices must come from the trusted selection and proof stream respectively.
///
/// # Errors
/// Rejects missing, duplicate, reordered or inconsistent metadata. No partial result
/// is available if a later record fails.
pub fn project(approved: &[Assignment<'_>], evidence: &[Evidence<'_>]) -> Result<Vec<Binding>> {
    ensure!(
        !approved.is_empty() && approved.len() == evidence.len(),
        "one proof per released opening required"
    );
    let mut ids = BTreeSet::new();
    let mut positions = BTreeSet::new();
    let mut pins = Vec::with_capacity(approved.len());
    for (index, (order, row)) in approved.iter().zip(evidence).enumerate() {
        let opened = row.opening;
        let replay = row.replay;
        ensure!(
            !order.id.is_empty()
                && ids.insert(order.id)
                && *order == row.slot
                && order.id == opened.id
                && order.id == replay.id
                && positions.insert(order.position_sha256),
            "opening assignment or order changed at row {index}"
        );
        ensure!(
            valid_digest(order.offer_sha256)
                && order.offer_sha256 == opened.input_sha256
                && valid_digest(row.input_sha256)
                && row.input_sha256 == replay.input_sha256
                && order.position_sha256 == opened.position_sha256
                && order.position_sha256 == replay.position_sha256
                && opened.preset_sha256 == replay.preset_sha256,
            "opening source changed at row {index}"
        );
        let obs = opened.initial;
        ensure!(
            obs == replay.initial && obs == row.divergence,
            "opening observation changed at row {index}"
        );
        let start_step = match (order.window, obs.phase, obs.step) {
            ("FirstMain", "FirstMain", "Main") => ScenarioStartStep::FirstMain,
            ("CombatBegin", "Combat", "CombatBegin") => ScenarioStartStep::CombatBegin,
            _ => anyhow::bail!("opening phase changed at row {index}"),
        };
        let binding = Binding {
            split: order.role.to_owned(),
            start_step,
            position_sha256: replay.position_sha256.to_owned(),
            preset_sha256: replay.preset_sha256.to_owned(),
            view_sha256: obs.view_sha256.to_owned(),
            pending_sha256: obs.pending_sha256.to_owned(),
            win_sha256: row.win_sha256.to_owned(),
            loss_sha256: row.loss_sha256.to_owned(),
        };
        binding.validate()?;
        pins.push(binding);
    }
    Ok(pins)
}
