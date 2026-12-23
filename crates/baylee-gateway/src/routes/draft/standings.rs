//! Results of the round robin. A match is written down when its game starts
//! and again when the engine names the winners, so a reaped game keeps its
//! place in the table.

use super::matches::Round;
use baylee_cards::draft::{DraftMatch, DraftStanding, DraftStandings, MatchResult};

/// The result of every chair in every round, first round first.
pub(super) struct Results(Vec<Vec<MatchResult>>);

impl Results {
    pub fn new(seats: usize) -> Self {
        Self(vec![vec![MatchResult::Open; seats]; seats - 1])
    }

    fn set(&mut self, round: usize, seat: usize, result: MatchResult) {
        if let Some(cell) = self
            .0
            .get_mut(round.wrapping_sub(1))
            .and_then(|round| round.get_mut(seat))
        {
            *cell = result;
        }
    }

    pub fn started(&mut self, round: usize, pair: [usize; 2]) {
        for seat in pair {
            self.set(round, seat, MatchResult::Running);
        }
    }

    /// `pair` in the seating order of the game, which `winners` counts in.
    pub fn ended(&mut self, round: usize, pair: [usize; 2], winners: &[u32]) {
        for (at, seat) in pair.into_iter().enumerate() {
            let won = |at: usize| winners.iter().any(|&w| w as usize == at);
            let result = match (won(at), won(1 - at)) {
                (true, false) => MatchResult::Won,
                (false, true) => MatchResult::Lost,
                _ => MatchResult::Drawn,
            };
            self.set(round, seat, result);
        }
    }

    /// The round is over: what has not been played will not be, and a game
    /// that went away without naming a winner has none.
    pub fn close(&mut self, round: usize) {
        for result in self.0.get_mut(round.wrapping_sub(1)).into_iter().flatten() {
            *result = match *result {
                MatchResult::Open => MatchResult::Skipped,
                MatchResult::Running => MatchResult::Drawn,
                done => done,
            };
        }
    }

    pub fn table(&self) -> DraftStandings {
        let seats = self.0.len() + 1;
        let mut rows: Vec<_> = (0..seats)
            .map(|seat| {
                let matches: Vec<_> = self
                    .0
                    .iter()
                    .enumerate()
                    .map(|(round, results)| DraftMatch {
                        opponent: Round::new(round + 1, seats).opponent(seat),
                        result: results[seat],
                    })
                    .collect();
                let count = |result| matches.iter().filter(|m| m.result == result).count() as u8;
                DraftStanding {
                    seat,
                    wins: count(MatchResult::Won),
                    losses: count(MatchResult::Lost),
                    draws: count(MatchResult::Drawn),
                    matches,
                }
            })
            .collect();
        // Shares compared by cross multiplication; no match is no share.
        let share = |row: &DraftStanding| {
            let played = u32::from(row.wins + row.losses + row.draws);
            (u32::from(row.wins), played.max(1))
        };
        rows.sort_by(|a, b| {
            let ((a_won, a_played), (b_won, b_played)) = (share(a), share(b));
            b.wins
                .cmp(&a.wins)
                .then_with(|| (b_won * a_played).cmp(&(a_won * b_played)))
                .then_with(|| a.seat.cmp(&b.seat))
        });
        DraftStandings { rows }
    }
}
