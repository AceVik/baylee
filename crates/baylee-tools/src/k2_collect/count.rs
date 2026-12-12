//! What a block's games say: wins per seat, the answer cap (#591's loop cap)
//! and strict aborts, read from `records/games.jsonl`, one line per game with
//! `outcome.kind` of `won` (with `seat`), `draw`, `answer_cap` or `strict_abort`.

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The share of answer-capped games above which a block fails (plan §3.2 B23b).
pub const MAX_ANSWER_CAP: f64 = 0.04;

/// The counts of one block.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counts {
    /// Games read.
    pub games: u64,
    /// Games won by the seat at the index.
    pub wins_by_seat: Vec<u64>,
    /// Games the seat at the index played as the net (focal seat).
    pub games_by_focal_seat: Vec<u64>,
    /// Games the net seat won.
    pub focal_wins: u64,
    /// Drawn games.
    pub draws: u64,
    /// Games that hit the answer cap and carry no outcome.
    pub answer_cap: u64,
    /// Games a strict decode aborted.
    pub strict_aborts: u64,
    /// Games with any other outcome.
    pub other: u64,
}

fn bump(v: &mut Vec<u64>, at: usize) {
    if v.len() <= at {
        v.resize(at + 1, 0);
    }
    v[at] += 1;
}

impl Counts {
    /// Counts the games of `games.jsonl` (`seats` seats at the table).
    ///
    /// # Errors
    /// A line that is no JSON object with an `outcome`.
    pub fn read(text: &str, seats: usize) -> Result<Self> {
        let mut c = Self {
            wins_by_seat: vec![0; seats],
            games_by_focal_seat: vec![0; seats],
            ..Self::default()
        };
        for (n, line) in text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty())
        {
            let game: Value = serde_json::from_str(line)
                .map_err(|e| anyhow::anyhow!("games.jsonl line {}: {e}", n + 1))?;
            let Some(kind) = game["outcome"]["kind"].as_str() else {
                bail!("games.jsonl line {}: no outcome.kind", n + 1);
            };
            c.games += 1;
            let focal = game["focal_seat"].as_u64().map(|s| s as usize);
            if let Some(focal) = focal {
                bump(&mut c.games_by_focal_seat, focal);
            }
            match kind {
                "won" => {
                    let seat = game["outcome"]["seat"].as_u64().map(|s| s as usize);
                    if let Some(seat) = seat {
                        bump(&mut c.wins_by_seat, seat);
                        c.focal_wins += u64::from(Some(seat) == focal);
                    } else {
                        c.other += 1;
                    }
                }
                "draw" => c.draws += 1,
                "answer_cap" => c.answer_cap += 1,
                "strict_abort" => c.strict_aborts += 1,
                _ => c.other += 1,
            }
        }
        Ok(c)
    }

    /// The share of games that hit the answer cap.
    #[must_use]
    #[allow(clippy::cast_precision_loss, reason = "game counts are far below 2^52")]
    pub fn cap_rate(&self) -> f64 {
        if self.games == 0 {
            return 0.0;
        }
        self.answer_cap as f64 / self.games as f64
    }

    /// Fails when the answer cap exceeds `max` of the games.
    ///
    /// # Errors
    /// The cap share above `max`.
    pub fn check_cap(&self, max: f64) -> Result<()> {
        if self.cap_rate() > max {
            bail!(
                "answer_cap {} of {} games = {:.1} % exceeds {:.1} %",
                self.answer_cap,
                self.games,
                100.0 * self.cap_rate(),
                100.0 * max
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(kind: &str, seat: Option<u64>, focal: u64) -> String {
        match seat {
            Some(s) => format!(
                "{{\"focal_seat\":{focal},\"outcome\":{{\"kind\":\"{kind}\",\"seat\":{s}}}}}"
            ),
            None => format!("{{\"focal_seat\":{focal},\"outcome\":{{\"kind\":\"{kind}\"}}}}"),
        }
    }

    #[test]
    fn wins_per_seat_caps_and_aborts_are_counted() {
        let lines = [
            game("won", Some(0), 0),
            game("won", Some(1), 0),
            game("won", Some(1), 1),
            game("draw", None, 1),
            game("answer_cap", None, 0),
            game("strict_abort", None, 1),
        ]
        .join("\n");
        let c = Counts::read(&lines, 2).unwrap();
        assert_eq!(
            (c.games, c.draws, c.answer_cap, c.strict_aborts),
            (6, 1, 1, 1)
        );
        assert_eq!(c.wins_by_seat, [1, 2]);
        assert_eq!(c.focal_wins, 2);
        assert_eq!(c.games_by_focal_seat, [3, 3]);
        assert!(Counts::read("{\"focal_seat\":0}", 2).is_err());
    }

    #[test]
    fn a_cap_share_over_four_percent_fails_the_block() {
        let mut lines: Vec<String> = (0..49).map(|_| game("won", Some(0), 0)).collect();
        lines.push(game("answer_cap", None, 0));
        let ok = Counts::read(&lines.join("\n"), 2).unwrap();
        assert!((ok.cap_rate() - 0.02).abs() < 1e-9);
        ok.check_cap(MAX_ANSWER_CAP).unwrap();
        lines.pop();
        lines.extend([
            game("answer_cap", None, 0),
            game("answer_cap", None, 1),
            game("answer_cap", None, 1),
        ]);
        let bad = Counts::read(&lines.join("\n"), 2).unwrap();
        assert!(bad.check_cap(MAX_ANSWER_CAP).is_err());
        // exactly 4 % (2 of 50) passes
        let edge = Counts {
            games: 50,
            answer_cap: 2,
            ..Counts::default()
        };
        edge.check_cap(MAX_ANSWER_CAP).unwrap();
    }
}
