//! `--count-report FILE`: what a round holds on the remote, per format, opponent and seat count.
//!
//! Reads the manifest of every planned block (`remote_done`) and sums the counts of
//! `count.rs`; a block that is not done on the remote shows up as missing, with its planned games.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use anyhow::Result;

use super::count::Counts;
use super::drive::{Remote, remote_done};
use super::plan::{Block, Plan};

/// One row of the report: the blocks of one format, opponent and seat count.
#[derive(Default)]
struct Row {
    blocks: u64,
    missing: u64,
    planned: u64,
    counts: Counts,
    worst_cap: f64,
}

impl Row {
    fn add(&mut self, planned: u64, counts: Option<Counts>) {
        self.blocks += 1;
        self.planned += planned;
        let Some(c) = counts else {
            self.missing += 1;
            return;
        };
        if c.games > 0 {
            #[allow(clippy::cast_precision_loss, reason = "game counts are small")]
            let cap = c.answer_cap as f64 / c.games as f64;
            self.worst_cap = self.worst_cap.max(cap);
        }
        let k = &mut self.counts;
        k.games += c.games;
        k.focal_wins += c.focal_wins;
        k.draws += c.draws;
        k.answer_cap += c.answer_cap;
        k.strict_aborts += c.strict_aborts;
        k.other += c.other;
        for (i, w) in c.games_by_focal_seat.iter().enumerate() {
            if k.games_by_focal_seat.len() <= i {
                k.games_by_focal_seat.resize(i + 1, 0);
            }
            k.games_by_focal_seat[i] += w;
        }
    }

    #[allow(clippy::cast_precision_loss, reason = "game counts are small")]
    fn line(&self, label: &str) -> String {
        let c = &self.counts;
        let pct = |a: u64, b: u64| {
            if b == 0 {
                "-".to_owned()
            } else {
                format!("{:.1}", 100.0 * a as f64 / b as f64)
            }
        };
        format!(
            "| {label} | {} | {} | {} | {} | {} | {} | {} | {} | {:.2} |",
            self.blocks,
            self.missing,
            self.planned,
            c.games,
            c.focal_wins,
            pct(c.focal_wins, c.games),
            c.draws,
            c.answer_cap,
            100.0 * self.worst_cap
        )
    }
}

/// The Markdown report of `plan` as it stands on `remote`.
///
/// # Errors
/// The remote cannot be read.
pub fn count_report(remote: &dyn Remote, plan: &Plan, max_cap: f64) -> Result<String> {
    let mut rows: BTreeMap<(String, String, usize), Row> = BTreeMap::new();
    let mut formats: BTreeMap<String, Row> = BTreeMap::new();
    let mut all = Row::default();
    let mut failed_cap: Vec<String> = Vec::new();
    let mut short: Vec<String> = Vec::new();
    for b in &plan.blocks {
        let counts = block_counts(remote, b)?;
        if let Some(c) = &counts {
            if c.games != b.deals {
                short.push(format!("{} ({} of {})", b.id, c.games, b.deals));
            }
            #[allow(clippy::cast_precision_loss, reason = "game counts are small")]
            if c.games > 0 && c.answer_cap as f64 / c.games as f64 > max_cap {
                failed_cap.push(b.id.clone());
            }
        }
        for row in [
            rows.entry((b.format.clone(), b.opponent.clone(), b.seats))
                .or_default(),
            formats.entry(b.format.clone()).or_default(),
            &mut all,
        ] {
            row.add(b.deals, counts.clone());
        }
    }
    let mut out = String::new();
    let cols = "| blocks | missing | planned | games | focal wins | focal win % | draws | answer_cap | worst block cap % |";
    let sep = "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|";
    let _ = writeln!(
        out,
        "# Round {} count (`k2-collect --count-report`)\n\nFocal = the net seat (terra11-main). Win % = focal wins / games, draws count as not won.\n\n## Per format\n\n| format {cols}\n{sep}",
        plan.round
    );
    for (f, r) in &formats {
        let _ = writeln!(out, "{}", r.line(f));
    }
    let _ = writeln!(out, "{}", all.line("**all**"));
    let _ = writeln!(
        out,
        "\n## Per format, opponent, seats\n\n| format / opponent / seats {cols}\n{sep}"
    );
    for ((f, o, s), r) in &rows {
        let _ = writeln!(out, "{}", r.line(&format!("{f} / {o} / {s}")));
    }
    let _ = writeln!(
        out,
        "\nBlocks over the answer_cap limit ({:.1} %): {}\nBlocks with games != planned: {}",
        100.0 * max_cap,
        list(&failed_cap),
        list(&short)
    );
    Ok(out)
}

fn list(v: &[String]) -> String {
    if v.is_empty() {
        "none".to_owned()
    } else {
        v.join(", ")
    }
}

fn block_counts(remote: &dyn Remote, b: &Block) -> Result<Option<Counts>> {
    Ok(remote_done(remote, &b.id)?
        .and_then(|m| serde_json::from_value::<Counts>(m["counts"].clone()).ok()))
}
