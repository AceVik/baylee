//! Re-scores play-gate runs (eval4, net against the house) as mirror pairs.
//!
//! ```text
//! rclone copy gdrive:Baylee/AI/h2/play play --include games.jsonl
//! cargo run -p baylee-train --features play --release --bin mirror_score -- \
//!     --root play --reference terra11-main
//! ```
//!
//! Owner rule, 12 Dec: a comparison is A against B on a seed, then the same
//! seed with the sides swapped. Both games won is a win, both lost a loss,
//! one each a draw. The pair filters out hand luck and deck strength.
//!
//! eval4 rotates the focal seat over a deal's seats with one seed and one set
//! of decks per table (`deals4::deal_seat`: table `i / seats`, focal seat
//! `i % seats`). With two seats, the deals `2k` and `2k + 1` are one game
//! with the net at seat 0 and then at seat 1: a mirror pair. The tool does
//! not trust that: it checks, from the rows, that both rows of a table share
//! the seed, that their focal seats are 0 and 1, that every winner seat is 0
//! or 1, that tables do not share seeds, and (for the comparison with the
//! reference net) that candidate and reference played the same seed at every
//! table. Any violation is an error.
//!
//! Layout read: `<root>/<format>/<opponent>/<candidate>/c*/games.jsonl`.
//! A game stopped at its cap (`capped`, outcome kind `answer_cap`) or drawn
//! counts half a point for the net: a pair is a win above one point, a loss
//! below, a draw at exactly one.

use anyhow::{Context as _, bail, ensure};
use clap::Parser;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Parser, Debug)]
#[command(about = "Re-scores eval4 play-gate runs as mirror pairs (seed, then sides swapped)")]
struct Args {
    /// Directory holding `<format>/<opponent>/<candidate>/c*/games.jsonl`.
    #[arg(long)]
    root: PathBuf,
    /// The candidate every other one is compared with, table by table.
    #[arg(long, default_value = "terra11-main")]
    reference: String,
}

#[derive(Deserialize, Debug)]
struct Outcome {
    kind: String,
    seat: Option<u64>,
}

/// The fields of a games.jsonl row this tool reads; the rest is ignored.
#[derive(Deserialize, Debug)]
struct Row {
    i: u64,
    seed: u64,
    focal_seat: u64,
    #[serde(default)]
    capped: bool,
    outcome: Outcome,
}

const SEATS: u64 = 2;

/// The net's points in a game, in halves: 2 won, 1 drawn or capped, 0 lost.
fn halves(row: &Row) -> anyhow::Result<u8> {
    ensure!(row.focal_seat < SEATS, "deal {}: focal seat {}", row.i, row.focal_seat);
    if row.capped {
        return Ok(1);
    }
    match (row.outcome.kind.as_str(), row.outcome.seat) {
        ("won", Some(seat)) if seat < SEATS => Ok(if seat == row.focal_seat { 2 } else { 0 }),
        ("won", seat) => bail!("deal {}: winner seat {seat:?} outside {SEATS} seats", row.i),
        ("draw" | "answer_cap", _) => Ok(1),
        ("lost", Some(seat)) if seat < SEATS => Ok(if seat == row.focal_seat { 0 } else { 2 }),
        (kind, seat) => bail!("deal {}: unknown outcome {kind} {seat:?}", row.i),
    }
}

/// One table: its seed and the net's points (in halves) from both seats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pair {
    seed: u64,
    seat0: u8,
    seat1: u8,
}

impl Pair {
    /// Points of the pair in halves, 0..=4.
    fn halves(self) -> u8 {
        self.seat0 + self.seat1
    }
}

