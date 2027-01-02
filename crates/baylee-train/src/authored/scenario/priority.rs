//! First-priority evidence, with no pump, player input or model.

use super::{Identity, Prepared, ScenarioBinding, menu};
use crate::features4::SeatKnowledge4;
use anyhow::{Context as _, Result, ensure};
use baylee_core::{ids::PlayerId, mana::ManaPool, preset::ScenarioStartStep};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::Session;
use baylee_train_ops::files::hex;
use baylee_view::{Phase, Step};
use serde::Serialize;
use sha2::{Digest, Sha256};

const SEAT: PlayerId = PlayerId::new(0);

/// Reproducible observation of a pristine two-command opening. Only the
/// fingerprints and time window leave the checker, never a choice or label.
#[derive(Serialize)]
pub struct Opening {
    identity: Identity,
    phase: Phase,
    step: Step,
    view_sha256: String,
    pending_sha256: String,
    #[serde(skip)]
    alternative: PlayerAction,
}

impl Prepared {
    /// Start a fresh session and inspect its first question without answering it.
    ///
    /// # Errors
    /// Fails if the setup needs prior actions, the time window changed, or
    /// the two encoders cannot represent exactly the two offered commands.
    pub fn first_priority(&self) -> Result<Opening> {
        let mut game = Session::new(self.preset()).context("opening scenario")?;
        game.discard_frames();
        ensure!(
            !game.needs_pump()
                && matches!(game.pending(), Pending::Priority { player, .. } if *player == SEAT)
                && game
                    .state()
                    .players
                    .iter()
                    .all(|p| p.mana_pool == ManaPool::new()),
            "expected immediate solver priority with empty pools"
        );
        let mut knowledge = SeatKnowledge4::from_own_cards(SEAT, 2, &[]);
        let _ = knowledge.observe(&game.observe_view_with_context(SEAT));
        let (pending, view) = game
            .view_for_with_context(SEAT)
            .context("no solver question")?;
        let expected = match self.identity.start_step {
            ScenarioStartStep::FirstMain => (Phase::FirstMain, Step::Main),
            ScenarioStartStep::CombatBegin => (Phase::Combat, Step::CombatBegin),
        };
        ensure!(
            view.turn == 1
                && view.active == SEAT
                && view.seat == SEAT
                && view.stack.is_empty()
                && (view.phase, view.step) == expected,
            "wrong initial solver window"
        );
        let alternative = menu::alternative(&view, &pending, &knowledge)?;
        Ok(Opening {
            identity: self.identity.clone(),
            phase: view.phase,
            step: view.step,
            view_sha256: hex(&Sha256::digest(serde_json::to_vec(&view)?)),
            pending_sha256: hex(&Sha256::digest(serde_json::to_vec(&pending)?)),
            alternative,
        })
    }
}

impl Opening {
    /// Check that the supplied first actions cover the *entire* original menu.
    /// Full replay must still establish both outcomes.
    ///
    /// # Errors
    /// Rejects different pins, a changed observation or any other contrast.
    pub fn verify(
        &self,
        pins: &ScenarioBinding,
        win: &PlayerAction,
        loss: &PlayerAction,
    ) -> Result<()> {
        pins.validate()?;
        ensure!(
            self.identity == Identity::from(pins)
                && self.view_sha256 == pins.opening.view_sha256
                && self.pending_sha256 == pins.opening.pending_sha256,
            "scenario opening changed"
        );
        let pass = PlayerAction::PassPriority;
        ensure!(
            (win == &pass && loss == &self.alternative)
                || (loss == &pass && win == &self.alternative),
            "witnesses must start with the two exact opening commands"
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::ObjectId;
    use baylee_train_ops::opening_pins::{Binding, scenario::FORMAT};

    #[test]
    fn observation_and_exact_first_commands_are_bound_without_publishing_a_label() -> Result<()> {
        let mut pins = ScenarioBinding {
            format: FORMAT.into(),
            opening: Binding {
                split: "fit".into(),
                start_step: ScenarioStartStep::FirstMain,
                position_sha256: "1".repeat(64),
                preset_sha256: "2".repeat(64),
                view_sha256: "3".repeat(64),
                pending_sha256: "4".repeat(64),
                win_sha256: "5".repeat(64),
                loss_sha256: "6".repeat(64),
            },
        };
        let pass = PlayerAction::PassPriority;
        let land = PlayerAction::PlayLand {
            card: ObjectId::new(1, 0),
        };
        let other = PlayerAction::PlayLand {
            card: ObjectId::new(2, 0),
        };
        let opening = Opening {
            identity: Identity::from(&pins),
            phase: Phase::FirstMain,
            step: Step::Main,
            view_sha256: pins.opening.view_sha256.clone(),
            pending_sha256: pins.opening.pending_sha256.clone(),
            alternative: land.clone(),
        };
        opening.verify(&pins, &land, &pass)?;
        opening.verify(&pins, &pass, &land)?;
        assert!(opening.verify(&pins, &pass, &other).is_err());
        assert!(opening.verify(&pins, &land, &land).is_err());
        assert!(serde_json::to_value(&opening)?.get("alternative").is_none());
        pins.opening.view_sha256 = "7".repeat(64);
        assert!(opening.verify(&pins, &pass, &land).is_err());
        pins.opening.view_sha256.clone_from(&opening.view_sha256);
        pins.opening.pending_sha256 = "8".repeat(64);
        assert!(opening.verify(&pins, &land, &pass).is_err());
        Ok(())
    }
}
