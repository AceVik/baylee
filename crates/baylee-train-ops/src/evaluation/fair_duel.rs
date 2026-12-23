//! Absolute duel scores against both fair house opponents. The caller must
//! verify the frozen experiment, its round-robin schedule, seed registry and
//! actual game receipts before handing their fields to this statistical check.
//! This module neither selects a checkpoint nor authorizes deployment.
use anyhow::{Context as _, Result, ensure};
use baylee_core::preset::HouseRules;
use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
mod tests;

/// Ranked deck legality checked before the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Format {
    /// Standard duel at 20 life.
    Standard,
    /// Highlander duel at 20 life.
    Highlander,
    /// Two-seat Commander at 40 life.
    Commander,
}

/// Fair house profiles included in the comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Opponent {
    /// Current Sharp profile.
    Sharp,
    /// Current Expert profile.
    Expert,
}

const FORMATS: [Format; 3] = [Format::Standard, Format::Highlander, Format::Commander];
const OPPONENTS: [Opponent; 2] = [Opponent::Sharp, Opponent::Expert];

/// One shuffle shared by both seat assignments and both opponents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Table {
    /// Format checked for both lists.
    pub format: Format,
    /// Fresh shuffle identifier, unique across the schedule.
    pub seed: u64,
    /// Host policy seeds derived from the same public table ID for physical
    /// seats zero and one. They do not come from the hidden shuffle.
    pub house_seeds: [u64; 2],
    /// Physical seat on the play, either zero or one.
    pub starting_seat: u8,
    /// Ordered by physical seat, never by actor.
    pub decks: [[u8; 32]; 2],
}

/// The externally pinned registration covers model, build, search settings,
/// profile versions, ordered tables, caps and resource limits.
pub struct Plan {
    /// SHA-256 of the entire frozen experiment registration.
    pub registration: [u8; 32],
    /// Every table to be played, each appearing once.
    pub tables: Vec<Table>,
}

/// Terminal disposition from the network seat's perspective.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Network victory.
    Win,
    /// Rules-declared draw.
    Draw,
    /// House victory.
    Loss,
    /// A time, decision or other resource limit was reached.
    Capped,
    /// No clean terminal result.
    Aborted,
}

/// Observed values from one independently verified game receipt.
#[derive(Clone, Copy, Debug)]
pub struct Game {
    /// Experiment registration attributed to the actual run.
    pub registration: [u8; 32],
    /// Observed shuffle, decks and seat conditions.
    pub table: Table,
    /// House profile used by the other seat.
    pub opponent: Opponent,
    /// Physical seat played by the network.
    pub network_seat: u8,
    /// Actual policy seed of the house in the opposite physical seat.
    pub observed_house_seed: u64,
    /// Engine rules revision for this game.
    pub rules_revision: u16,
    /// Reserved for confirmation before play, never used for tuning.
    pub confirmation: bool,
    /// Opponent information restricted to the fair view.
    pub fair_scouting: bool,
    /// House lookahead enabled on the host.
    pub foresight: bool,
    /// Number of substitute actions.
    pub fallbacks: u32,
    /// Number of rejected actions.
    pub refusals: u32,
    /// Final state of this duel.
    pub outcome: Outcome,
}

/// Score on the fixed deck schedule for one format and house profile.
#[derive(Debug)]
pub struct Score {
    /// Number of independent mirrored tables.
    pub tables: u32,
    /// Mean points per game, counting draws as half.
    pub mean: f64,
    /// One-sided 95% lower bound adjusted for the six comparisons.
    pub lower: f64,
}

/// Statistical result conditional on the supplied plan and game evidence.
#[derive(Debug)]
pub struct Report {
    /// Every combination of format and opponent.
    pub scores: BTreeMap<(Format, Opponent), Score>,
    /// Whether every adjusted lower bound reaches the provisional 0.60 target.
    pub all_lower_bounds_at_least_sixty_percent: bool,
}

