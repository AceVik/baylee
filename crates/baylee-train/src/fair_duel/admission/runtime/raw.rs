//! Strict raw diagnostic. The measured tactical player is a separate policy.
use super::{Duel, HostRecord};
use crate::features4::{SourceKind4, StepProvenance4};
use crate::netplay4::{
    CatalogBinding4, CatalogPolicy4, ModelIdentity, NetPlayer4, PolicyMode4, search::SearchPlayer4,
};
use anyhow::{Context as _, Result, ensure};
use std::path::Path;

/// A dedicated greedy diagnostic policy. Reuse its ONNX sessions without
/// exposing the player to changes between games.
pub struct RawPolicy {
    player: NetPlayer4,
    depth: u8,
}

impl RawPolicy {
    /// Load an exact E10/E11 export with the independently pinned identity.
    ///
    /// # Errors
    /// Rejects incompatible exports, catalog drift and out-of-range depths.
    pub fn load(path: &Path, expected: &ModelIdentity, depth: u8) -> Result<Self> {
        check_settings(expected.encoder_version, depth)?;
        ensure!(
            expected.depth_graph_sha256.contains_key(&0),
            "missing observation graph"
        );
        let mut player = NetPlayer4::load(path)?
            .with_policy_mode(PolicyMode4::Raw)
            .with_temperature(0.0)
            .with_thinking_steps(depth)?;
        ensure!(player.model_identity() == expected, "wrong duel model");
        let binding = player.catalog_binding().context("missing duel catalog")?;
        ensure!(
            binding.policy == CatalogPolicy4::Exact
                && binding.identical
                && !binding.identity_left_out
                && binding.rule_table_ablation.is_none(),
            "expected complete exact duel catalog"
        );
        player.set_strict_raw();
        player.prepare_duel_graphs()?;
        Ok(Self { player, depth })
    }
}

fn check_settings(encoder: u32, depth: u8) -> Result<()> {
    ensure!(matches!(encoder, 10 | 11), "unsupported strict raw encoder");
    ensure!((1..=8).contains(&depth), "invalid fixed thinking depth");
    Ok(())
}

/// One private offline host bound to one network for the entire game.
/// The caller remains responsible for budget checks between steps.
pub struct RawDuel<'a> {
    host: Duel,
    policy: &'a mut RawPolicy,
    answers: Vec<(u64, StepProvenance4)>,
}

/// Private diagnostic evidence. The model comes from the bound player,
/// and the positions have been checked against the replayed host record.
pub struct RawRecord {
    host: HostRecord,
    model: ModelIdentity,
    catalog: CatalogBinding4,
    seed: u64,
    depth: u8,
    answers: Vec<(u64, StepProvenance4)>,
    neural: usize,
}

impl RawRecord {
    /// Full original session. Contains hidden information.
    #[must_use]
    pub const fn host(&self) -> &HostRecord {
        &self.host
    }

    /// Graph and metadata used to answer the network seat's questions.
    #[must_use]
    pub const fn model(&self) -> &ModelIdentity {
        &self.model
    }

    /// The catalog binding checked by the loader.
    #[must_use]
    pub const fn catalog(&self) -> &CatalogBinding4 {
        &self.catalog
    }

    /// Policy RNG seed derived from the public table and physical seat.
    #[must_use]
    pub const fn network_seed(&self) -> u64 {
        self.seed
    }

    /// Fixed thinking steps for neural answers.
    #[must_use]
    pub const fn depth(&self) -> u8 {
        self.depth
    }

    /// Every network seat answer, in zero-based host decision order.
    #[must_use]
    pub fn answers(&self) -> &[(u64, StepProvenance4)] {
        &self.answers
    }

    /// Accepted neural decisions, excluding forced answers.
    #[must_use]
    pub const fn neural(&self) -> usize {
        self.neural
    }

    /// Accepted single-option answers verified by the strict decoder.
    #[must_use]
    pub fn forced(&self) -> usize {
        self.answers.len() - self.neural
    }
}

impl Duel {
    /// Reseed and initialize the dedicated diagnostic before either seat acts.
    ///
    /// # Errors
    /// Rejects an already started session or failed initialization.
    pub fn bind_raw(mut self, policy: &mut RawPolicy) -> Result<RawDuel<'_>> {
        policy.player.reseed(self.network_seed);
        self.initialize_network(&mut policy.player)?;
        Ok(RawDuel {
            host: self,
            policy,
            answers: Vec::new(),
        })
    }
}

impl RawDuel<'_> {
    /// Observe passively before either seat acts. The net handles repeated
    /// views with the cursor of its own encoder. Never skip a question.
    ///
    /// # Errors
    /// An observation error, fallback or rejected action invalidates the run.
    pub fn step(&mut self) -> Result<bool> {
        let sequence = self.host.session.decision_seq();
        let mut origin = None;
        let depth = self.policy.depth;
        let player = &mut self.policy.player;
        let ended = self.host.advance(player.view_context(), |passive, asked| {
            player.observe(passive)?;
            let Some((pending, view)) = asked else {
                return Ok(None);
            };
            let answer = player.act_strict_raw(view, pending, &[None, None])?;
            ensure!(player.last_fallback().is_none(), "raw fallback");
            check_origin(&answer.provenance, depth)?;
            origin = Some(answer.provenance);
            Ok(Some(answer.action))
        })?;
        if let Some(provenance) = origin {
            self.answers.push((sequence, provenance));
        }
        Ok(ended)
    }

    /// Bind the actual model and answers to the original host record.
    /// This does not certify timing or authorize scoring.
    ///
    /// # Errors
    /// Rejects failed host checks, missing, extra or misattributed answers.
    pub fn finish(self) -> Result<RawRecord> {
        let seed = self.host.network_seed;
        let (host, positions) = self.host.finish_with_positions()?;
        let player = &self.policy.player;
        ensure!(
            player.rule_refs_left_out() == 0,
            "missing duel rule references"
        );
        let neural = check_answers(&positions, &self.answers)?;
        Ok(RawRecord {
            host,
            model: player.model_identity().clone(),
            catalog: player
                .catalog_binding()
                .context("missing duel catalog")?
                .clone(),
            depth: self.policy.depth,
            seed,
            answers: self.answers,
            neural,
        })
    }
}

fn check_origin(origin: &StepProvenance4, depth: u8) -> Result<()> {
    ensure!(
        origin.temperature == 0.0 && !origin.has_logprob && origin.behavior_logprob == 0.0,
        "expected greedy raw answer"
    );
    let valid = match origin.source {
        SourceKind4::Net => origin.thinking_steps == depth,
        // A forced trigger ordering uses the default provenance (K=1).
        SourceKind4::Forced => origin.thinking_steps <= 1,
        _ => false,
    };
    ensure!(valid, "wrong raw origin or depth");
    Ok(())
}

fn check_answers(positions: &[u64], answers: &[(u64, StepProvenance4)]) -> Result<usize> {
    ensure!(positions.len() == answers.len(), "wrong raw answer count");
    let mut neural = 0;
    for (expected, (actual, origin)) in positions.iter().zip(answers) {
        ensure!(actual == expected, "wrong raw answer position");
        match origin.source {
            SourceKind4::Net => neural += 1,
            SourceKind4::Forced => {}
            _ => anyhow::bail!("unexpected raw answer source"),
        }
    }
    Ok(neural)
}

#[cfg(test)]
mod tests;