/// Pairs the rows of one run by table, checking the eval4 mapping.
fn pair_rows(rows: &[Row]) -> anyhow::Result<BTreeMap<u64, Pair>> {
    let mut seen: BTreeMap<u64, &Row> = BTreeMap::new();
    for row in rows {
        ensure!(seen.insert(row.i, row).is_none(), "deal {} appears twice", row.i);
    }
    let mut tables = BTreeMap::new();
    let mut seeds: BTreeMap<u64, u64> = BTreeMap::new();
    for (&i, row) in &seen {
        let table = i / SEATS;
        if i % SEATS != row.focal_seat {
            bail!("deal {i}: focal seat {} is not i % {SEATS}", row.focal_seat);
        }
        if row.focal_seat != 0 {
            continue;
        }
        let Some(other) = seen.get(&(i + 1)) else {
            bail!("deal {i}: its mirror deal {} is missing", i + 1);
        };
        ensure!(
            other.seed == row.seed,
            "table {table}: seeds {} and {} differ",
            row.seed,
            other.seed
        );
        if let Some(first) = seeds.insert(row.seed, table) {
            bail!("tables {first} and {table} share seed {}", row.seed);
        }
        let pair = Pair { seed: row.seed, seat0: halves(row)?, seat1: halves(other)? };
        tables.insert(table, pair);
    }
    ensure!(
        seen.len() as u64 == 2 * tables.len() as u64,
        "{} deals do not form whole tables",
        seen.len()
    );
    Ok(tables)
}

fn load_rows(dir: &Path) -> anyhow::Result<Vec<Row>> {
    let mut rows = Vec::new();
    let mut chunks: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path().join("games.jsonl"))
        .filter(|p| p.is_file())
        .collect();
    chunks.sort();
    ensure!(!chunks.is_empty(), "{}: no c*/games.jsonl", dir.display());
    for path in chunks {
        let text = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
        for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
            let row: Row = serde_json::from_str(line)
                .with_context(|| format!("{} line {}", path.display(), n + 1))?;
            rows.push(row);
        }
    }
    Ok(rows)
}

/// Counts of one candidate's pairs against one opponent.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
struct Tally {
    win: u64,
    draw: u64,
    loss: u64,
    games_won: u64,
    games_drawn: u64,
    games: u64,
}

impl Tally {
    fn of(pairs: &BTreeMap<u64, Pair>) -> Self {
        let mut t = Self::default();
        for pair in pairs.values() {
            match pair.halves().cmp(&2) {
                std::cmp::Ordering::Greater => t.win += 1,
                std::cmp::Ordering::Equal => t.draw += 1,
                std::cmp::Ordering::Less => t.loss += 1,
            }
            for h in [pair.seat0, pair.seat1] {
                t.games += 1;
                match h {
                    2 => t.games_won += 1,
                    1 => t.games_drawn += 1,
                    _ => {}
                }
            }
        }
        t
    }

    fn n(self) -> u64 {
        self.win + self.draw + self.loss
    }

    /// `(W + 0.5 D) / n`.
    fn score(self) -> f64 {
        rate(2 * self.win + self.draw, 2 * self.n())
    }
}

#[allow(clippy::cast_precision_loss, reason = "counts are small")]
fn rate(k: u64, n: u64) -> f64 {
    if n == 0 { 0.0 } else { k as f64 / n as f64 }
}

/// The Wilson score interval at 95 %.
#[allow(clippy::cast_precision_loss, reason = "counts are small")]
fn wilson(k: u64, n: u64) -> (f64, f64) {
    if n == 0 {
        return (0.0, 1.0);
    }
    let z = 1.959_964_f64;
    let n = n as f64;
    let p = k as f64 / n;
    let centre = p + z * z / (2.0 * n);
    let spread = z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt();
    let scale = 1.0 + z * z / n;
    ((centre - spread) / scale, (centre + spread) / scale)
}

/// The two-sided exact sign test of `wins` against `losses`.
fn sign_test(wins: u64, losses: u64) -> f64 {
    let n = wins + losses;
    if n == 0 {
        return 1.0;
    }
    let tail = wins.max(losses);
    #[allow(clippy::cast_precision_loss, reason = "counts are small")]
    let ln = |x: u64| (x as f64).ln();
    let mut ln_choose = 0.0_f64;
    let mut terms = Vec::new();
    for i in 0..=n {
        if i >= tail {
            terms.push(ln_choose);
        }
        if i < n {
            ln_choose += ln(n - i) - ln(i + 1);
        }
    }
    #[allow(clippy::cast_precision_loss, reason = "counts are small")]
    let half = -(n as f64) * std::f64::consts::LN_2;
    let top = terms.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let sum: f64 = terms.iter().map(|t| (t - top).exp()).sum();
    (2.0 * (top + sum.ln() + half).exp()).min(1.0)
}

