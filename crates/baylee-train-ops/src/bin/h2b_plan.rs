//! The terra12b plan of a merged `convert4 --live-bc --live-bc-tiers` dataset.
//!
//! ```text
//! h2b_plan --data DIR --classes classes.json --out h2b-plan.json [--tier-cap 0.20]
//!          [--share standard=0.5 ...]
//! ```
//!
//! Writes the plan (`version` 1 like H2's, with a `seat_scale` per game that the trainer prefers
//! to `scale` where present) and the report (`report` key, also printed).
use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use baylee_train_ops::h2_plan::{group_by_format, read_source};
use baylee_train_ops::h2b_plan::plan;
use clap::Parser;
use serde_json::json;

#[derive(Parser)]
struct Args {
    #[arg(long)]
    data: PathBuf,
    /// JSON list of the pilot classes: the checkpoint's, then the new tokens.
    #[arg(long)]
    classes: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long = "share")]
    shares: Vec<String>,
    /// Upper bound of the House and Baylee share of each format's weight.
    #[arg(long, default_value_t = 0.20)]
    tier_cap: f64,
    /// The `live_union` report: which export each record file came from.
    #[arg(long)]
    union_report: Option<PathBuf>,
    #[arg(long, default_value_t = 8)]
    threads: usize,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let classes: Vec<String> = serde_json::from_slice(&std::fs::read(&args.classes)?)?;
    let mut shares: BTreeMap<String, f64> = [("standard", 0.5), ("highlander", 0.25), ("commander", 0.25)]
        .into_iter()
        .map(|(n, w)| (n.to_owned(), w))
        .collect();
    for item in &args.shares {
        let (name, value) = item.split_once('=').with_context(|| format!("{item}: want name=share"))?;
        shares.insert(name.to_owned(), value.parse()?);
    }
    let sources = group_by_format(read_source(&args.data, args.threads)?);
    if sources.keys().ne(shares.keys()) {
        bail!("formats in the data {:?} differ from the shares {:?}", sources.keys(), shares.keys());
    }
    let mut export_of = BTreeMap::new();
    if let Some(path) = &args.union_report {
        let report: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
        for file in report["files"].as_array().context("union report has no files")? {
            export_of.insert(
                file["file"].as_str().context("file")?.to_owned(),
                file["export"].as_str().context("export")?.to_owned(),
            );
        }
    }
    let plan = plan(&sources, &classes, &shares, args.tier_cap, &export_of)?;
    let games: BTreeMap<String, serde_json::Value> = plan
        .games
        .iter()
        .map(|(id, line)| (id.to_string(), serde_json::to_value(line).expect("plain data")))
        .collect();
    let plan_json = json!({
        "version": 1, "classes": classes, "unknown_index": classes.len(),
        "new_decks": [], "tier_cap": args.tier_cap, "games": games, "report": plan.report,
    });
    std::fs::write(&args.out, serde_json::to_vec(&plan_json)?)?;
    println!("{}", serde_json::to_string_pretty(&plan_json["report"])?);
    Ok(())
}
