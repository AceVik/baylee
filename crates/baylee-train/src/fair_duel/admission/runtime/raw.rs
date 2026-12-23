//! Strict raw diagnostic. The measured tactical player is a separate policy.
use super::{Duel, HostRecord};
use crate::features4::{SourceKind4, StepProvenance4};
use crate::netplay4::{ModelIdentity, NetPlayer4, PolicyMode4, search::SearchPlayer4};
use anyhow::{Result, ensure};

/// One private offline host bound to one network for the entire game.
/// The caller remains responsible for budget checks between steps.
pub struct RawDuel<'a> {
    host: Duel,
    player: &'a mut NetPlayer4,
    answers: Vec<(u64, StepProvenance4)>,
}

/// Private diagnostic evidence. The model comes from the bound player,
/// and the positions have been checked against the replayed host record.
pub struct RawRecord {
    host: HostRecord,
    model: ModelIdentity,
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
    /// Begin a strict raw diagnostic with the exact requested model.
    /// Use a dedicated raw player. Its strict decoder stays enabled.
    ///
    /// # Errors
    /// Rejects a different model or policy, or an already started session.
    pub fn bind_raw<'a>(
        mut self,
        player: &'a mut NetPlayer4,
        expected: &ModelIdentity,
    ) -> Result<RawDuel<'a>> {
        ensure!(player.model_identity() == expected, "wrong duel model");
        ensure!(
            player.policy_mode() == PolicyMode4::Raw,
            "expected raw policy"
        );
        self.initialize_network(player)?;
        player.set_strict_raw();
        Ok(RawDuel {
            host: self,
            player,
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
        let player = &mut *self.player;
        let ended = self.host.advance(player.view_context(), |passive, asked| {
            player.observe(passive)?;
            let Some((pending, view)) = asked else {
                return Ok(None);
            };
            let answer = player.act_strict_raw(view, pending, &[None, None])?;
            ensure!(
                matches!(
                    answer.provenance.source,
                    SourceKind4::Net | SourceKind4::Forced
                ) && player.last_fallback().is_none(),
                "invalid raw action origin"
            );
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
        let (host, positions) = self.host.finish_with_positions()?;
        let neural = check_answers(&positions, &self.answers)?;
        Ok(RawRecord {
            host,
            model: self.player.model_identity().clone(),
            answers: self.answers,
            neural,
        })
    }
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
