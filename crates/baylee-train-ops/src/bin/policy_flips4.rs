//! Join two `diagnose_policy4.py --decisions-out` files (same data, two checkpoints) and report which
//! decisions the base net got right and the other net got wrong ("flips"), and what the other predicted.
//!
//! Row identity is the decision key `(game, seat, cursor, head)`; the key sets and the labels must match
//! exactly, otherwise the run is rejected. Nothing here assumes which decisions are labelled: it scores
//! whatever rows the files contain.
use anyhow::{Context, Result, bail, ensure};
use clap::Parser;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Parser)]
struct Arguments {
    /// Decisions file of the base checkpoint.
    #[arg(long)]
    base: PathBuf,
    /// Decisions file of the checkpoint compared against the base.
    #[arg(long)]
    other: PathBuf,
    /// Write the full report here (must not exist).
    #[arg(long)]
    out: Option<PathBuf>,
}

#[derive(Clone, Debug, Deserialize)]
struct Candidate {
    kind: String,
    entity_idx: i64,
    card_sig: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct Row {
    game: i64,
    seat: i64,
    cursor: i64,
    head: String,
    pending_name: String,
    #[serde(default)]
    n_cand: Option<u64>,
    #[serde(default)]
    target: Option<i64>,
    #[serde(default)]
    pred: Option<i64>,
    #[serde(default)]
    margin: Option<f64>,
    #[serde(default)]
    target_cand: Option<Candidate>,
    #[serde(default)]
    pred_cand: Option<Candidate>,
    #[serde(default)]
    exact: Option<bool>,
}

type Key = (i64, i64, i64, String);

struct File {
    header: Value,
    rows: BTreeMap<Key, Row>,
}

/// Fields that must be identical for two files to describe the same decisions.
const IDENTITY_FIELDS: [&str; 4] = ["data_fingerprint", "namespace_id", "split", "encoder_version"];

fn parse(text: &str, name: &str) -> Result<File> {
    let mut header = None;
    let mut rows = BTreeMap::new();
    for (number, line) in text.lines().enumerate().filter(|(_, line)| !line.trim().is_empty()) {
        let at = || format!("{name}:{}", number + 1);
        let value: Value = serde_json::from_str(line).with_context(|| format!("{}: invalid JSON", at()))?;
        match value.get("kind").and_then(Value::as_str) {
            Some("header") => {
                ensure!(header.replace(value).is_none(), "{}: second header", at());
            }
            Some("decision") => {
                let row: Row = serde_json::from_value(value).with_context(|| format!("{}: bad decision row", at()))?;
                let key = (row.game, row.seat, row.cursor, row.head.clone());
                ensure!(rows.insert(key.clone(), row).is_none(), "{}: duplicate decision key {key:?}", at());
            }
            other => bail!("{}: unknown row kind {other:?}", at()),
        }
    }
    Ok(File { header: header.with_context(|| format!("{name}: no header line"))?, rows })
}

fn load(path: &Path) -> Result<File> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    parse(&text, &path.display().to_string())
}

#[derive(Default)]
struct Counts {
    total: u64,
    both: u64,
    base_only: u64,
    other_only: u64,
    neither: u64,
}

impl Counts {
    fn add(&mut self, base: bool, other: bool) {
        self.total += 1;
        match (base, other) {
            (true, true) => self.both += 1,
            (true, false) => self.base_only += 1,
            (false, true) => self.other_only += 1,
            (false, false) => self.neither += 1,
        }
    }
    fn json(&self) -> Value {
        json!({"total": self.total, "both_correct": self.both, "base_only": self.base_only,
               "other_only": self.other_only, "neither": self.neither})
    }
}

fn quartiles(values: &mut [f64]) -> Value {
    if values.is_empty() {
        return json!({"n": 0});
    }
    values.sort_by(f64::total_cmp);
    let at = |q: f64| {
        let position = q * (values.len() - 1) as f64;
        let (low, high) = (position.floor() as usize, position.ceil() as usize);
        values[low] + (values[high] - values[low]) * (position - low as f64)
    };
    json!({"n": values.len(), "min": values[0], "q1": at(0.25), "median": at(0.5), "q3": at(0.75),
           "max": values[values.len() - 1], "mean": values.iter().sum::<f64>() / values.len() as f64})
}

