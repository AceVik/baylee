//! The account of a `--value-only` conversion: per source (run directory),
//! the games kept, by how their hashes were checked, and the games rejected,
//! by reason. A critic's data may come from builds older than this one, so
//! which records still replay is a result, never a quiet skip: a source that
//! loses more than a fifth of its games stays out.

use std::collections::BTreeMap;

use baylee_train::convert4::{BOUNDARY_REFUSAL, COUNT_REFUSAL, QUESTION_REFUSAL, SPLIT_REFUSAL};
use serde_json::{Value, json};

/// The share of a source's games above which it is no usable source.
pub(super) const MAX_REJECTED_SHARE: f64 = 0.2;

/// One source's games.
#[derive(Default, Debug)]
struct Source {
    /// Games kept whole.
    kept: u64,
    /// Games kept as the exact prefix up to a divergence (`--value-prefix-on-divergence`).
    cut: u64,
    /// Decision inputs of the games kept (up to their cut) and of every game seen, by which
    /// the kept-frame fraction is read.
    kept_inputs: u64,
    total_inputs: u64,
    /// For each cut game, the fraction of it that was kept.
    cut_points: Vec<f64>,
    /// Kept games by how their hashes were checked (`ReplayCheck::name`).
    checks: BTreeMap<String, u64>,
    rejected: BTreeMap<String, u64>,
}

impl Source {
    fn rejected(&self) -> u64 {
        self.rejected.values().sum()
    }

    /// Kept over all decision inputs of the source: the kept-frame fraction.
    #[allow(clippy::cast_precision_loss, reason = "input counts")]
    fn frame_fraction(&self) -> f64 {
        if self.total_inputs == 0 {
            0.0
        } else {
            self.kept_inputs as f64 / self.total_inputs as f64
        }
    }

    fn median_cut_point(&self) -> Option<f64> {
        let mut points = self.cut_points.clone();
        points.sort_by(f64::total_cmp);
        (!points.is_empty()).then(|| points[points.len() / 2])
    }

    #[allow(clippy::cast_precision_loss, reason = "game counts")]
    fn share(&self) -> f64 {
        let total = self.kept + self.cut + self.rejected();
        if total == 0 {
            0.0
        } else {
            self.rejected() as f64 / total as f64
        }
    }
}

/// The games of every source of a conversion.
#[derive(Default, Debug)]
pub(super) struct Tally {
    sources: BTreeMap<String, Source>,
}

impl Tally {
    /// A game of `source` that converted whole (`inputs` decision inputs), its hashes
    /// checked as `check` says.
    pub(super) fn kept(&mut self, source: &str, check: &str, inputs: u64) {
        let source = self.sources.entry(source.to_owned()).or_default();
        source.kept += 1;
        source.kept_inputs += inputs;
        source.total_inputs += inputs;
        *source.checks.entry(check.to_owned()).or_default() += 1;
    }

    /// A game of `source` kept as its exact prefix: `kept` of its `total` decision inputs.
    #[allow(clippy::cast_precision_loss, reason = "input counts")]
    pub(super) fn cut(&mut self, source: &str, check: &str, kept: u64, total: u64) {
        let source = self.sources.entry(source.to_owned()).or_default();
        source.cut += 1;
        source.kept_inputs += kept;
        source.total_inputs += total;
        source.cut_points.push(kept as f64 / total.max(1) as f64);
        *source.checks.entry(check.to_owned()).or_default() += 1;
    }

    /// A game of `source` (`inputs` decision inputs) left out, for the reason the replay gave.
    pub(super) fn rejected(&mut self, source: &str, reason: &str, inputs: u64) {
        let source = self.sources.entry(source.to_owned()).or_default();
        source.total_inputs += inputs;
        *source.rejected.entry(reason_class(reason)).or_default() += 1;
    }

    fn totals(&self) -> (u64, BTreeMap<&str, u64>) {
        let mut reasons = BTreeMap::new();
        let mut kept = 0;
        for source in self.sources.values() {
            kept += source.kept + source.cut;
            for (reason, n) in &source.rejected {
                *reasons.entry(reason.as_str()).or_default() += n;
            }
        }
        (kept, reasons)
    }