/// A candidate against the reference on the same tables: per-table
/// difference in pair points (−2..=+2), its mean with a 95 % interval, and
/// the sign test over the tables where they differ.
#[derive(Debug, PartialEq)]
struct Versus {
    tables: u64,
    better: u64,
    worse: u64,
    mean: f64,
    ci: (f64, f64),
    p: f64,
}

fn versus(cand: &BTreeMap<u64, Pair>, reference: &BTreeMap<u64, Pair>) -> anyhow::Result<Versus> {
    ensure!(
        cand.keys().eq(reference.keys()),
        "candidate and reference play different tables ({} against {})",
        cand.len(),
        reference.len()
    );
    let mut diffs = Vec::with_capacity(cand.len());
    let (mut better, mut worse) = (0, 0);
    for (table, c) in cand {
        let r = reference[table];
        ensure!(c.seed == r.seed, "table {table}: seed {} against {}", c.seed, r.seed);
        let d = i32::from(c.halves()) - i32::from(r.halves());
        match d.cmp(&0) {
            std::cmp::Ordering::Greater => better += 1,
            std::cmp::Ordering::Less => worse += 1,
            std::cmp::Ordering::Equal => {}
        }
        diffs.push(f64::from(d) / 2.0);
    }
    #[allow(clippy::cast_precision_loss, reason = "counts are small")]
    let n = diffs.len() as f64;
    let mean = diffs.iter().sum::<f64>() / n;
    let var = diffs.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / (n - 1.0).max(1.0);
    let half = 1.959_964 * (var / n).sqrt();
    Ok(Versus {
        tables: diffs.len() as u64,
        better,
        worse,
        mean,
        ci: (mean - half, mean + half),
        p: sign_test(better, worse),
    })
}

fn subdirs(dir: &Path) -> anyhow::Result<Vec<String>> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    Ok(names)
}

