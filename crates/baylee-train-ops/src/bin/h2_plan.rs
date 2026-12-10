//! The H2 weight plan of converted live games: pilot class per seat, scale per game, report.
//!
//! ```text
//! h2_plan --data DIR \
//!     --classes tools/trainer/h2_pilot_classes.json --out h2-plan.json \
//!     [--share standard=0.5 --share highlander=0.25 --share commander=0.25] [--new-deck KEY]...
//! ```
//!
//! `DIR` is a `convert4 --live-bc` output (`meta.json`, `train/`, `val/`, `ready/`). The plan
//! (`baylee_train_ops::h2_plan`) goes to `--out`; the report is also printed.
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use baylee_train_ops::h2_plan::{Params, Plan, group_by_format, plan, read_source};
use clap::Parser;
use serde_json::{Value, json};

#[derive(Parser)]
struct Args {
    /// The converted dataset (all formats in one conversion).
    #[arg(long)]
    data: PathBuf,
    /// JSON list of the listed pilot classes (`llm:<model>@<effort>`).
    #[arg(long)]
    classes: PathBuf,
    /// Plan output.
    #[arg(long)]
    out: PathBuf,
    /// `name=share` of the weight sum.
    #[arg(long = "share")]
    shares: Vec<String>,
    /// Deck key of a new live-instance deck (repeatable).
    #[arg(long = "new-deck")]
    new_decks: Vec<String>,
    /// Weight factor of games seating a new deck.
    #[arg(long, default_value_t = 4.0)]
    new_deck_factor: f64,
    /// Upper bound of the new decks' share of the weight sum.
    #[arg(long, default_value_t = 0.30)]
    new_deck_cap: f64,
    /// Reader threads.
    #[arg(long, default_value_t = 8)]
    threads: usize,
}

fn pairs(items: &[String]) -> Result<Vec<(String, String)>> {
    items
        .iter()
        .map(|item| {
            let (name, value) = item.split_once('=').with_context(|| format!("{item}: want name=value"))?;
            Ok((name.to_owned(), value.to_owned()))
        })
        .collect()
}

fn main() -> Result<()> {
    let args = Args::parse();
    let classes: Vec<String> = serde_json::from_slice(&std::fs::read(&args.classes)?)?;
    let mut shares: BTreeMap<String, f64> = [("standard", 0.5), ("highlander", 0.25), ("commander", 0.25)]
        .into_iter()
        .map(|(n, w)| (n.to_owned(), w))
        .collect();
    for (name, value) in pairs(&args.shares)? {
        shares.insert(name, value.parse()?);
    }
    let sources = group_by_format(read_source(&args.data, args.threads)?);
    if sources.keys().ne(shares.keys()) {
        bail!("formats in the data {:?} differ from the shares {:?}", sources.keys(), shares.keys());
    }
    let params = Params {
        shares,
        new_decks: args.new_decks.iter().cloned().collect::<BTreeSet<_>>(),
        new_deck_factor: args.new_deck_factor,
        new_deck_cap: args.new_deck_cap,
    };
    let Plan { games, report } = plan(&sources, &classes, &params)?;
    let flat = Plan { games: games.clone(), report: report.clone() };
    let sources_json: BTreeMap<String, Value> = flat
        .flat()?
        .into_iter()
        .map(|(id, line)| (id.to_string(), serde_json::to_value(line).expect("plain data")))
        .collect();
    let plan_json = json!({
        "version": 1,
        "classes": classes,
        "unknown_index": classes.len(),
        "new_decks": args.new_decks,
        "games": sources_json,
        "report": report,
    });
    std::fs::write(&args.out, serde_json::to_vec(&plan_json)?)?;
    println!("{}", serde_json::to_string_pretty(&plan_json["report"])?);
    Ok(())
}