    /// How many games were rejected, over all sources.
    pub(super) fn rejected_total(&self) -> u64 {
        self.sources.values().map(Source::rejected).sum()
    }

    /// The summary line, then one per source when there are several.
    #[allow(clippy::cast_precision_loss, reason = "game counts")]
    pub(super) fn lines(&self) -> Vec<String> {
        let (kept, reasons) = self.totals();
        let rejected = self.rejected_total();
        let cut: u64 = self.sources.values().map(|s| s.cut).sum();
        let whole = if cut == 0 {
            String::new()
        } else {
            format!(" ({} whole, {cut} cut)", kept - cut)
        };
        let mut lines = vec![format!(
            "[convert4] value-only: kept {kept}{whole}, rejected {rejected} ({})",
            describe(reasons.iter().map(|(reason, n)| (*reason, *n)))
        )];
        for (name, source) in &self.sources {
            let share = source.share();
            lines.push(format!(
                "[convert4] value-only source {name}: kept whole {}, cut {}{} [{}], rejected {} = {:.1} % ({}); kept-frame fraction {:.1} %{}",
                source.kept,
                source.cut,
                source.median_cut_point().map_or(String::new(), |m| format!(
                    " (median cut at {:.1} % of the game)",
                    100.0 * m
                )),
                describe(source.checks.iter().map(|(check, n)| (check.as_str(), *n))),
                source.rejected(),
                100.0 * share,
                describe(
                    source
                        .rejected
                        .iter()
                        .map(|(reason, n)| (reason.as_str(), *n))
                ),
                100.0 * source.frame_fraction(),
                if share > MAX_REJECTED_SHARE {
                    ": over 20 %, this source stays out"
                } else {
                    ""
                }
            ));
        }
        lines
    }

    /// What `meta.json` and `value-only.json` say.
    pub(super) fn report(&self) -> Value {
        let (kept, reasons) = self.totals();
        let sources: serde_json::Map<String, Value> = self
            .sources
            .iter()
            .map(|(name, source)| {
                (
                    name.clone(),
                    json!({"kept": source.kept + source.cut, "kept_whole": source.kept, "cut": source.cut,
                        "median_cut_point": source.median_cut_point(),
                        "kept_frame_fraction": source.frame_fraction(),
                        "decision_inputs_kept": source.kept_inputs,
                        "decision_inputs_total": source.total_inputs,
                        "hash_checks": source.checks,
                        "rejected": source.rejected(), "rejected_share": source.share(),
                        "rejected_by_reason": source.rejected,
                        "usable": source.share() <= MAX_REJECTED_SHARE}),
                )
            })
            .collect();
        json!({"kept": kept, "rejected": self.rejected_total(),
            "rejected_by_reason": reasons, "max_rejected_share": MAX_REJECTED_SHARE,
            "sources": sources})
    }
}

fn describe<'a>(counts: impl Iterator<Item = (&'a str, u64)>) -> String {
    let mut counts: Vec<_> = counts.collect();
    counts.sort_by_key(|(name, n)| (std::cmp::Reverse(*n), *name));
    if counts.is_empty() {
        return "none".to_owned();
    }
    counts
        .iter()
        .map(|(name, n)| format!("{name}: {n}"))
        .collect::<Vec<_>>()
        .join("; ")
}