fn bump(map: &mut BTreeMap<String, u64>, key: impl Into<String>) {
    *map.entry(key.into()).or_default() += 1;
}

fn candidate<'a>(row: &'a Row, which: &'a Option<Candidate>) -> Result<&'a Candidate> {
    which.as_ref().with_context(|| format!("single row {:?} lacks candidate details", (row.game, row.seat, row.cursor)))
}

/// How the other net's wrong pick relates to the target when both have the same kind.
fn same_kind_relation(target: &Candidate, pred: &Candidate) -> &'static str {
    if target.entity_idx >= 0 && target.entity_idx == pred.entity_idx {
        "same_entity_other_candidate"
    } else if target.entity_idx >= 0 && pred.entity_idx >= 0 {
        match (&target.card_sig, &pred.card_sig) {
            (Some(a), Some(b)) if a == b => "same_card_different_entity",
            (Some(_), Some(_)) => "different_card",
            _ => "different_entity_card_unknown",
        }
    } else {
        "entity_unknown"
    }
}

fn missing<'a>(have: &File, other: &'a File) -> Vec<&'a Key> {
    other.rows.keys().filter(|key| !have.rows.contains_key(*key)).take(5).collect()
}

fn compare(base: &File, other: &File) -> Result<Value> {
    for field in IDENTITY_FIELDS {
        ensure!(
            base.header.get(field) == other.header.get(field),
            "headers differ in {field}: {:?} vs {:?}; these files are not the same data",
            base.header.get(field),
            other.header.get(field)
        );
    }
    ensure!(
        base.rows.len() == other.rows.len() && missing(base, other).is_empty() && missing(other, base).is_empty(),
        "decision keys differ: base {} rows, other {} rows; only in other {:?}; only in base {:?}",
        base.rows.len(),
        other.rows.len(),
        missing(base, other),
        missing(other, base)
    );
    let mut single = Counts::default();
    let (mut subset, mut pair) = (Counts::default(), Counts::default());
    let mut base_correct_by_pending: BTreeMap<String, u64> = BTreeMap::new();
    let mut flips_by_pending = BTreeMap::new();
    let mut flips_by_kind = BTreeMap::new();
    let mut same_kind_relation_counts = BTreeMap::new();
    let (mut same_kind, mut flips) = (0_u64, 0_u64);
    let (mut flipped_margin, mut kept_margin, mut base_ok_kept_margin) = (vec![], vec![], vec![]);
    for (key, a) in &base.rows {
        let b = &other.rows[key];
        ensure!(
            a.pending_name == b.pending_name && a.n_cand == b.n_cand && a.target == b.target,
            "labels differ for {key:?}: the files were not produced on the same data"
        );
        match a.head.as_str() {
            "single" => {
                let (base_ok, other_ok) = (a.pred == a.target, b.pred == b.target);
                single.add(base_ok, other_ok);
                if base_ok {
                    bump(&mut base_correct_by_pending, &a.pending_name);
                }
                let margin = a.margin.with_context(|| format!("single row {key:?} lacks margin"))?;
                if !(base_ok && !other_ok) {
                    kept_margin.push(margin);
                    if base_ok {
                        base_ok_kept_margin.push(margin);
                    }
                    continue;
                }
                flips += 1;
                flipped_margin.push(margin);
                bump(&mut flips_by_pending, &a.pending_name);
                let target = candidate(a, &b.target_cand)?;
                let predicted = candidate(b, &b.pred_cand)?;
                bump(&mut flips_by_kind, format!("{} -> {}", target.kind, predicted.kind));
                if target.kind == predicted.kind {
                    same_kind += 1;
                    bump(&mut same_kind_relation_counts, same_kind_relation(target, predicted));
                }
            }
            head @ ("subset" | "pair") => {
                let counts = if head == "subset" { &mut subset } else { &mut pair };
                let exact = |row: &Row| row.exact.with_context(|| format!("{head} row {key:?} lacks exact"));
                counts.add(exact(a)?, exact(b)?);
            }
            head => bail!("unknown head {head:?} at {key:?}"),
        }
    }
    let ranked = |map: BTreeMap<String, u64>| {
        let mut items: Vec<_> = map.into_iter().collect();
        items.sort_by(|x, y| y.1.cmp(&x.1).then_with(|| x.0.cmp(&y.0)));
        items.into_iter().map(|(name, count)| json!({"name": name, "count": count})).collect::<Vec<_>>()
    };
    let pending_rows: Vec<Value> = {
        let mut items: Vec<_> = flips_by_pending.into_iter().collect();
        items.sort_by(|x, y| y.1.cmp(&x.1).then_with(|| x.0.cmp(&y.0)));
        items
            .into_iter()
            .map(|(name, count)| {
                let base_correct = base_correct_by_pending.get(&name).copied().unwrap_or(0);
                json!({"pending": name, "flips": count, "base_correct": base_correct,
                       "flip_rate_of_base_correct": count as f64 / base_correct.max(1) as f64})
            })
            .collect()
    };
    Ok(json!({
        "base": base.header, "other": other.header,
        "single": single.json(), "subset_exact": subset.json(), "pair_exact": pair.json(),
        "flips": {
            "total": flips,
            "by_pending": pending_rows,
            "by_target_kind_to_other_predicted_kind": ranked(flips_by_kind),
            "same_kind": same_kind,
            "same_kind_different_entity": same_kind - same_kind_relation_counts.get("same_entity_other_candidate").copied().unwrap_or(0),
            "same_kind_relation": same_kind_relation_counts,
            "kind_changed": flips - same_kind,
        },
        "base_margin_top1_minus_top2": {
            "flipped": quartiles(&mut flipped_margin),
            "not_flipped": quartiles(&mut kept_margin),
            "base_correct_not_flipped": quartiles(&mut base_ok_kept_margin),
        },
    }))
}

