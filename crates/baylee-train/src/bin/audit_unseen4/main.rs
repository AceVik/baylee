//! Carve out candidate decks absent from the supplied history. Run offline:
//!
//! ```text
//! audit_unseen4 --history prior/run.json --history pilot-catalog.json \
//!   --candidates manifest.v4.json --split train --near 0.8 --out new-audit
//! manifest_split4 --manifest manifest.v4.json --keys-from new-audit/clean-keys.json \
//!   --from-split train --split g3-holdout --out new-manifest.json
//! ```
//!
//! History accepts v4 manifests, `deck_catalog4` exports and eval4 run.json.
//! Only v4 history manifests are filtered by `--history-split`. Use separate
//! catalog files for pilot training and validation to count both exposures.
//! The run.json file gives all offered decks, including unplayed decks, with command
//! zones folded into the cards. For those rows compare both decks with their
//! commanders included. In other inputs compare main decks without leaders.
//! Exact cards include basics and leaders. For near matches check nonbasic
//! copy counts and the existing distinct-card guard separately. A format or
//! key change never exempts a comparison. Sideboards do not enter either.
//!
//! The report covers only supplied files. It cannot establish that the
//! history covers every ancestor checkpoint or that a deck is legal or strong.

mod input;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use anyhow::{Context as _, Result, ensure};
use baylee_cards::deckgen::strategy::multiset_jaccard;
use baylee_cards_pool as _;
use baylee_core::ids::CardIndex;
use baylee_train::{decksplit, working::repo_root};
use baylee_train_ops::files::atomic_json;
use clap::Parser;
use serde_json::{Value, json};

#[derive(Parser)]
#[command(about = "Audit a v4 candidate pool against historical deck lists")]
struct Args {
    /// Historical v4 manifest, `deck_catalog4` export or eval4 run.json. Repeat for every source.
    #[arg(long, required = true)]
    history: Vec<PathBuf>,
    /// Candidate v4 manifest or `deck_catalog4` export with per-deck format.
    #[arg(long)]
    candidates: PathBuf,
    /// Select only this candidate split. By default include every split.
    #[arg(long)]
    split: Option<String>,
    /// Restrict historical v4 manifests. Catalogs and run.json always count in full.
    #[arg(long)]
    history_split: Option<String>,
    /// Resolve relative deck paths here, as eval4 does at the repository root.
    #[arg(long, default_value_os_t = repo_root())]
    deck_root: PathBuf,
    /// Reject Jaccard similarity at or above this fraction, in (0, 1].
    #[arg(long, default_value_t = decksplit::NEAR)]
    near: f64,
    /// New directory for audit.json, clean-keys.json and, for v4 candidates, clean-manifest.json.
    #[arg(long)]
    out: PathBuf,
}

type Copies = BTreeMap<CardIndex, u32>;

struct Deck {
    id: String,
    format: Option<String>,
    commanders: Option<Vec<CardIndex>>,
    all: Copies,
    nonbasic: Copies,
    distinct: BTreeSet<u32>,
}

struct Source {
    receipt: Value,
    decks: Vec<Deck>,
    manifest_rows: Option<Vec<Value>>,
}

#[derive(Default)]
struct Nearest<'a> {
    score: f64,
    witness: Option<(usize, &'a Deck)>,
}

impl<'a> Nearest<'a> {
    fn note(&mut self, score: f64, source: usize, other: &'a Deck) {
        if score > self.score || self.witness.is_none() {
            self.score = score;
            self.witness = Some((source, other));
        }
    }

    fn report(&self) -> Value {
        json!({"jaccard": self.score, "deck": witness(self.witness)})
    }
}

fn witness(hit: Option<(usize, &Deck)>) -> Value {
    hit.map_or(Value::Null, |(source, deck)| {
        json!({"history_index": source, "id": deck.id, "format": deck.format,
            "commanders": deck.commanders})
    })
}