/// A replay's reason with what differs from game to game taken out: the
/// boundary refusals by name, digits as `N`, the debug detail after a brace or
/// a line break cut, and the rest cut to 100 characters.
pub(super) fn reason_class(reason: &str) -> String {
    for (refusal, name) in [
        (BOUNDARY_REFUSAL, "written before the activator boundary"),
        (QUESTION_REFUSAL, "written before the question boundary"),
        (COUNT_REFUSAL, "written before the count boundary"),
        (SPLIT_REFUSAL, "written before the split boundary"),
    ] {
        if reason.starts_with(refusal) {
            return name.to_owned();
        }
    }
    let head = reason.split(['{', '\n']).next().unwrap_or("").trim();
    let mut out = String::new();
    let mut digits = false;
    for c in head.chars() {
        if c.is_ascii_digit() {
            if !digits {
                out.push('N');
            }
            digits = true;
        } else {
            digits = false;
            out.push(c);
        }
    }
    let out = out.trim_end_matches([':', ' ']).to_owned();
    out.chars().take(100).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reasons_lose_what_differs_between_games() {
        assert_eq!(
            reason_class("seen replay audit: table differs after input 57"),
            "seen replay audit: table differs after input N"
        );
        assert_eq!(
            reason_class("replay audit: Diverged { n: Some(12), expected: \"ab\" }"),
            "replay audit: Diverged"
        );
        assert_eq!(
            reason_class("replay audit: Refused { n: 3 }"),
            "replay audit: Refused"
        );
        assert_eq!(reason_class("unencoded decisions"), "unencoded decisions");
        assert_eq!(
            reason_class(&format!(
                "{BOUNDARY_REFUSAL} written by 0.1.0+build.0 (1259551af4)"
            )),
            "written before the activator boundary"
        );
        assert_eq!(
            reason_class("engine rejected recorded action for PlayerId(1): not legal\nmore"),
            "engine rejected recorded action for PlayerId(N): not legal"
        );
        assert!(reason_class(&"x".repeat(500)).chars().count() <= 100);
        // Two games failing at different inputs fall into one class.
        assert_eq!(
            reason_class("seen replay audit: input 4 refused"),
            reason_class("seen replay audit: input 998 refused")
        );
    }

    #[test]
    fn the_tally_says_kept_rejected_and_why_per_source() {
        let mut tally = Tally::default();
        for _ in 0..8 {
            tally.kept("runs/a", "exact", 10);
        }
        tally.kept("runs/a", "seen_across_builds", 10);
        tally.rejected(
            "runs/a",
            "seen replay audit: table differs after input 5",
            10,
        );
        for _ in 0..3 {
            tally.kept("runs/b", "exact", 10);
        }
        tally.rejected("runs/b", "unencoded decisions", 10);
        tally.rejected("runs/b", "outcome capped", 10);
        let lines = tally.lines();
        assert_eq!(
            lines[0],
            "[convert4] value-only: kept 12, rejected 3 (outcome capped: 1; seen replay \
             audit: table differs after input N: 1; unencoded decisions: 1)"
        );
        assert!(
            lines[1]
                .contains("source runs/a: kept whole 9, cut 0 [exact: 8; seen_across_builds: 1]")
        );
        assert!(lines[1].contains("rejected 1 = 10.0 %"));
        assert!(!lines[1].contains("stays out"));
        // Half of b is gone: b stays out, and the report says so.
        assert!(lines[2].contains("rejected 2 = 40.0 %"));
        assert!(lines[2].ends_with("over 20 %, this source stays out"));
        let report = tally.report();
        assert_eq!(report["kept"], 12);
        assert_eq!(report["rejected"], 3);
        assert_eq!(report["sources"]["runs/a"]["usable"], true);
        assert_eq!(report["sources"]["runs/b"]["usable"], false);
        assert_eq!(
            report["sources"]["runs/b"]["rejected_by_reason"]["outcome capped"],
            1
        );
    }

    #[test]
    fn cut_games_count_kept_and_say_how_much_of_the_game() {
        let mut tally = Tally::default();
        tally.kept("s", "exact", 100);
        tally.cut("s", "exact", 20, 100);
        tally.cut("s", "exact", 60, 100);
        tally.cut("s", "exact", 40, 100);
        tally.rejected("s", "cut before the first frame", 100);
        let lines = tally.lines();
        assert!(lines[0].starts_with("[convert4] value-only: kept 4 (1 whole, 3 cut), rejected 1"));
        assert!(lines[1].contains("kept whole 1, cut 3 (median cut at 40.0 % of the game)"));
        // 100 + 20 + 60 + 40 of 500 decision inputs.
        assert!(
            lines[1].contains("kept-frame fraction 44.0 %"),
            "{}",
            lines[1]
        );
        let report = tally.report();
        assert_eq!(report["kept"], 4);
        assert_eq!(report["sources"]["s"]["cut"], 3);
        assert_eq!(report["sources"]["s"]["kept_frame_fraction"], 0.44);
    }

    #[test]
    fn an_empty_tally_says_none() {
        assert_eq!(
            Tally::default().lines(),
            ["[convert4] value-only: kept 0, rejected 0 (none)"]
        );
    }
}
