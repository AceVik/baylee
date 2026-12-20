//! Import only draftable set membership and the two historical print sheets.
//! Unpack <https://mtgjson.com/api/v5/AllSetFiles.tar.gz> under
//! `data/mtgjson-cache/sets/`, then run
//! `cargo run -p xtask --example draft_catalog` from the workspace root.
//! Source licensed under MIT (see NOTICE). No card text or artwork is imported.

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;

const INPUT: &str = "data/mtgjson-cache/sets/AllSetFiles";
const OUTPUT: &str = "crates/cards/src/draft/packs/catalog.tsv";

fn main() -> Result<()> {
    let ledger: BTreeMap<_, _> = baylee_cards_index::ROWS
        .iter()
        .map(|r| (r.oracle_id, r.index.get()))
        .collect();
    let mut sets = BTreeMap::new();
    let mut version = None;
    for entry in fs::read_dir(INPUT)? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let file: Value = serde_json::from_slice(&fs::read(path)?)?;
        let current = file["meta"]["version"]
            .as_str()
            .context("missing version")?;
        ensure!(
            version.get_or_insert_with(|| current.to_owned()) == current,
            "mixed archives"
        );
        let set = &file["data"];
        let Some(booster) = ["draft", "play", "default"]
            .iter()
            .find_map(|&kind| set["booster"].get(kind))
        else {
            continue;
        };
        let code = set["code"].as_str().context("missing code")?;
        if let Some(line) = import(code, set, booster, &ledger)? {
            ensure!(
                sets.insert(code.to_owned(), line).is_none(),
                "duplicate set {code}"
            );
        }
    }
    ensure!(
        sets.contains_key("DRK") && sets.contains_key("FEM"),
        "missing sheets"
    );
    let mut out = format!(
        "# MTGJSON {} (MIT, see NOTICE). Rebuild with xtask/examples/draft_catalog.rs\n\
         # Set, common, uncommon, rare, mythic. @ rows hold two weighted print sheets.\n",
        version.context("no sets")?
    );
    for line in sets.values() {
        out.push_str(line);
    }
    fs::write(OUTPUT, out)?;
    Ok(())
}

fn import(
    code: &str,
    set: &Value,
    booster: &Value,
    ledger: &BTreeMap<&str, u32>,
) -> Result<Option<String>> {
    let sheets = booster["sheets"].as_object().context("missing sheets")?;
    let mut prints = BTreeSet::new();
    for sheet in sheets.values() {
        prints.extend(
            sheet["cards"]
                .as_object()
                .context("missing sheet cards")?
                .keys()
                .map(String::as_str),
        );
    }
    // A Baylee filter names cards printed *in this set*. A bonus sheet
    // from a different edition does not make the bonus cards members.
    let mut by_uuid = BTreeMap::new();
    let mut rarity = BTreeMap::new();
    for card in set["cards"].as_array().context("missing cards")? {
        let uuid = card["uuid"].as_str().context("missing printing")?;
        let Some(&id) = card["identifiers"]["scryfallOracleId"]
            .as_str()
            .and_then(|oid| ledger.get(oid))
        else {
            continue;
        };
        by_uuid.insert(uuid, id);
        if prints.contains(uuid) {
            let slot = match card["rarity"].as_str() {
                Some("common") => 0,
                Some("uncommon") => 1,
                Some("mythic") => 3,
                _ => 2,
            };
            rarity
                .entry(id)
                .and_modify(|r: &mut usize| *r = (*r).min(slot))
                .or_insert(slot);
        }
    }
    if rarity.len() < 15 {
        return Ok(None);
    }
    let mut line = code.to_owned();
    for slot in 0..4 {
        line.push('\t');
        append(
            &mut line,
            rarity
                .iter()
                .filter_map(|(&id, &r)| (r == slot).then_some(id)),
        )?;
    }
    line.push('\n');
    if matches!(code, "DRK" | "FEM") {
        ensure!(
            booster["boosters"] == json!([{"contents":{"common":6,"uncommon":2},"weight":1}]),
            "{code} recipe changed"
        );
        write!(&mut line, "@{code}")?;
        for sheet in ["common", "uncommon"] {
            let mut ids = Vec::new();
            for (uuid, weight) in sheets[sheet]["cards"]
                .as_object()
                .context("missing sheet")?
            {
                let id = *by_uuid
                    .get(uuid.as_str())
                    .with_context(|| format!("unknown {code} printing {uuid}"))?;
                let count = weight.as_u64().context("invalid weight")?;
                ensure!((1..=4).contains(&count), "unexpected weight");
                ids.extend(std::iter::repeat_n(id, count as usize));
            }
            ensure!(ids.len() == 121, "{code} sheet size changed");
            ids.sort_unstable();
            line.push('\t');
            append(&mut line, ids.into_iter())?;
        }
        line.push('\n');
    }
    Ok(Some(line))
}

fn append(out: &mut String, ids: impl Iterator<Item = u32>) -> Result<()> {
    let start = out.len();
    for (i, id) in ids.enumerate() {
        if i > 0 {
            out.push(' ');
        }
        write!(out, "{id}")?;
    }
    if out.len() == start {
        out.push('-');
    }
    Ok(())
}
