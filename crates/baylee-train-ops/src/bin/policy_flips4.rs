//! Join two `diagnose_policy4.py --decisions-out` files (same data, two checkpoints) and report which
//! decisions the base net got right and the other net got wrong ("flips"), and what the other predicted.
//!
//! Row identity is the decision key `(game, seat, cursor, head)`; the key sets and the labels must match
//! exactly, otherwise the run is rejected. Nothing here assumes which decisions are labelled: it scores
//! whatever rows the files contain.
#![allow(
    clippy::cast_precision_loss,
    clippy::doc_markdown,
    clippy::ref_option,
    clippy::too_many_lines,
    clippy::nonminimal_bool,
    clippy::needless_pass_by_value,
    clippy::bool_to_int_with_if,
    reason = "a one-reader diagnostic: its counts stay far below 2^52 and its shapes follow the report"
)]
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
    #[arg(long, requires = "other", conflicts_with = "single")]
    base: Option<PathBuf>,
    /// Decisions file of the checkpoint compared against the base.
    #[arg(long, requires = "base", conflicts_with = "single")]
    other: Option<PathBuf>,
    /// Score a single decisions file: only the `groups` table (base columns), no comparison.
    #[arg(long, required_unless_present = "base")]
    single: Option<PathBuf>,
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
    #[serde(default)]
    source_kind: Option<i64>,
    #[serde(default)]
    weight: Option<f64>,
    #[serde(default)]
    source: Option<Value>,
}

type Key = (i64, i64, i64, String);

struct File {
    header: Value,
    rows: BTreeMap<Key, Row>,
}

/// Fields that must be identical for two files to describe the same decisions.
const IDENTITY_FIELDS: [&str; 4] = [
    "data_fingerprint",
    "namespace_id",
    "split",
    "encoder_version",
];

