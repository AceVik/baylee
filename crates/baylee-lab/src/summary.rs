//! What a run adds up to: games, wins, losses and draws per pilot, and for a
//! two-seat mirror job the owner's pair rule per deal.
//!
//! A table that ended (`over`) is a game for every chair: a win for a
//! winner, a draw when nobody won, a loss otherwise. A table the gateway
//! closed without an end (`gone`) or this tool gave up on (`aborted`) is
//! counted apart and decides nothing; so is a void table, one on which a
//! pilot's child exited before the table ended (the house then answers for
//! its chair, or the gateway concedes for it), counted in `void`.
//!
//! The pair rule (owner, 14.12.2026): a deal is played twice with the pilots
//! swapped, and a pilot that won both tables wins the pair (2:0), one that
//! won one and lost one draws it (1:1), one that lost both loses it (0:2).
//! Counted in points (a win 2, a draw 1, a loss 0), more than 2 wins the
//! pair, 2 draws it and less loses it, so a win and a draw wins it and a draw
//! and a loss loses it. A deal with a table that did not end is skipped.

use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// How one table ended, by pilot name per chair.
#[derive(Clone, Debug)]
pub struct TableResult {
    /// The deal.
    pub deal: u32,
    /// The table within the deal.
    pub table: usize,
    /// Each chair's pilot.
    pub pilots: Vec<String>,
    /// `over`, `gone` or `aborted`.
    pub state: String,
    /// The winning chairs of an `over` table.
    pub winners: Vec<u32>,
    /// A pilot exited before the table ended: it decides nothing.
    pub void: bool,
}

/// One pilot's games.
#[derive(Debug, Default, Serialize, PartialEq, Eq)]
pub struct PilotStats {
    /// Games that ended.
    pub games: u32,
    /// Won.
    pub wins: u32,
    /// Lost.
    pub losses: u32,
    /// Ended with no winner.
    pub draws: u32,
    /// Chairs of tables the gateway closed without an end.
    pub gone: u32,
    /// Chairs of tables this tool gave up on.
    pub aborted: u32,
    /// Chairs of tables void because a pilot exited early.
    pub void: u32,
}

/// A pilot's pairs.
#[derive(Debug, Default, Serialize, PartialEq, Eq)]
pub struct PairTotals {
    /// Pairs won.
    pub wins: u32,
    /// Pairs drawn.
    pub draws: u32,
    /// Pairs lost.
    pub losses: u32,
}

/// One deal's pair result.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct PairDeal {
    /// The deal.
    pub deal: u32,
    /// `win`, `draw` or `loss` per pilot.
    pub results: BTreeMap<String, &'static str>,
}

/// The pair rule over a two-seat mirror job.
#[derive(Debug, Default, Serialize, PartialEq, Eq)]
pub struct Pairs {
    /// Deals that were scored.
    pub deals: Vec<PairDeal>,
    /// Deals with a table that did not end, or a pilot against itself.
    pub skipped: Vec<u32>,
    /// Per pilot.
    pub totals: BTreeMap<String, PairTotals>,
}

/// The whole summary.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Summary {
    /// The job's tag.
    pub tag: String,
    /// Tables played or given up.
    pub tables: usize,
    /// Per pilot.
    pub pilots: BTreeMap<String, PilotStats>,
    /// Present for a two-seat mirror job.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pairs: Option<Pairs>,
}

/// Points of `chair` in an `over` table: win 2, draw 1, loss 0.
fn points(winners: &[u32], chair: usize) -> u32 {
    if winners.is_empty() {
        1
    } else if winners.contains(&(chair as u32)) {
        2
    } else {
        0
    }
}

/// Add up `results`; `pairs` asks for the pair rule.
#[must_use]
pub fn summarize(tag: &str, results: &[TableResult], pairs: bool) -> Summary {
    let mut pilots: BTreeMap<String, PilotStats> = BTreeMap::new();
    for table in results {
        for (chair, pilot) in table.pilots.iter().enumerate() {
            let stats = pilots.entry(pilot.clone()).or_default();
            match table.state.as_str() {
                _ if table.void => stats.void += 1,
                "over" => {
                    stats.games += 1;
                    match points(&table.winners, chair) {
                        2 => stats.wins += 1,
                        1 => stats.draws += 1,
                        _ => stats.losses += 1,
                    }
                }
                "gone" => stats.gone += 1,
                _ => stats.aborted += 1,
            }
        }
    }
    Summary {
        tag: tag.to_owned(),
        tables: results.len(),
        pilots,
        pairs: pairs.then(|| pair_rule(results)),
    }
}

fn pair_rule(results: &[TableResult]) -> Pairs {
    let mut by_deal: BTreeMap<u32, Vec<&TableResult>> = BTreeMap::new();
    for table in results {
        by_deal.entry(table.deal).or_default().push(table);
    }
    let mut out = Pairs::default();
    for (deal, tables) in by_deal {
        let scored = tables.len() == 2
            && tables.iter().all(|t| t.state == "over" && !t.void)
            && tables[0].pilots.len() == 2
            && tables[0].pilots[0] != tables[0].pilots[1];
        if !scored {
            out.skipped.push(deal);
            continue;
        }
        let mut sums: BTreeMap<&str, u32> = BTreeMap::new();
        for table in &tables {
            for (chair, pilot) in table.pilots.iter().enumerate() {
                *sums.entry(pilot).or_default() += points(&table.winners, chair);
            }
        }
        let mut deal_result = PairDeal {
            deal,
            results: BTreeMap::new(),
        };
        for (pilot, sum) in sums {
            let totals = out.totals.entry(pilot.to_owned()).or_default();
            let word = match sum.cmp(&2) {
                std::cmp::Ordering::Greater => {
                    totals.wins += 1;
                    "win"
                }
                std::cmp::Ordering::Equal => {
                    totals.draws += 1;
                    "draw"
                }
                std::cmp::Ordering::Less => {
                    totals.losses += 1;
                    "loss"
                }
            };
            deal_result.results.insert(pilot.to_owned(), word);
        }
        out.deals.push(deal_result);
    }
    out
}