/// Keep independent witnesses so that a key match cannot hide a closer deck,
/// and a list with different leaders cannot hide a genuine exact match.
fn compare(deck: &Deck, history: &[Source], near: f64) -> (bool, Value) {
    let mut flat = deck.nonbasic.clone();
    for &leader in deck.commanders.iter().flatten() {
        *flat.entry(leader).or_default() += 1;
    }
    let mut key = None;
    let mut exact = None;
    let mut same_cards = None;
    let mut same_commanders = None;
    let mut copies = Nearest::default();
    let mut distinct = Nearest::default();
    for (index, source) in history.iter().enumerate() {
        for other in &source.decks {
            let hit = (index, other);
            if deck.id == other.id {
                key.get_or_insert(hit);
            }
            if deck.commanders == other.commanders
                && deck.commanders.as_ref().is_some_and(|c| !c.is_empty())
            {
                same_commanders.get_or_insert(hit);
            }
            if deck.all == other.all {
                same_cards.get_or_insert(hit);
                if deck.commanders == other.commanders {
                    exact.get_or_insert(hit);
                }
            }
            let main = if other.commanders.is_some() {
                &deck.nonbasic
            } else {
                &flat
            };
            copies.note(multiset_jaccard(main, &other.nonbasic), index, other);
            distinct.note(
                decksplit::share(&deck.distinct, &other.distinct),
                index,
                other,
            );
        }
    }
    let clean =
        key.is_none() && same_cards.is_none() && copies.score < near && distinct.score < near;
    let row = json!({
        "id": deck.id, "format": deck.format, "commanders": deck.commanders,
        "clean": clean, "same_key": witness(key), "exact_main_and_commanders": witness(exact),
        "same_cards": witness(same_cards), "same_commanders": witness(same_commanders),
        "nearest_nonbasic_copies": copies.report(), "nearest_distinct": distinct.report()
    });
    (clean, row)
}

fn run(args: &Args) -> Result<()> {
    ensure!(
        args.near > 0.0 && args.near <= 1.0,
        "--near must be in (0, 1]"
    );
    ensure!(!args.history.is_empty(), "missing history");
    ensure!(!args.out.exists(), "{} already exists", args.out.display());
    let history = args
        .history
        .iter()
        .map(|path| input::read(path, &args.deck_root, args.history_split.as_deref(), false))
        .collect::<Result<Vec<_>>>()?;
    let candidates = input::read(
        &args.candidates,
        &args.deck_root,
        args.split.as_deref(),
        true,
    )?;
    let mut keys = BTreeSet::new();
    let mut by_format: BTreeMap<&str, [usize; 2]> = BTreeMap::new();
    let mut rows = Vec::new();
    for deck in &candidates.decks {
        let (clean, row) = compare(deck, &history, args.near);
        let format = deck.format.as_deref().context("missing candidate format")?;
        let counts = by_format.entry(format).or_default();
        counts[0] += 1;
        if clean {
            keys.insert(deck.id.as_str());
            counts[1] += 1;
        }
        rows.push(row);
    }
    let formats: BTreeMap<_, _> = by_format
        .into_iter()
        .map(|(format, [total, clean])| (format, json!({"total": total, "clean": clean})))
        .collect();
    let report = json!({
        "schema": 1, "near": args.near, "history": history.iter().map(|s| &s.receipt).collect::<Vec<_>>(),
        "candidates": candidates.receipt, "total": rows.len(), "clean": keys.len(),
        "by_format": formats, "decks": rows,
        "scope": "Supplied history only. Compare across formats. Ignore sideboards. A shared leader alone does not exclude a deck. A null commander list means unknown roles in a flat run.json list.",
        "rule": "Exclude matching keys, identical combined cards, or either Jaccard >= near: nonbasic main copies (include leaders for flat history) or all distinct cards."
    });
    std::fs::create_dir(&args.out).with_context(|| format!("creating {}", args.out.display()))?;
    atomic_json(&args.out.join("audit.json"), &report)?;
    atomic_json(&args.out.join("clean-keys.json"), &keys)?;
    if let Some(mut entries) = candidates.manifest_rows {
        entries.retain(|row| row["id"].as_str().is_some_and(|id| keys.contains(id)));
        // Keep the source order and all per-deck metadata. Summary counts
        // and weights in the original manifest describe a different pool.
        atomic_json(
            &args.out.join("clean-manifest.json"),
            &json!({"decks": entries}),
        )?;
    }
    println!(
        "{} of {} decks clear the supplied history",
        keys.len(),
        rows.len()
    );
    Ok(())
}

fn main() -> Result<()> {
    run(&Args::parse())
}
