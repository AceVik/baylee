//! A private host for a single scheduled duel. Only a seat view and its
//! own question cross the boundary to the network.
use super::{Admitted, deal::check_players};
use crate::netplay4::search::ViewContext4;
use anyhow::{Context as _, Result, ensure};
use baylee_core::{ids::PlayerId, preset::HouseRules};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::Session;
use baylee_train_ops::evaluation::fair_duel::Opponent;
use baylee_view::PlayerView;

mod evidence;
mod own;
mod raw;
mod timing;
pub use evidence::{HostFacts, HostRecord};
pub use raw::{RawDuel, RawPolicy, RawRecord};
pub use timing::{DuelCap, RawDiagnostic};

#[cfg(test)]
mod tests;

/// One recorded session with a fixed house policy and decision cap.
/// The caller controls the separate time budget and policy runtime.
pub struct Duel {
    session: Session,
    registration: [u8; 32],
    index: usize,
    opening_hash: u64,
    network: PlayerId,
    network_seed: u64,
    own: Option<baylee_seat::DeckList>,
    opponent: Opponent,
    house_seed: u64,
    limit: u64,
    failed: bool,
}

impl Admitted {
    /// Begin at the initial deal without allowing a caller-supplied session
    /// or a replay to stand in for the original host.
    ///
    /// # Errors
    /// Rejects invalid deals, a zero decision budget or a noninitial state.
    pub fn duel(
        &self,
        index: usize,
        opponent: Opponent,
        network_seat: u8,
        limit: u64,
    ) -> Result<Duel> {
        ensure!(limit > 0, "empty duel budget");
        // Keep ordinary frame generation. It also seals the visible log
        // lines whose count the host records with each accepted input.
        let session = self.deal(index, opponent, network_seat)?;
        ensure!(
            session.decision_seq() == 0 && session.record_pending() > 0,
            "invalid initial record"
        );
        let (table, decks) = self.table(index).context("missing duel table")?;
        // Never seed the policy from the private registration or shuffle.
        let id = self.table_id(index).context("missing public table")?;
        Ok(Duel {
            own: Some(own::submission(decks[usize::from(network_seat)])),
            registration: self.plan().registration,
            index,
            opening_hash: session.snapshot_hash(),
            session,
            network: PlayerId::new(network_seat),
            network_seed: baylee_ai::policy_seed(&format!("{id}/network"), network_seat),
            opponent,
            house_seed: table.house_seeds[usize::from(1 - network_seat)],
            limit,
            failed: false,
        })
    }
}

impl Duel {
    fn check(&self) -> Result<()> {
        ensure!(
            self.session.state().rules_revision == HouseRules::ranked().rules_revision,
            "unexpected duel revision"
        );
        check_players(&self.session, self.network, self.opponent, self.house_seed)
    }

    /// Advance one decision. On simultaneous questions the house answers
    /// first. The callback must observe passively (return `None`) when no
    /// question is supplied and provide exactly one original answer otherwise.
    /// A callback unable to do so without substitution must return an error.
    /// Returns true at game over. This alone does not certify the game.
    ///
    /// # Errors
    /// Any failed check, rejected answer or exhausted budget permanently
    /// invalidates this host, even if a subsequent answer would succeed.
    pub fn step(
        &mut self,
        decide: impl FnOnce(&PlayerView, Option<&Pending>) -> Result<Option<PlayerAction>>,
    ) -> Result<bool> {
        self.advance(ViewContext4::Announcement, |passive, asked| match asked {
            None => decide(passive, None),
            Some((pending, view)) => decide(view, Some(pending)),
        })
    }

    fn advance(
        &mut self,
        context: ViewContext4,
        decide: impl FnOnce(
            &PlayerView,
            Option<(&Pending, &PlayerView)>,
        ) -> Result<Option<PlayerAction>>,
    ) -> Result<bool> {
        ensure!(!self.failed, "duel already invalid");
        self.failed = true;
        self.check()?;
        if !matches!(self.session.pending(), Pending::GameOver(_)) {
            let before = self.session.decision_seq();
            ensure!(before < self.limit, DuelCap::Decisions(self.limit));
            let seat = self.network;
            let passive = match context {
                ViewContext4::Plain => self.session.observe_view(seat),
                ViewContext4::Choice => self.session.observe_view_with_context(seat),
                ViewContext4::Payment => self.session.observe_view_with_payment_context(seat),
                ViewContext4::Announcement => {
                    self.session.observe_view_with_announcement_context(seat)
                }
            };
            if self.session.needs_pump() {
                ensure!(
                    decide(&passive, None)?.is_none(),
                    "unexpected passive action"
                );
                self.session.pump_at_most(1);
            } else {
                let (pending, view) = match context {
                    ViewContext4::Plain => self.session.view_for(seat),
                    ViewContext4::Choice => self.session.view_for_with_context(seat),
                    ViewContext4::Payment => self.session.view_for_with_payment_context(seat),
                    ViewContext4::Announcement => {
                        self.session.view_for_with_announcement_context(seat)
                    }
                }
                .context("missing network question")?;
                let action =
                    decide(&passive, Some((&pending, &view)))?.context("missing network action")?;
                ensure!(
                    !action.is_automation_setting() && action != PlayerAction::Concede,
                    "expected a game decision"
                );
                self.session
                    .act_slice(self.network, action, 0)
                    .map_err(anyhow::Error::msg)?;
            }
            self.check()?;
            ensure!(
                self.session.decision_seq() == before + 1,
                "wrong decision count"
            );
        }
        self.failed = false;
        Ok(matches!(self.session.pending(), Pending::GameOver(_)))
    }
}