fn parse(text: &str, name: &str) -> Result<File> {
    let mut header = None;
    let mut rows = BTreeMap::new();
    for (number, line) in text
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
    {
        let at = || format!("{name}:{}", number + 1);
        let value: Value =
            serde_json::from_str(line).with_context(|| format!("{}: invalid JSON", at()))?;
        match value.get("kind").and_then(Value::as_str) {
            Some("header") => {
                ensure!(header.replace(value).is_none(), "{}: second header", at());
            }
            Some("decision") => {
                let row: Row = serde_json::from_value(value)
                    .with_context(|| format!("{}: bad decision row", at()))?;
                let key = (row.game, row.seat, row.cursor, row.head.clone());
                ensure!(
                    rows.insert(key.clone(), row).is_none(),
                    "{}: duplicate decision key {key:?}",
                    at()
                );
            }
            other => bail!("{}: unknown row kind {other:?}", at()),
        }
    }
    Ok(File {
        header: header.with_context(|| format!("{name}: no header line"))?,
        rows,
    })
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

/// Whether the row's prediction is right: `exact` for subset/pair rows, `pred == target` for single rows.
fn correct(key: &Key, row: &Row) -> Result<bool> {
    match key.3.as_str() {
        "single" => Ok(row.pred == row.target),
        "subset" | "pair" => row
            .exact
            .with_context(|| format!("{} row {key:?} lacks exact", key.3)),
        head => bail!("unknown head {head:?} at {key:?}"),
    }
}

/// Source kind label: the name carried by the `source` object if any, else the number.
fn source_label(row: &Row) -> String {
    let named = row.source.as_ref().and_then(|source| {
        ["name", "source_name", "kind"]
            .iter()
            .find_map(|field| source.get(field).and_then(Value::as_str))
    });
    match (named, row.source_kind) {
        (Some(name), _) => name.to_string(),
        (None, Some(number)) => number.to_string(),
        (None, None) => "unknown".to_string(),
    }
}

/// Two-sided paired z statistic of the change; null when nothing changed either way.
fn paired_z(base_only: u64, other_only: u64) -> Value {
    let denominator = ((other_only + base_only) as f64).sqrt();
    if denominator == 0.0 {
        Value::Null
    } else {
        json!((other_only as f64 - base_only as f64) / denominator)
    }
}

/// Decisions grouped by (source_kind, weight rounded to 4 decimals, head). With `other`, the files must
/// already have been checked to hold the same keys.
fn groups(base: &File, other: Option<&File>) -> Result<Value> {
    // (source_kind, weight in 1e-4 units, head) -> (label, counts)
    let mut table: BTreeMap<(Option<i64>, i64, String), (String, Counts)> = BTreeMap::new();
    for (key, a) in &base.rows {
        let weight = (a.weight.unwrap_or(f64::NAN) * 1e4).round();
        let group = (
            a.source_kind,
            if weight.is_nan() {
                i64::MIN
            } else {
                weight as i64
            },
            key.3.clone(),
        );
        let entry = table
            .entry(group)
            .or_insert_with(|| (source_label(a), Counts::default()));
        let base_ok = correct(key, a)?;
        match other {
            Some(other) => entry.1.add(base_ok, correct(key, &other.rows[key])?),
            None => entry.1.add(base_ok, base_ok),
        }
    }
    let rows = table
        .into_iter()
        .map(|((_, weight, head), (label, c))| {
            let share = |count: u64| count as f64 / c.total.max(1) as f64;
            let weight = if weight == i64::MIN {
                Value::Null
            } else {
                json!(weight as f64 / 1e4)
            };
            let mut row =
                json!({"source_kind": label, "weight": weight, "head": head, "n": c.total});
            let fields = row.as_object_mut().expect("object");
            if other.is_some() {
                let (base_correct, other_correct) = (c.both + c.base_only, c.both + c.other_only);
                for (name, value) in [
                    ("base_correct", json!(base_correct)),
                    ("other_correct", json!(other_correct)),
                    ("both", json!(c.both)),
                    ("base_only", json!(c.base_only)),
                    ("other_only", json!(c.other_only)),
                    ("neither", json!(c.neither)),
                    ("base_accuracy", json!(share(base_correct))),
                    ("other_accuracy", json!(share(other_correct))),
                    ("paired_z", paired_z(c.base_only, c.other_only)),
                ] {
                    fields.insert(name.to_string(), value);
                }
            } else {
                let correct = c.both;
                fields.insert("correct".into(), json!(correct));
                fields.insert("accuracy".into(), json!(share(correct)));
            }
            row
        })
        .collect::<Vec<_>>();
    Ok(Value::Array(rows))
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
    which.as_ref().with_context(|| {
        format!(
            "single row {:?} lacks candidate details",
            (row.game, row.seat, row.cursor)
        )
    })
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
    other
        .rows
        .keys()
        .filter(|key| !have.rows.contains_key(*key))
        .take(5)
        .collect()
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
        base.rows.len() == other.rows.len()
            && missing(base, other).is_empty()
            && missing(other, base).is_empty(),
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
                let margin = a
                    .margin
                    .with_context(|| format!("single row {key:?} lacks margin"))?;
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
                bump(
                    &mut flips_by_kind,
                    format!("{} -> {}", target.kind, predicted.kind),
                );
                if target.kind == predicted.kind {
                    same_kind += 1;
                    bump(
                        &mut same_kind_relation_counts,
                        same_kind_relation(target, predicted),
                    );
                }
            }
            head @ ("subset" | "pair") => {
                let counts = if head == "subset" {
                    &mut subset
                } else {
                    &mut pair
                };
                let exact = |row: &Row| {
                    row.exact
                        .with_context(|| format!("{head} row {key:?} lacks exact"))
                };
                counts.add(exact(a)?, exact(b)?);
            }
            head => bail!("unknown head {head:?} at {key:?}"),
        }
    }
    let ranked = |map: BTreeMap<String, u64>| {
        let mut items: Vec<_> = map.into_iter().collect();
        items.sort_by(|x, y| y.1.cmp(&x.1).then_with(|| x.0.cmp(&y.0)));
        items
            .into_iter()
            .map(|(name, count)| json!({"name": name, "count": count}))
            .collect::<Vec<_>>()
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
        "groups": groups(base, Some(other))?,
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
    let report = match (&args.base, &args.other, &args.single) {
        (Some(base), Some(other), None) => compare(&load(base)?, &load(other)?)?,
        (None, None, Some(single)) => {
            let file = load(single)?;
            json!({"base": file.header, "groups": groups(&file, None)?})
        }
        _ => bail!("give either --base with --other, or --single"),
    };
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

    fn single(
        cursor: i64,
        pending: &str,
        target: (i64, Value),
        pred: (i64, Value),
        margin: f64,
    ) -> String {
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
        let t =
            |c: i64, tc: Value, p: i64, pc: Value, m| single(c, "Priority", (0, tc), (p, pc), m);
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
        assert_eq!(
            report["single"],
            json!({"total": 6, "both_correct": 1, "base_only": 3, "other_only": 1, "neither": 1})
        );
        let flips = &report["flips"];
        assert_eq!(flips["total"], 3);
        assert_eq!(flips["same_kind"], 2);
        assert_eq!(flips["kind_changed"], 1);
        assert_eq!(flips["same_kind_different_entity"], 1);
        assert_eq!(
            flips["same_kind_relation"],
            json!({"same_card_different_entity": 1, "same_entity_other_candidate": 1})
        );
        let kinds = flips["by_target_kind_to_other_predicted_kind"]
            .as_array()
            .unwrap();
        assert!(kinds.contains(
            &json!({"name": "Priority/PassPriority -> Priority/ActivateManaAbility", "count": 1})
        ));
        assert_eq!(
            flips["by_pending"],
            json!([{"pending": "Priority", "flips": 3, "base_correct": 4, "flip_rate_of_base_correct": 0.75}])
        );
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

    fn grouped(cursor: i64, source_kind: i64, weight: f64, head: &str, ok: bool) -> String {
        let mut row = json!({"kind": "decision", "game": 1, "seat": 0, "cursor": cursor, "head": head, "pending_name": "P",
                             "source_kind": source_kind, "weight": weight, "source": {"source_shard": "s"}});
        if head == "single" {
            row["n_cand"] = json!(2);
            row["target"] = json!(0);
            row["pred"] = json!(if ok { 0 } else { 1 });
            row["margin"] = json!(1.0);
            row["target_cand"] = json!({"kind": "a", "entity_idx": 1, "card_sig": "x"});
            row["pred_cand"] = json!({"kind": "b", "entity_idx": 2, "card_sig": "y"});
        } else {
            row["exact"] = json!(ok);
        }
        row.to_string()
    }

    #[test]
    fn groups_table_pairs_and_single_mode() {
        let base = file(&[
            header("f"),
            grouped(1, 0, 1.0, "single", true),
            grouped(2, 0, 1.00004, "single", true),
            grouped(3, 0, 1.0, "single", false),
            grouped(4, 0, 1.0, "single", false),
            grouped(5, 1, 0.5, "single", true),
            grouped(6, 0, 1.0, "subset", true),
        ]);
        let other = file(&[
            header("f"),
            grouped(1, 0, 1.0, "single", true),
            grouped(2, 0, 1.0, "single", false),
            grouped(3, 0, 1.0, "single", true),
            grouped(4, 0, 1.0, "single", true),
            grouped(5, 1, 0.5, "single", true),
            grouped(6, 0, 1.0, "subset", false),
        ]);
        let table = compare(&base, &other).unwrap()["groups"]
            .as_array()
            .unwrap()
            .clone();
        assert_eq!(table.len(), 3);
        let find = |kind: &str, head: &str| {
            table
                .iter()
                .find(|r| r["source_kind"] == kind && r["head"] == head)
                .unwrap()
        };
        // Weight 1.00004 rounds to 1.0 and joins the group: rows 1-4.
        let first = find("0", "single");
        assert_eq!(
            (first["n"].as_u64(), first["weight"].as_f64()),
            (Some(4), Some(1.0))
        );
        assert_eq!(
            (
                first["base_correct"].as_u64(),
                first["other_correct"].as_u64(),
                first["both"].as_u64()
            ),
            (Some(2), Some(3), Some(1))
        );
        assert_eq!(
            (
                first["base_only"].as_u64(),
                first["other_only"].as_u64(),
                first["neither"].as_u64()
            ),
            (Some(1), Some(2), Some(0))
        );
        assert_eq!(
            (
                first["base_accuracy"].as_f64(),
                first["other_accuracy"].as_f64()
            ),
            (Some(0.5), Some(0.75))
        );
        assert!((first["paired_z"].as_f64().unwrap() - 1.0 / 3.0_f64.sqrt()).abs() < 1e-12);
        // No change either way: z is null.
        assert_eq!(find("1", "single")["paired_z"], Value::Null);
        // Subset rows use exact.
        let subset = find("0", "subset");
        assert_eq!(
            (subset["base_only"].as_u64(), subset["paired_z"].as_f64()),
            (Some(1), Some(-1.0))
        );

        let alone = groups(&base, None).unwrap();
        let alone = alone.as_array().unwrap();
        let first = alone
            .iter()
            .find(|r| r["source_kind"] == "0" && r["head"] == "single")
            .unwrap();
        assert_eq!(
            (
                first["n"].as_u64(),
                first["correct"].as_u64(),
                first["accuracy"].as_f64()
            ),
            (Some(4), Some(2), Some(0.5))
        );
        assert!(first.get("other_correct").is_none());
    }

    #[test]
    fn source_name_is_preferred_over_number() {
        let named = json!({"kind": "decision", "game": 1, "seat": 0, "cursor": 1, "head": "single", "pending_name": "P",
                           "source_kind": 3, "weight": 1.0, "source": {"name": "live"}, "target": 0, "pred": 0});
        let f = file(&[header("f"), named.to_string()]);
        assert_eq!(groups(&f, None).unwrap()[0]["source_kind"], "live");
    }

    #[test]
    fn single_and_base_other_are_mutually_exclusive() {
        let parse = |args: &[&str]| {
            Arguments::try_parse_from(["policy_flips4"].into_iter().chain(args.iter().copied()))
        };
        assert!(parse(&["--single", "a"]).is_ok());
        assert!(parse(&["--base", "a", "--other", "b"]).is_ok());
        assert!(parse(&["--single", "a", "--base", "b"]).is_err());
        assert!(parse(&["--single", "a", "--other", "b"]).is_err());
        assert!(parse(&["--base", "a"]).is_err());
        assert!(parse(&[]).is_err());
    }

    #[test]
    fn mismatched_keys_headers_and_duplicates_are_errors() {
        let (base, other) = pair();
        let mut short = File {
            header: other.header.clone(),
            rows: other.rows.clone(),
        };
        let key = short.rows.keys().next().unwrap().clone();
        short.rows.remove(&key);
        assert!(
            compare(&base, &short)
                .unwrap_err()
                .to_string()
                .contains("decision keys differ")
        );
        let moved = File {
            header: parse(&header("g"), "h").unwrap().header,
            rows: other.rows.clone(),
        };
        assert!(
            compare(&base, &moved)
                .unwrap_err()
                .to_string()
                .contains("data_fingerprint")
        );
        let row = single(
            1,
            "Priority",
            (0, cand("a", 1, "x")),
            (0, cand("a", 1, "x")),
            1.0,
        );
        let duplicate = parse(&[header("f"), row.clone(), row].join("\n"), "dup");
        assert!(
            duplicate
                .err()
                .unwrap()
                .to_string()
                .contains("duplicate decision key")
        );
    }

    #[test]
    fn label_disagreement_is_an_error_and_subset_pair_use_exact() {
        let (base, mut other) = pair();
        let key = other.rows.keys().next().unwrap().clone();
        other.rows.get_mut(&key).unwrap().target = Some(2);
        assert!(
            compare(&base, &other)
                .unwrap_err()
                .to_string()
                .contains("labels differ")
        );
        let row = |head: &str, exact: bool| {
            json!({"kind": "decision", "game": 2, "seat": 0, "cursor": 1, "head": head, "pending_name": "DeclareAttackers",
                   "n_free": 2, "exact": exact}).to_string()
        };
        let report = compare(
            &file(&[header("f"), row("subset", true)]),
            &file(&[header("f"), row("subset", false)]),
        )
        .unwrap();
        assert_eq!(report["subset_exact"]["base_only"], 1);
        assert_eq!(report["single"]["total"], 0);
    }
}