impl Summary {
    /// The summary as lines for a terminal.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = format!("{}: {} tables\n", self.tag, self.tables);
        for (name, s) in &self.pilots {
            let _ = writeln!(
                out,
                "  {name}: {} games, {} won, {} lost, {} drawn, {} gone, {} aborted, {} void",
                s.games, s.wins, s.losses, s.draws, s.gone, s.aborted, s.void
            );
        }
        if let Some(pairs) = &self.pairs {
            let _ = writeln!(
                out,
                "pairs ({} deals scored, {} skipped)",
                pairs.deals.len(),
                pairs.skipped.len()
            );
            for (name, t) in &pairs.totals {
                let _ = writeln!(
                    out,
                    "  {name}: {} won, {} drawn, {} lost",
                    t.wins, t.draws, t.losses
                );
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(deal: u32, n: usize, pilots: [&str; 2], state: &str, winners: &[u32]) -> TableResult {
        TableResult {
            deal,
            table: n,
            pilots: pilots.iter().map(|p| (*p).to_owned()).collect(),
            state: state.to_owned(),
            winners: winners.to_vec(),
            void: false,
        }
    }

    #[test]
    fn games_wins_losses_draws_and_the_unfinished() {
        let results = [
            table(0, 0, ["a", "b"], "over", &[0]),
            table(0, 1, ["b", "a"], "over", &[]),
            table(1, 0, ["a", "b"], "gone", &[]),
            table(1, 1, ["b", "a"], "aborted", &[]),
        ];
        let s = summarize("t", &results, false);
        assert_eq!(s.tables, 4);
        assert!(s.pairs.is_none());
        assert_eq!(
            s.pilots["a"],
            PilotStats {
                games: 2,
                wins: 1,
                draws: 1,
                losses: 0,
                gone: 1,
                aborted: 1,
                void: 0
            }
        );
        assert_eq!(s.pilots["b"].losses, 1);
        assert_eq!(s.pilots["b"].draws, 1);
    }

    #[test]
    fn the_pair_rule_scores_two_nil_one_one_and_nil_two() {
        let results = [
            // Deal 0: a wins both (seat 0 in table 0, seat 1 in table 1).
            table(0, 0, ["a", "b"], "over", &[0]),
            table(0, 1, ["b", "a"], "over", &[1]),
            // Deal 1: each wins as the same seat: 1:1.
            table(1, 0, ["a", "b"], "over", &[0]),
            table(1, 1, ["b", "a"], "over", &[0]),
            // Deal 2: b wins both.
            table(2, 0, ["a", "b"], "over", &[1]),
            table(2, 1, ["b", "a"], "over", &[0]),
            // Deal 3: an aborted table skips the deal.
            table(3, 0, ["a", "b"], "over", &[0]),
            table(3, 1, ["b", "a"], "aborted", &[]),
            // Deal 4: a draw and a win is a win of the pair.
            table(4, 0, ["a", "b"], "over", &[]),
            table(4, 1, ["b", "a"], "over", &[1]),
        ];
        let pairs = summarize("t", &results, true).pairs.unwrap();
        assert_eq!(pairs.skipped, [3]);
        assert_eq!(pairs.deals.len(), 4);
        assert_eq!(pairs.deals[0].results["a"], "win");
        assert_eq!(pairs.deals[0].results["b"], "loss");
        assert_eq!(pairs.deals[1].results["a"], "draw");
        assert_eq!(pairs.deals[2].results["b"], "win");
        assert_eq!(pairs.deals[3].results["a"], "win");
        assert_eq!(
            pairs.totals["a"],
            PairTotals {
                wins: 2,
                draws: 1,
                losses: 1
            }
        );
        assert_eq!(
            pairs.totals["b"],
            PairTotals {
                wins: 1,
                draws: 1,
                losses: 2
            }
        );
    }

    #[test]
    fn a_void_table_counts_apart_and_skips_its_deal() {
        let mut dead = table(0, 1, ["b", "a"], "over", &[1]);
        dead.void = true;
        let results = [table(0, 0, ["a", "b"], "over", &[0]), dead];
        let s = summarize("t", &results, true);
        assert_eq!(s.pilots["a"].games, 1);
        assert_eq!(s.pilots["a"].wins, 1);
        assert_eq!(s.pilots["a"].void, 1);
        assert_eq!(s.pilots["b"].losses, 1);
        assert_eq!(s.pilots["b"].void, 1);
        assert_eq!(s.pilots["b"].wins, 0);
        let pairs = s.pairs.unwrap();
        assert_eq!(pairs.skipped, [0]);
        assert!(pairs.totals.is_empty());
    }

    #[test]
    fn a_pilot_against_itself_is_no_pair() {
        let results = [
            table(0, 0, ["a", "a"], "over", &[0]),
            table(0, 1, ["a", "a"], "over", &[0]),
        ];
        let pairs = summarize("t", &results, true).pairs.unwrap();
        assert_eq!(pairs.skipped, [0]);
        assert!(pairs.totals.is_empty());
    }

    #[test]
    fn the_text_names_every_pilot() {
        let results = [table(0, 0, ["a", "b"], "over", &[0])];
        let text = summarize("tag", &results, false).text();
        assert!(text.contains("a: 1 games, 1 won"));
        assert!(text.contains("b: 1 games, 0 won, 1 lost"));
    }
}