fn main() -> Result<()> {
    let args = Arguments::parse();
    ensure!(
        args.out.as_ref().is_none_or(|path| !path.exists()),
        "preserving existing report; choose a fresh --out path"
    );
    let report = compare(&load(&args.base)?, &load(&args.other)?)?;
    let text = serde_json::to_string_pretty(&report)?;
    if let Some(out) = &args.out {
        baylee_train_ops::files::atomic_json(out, &report)?;
    }
    println!("{text}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(fingerprint: &str) -> String {
        json!({"kind": "header", "data_fingerprint": fingerprint, "namespace_id": "n", "split": "val", "encoder_version": 11}).to_string()
    }

    fn cand(kind: &str, entity: i64, sig: &str) -> Value {
        json!({"kind": kind, "entity_idx": entity, "card_sig": sig})
    }

    fn single(cursor: i64, pending: &str, target: (i64, Value), pred: (i64, Value), margin: f64) -> String {
        json!({"kind": "decision", "game": 1, "seat": 0, "cursor": cursor, "head": "single", "pending_name": pending,
               "n_cand": 3, "target": target.0, "pred": pred.0, "margin": margin,
               "target_cand": target.1, "pred_cand": pred.1}).to_string()
    }

    fn file(lines: &[String]) -> File {
        parse(&lines.join("\n"), "fixture").unwrap()
    }

    fn pair() -> (File, File) {
        let land = |e| cand("Priority/PlayLand", e, "forest");
        let mana = |e| cand("Priority/ActivateManaAbility", e, "m");
        let pass = || cand("Priority/PassPriority", -1, "null");
        let t = |c: i64, tc: Value, p: i64, pc: Value, m| single(c, "Priority", (0, tc), (p, pc), m);
        // Row 1: both right. 2: flip to another land (same card, other entity). 3: flip to a mana ability.
        // 4: base wrong, other right. 5: both wrong. 6: flip to same entity other candidate.
        let base = [
            header("f"),
            t(1, land(3), 0, land(3), 4.0),
            t(2, land(3), 0, land(3), 1.0),
            t(3, pass(), 0, pass(), 3.0),
            t(4, pass(), 1, mana(2), 0.5),
            t(5, pass(), 1, mana(2), 0.2),
            t(6, mana(7), 0, mana(7), 2.0),
        ];
        let other = [
            header("f"),
            t(1, land(3), 0, land(3), 9.0),
            t(2, land(3), 1, land(5), 9.0),
            t(3, pass(), 1, mana(2), 9.0),
            t(4, pass(), 0, pass(), 9.0),
            t(5, pass(), 2, mana(2), 9.0),
            t(6, mana(7), 1, mana(7), 9.0),
        ];
        (file(&base), file(&other))
    }

    #[test]
    fn counts_flips_and_kind_transitions() {
        let (base, other) = pair();
        let report = compare(&base, &other).unwrap();
        assert_eq!(report["single"], json!({"total": 6, "both_correct": 1, "base_only": 3, "other_only": 1, "neither": 1}));
        let flips = &report["flips"];
        assert_eq!(flips["total"], 3);
        assert_eq!(flips["same_kind"], 2);
        assert_eq!(flips["kind_changed"], 1);
        assert_eq!(flips["same_kind_different_entity"], 1);
        assert_eq!(flips["same_kind_relation"], json!({"same_card_different_entity": 1, "same_entity_other_candidate": 1}));
        let kinds = flips["by_target_kind_to_other_predicted_kind"].as_array().unwrap();
        assert!(kinds.contains(&json!({"name": "Priority/PassPriority -> Priority/ActivateManaAbility", "count": 1})));
        assert_eq!(flips["by_pending"], json!([{"pending": "Priority", "flips": 3, "base_correct": 4, "flip_rate_of_base_correct": 0.75}]));
    }

    #[test]
    fn margin_quartiles_split_flipped_from_kept() {
        let (base, other) = pair();
        let margins = compare(&base, &other).unwrap()["base_margin_top1_minus_top2"].clone();
        // Flipped margins 1.0, 3.0, 2.0 ; kept 4.0, 0.5, 0.2.
        assert_eq!(margins["flipped"]["median"], 2.0);
        assert_eq!(margins["flipped"]["q1"], 1.5);
        assert_eq!(margins["flipped"]["q3"], 2.5);
        assert_eq!(margins["not_flipped"]["n"], 3);
        assert_eq!(margins["not_flipped"]["min"], 0.2);
        assert_eq!(margins["base_correct_not_flipped"]["n"], 1);
    }

    #[test]
    fn mismatched_keys_headers_and_duplicates_are_errors() {
        let (base, other) = pair();
        let mut short = File { header: other.header.clone(), rows: other.rows.clone() };
        let key = short.rows.keys().next().unwrap().clone();
        short.rows.remove(&key);
        assert!(compare(&base, &short).unwrap_err().to_string().contains("decision keys differ"));
        let moved = File { header: parse(&header("g"), "h").unwrap().header, rows: other.rows.clone() };
        assert!(compare(&base, &moved).unwrap_err().to_string().contains("data_fingerprint"));
        let row = single(1, "Priority", (0, cand("a", 1, "x")), (0, cand("a", 1, "x")), 1.0);
        let duplicate = parse(&[header("f"), row.clone(), row].join("\n"), "dup");
        assert!(duplicate.err().unwrap().to_string().contains("duplicate decision key"));
    }

    #[test]
    fn label_disagreement_is_an_error_and_subset_pair_use_exact() {
        let (base, mut other) = pair();
        let key = other.rows.keys().next().unwrap().clone();
        other.rows.get_mut(&key).unwrap().target = Some(2);
        assert!(compare(&base, &other).unwrap_err().to_string().contains("labels differ"));
        let row = |head: &str, exact: bool| {
            json!({"kind": "decision", "game": 2, "seat": 0, "cursor": 1, "head": head, "pending_name": "DeclareAttackers",
                   "n_free": 2, "exact": exact}).to_string()
        };
        let report = compare(&file(&[header("f"), row("subset", true)]), &file(&[header("f"), row("subset", false)])).unwrap();
        assert_eq!(report["subset_exact"]["base_only"], 1);
        assert_eq!(report["single"]["total"], 0);
    }
}
