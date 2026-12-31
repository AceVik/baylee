//! The host takes a seated player's chair back before the game
//! (`docs/protocol/lobby.md` §"The host removes a player").
//!
//! Only at a room somebody hosts and only while it waits. A match Central
//! made, a Tower run, a challenge, an Adventure encounter and a lab table
//! have no host's say in who plays; a draft's matches are made running and
//! never wait. The chair goes the way it goes when its player stands up
//! ([`LobbyGame::leave`]), so nothing of them stays behind that a leaving
//! player would not leave. There is no list of people kept out: whoever was
//! removed may sit down again, and that takes the note about it back.

use super::{LobbyGame, LobbySeat, LobbyState, SeatKind};
use crate::namebook::Names;

/// How many removals one room remembers. The note is for the listing the
/// removed player is about to be sent, so the oldest has long been read.
const REMEMBERED: usize = 32;

/// Who was removed from a room, for their own listing alone.
#[derive(Debug, Default)]
pub(crate) struct Removals(Vec<(String, u64)>);

impl Removals {
    fn note(&mut self, account_id: String, number: u64) {
        self.forget(&account_id);
        if self.0.len() >= REMEMBERED {
            self.0.remove(0);
        }
        self.0.push((account_id, number));
    }

    /// `account_id` sat down again, or is no more.
    pub(crate) fn forget(&mut self, account_id: &str) {
        self.0.retain(|(who, _)| who != account_id);
    }

    /// The number of the removal of `account_id`, if the host removed them
    /// and they have not sat down since. A later removal has a higher one.
    pub(crate) fn of(&self, account_id: &str) -> Option<u64> {
        self.0
            .iter()
            .find(|(who, _)| who == account_id)
            .map(|&(_, number)| number)
    }
}

/// Why nobody was removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotRemoved {
    NotTheHost,
    Started,
    /// A table whose players are not its host's to choose.
    Fixed,
    NoSuchSeat,
    /// The host's own chair, which they leave themselves.
    Yourself,
    /// Nobody sits there, or an AI does.
    Nobody,
    /// The player named is not the one who sits there now.
    SomebodyElse,
}

impl LobbyGame {
    /// Whether the host may take this chair back from the player in it.
    pub(crate) fn removable(&self, chair: &LobbySeat) -> bool {
        self.state == LobbyState::Waiting
            && self.host.is_some()
            && self.public_in_lobby()
            && chair.kind == SeatKind::Human
            && chair.account_id.is_some()
            && chair.account_id != self.host
    }

    /// Takes chair `seat` back from the player `account_id` sees there as
    /// `player`, and answers whose it was.
    ///
    /// The name is asked for because a chair is only a place: between the
    /// listing the host read and this call the player may have moved, or
    /// left and somebody else sat down.
    pub(crate) fn remove_player(
        &mut self,
        account_id: &str,
        seat: usize,
        player: &str,
        names: &Names,
        now: u64,
    ) -> Result<String, NotRemoved> {
        if !self.hosted_by(account_id) {
            return Err(NotRemoved::NotTheHost);
        }
        if self.state != LobbyState::Waiting {
            return Err(NotRemoved::Started);
        }
        if !self.public_in_lobby() {
            return Err(NotRemoved::Fixed);
        }
        let chair = self.seats.get(seat).ok_or(NotRemoved::NoSuchSeat)?;
        if chair.account_id.as_deref() == Some(account_id) {
            return Err(NotRemoved::Yourself);
        }
        if !self.removable(chair) {
            return Err(NotRemoved::Nobody);
        }
        let sitting = chair.account_id.clone().ok_or(NotRemoved::Nobody)?;
        if names.get(&sitting).map(String::as_str) != Some(player) {
            return Err(NotRemoved::SomebodyElse);
        }
        self.dismiss(&sitting, now);
        Ok(sitting)
    }

    /// Takes `account_id` out of a room that waits, host or not, and notes it
    /// for their own listing. `false` when they do not sit there. Whether the
    /// room is one people may be taken out of is the caller's to know: its host
    /// asks through [`Self::remove_player`], and the gateway's administration
    /// through `POST /manage/games/{id}/remove`.
    pub(crate) fn dismiss(&mut self, account_id: &str, now: u64) -> bool {
        if !self.leave(account_id, now) {
            return false;
        }
        let number = self.claim_seq();
        self.removals.note(account_id.to_owned(), number);
        true
    }
}

#[cfg(test)]
mod tests;
