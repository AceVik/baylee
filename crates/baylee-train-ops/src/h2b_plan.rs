//! The terra12b weight plan: the H2 plan's pilot classes and format shares, plus the cap on House
//! and Baylee seats and the effective-weight report by format, game type, pilot and outcome.
//!
//! Frames already carry the convert4 weights (ladder, class weights, game factor). The plan adds
//! per seat a final scale:
//!
//! 1. per format, the House and Baylee seats together are scaled down so that they hold at most
//!    `tier_cap` of the format's weight (language-model and person seats keep their weight);
//! 2. per format, everything is scaled so that the formats hold their shares of the set's total
//!    (the total is the one after step 1, so it does not change by the normalisation).
//!
//! A marker's class `unknown` (a live seat that declared no mind: a Baylee net) is the class
//! `baylee`. `classes` is the checkpoint's list followed by the new tokens; a class the list does
//! not name falls to the index after the list, as in H2.
use crate::h2_plan::{GameFacts, class_index};
use anyhow::{Result, ensure};
use serde::Serialize;
use std::collections::BTreeMap;

/// Pilot token of a live seat that declared no mind.
pub const BAYLEE: &str = "baylee";

/// House and Baylee seats (`true`) or language models and persons (`false`).
#[must_use]
pub fn is_ai_tier(token: &str) -> bool {
    token == "house" || token == BAYLEE
}

/// The marker's class as the plan's token.
#[must_use]
pub fn token(marker: &str) -> &str {
    if marker == "unknown" { BAYLEE } else { marker }
}

/// One game's line.
#[derive(Clone, Debug, Serialize)]
pub struct GameLine {
    /// `train` or `val`.
    pub split: &'static str,
    /// The format's scale (what H2 called `scale`); an LLM or person seat's final scale.
    pub scale: f64,
    /// Final scale per seat (House and Baylee seats carry the cap factor as well).
    pub seat_scale: Vec<f64>,
    /// Class index per seat.
    pub pilots: Vec<usize>,
}

/// A row of the effective-weight table.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Cell {
    /// Weighted decisions (frames with a positive weight).
    pub decisions: u64,
    /// Train weight as convert4 wrote it.
    pub raw: f64,
    /// After the House and Baylee cap, before the format shares.
    pub capped: f64,
    /// Final: after the cap and the format shares.
    pub effective: f64,
}

/// What the plan says about itself.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Report {
    /// Per format, the House and Baylee share of the weight before the cap.
    pub ai_share_before_cap: BTreeMap<String, f64>,
    /// And after it.
    pub ai_share_after_cap: BTreeMap<String, f64>,
    /// The factor applied to House and Baylee seats per format (1 where the cap did not bind).
    pub cap_factor: BTreeMap<String, f64>,
    /// Scale of the format (final share over capped weight).
    pub format_scale: BTreeMap<String, f64>,
    /// Final share per format.
    pub final_share: BTreeMap<String, f64>,
    /// `format | game_type | pilot token | outcome` to its cell (train split only).
    pub cells: BTreeMap<String, Cell>,
    /// Marker classes of the form `llm:...` the class list does not name.
    pub unlisted_llm_classes: BTreeMap<String, usize>,
    /// Per source export (by `sources`), train split only.
    pub by_export: BTreeMap<String, Cell>,
    /// The model-less MCP class (#596) per `format | export`, train split only.
    pub fallback_by_export: BTreeMap<String, Cell>,
    /// Games per source export, all splits.
    pub games_by_export: BTreeMap<String, usize>,
}

/// The plan: a line per game (by game id) and the report.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    /// `game id -> line`.
    pub games: BTreeMap<u32, GameLine>,
    /// The numbers.
    pub report: Report,
}

