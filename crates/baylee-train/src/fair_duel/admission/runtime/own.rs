//! Use the same deck knowledge as a socket seat. Physical print rules and
//! pregame choices stay in the host's ranked registration and game record.
use super::{Duel, PlayerId};
use crate::netplay4::NetPlayer4;
use anyhow::{Context as _, Result, ensure};
use baylee_cards::decks::LoadedDeck;
use baylee_seat::DeckList;

pub(super) fn submission(own: &LoadedDeck) -> DeckList {
    let mut list = baylee_seat::deck::list_of(own);
    list.name.clear();
    for zone in [&mut list.main, &mut list.sideboard, &mut list.commanders] {
        zone.sort_unstable_by_key(|row| row.card.get());
    }
    list
}

impl Duel {
    /// Reset the net once from the scheduled seat's own card counts.
    /// A separate policy seed, if needed, must be set before this call.
    ///
    /// # Errors
    /// Rejects reinitialization, a late start or any failed setup.
    pub fn initialize_network(&mut self, player: &mut NetPlayer4) -> Result<()> {
        self.initialize_with(|seat, list, teams| player.init_own_deck_list(seat, list, teams))
    }

    fn initialize_with(
        &mut self,
        start: impl FnOnce(PlayerId, &DeckList, &[Option<u8>]) -> Result<()>,
    ) -> Result<()> {
        ensure!(!self.failed, "duel already invalid");
        self.failed = true;
        self.check()?;
        ensure!(
            self.session.decision_seq() == 0,
            "late network initialization"
        );
        let own = self.own.take().context("network already initialized")?;
        start(self.network, &own, &[None, None])?;
        self.failed = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
