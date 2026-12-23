//! Team deck checks on a waiting room. The cached report is informational.
//! A list-enforced start checks the actual decks again under the room lock.
use super::{LobbyGame, LobbySeat};
use baylee_cards::decks::LoadedDeck;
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
                    || other.deck_format() == seat.deck_format())
        })
    }

    /// What the team's rules say of the chair at `at` with `deck` in it: one
    /// of its own, or one of the set it draws from.
    pub(super) fn team_problems(&self, at: usize, deck: &LoadedDeck, format: &str) -> Vec<Problem> {
        if !self.setup.two_headed_giant {
            return Vec::new();
        }
        let sixty = self.setup.starting_life == 60;
        // Never compare another player's unclaimed rematch deck or probe
        // their deck by moving an unready chair between teams.
        let mut mates = self
            .giant_partner(at)
            .map(|i| &self.seats[i])
            .filter(|partner| self.seat_ready(&self.seats[at]) && self.seat_ready(partner))
            .into_iter()
            .flat_map(LobbySeat::loaded)
            .peekable();
        if mates.peek().is_none() {
            return two_headed_giant(deck, None, format, sixty);
        }
        let mut problems = Vec::new();
        for mate in mates {
            for problem in two_headed_giant(deck, Some(mate), format, sixty) {
                if !problems.contains(&problem) {
                    problems.push(problem);
                }
            }
        }
        problems
    }
}
