//! Team deck checks on a waiting room. The cached report is informational.
//! A list-enforced start checks the actual decks again under the room lock.
use super::{LobbyGame, LobbySeat};
use baylee_cards::formats::{Problem, two_headed_giant};

impl LobbyGame {
    pub(crate) fn giant_partner(&self, at: usize) -> Option<usize> {
        let seat = self.seats.get(at)?;
        let team = seat.team?;
        self.seats.iter().position(|other| {
            other.seat != at
                && other.team == Some(team)
                && (self.setup.format.is_host()
                    || self.format.is_some()
                    || other.deck.as_ref().map(|d| &d.format)
                        == seat.deck.as_ref().map(|d| &d.format))
        })
    }

    pub(super) fn team_problems(&self, at: usize, format: &str) -> Vec<Problem> {
        if !self.setup.two_headed_giant {
            return Vec::new();
        }
        let Some(deck) = self.seats.get(at).and_then(LobbySeat::loaded) else {
            return Vec::new();
        };
        // Never compare another player's unclaimed rematch deck or probe
        // their deck by moving an unready chair between teams.
        let teammate = self
            .giant_partner(at)
            .map(|i| &self.seats[i])
            .filter(|partner| self.seat_ready(&self.seats[at]) && self.seat_ready(partner))
            .and_then(LobbySeat::loaded);
        two_headed_giant(deck, teammate, format, self.setup.starting_life == 60)
    }
}
