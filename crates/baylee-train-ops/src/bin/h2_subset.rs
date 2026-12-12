//! One format of an H2 dataset and its plan (measurement M2: a fit on Highlander data only).
//!
//! ```text
//! h2_subset --data DIR --plan h2-plan.json --format highlander --out-data OUT --out-plan OUT/h2-plan.json
//! ```
//!
//! `OUT` holds the shared tables and a `train/` and `val/` of hard links to the format's shards (same file system; pack it with
//! `tar`), the format's ready markers and a `meta.json` that lists only those shards. The plan keeps the
//! format's games with their H2 pilots and scales unchanged; the class list stays, so the pilot table has the
//! shape of terra12's.
use std::collections::BTreeSet;
use std::fs;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use clap::Parser;
use serde_json::{Value, json};

#[derive(Parser)]
struct Args {
    /// The converted H2 dataset (all formats).
    #[arg(long)]
    data: PathBuf,
    /// The H2 plan of that dataset.
    #[arg(long)]
    plan: PathBuf,
    /// Format to keep (`deal.format` of the ready markers).
    #[arg(long)]
    format: String,
    /// Output dataset directory (created, must not exist).
    #[arg(long)]
    out_data: PathBuf,
    /// Output plan.
    #[arg(long)]
    out_plan: PathBuf,
}

/// Files every format shares.
const SHARED: [&str; 7] = [
    "card_abilities.bin", "card_dsl.bin", "card_dsl_back.bin", "card_structure.json",
    "dataset_header.json", "token_dsl.bin", "rejected-games.json",
];

fn read_json(path: &Path) -> Result<Value> {
    serde_json::from_slice(&fs::read(path).with_context(|| path.display().to_string())?)
        .with_context(|| path.display().to_string())
}

fn main() -> Result<()> {
    let args = Args::parse();
    ensure!(!args.out_data.exists(), "{} exists", args.out_data.display());
    let data = fs::canonicalize(&args.data)?;
    let mut meta = read_json(&data.join("meta.json"))?;
    let mut plan = read_json(&args.plan)?;
    let want = args.format.to_lowercase();
    for dir in ["train", "val", "ready"] {
        fs::create_dir_all(args.out_data.join(dir))?;
    }
    for name in SHARED {
        if data.join(name).exists() {
            fs::hard_link(data.join(name), args.out_data.join(name))?;
        }
    }
    let mut kept = BTreeSet::new();
    let mut steps = [0u64; 2];
    let mut shards: [Vec<Value>; 2] = [Vec::new(), Vec::new()];
    for (slot, key, dir) in [(0, "train_shards", "train"), (1, "val_shards", "val")] {
        for name in meta[key].as_array().with_context(|| key.to_owned())? {
            let name = name.as_str().context("shard name")?;
            let id: u32 = name.trim_start_matches("game-").trim_end_matches(".bst4").parse()?;
            let marker_path = data.join("ready").join(format!("game-{id:06}.json"));
            let marker = read_json(&marker_path)?;
            if marker["deal"]["format"].as_str().map(str::to_lowercase).as_deref() != Some(want.as_str()) {
                continue;
            }
            ensure!(marker["split"].as_str() == Some(dir), "game {id}: marker split differs from the shard list");
            fs::hard_link(data.join(dir).join(name), args.out_data.join(dir).join(name))?;
            fs::copy(&marker_path, args.out_data.join("ready").join(format!("game-{id:06}.json")))?;
            steps[slot] += marker["steps"].as_u64().context("marker steps")?;
            shards[slot].push(json!(name));
            kept.insert(id.to_string());
        }
    }
    if kept.is_empty() {
        bail!("no game of format {want}");
    }
    let games = plan["games"].as_object_mut().context("plan games")?;
    games.retain(|id, _| kept.contains(id));
    ensure!(games.len() == kept.len(), "{} data games, {} in the plan", kept.len(), games.len());
    let scales: BTreeSet<String> = games.values().map(|g| g["scale"].to_string()).collect();
    ensure!(scales.len() == 1, "format {want} has {} different scales", scales.len());
    plan["report"] = json!({"subset_of": args.plan.display().to_string(), "format": want, "games": kept.len()});
    let [train, val] = shards;
    meta["train_shards"] = json!(train);
    meta["val_shards"] = json!(val);
    meta["train_steps"] = json!(steps[0]);
    meta["val_steps"] = json!(steps[1]);
    meta["games_converted"] = json!(kept.len());
    meta["games_requested"] = json!(kept.len());
    meta["games_rejected"] = json!(0);
    meta["subset"] = json!({"format": want, "note": "M2 subset of the H2 data; weight sums of the full set removed"});
    for key in ["live_bc_weight_sum", "live_bc_weighted_decisions"] {
        meta.as_object_mut().context("meta")?.remove(key);
    }
    fs::write(args.out_data.join("meta.json"), serde_json::to_vec_pretty(&meta)?)?;
    fs::write(&args.out_plan, serde_json::to_vec(&plan)?)?;
    println!("{want}: train {} games / {} frames, val {} games / {} frames, scale {}",
        meta["train_shards"].as_array().map_or(0, Vec::len), steps[0],
        meta["val_shards"].as_array().map_or(0, Vec::len), steps[1], scales.iter().next().unwrap());
    Ok(())
}
