//! Bind an already admitted opening to its original files, preset and observation.
//! These pins come from the trusted intake. They cannot establish admission.
use super::{EncodedCandidates4, Pending, PlayerAction, SEAT, authored, hex};
use anyhow::{Context as _, Result, ensure};
use baylee_core::preset::{GamePreset, ScenarioStartStep};
use baylee_view::{Phase, PlayerView, Step};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use std::path::Path;

pub(super) fn check_menu(
    menu: &EncodedCandidates4,
    good: &PlayerAction,
    bad: &PlayerAction,
) -> Result<()> {
    ensure!(
        menu.candidates.len() == 2
            && (menu.min_choices, menu.max_choices) == (1, 1)
            && menu.pairs.is_empty()
            && menu.pair_objects.is_empty()
            && (*good == PlayerAction::PassPriority || *bad == PlayerAction::PassPriority)
            && [good, bad].iter().all(|&a| menu
                .candidates
                .iter()
                .any(|c| { c.group_object_ids.len() <= 1 && c.action.as_ref() == Some(a) })),
        "expected the pinned two-action opening"
    );
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Binding {
    split: String,
    start_step: String,
    position_sha256: String,
    preset_sha256: String,
    view_sha256: String,
    pending_sha256: String,
    pub(super) win_sha256: String,
    pub(super) loss_sha256: String,
}

impl Binding {
    fn step(&self) -> Result<ScenarioStartStep> {
        match self.start_step.as_str() {
            "first_main" => Ok(ScenarioStartStep::FirstMain),
            "combat_begin" => Ok(ScenarioStartStep::CombatBegin),
            _ => anyhow::bail!("unknown opening start_step"),
        }
    }

    pub(super) fn read(&self, path: &Path, split: &str) -> Result<(String, GamePreset, String)> {
        ensure!(self.split == split, "opening split changed");
        let step = self.step()?;
        for digest in [
            &self.position_sha256,
            &self.preset_sha256,
            &self.view_sha256,
            &self.pending_sha256,
            &self.win_sha256,
            &self.loss_sha256,
        ] {
            ensure!(
                digest.len() == 64
                    && digest
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
                "invalid opening digest"
            );
        }
        let bytes = std::fs::read(path)?;
        ensure!(
            hex(&Sha256::digest(&bytes)) == self.position_sha256,
            "opening position changed"
        );
        let (name, preset) = authored::opening(&bytes, step)?;
        ensure!(
            hex(&Sha256::digest(serde_json::to_vec(&preset)?)) == self.preset_sha256,
            "opening preset changed"
        );
        Ok((name, preset, self.position_sha256.clone()))
    }

    pub(super) fn check_view(&self, view: &PlayerView, pending: &Pending) -> Result<()> {
        let expected = match self.step()? {
            ScenarioStartStep::FirstMain => (Phase::FirstMain, Step::Main),
            ScenarioStartStep::CombatBegin => (Phase::Combat, Step::CombatBegin),
        };
        ensure!(
            view.turn == 1
                && view.active == SEAT
                && view.seat == SEAT
                && (view.phase, view.step) == expected
                && matches!(pending, Pending::Priority { player, .. } if *player == SEAT),
            "expected the pinned opening priority"
        );
        ensure!(
            hex(&Sha256::digest(serde_json::to_vec(view)?)) == self.view_sha256
                && hex(&Sha256::digest(serde_json::to_vec(pending)?)) == self.pending_sha256,
            "opening observation changed"
        );
        Ok(())
    }

    pub(super) fn check_capture(&self, tensors: &Value) -> Result<()> {
        // Encoder 11 retains Encoder 7's one-hot turn step at global_feat[1..14].
        let index = match self.step()? {
            ScenarioStartStep::FirstMain => 4,
            ScenarioStartStep::CombatBegin => 5,
        };
        let global = tensors["global_feat"]["data"]
            .as_array()
            .context("missing opening global features")?;
        ensure!(
            global.len() >= 14
                && (1..14).all(|i| global[i].as_f64() == Some(if i == index { 1.0 } else { 0.0 })),
            "opening phase missing from K3 capture"
        );
        Ok(())
    }
}
