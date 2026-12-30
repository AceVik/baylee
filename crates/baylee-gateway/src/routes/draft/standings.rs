//! Results of the round robin. A match is written down when its game starts
//! and again when the engine names the winners or its players stay away, so a
//! reaped game keeps its place in the table. The first word stands.

use super::matches::Round;
use baylee_cards::draft::{DraftMatch, DraftStanding, DraftStandings, MatchResult};
use std::cmp::Reverse;

pub(super) struct Results {
    /// Of every chair in every round, first round first.
    rounds: Vec<Vec<MatchResult>>,
    /// Round and chair of everybody who lost by staying away.
    away: Vec<(usize, usize)>,
}

impl Results {
    pub fn new(seats: usize) -> Self {
        Self {
            rounds: vec![vec![MatchResult::Open; seats]; Round::count(seats)],
            away: Vec::new(),
        }
    }

    fn cell(&mut self, round: usize, seat: usize) -> Option<&mut MatchResult> {
        self.rounds.get_mut(round.wrapping_sub(1))?.get_mut(seat)
    }

    pub fn started(&mut self, round: usize, pair: [usize; 2]) {
        for seat in pair {
            if let Some(cell) = self.cell(round, seat) {
                *cell = MatchResult::Running;
            }
        }
    }

    /// Ends the match of `pair`, unless it has ended before.
    fn end(&mut self, round: usize, pair: [usize; 2], results: [MatchResult; 2]) -> bool {
        let mut ended = false;
        for (seat, result) in pair.into_iter().zip(results) {
            if let Some(cell) = self.cell(round, seat)
                && *cell == MatchResult::Running
            {
                *cell = result;
                ended = true;
            }
        }
        ended
    }

    /// Nobody came back to the match: lost for whoever is `away`. False when
    /// it has ended before.
    pub fn abandoned(&mut self, round: usize, pair: [usize; 2], away: [bool; 2]) -> bool {
        let results = away.map(|away| {
            if away {
                MatchResult::Lost
            } else {
                MatchResult::Won
            }
        });
        let ended = self.end(round, pair, results);
        if ended {
            let gone = pair.into_iter().zip(away).filter(|(_, away)| *away);
            self.away.extend(gone.map(|(seat, _)| (round, seat)));
        }
        ended
    }

    /// `pair` in the seating order of the game, which `winners` counts in.
    pub fn ended(&mut self, round: usize, pair: [usize; 2], winners: &[u32]) {
        let won = [0, 1].map(|at| winners.contains(&at));
        let results = match won {
            [true, false] => [MatchResult::Won, MatchResult::Lost],
            [false, true] => [MatchResult::Lost, MatchResult::Won],
            _ => [MatchResult::Drawn; 2],
        };
        self.end(round, pair, results);
    }

    /// The round is over: what has not been played will not be, and a game
    /// that went away without naming a winner has none.
    pub fn close(&mut self, round: usize) {
        let results = self.rounds.get_mut(round.wrapping_sub(1));
        for result in results.into_iter().flatten() {
            *result = match *result {
                MatchResult::Open => MatchResult::Skipped,
                MatchResult::Running => MatchResult::Drawn,
                done => done,
            };
        }
    }

    pub fn table(&self) -> DraftStandings {
        let seats = self.rounds[0].len();
        let mut rows: Vec<_> = (0..seats)
            .map(|seat| {
                let matches: Vec<_> = self
                    .rounds
                    .iter()
                    .enumerate()
                    .map(|(round, results)| {
                        let opponent = Round::new(round + 1, seats).opponent(seat);
                        DraftMatch {
                            opponent,
                            result: if opponent == seats {
                                MatchResult::Skipped
                            } else {
                                results[seat]
                            },
                            away: self.away.contains(&(round + 1, seat)),
                        }
                    })
                    .collect();
                let count = |result| matches.iter().filter(|m| m.result == result).count() as u8;
                DraftStanding {
                    seat,
                    place: 0,
                    wins: count(MatchResult::Won),
                    losses: count(MatchResult::Lost),
                    draws: count(MatchResult::Drawn),
                    matches,
                }
            })
            .collect();
        rows.sort_by_key(rank);
        let ranks: Vec<_> = rows.iter().map(rank).collect();
        for row in &mut rows {
            let better = ranks.iter().filter(|&&other| other < rank(row)).count();
            row.place = better as u8 + 1;
        }
        DraftStandings { rows }
    }
}

/// Less is better. A chair whose every match was skipped lost none of them,
/// which must not put it above a player who did.
fn rank(row: &DraftStanding) -> (bool, Reverse<u8>, u8, Reverse<u8>) {
    let idle =
        |played: &DraftMatch| matches!(played.result, MatchResult::Open | MatchResult::Skipped);
    (
        row.matches.iter().all(idle),
        Reverse(row.wins),
        row.losses,
        Reverse(row.draws),
    )
}
