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

    /// Return the private record and each accepted network decision's
    /// zero-based position and provenance. This does not certify timing.
    ///
    /// # Errors
    /// Rejects any game that fails the original host's completion checks.
    pub fn finish(self) -> Result<(HostRecord, Vec<(u64, StepProvenance4)>)> {
        Ok((self.host.finish()?, self.answers))
    }
}
