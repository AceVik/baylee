//! `k2-pack check`: over the entries of all packs, no gate seed anywhere and
//! no deal in two splits or two packs.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context as _, Result, bail};
use serde_json::{Value, json};

use super::Options;
use super::units::{blocked, gate_ranges};

/// The entries `pack-NNNN.json` of `dir`, in pack order, with their deal tables.
///
/// # Errors
/// An unreadable or gappy entry list.
pub fn entries(dir: &Path) -> Result<Vec<(Value, Value)>> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .with_context(|| dir.display().to_string())?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with("pack-") && n.ends_with(".json") && !n.ends_with(".deals.json"))
        .collect();
    names.sort();
    let mut found = Vec::new();
    for (number, name) in names.iter().enumerate() {
        let entry: Value = serde_json::from_slice(&fs::read(dir.join(name))?)?;
        if entry["index"].as_u64() != Some(number as u64 + 1) {
            bail!(
                "{name}: entry {} is not number {} (a pack is missing)",
                entry["index"],
                number + 1
            );
        }
        let deals = dir.join(name.replace(".json", ".deals.json"));
        let table: Value = serde_json::from_slice(
            &fs::read(&deals).with_context(|| deals.display().to_string())?,
        )?;
        found.push((entry, table));
    }
    Ok(found)
}

/// The check as a report.
///
/// # Errors
/// A gate seed in a pack, or a deal in two splits or two packs.
pub fn verify(all: &[(Value, Value)], ranges: &[(u64, u64)]) -> Result<Value> {
    let mut seen: BTreeMap<&str, (&str, &str)> = BTreeMap::new();
    let (mut seeds, mut deals) = (0_u64, 0_u64);
    let mut by_split: BTreeMap<&str, u64> = BTreeMap::new();
    for (entry, table) in all {
        let name = entry["name"].as_str().context("entry name")?;
        for seed in table["seeds"].as_array().context("seeds")? {
            let seed = seed.as_u64().context("a seed")?;
            seeds += 1;
            if let Some((lo, hi)) = blocked(seed, ranges) {
                bail!("{name}: deal seed {seed} is in the gate range {lo}..{hi}");
            }
        }
        for (key, split) in table["deals"].as_object().context("deals")? {
            let split = split.as_str().context("a split")?;
            deals += 1;
            *by_split.entry(split).or_insert(0) += 1;
            if let Some((other, pack)) = seen.insert(key, (split, name)) {
                bail!("deal {key} is in {pack} ({other}) and in {name} ({split})");
            }
        }
    }
    Ok(json!({
        "packs": all.len(),
        "deal_seeds_checked": seeds,
        "deals": deals,
        "deals_by_split": by_split,
        "gate_seed_ranges": ranges,
        "gate_seeds_in_packs": 0,
        "deals_in_two_splits_or_packs": 0,
    }))
}

pub fn run(o: &Options) -> Result<()> {
    let all = entries(&o.entries)?;
    let ranges = gate_ranges(&o.gate_seeds)?;
    let report = verify(&all, &ranges)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(name: &str, seeds: &[u64], deals: &[(&str, &str)]) -> (Value, Value) {
        let table: serde_json::Map<String, Value> = deals
            .iter()
            .map(|(k, s)| ((*k).to_owned(), json!(s)))
            .collect();
        (
            json!({"name": name}),
            json!({"seeds": seeds, "deals": table}),
        )
    }

    #[test]
    fn clean_packs_pass_and_are_counted() {
        let all = [
            pack("pack-0001", &[99_200_001], &[("a", "train"), ("b", "gate")]),
            pack("pack-0002", &[99_200_002], &[("c", "calibration")]),
        ];
        let report = verify(&all, &[(98_000_001, 98_100_000)]).unwrap();
        assert_eq!(report["deals"], 3);
        assert_eq!(report["deals_by_split"]["gate"], 1);
    }

    #[test]
    fn a_gate_seed_in_a_pack_fails() {
        let all = [pack("pack-0001", &[98_000_005], &[("a", "train")])];
        let error = verify(&all, &[(98_000_001, 98_100_000)]).unwrap_err();
        assert!(error.to_string().contains("gate range"), "{error}");
    }

    #[test]
    fn a_deal_in_two_packs_fails() {
        let all = [
            pack("pack-0001", &[1], &[("a", "train")]),
            pack("pack-0002", &[2], &[("a", "gate")]),
        ];
        assert!(verify(&all, &[]).is_err());
    }
}