fn pct(x: f64) -> String {
    format!("{:.1}", 100.0 * x)
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let mut scores = String::new();
    let mut versus_lines = String::new();
    for format in subdirs(&args.root)? {
        for opponent in subdirs(&args.root.join(&format))? {
            let dir = args.root.join(&format).join(&opponent);
            let mut runs = BTreeMap::new();
            for cand in subdirs(&dir)? {
                let pairs = pair_rows(&load_rows(&dir.join(&cand))?)
                    .with_context(|| format!("{format}/{opponent}/{cand}"))?;
                runs.insert(cand, pairs);
            }
            for (cand, pairs) in &runs {
                let t = Tally::of(pairs);
                let (lo, hi) = wilson(t.win, t.win + t.loss);
                let (glo, ghi) = wilson(t.games_won, t.games);
                scores.push_str(&format!(
                    "| {format} | {opponent} | {cand} | {} | {} | {} | {} | {} | {} | {} [{}, {}] | {} [{}, {}] | {:.2e} |\n",
                    t.n(), t.win, t.draw, t.loss, t.games_drawn,
                    pct(t.score()),
                    pct(rate(t.win, t.win + t.loss)), pct(lo), pct(hi),
                    pct(rate(t.games_won, t.games)), pct(glo), pct(ghi),
                    sign_test(t.win, t.loss),
                ));
            }
            let Some(reference) = runs.get(&args.reference) else {
                bail!("{format}/{opponent}: no reference run {}", args.reference);
            };
            for (cand, pairs) in runs.iter().filter(|(c, _)| **c != args.reference) {
                let v = versus(pairs, reference)
                    .with_context(|| format!("{format}/{opponent}/{cand}"))?;
                versus_lines.push_str(&format!(
                    "| {format} | {opponent} | {cand} | {} | {} | {} | {:+.3} [{:+.3}, {:+.3}] | {:.2e} |\n",
                    v.tables, v.better, v.worse, v.mean, v.ci.0, v.ci.1, v.p
                ));
            }
        }
    }
    println!("## Mirror score per run\n");
    println!("| format | opponent | candidate | pairs | 2:0 | 1:1 | 0:2 | drawn/capped games | mirror score % (W+D/2)/n | decided W/(W+L) % [Wilson95] | per-game win % [Wilson95] | sign p (W vs L) |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|");
    print!("{scores}");
    println!("\n## Candidate against {} on the same tables\n", args.reference);
    println!("| format | opponent | candidate | tables | better | worse | mean diff (pair points) [95% CI] | sign p |");
    println!("|---|---|---|---|---|---|---|---|");
    print!("{versus_lines}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(i: u64, seed: u64, kind: &str, seat: Option<u64>) -> Row {
        Row {
            i,
            seed,
            focal_seat: i % 2,
            capped: kind == "answer_cap",
            outcome: Outcome { kind: kind.into(), seat },
        }
    }

    #[test]
    fn pairs_both_seats_of_a_table() {
        // table 0: net wins from seat 0 (winner 0) and from seat 1 (winner 1).
        // table 1: net loses seat 0 (winner 1), wins seat 1 (winner 1).
        let rows = vec![
            row(0, 7, "won", Some(0)),
            row(1, 7, "won", Some(1)),
            row(2, 8, "won", Some(1)),
            row(3, 8, "won", Some(1)),
        ];
        let tables = pair_rows(&rows).unwrap();
        assert_eq!(tables[&0], Pair { seed: 7, seat0: 2, seat1: 2 });
        assert_eq!(tables[&1], Pair { seed: 8, seat0: 0, seat1: 2 });
        let t = Tally::of(&tables);
        assert_eq!((t.win, t.draw, t.loss, t.games_won, t.games), (1, 1, 0, 3, 4));
        assert!((t.score() - 0.75).abs() < 1e-12);
    }

    #[test]
    fn capped_games_are_half_points() {
        let rows = vec![row(0, 1, "answer_cap", None), row(1, 1, "won", Some(0))];
        let t = Tally::of(&pair_rows(&rows).unwrap());
        // 1 + 0 halves = half a point: a loss pair.
        assert_eq!((t.win, t.draw, t.loss, t.games_drawn), (0, 0, 1, 1));
    }

    #[test]
    fn mapping_violations_fail() {
        let seed_differs = vec![row(0, 1, "won", Some(0)), row(1, 2, "won", Some(0))];
        assert!(pair_rows(&seed_differs).is_err());
        let missing = vec![row(0, 1, "won", Some(0))];
        assert!(pair_rows(&missing).is_err());
        let shared = vec![
            row(0, 1, "won", Some(0)),
            row(1, 1, "won", Some(0)),
            row(2, 1, "won", Some(0)),
            row(3, 1, "won", Some(0)),
        ];
        assert!(pair_rows(&shared).is_err());
        let three_seats = vec![row(0, 1, "won", Some(2)), row(1, 1, "won", Some(0))];
        assert!(pair_rows(&three_seats).is_err());
        let mut wrong_focal = vec![row(0, 1, "won", Some(0)), row(1, 1, "won", Some(0))];
        wrong_focal[1].focal_seat = 0;
        assert!(pair_rows(&wrong_focal).is_err());
    }

    #[test]
    fn versus_reports_pair_point_differences() {
        let mk = |a: u8, b: u8, seed| Pair { seed, seat0: a, seat1: b };
        let cand: BTreeMap<u64, Pair> =
            [(0, mk(2, 2, 5)), (1, mk(2, 0, 6)), (2, mk(0, 0, 7))].into();
        let reference: BTreeMap<u64, Pair> =
            [(0, mk(0, 0, 5)), (1, mk(2, 0, 6)), (2, mk(0, 2, 7))].into();
        let v = versus(&cand, &reference).unwrap();
        assert_eq!((v.tables, v.better, v.worse), (3, 1, 1));
        // diffs +2, 0, -1 pair points
        assert!((v.mean - 1.0 / 3.0).abs() < 1e-12);
        assert!((v.p - 1.0).abs() < 1e-12);
        let other: BTreeMap<u64, Pair> = [(0, mk(0, 0, 9))].into();
        assert!(versus(&other, &reference).is_err());
        let wrong_seed: BTreeMap<u64, Pair> =
            [(0, mk(2, 2, 99)), (1, mk(2, 0, 6)), (2, mk(0, 0, 7))].into();
        assert!(versus(&wrong_seed, &reference).is_err());
    }

    #[test]
    fn stats_match_known_values() {
        assert!((sign_test(10, 0) - 2.0 / 1024.0).abs() < 1e-12);
        assert!((sign_test(5, 5) - 1.0).abs() < 1e-12);
        let (lo, hi) = wilson(50, 100);
        assert!((lo - 0.4038).abs() < 1e-3 && (hi - 0.5962).abs() < 1e-3);
    }
}