fn score(pairs: &[u8]) -> Result<Score> {
    let tables = u32::try_from(pairs.len())?;
    ensure!(tables > 0, "missing duel group");
    let n = f64::from(tables);
    // One observation in [0,1] per independent table on a fixed deck plan.
    // One-sided Hoeffding bounds with a Bonferroni correction across the six
    // groups. The two profiles can share shuffles. Seats are never iid units.
    let groups = f64::from(u32::try_from(FORMATS.len() * OPPONENTS.len())?);
    let mean = pairs.iter().copied().map(f64::from).sum::<f64>() / (4.0 * n);
    let lower = (mean - ((groups / 0.05).ln() / (2.0 * n)).sqrt()).max(0.0);
    Ok(Score {
        tables,
        mean,
        lower,
    })
}

impl Game {
    fn half_points(&self, registration: [u8; 32]) -> Result<u8> {
        ensure!(
            self.registration == registration && self.confirmation,
            "wrong duel registration or purpose"
        );
        ensure!(
            self.network_seat < 2
                && self.rules_revision == HouseRules::ranked().rules_revision
                && self.fair_scouting
                && self.foresight,
            "wrong seat, rules or house settings"
        );
        ensure!(
            self.observed_house_seed == self.table.house_seeds[1 - usize::from(self.network_seat)],
            "house policy seed differs from the physical seat"
        );
        ensure!(
            self.fallbacks == 0 && self.refusals == 0,
            "unclean duel actions"
        );
        match self.outcome {
            Outcome::Win => Ok(2),
            Outcome::Draw => Ok(1),
            Outcome::Loss => Ok(0),
            Outcome::Capped | Outcome::Aborted => anyhow::bail!("unfinished duel"),
        }
    }
}

/// Validate every seat of the predeclared schedule, in any report order.
/// The exclusion set must include the earlier training and diagnostic seeds.
///
/// # Errors
/// Rejects a missing format, reused shuffle, changed table, missing or repeated
/// seat, unclean game, or receipt inconsistent with the confirmation plan.
pub fn check(plan: &Plan, excluded: &BTreeSet<u64>, games: &[Game]) -> Result<Report> {
    ensure!(plan.registration != [0; 32], "missing registration");
    ensure!(
        plan.tables.len().checked_mul(4) == Some(games.len()),
        "wrong game count"
    );
    let mut seeds = BTreeSet::new();
    for table in &plan.tables {
        ensure!(
            !excluded.contains(&table.seed) && seeds.insert(table.seed),
            "reused shuffle seed"
        );
        ensure!(
            table.starting_seat < 2
                && table.house_seeds[0] != table.house_seeds[1]
                && table.decks[0] != table.decks[1]
                && !table.decks.contains(&[0; 32]),
            "invalid starting seat, house seeds or deck pair"
        );
    }
    let mut receipts = BTreeMap::new();
    for game in games {
        let key = (game.table.seed, game.opponent, game.network_seat);
        ensure!(receipts.insert(key, game).is_none(), "duplicate duel seat");
    }
    let mut scores = BTreeMap::new();
    for format in FORMATS {
        for opponent in OPPONENTS {
            let mut pairs = Vec::new();
            for table in plan.tables.iter().filter(|t| t.format == format) {
                let mut points = 0;
                for seat in 0..2 {
                    let game = receipts
                        .remove(&(table.seed, opponent, seat))
                        .context("missing duel seat")?;
                    ensure!(game.table == *table, "duel differs from registered table");
                    points += game.half_points(plan.registration)?;
                }
                pairs.push(points);
            }
            scores.insert((format, opponent), score(&pairs)?);
        }
    }
    ensure!(receipts.is_empty(), "unexpected duel receipts");
    Ok(Report {
        all_lower_bounds_at_least_sixty_percent: scores.values().all(|s| s.lower >= 0.60),
        scores,
    })
}