/// The terra12b plan for `sources` (`format -> game id -> facts`).
///
/// # Errors
/// Shares that do not sum to 1, a format without share or train weight, or a seat that carries
/// weight but has no pilot.
pub fn plan(
    sources: &BTreeMap<String, BTreeMap<u32, GameFacts>>,
    classes: &[String],
    shares: &BTreeMap<String, f64>,
    tier_cap: f64,
    export_of: &BTreeMap<String, String>,
) -> Result<Plan> {
    ensure!((shares.values().sum::<f64>() - 1.0).abs() < 1e-9, "format shares must sum to 1");
    ensure!(tier_cap > 0.0 && tier_cap < 1.0, "the cap is a share in (0, 1)");
    let mut report = Report::default();
    let mut capped_total = BTreeMap::new();
    let mut factors = BTreeMap::new();
    for (name, games) in sources {
        ensure!(shares.contains_key(name), "no share for format {name}");
        let (mut ai, mut other) = (0.0, 0.0);
        for facts in games.values().filter(|g| g.train) {
            for (seat, marker) in facts.pilots.iter().enumerate() {
                let w = facts.seat_weight.get(seat).copied().unwrap_or(0.0);
                if is_ai_tier(token(marker)) { ai += w } else { other += w }
            }
        }
        ensure!(ai + other > 0.0, "format {name} has no train weight");
        let before = ai / (ai + other);
        let factor = if before > tier_cap { tier_cap / (1.0 - tier_cap) * other / ai } else { 1.0 };
        report.ai_share_before_cap.insert(name.clone(), before);
        report.ai_share_after_cap.insert(name.clone(), factor * ai / (other + factor * ai));
        report.cap_factor.insert(name.clone(), factor);
        factors.insert(name.clone(), factor);
        capped_total.insert(name.clone(), other + factor * ai);
    }
    let total: f64 = capped_total.values().sum();
    let mut out = Plan::default();
    for (name, games) in sources {
        let format_scale = shares[name] * total / capped_total[name];
        report.format_scale.insert(name.clone(), format_scale);
        report.final_share.insert(name.clone(), shares[name]);
        for (&id, facts) in games {
            let export = export_of.get(&facts.source_file).map_or("?", String::as_str).to_owned();
            *report.games_by_export.entry(export.clone()).or_default() += 1;
            let mut pilots = Vec::new();
            let mut seat_scale = Vec::new();
            for (seat, marker) in facts.pilots.iter().enumerate() {
                let tok = token(marker);
                let index = class_index(classes, tok);
                if index == classes.len() && tok.starts_with("llm:") {
                    *report.unlisted_llm_classes.entry(tok.to_owned()).or_default() += 1;
                }
                pilots.push(index);
                let factor = if is_ai_tier(tok) { factors[name] } else { 1.0 };
                let scale = format_scale * factor;
                seat_scale.push(scale);
                let weight = facts.seat_weight.get(seat).copied().unwrap_or(0.0);
                if facts.train && weight > 0.0 {
                    let outcome = facts.outcomes.get(seat).map_or("?", String::as_str);
                    let key = format!("{name} | {} | {tok} | {outcome}", facts.game_type);
                    let cell = report.cells.entry(key).or_default();
                    cell.decisions += facts.seat_decisions.get(seat).copied().unwrap_or(0);
                    cell.raw += weight;
                    cell.capped += weight * factor;
                    cell.effective += weight * scale;
                    if tok == "llm:mcp-unknown" {
                        let f = report.fallback_by_export.entry(format!("{name} | {export}")).or_default();
                        f.decisions += facts.seat_decisions.get(seat).copied().unwrap_or(0);
                        f.raw += weight;
                        f.capped += weight * factor;
                        f.effective += weight * scale;
                    }
                    let by = report.by_export.entry(export.clone()).or_default();
                    by.decisions += facts.seat_decisions.get(seat).copied().unwrap_or(0);
                    by.raw += weight;
                    by.capped += weight * factor;
                    by.effective += weight * scale;
                }
            }
            ensure!(
                facts.seat_weight.len() <= facts.pilots.len()
                    || facts.seat_weight[facts.pilots.len()..].iter().all(|w| *w <= 0.0),
                "game {id} of {name}: weight on a seat the marker has no pilot for"
            );
            out.games.insert(
                id,
                GameLine { split: if facts.train { "train" } else { "val" }, scale: format_scale, seat_scale, pilots },
            );
        }
    }
    ensure!(
        out.games.len() == sources.values().map(BTreeMap::len).sum::<usize>(),
        "a game id is in two formats"
    );
    out.report = report;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(train: bool, pilots: &[&str], weights: &[f64]) -> GameFacts {
        GameFacts {
            train,
            pilots: pilots.iter().map(|s| (*s).to_owned()).collect(),
            seat_weight: weights.to_vec(),
            seat_decisions: weights.iter().map(|w| u64::from(*w > 0.0)).collect(),
            outcomes: vec!["win".into(); pilots.len()],
            game_type: "with_llm".into(),
            ..GameFacts::default()
        }
    }

    fn shares() -> BTreeMap<String, f64> {
        [("s", 0.5), ("h", 0.25), ("c", 0.25)].into_iter().map(|(n, w)| (n.to_owned(), w)).collect()
    }

    fn sources() -> BTreeMap<String, BTreeMap<u32, GameFacts>> {
        let mut s = BTreeMap::new();
        // Standard: AI 60 of 100 (over the cap); highlander: 5 of 100 (under it).
        s.insert("s".into(), [(1, game(true, &["llm:a@", "unknown"], &[40.0, 60.0]))].into_iter().collect());
        s.insert("h".into(), [(2, game(true, &["llm:a@", "house"], &[95.0, 5.0]))].into_iter().collect());
        s.insert("c".into(), [(3, game(true, &["llm:a@", "house"], &[100.0, 0.0])), (4, game(false, &["llm:a@", "house"], &[7.0, 7.0]))].into_iter().collect());
        s
    }

    #[test]
    fn the_cap_binds_where_it_must_and_formats_hold_their_share() {
        let classes = vec!["llm:a@".to_owned(), "house".to_owned(), "baylee".to_owned()];
        let p = plan(&sources(), &classes, &shares(), 0.2, &BTreeMap::new()).unwrap();
        let r = &p.report;
        assert!((r.ai_share_before_cap["s"] - 0.6).abs() < 1e-12);
        assert!((r.ai_share_after_cap["s"] - 0.2).abs() < 1e-12);
        assert_eq!(r.cap_factor["h"], 1.0);
        // Capped totals: s 40 + 10 = 50, h 100, c 100; total 250; shares 125 / 62.5 / 62.5.
        let eff = |name: &str| -> f64 {
            r.cells.iter().filter(|(k, _)| k.starts_with(&format!("{name} |"))).map(|(_, c)| c.effective).sum()
        };
        assert!((eff("s") - 125.0).abs() < 1e-9);
        assert!((eff("h") - 62.5).abs() < 1e-9);
        assert!((eff("c") - 62.5).abs() < 1e-9);
        // The set's total weight does not change by the normalisation.
        assert!((eff("s") + eff("h") + eff("c") - 250.0).abs() < 1e-9);
        // The unknown seat is the Baylee token, with a smaller scale than the model seat.
        let line = &p.games[&1];
        assert_eq!(line.pilots, vec![0, 2]);
        assert!(line.seat_scale[1] < line.seat_scale[0]);
        assert_eq!(p.games[&4].split, "val");
    }

    #[test]
    fn a_tier_cap_of_a_share_outside_zero_one_is_refused() {
        let classes = vec!["llm:a@".to_owned()];
        assert!(plan(&sources(), &classes, &shares(), 1.0, &BTreeMap::new()).is_err());
        assert!(plan(&sources(), &classes, &shares(), 0.0, &BTreeMap::new()).is_err());
    }
}
