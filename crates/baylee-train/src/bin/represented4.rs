//! Which live decks a model can play without an `unrepresented rule` abort,
//! and the manifests without the others.
//!
//! eval4 packs every rule reference the encoder emits against the rule roots
//! of the model's `card_structure.json`; a key in neither the model nor the
//! rules it leaves out on purpose aborts the run (`netplay4::structure::pack`).
//! The encoder keys an ability `a/<card>/<face>/<index>`. For a Room (a card
//! with one shared type line) with both doors unlocked the engine's ability
//! list is the card-level list, so the index of the second door's ability
//! runs past the face's own list and the key names no root (`a/29105/0/1`,
//! Funeral Room). This reads the model's roots and, for every card of a deck,
//! asks whether every key the encoder can emit for it is a root of the model.
//!
//! A card the model does not know at all is not a hazard: its references are
//! left out, as the policy `--catalog-superset` says.
//!
//! Writes `manifest.<variant>.represented.json` and the matching weights files
//! next to each input manifest, and prints a report.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use baylee_cards_pool as _;
use baylee_train::housedeck::HouseDeck;
use clap::Parser;
use serde_json::{Value, json};

#[derive(Parser)]
#[command(about = "Drops live decks whose cards the model's rule roots cannot represent")]
struct Args {
    /// The model's `card_structure.json`.
    #[arg(long)]
    structure: PathBuf,
    /// Manifests to filter; each gets a `.represented.json` sibling and its
    /// weights files (`weights.<variant>.<split>.json`) are filtered too.
    #[arg(long, required = true)]
    manifest: Vec<PathBuf>,
    /// Deck files (`runner-decks/*.txt`) to check and report only.
    #[arg(long)]
    check_deck: Vec<PathBuf>,
    /// Write the filtered files; without it only the report is printed.
    #[arg(long)]
    write: bool,
}

/// The cards of `deck` with a key the encoder can emit and the model lacks.
fn hazards(deck: &HouseDeck, roots: &BTreeSet<String>) -> BTreeMap<u32, Vec<String>> {
    let mut out = BTreeMap::new();
    for idx in deck.distinct() {
        let id = idx.get();
        let Some(def) = baylee_cards::by_index(idx) else {
            continue;
        };
        // A card the model never saw is left out whole, not an error.
        if !roots.contains(&format!("c/{id}/0")) {
            continue;
        }
        let mut missing = Vec::new();
        for face in 0..def.faces.len() {
            let own = if def.has_shared_type_line() {
                def.faces[face].abilities.len()
            } else {
                def.abilities_for_face(face).len()
            };
            // Both doors unlocked: the card-level list indexes the abilities.
            let reach = if def.has_shared_type_line() {
                own.max(def.abilities.len())
            } else {
                own
            };
            for i in 0..reach {
                let key = format!("a/{id}/{face}/{i}");
                if !roots.contains(&key) {
                    missing.push(key);
                }
            }
        }
        if !missing.is_empty() {
            out.insert(id, missing);
        }
    }
    out
}

fn name_of(id: u32) -> String {
    baylee_cards::by_index(baylee_core::ids::CardIndex::new(id))
        .map_or_else(|| id.to_string(), |d| d.name().to_owned())
}

fn read_json(path: &Path) -> Result<Value> {
    serde_json::from_slice(&std::fs::read(path).with_context(|| path.display().to_string())?)
        .with_context(|| path.display().to_string())
}

fn main() -> Result<()> {
    let args = Args::parse();
    let forest = read_json(&args.structure)?;
    let roots: BTreeSet<String> = forest["roots"]
        .as_object()
        .context("no roots in the structure")?
        .keys()
        .cloned()
        .collect();
    let mut causes: BTreeMap<u32, usize> = BTreeMap::new();
    for manifest_path in &args.manifest {
        let mut manifest = read_json(manifest_path)?;
        let decks = manifest["decks"].as_array().context("no decks")?.clone();
        let mut kept = Vec::new();
        let mut dropped: BTreeSet<String> = BTreeSet::new();
        let mut per_split: BTreeMap<(String, bool), usize> = BTreeMap::new();
        for entry in decks {
            let path = entry["path"].as_str().context("deck path")?;
            let text = std::fs::read_to_string(path).with_context(|| path.to_owned())?;
            let id = entry["id"].as_str().unwrap_or(path).to_owned();
            let deck = HouseDeck::parse_any(&id, &text)?;
            let bad = hazards(&deck, &roots);
            let split = entry["split"].as_str().unwrap_or("").to_owned();
            *per_split.entry((split, !bad.is_empty())).or_default() += 1;
            if bad.is_empty() {
                kept.push(entry);
            } else {
                for card in bad.keys() {
                    *causes.entry(*card).or_default() += 1;
                }
                println!(
                    "drop {id}: {}",
                    bad.iter()
                        .map(|(c, k)| format!("{} ({c}) {}", name_of(*c), k.join(",")))
                        .collect::<Vec<_>>()
                        .join("; ")
                );
                dropped.insert(id);
            }
        }
        println!("{}:", manifest_path.display());
        for ((split, bad), n) in &per_split {
            println!(
                "  split {split:5} {}: {n}",
                if *bad { "dropped" } else { "kept" }
            );
        }
        let stem = manifest_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        let dir = manifest_path.parent().context("manifest dir")?;
        manifest["decks"] = Value::Array(kept);
        if let Some(obj) = manifest.as_object_mut() {
            obj.insert(
                "represented_against".into(),
                json!(args.structure.display().to_string()),
            );
            if let Some(v) = obj
                .get("variant")
                .and_then(Value::as_str)
                .map(str::to_owned)
            {
                obj.insert("variant".into(), json!(format!("{v}.represented")));
            }
        }
        if args.write {
            let out = dir.join(format!("{stem}.represented.json"));
            std::fs::write(&out, serde_json::to_string_pretty(&manifest)? + "\n")?;
            println!("  wrote {}", out.display());
            let variant = stem.strip_prefix("manifest.").unwrap_or(stem);
            for split in ["train", "test"] {
                let weights = dir.join(format!("weights.{variant}.{split}.json"));
                if let Ok(mut w) = read_json(&weights) {
                    if let Some(obj) = w.as_object_mut() {
                        obj.retain(|k, _| !dropped.contains(k));
                    }
                    let out = dir.join(format!("weights.{variant}.represented.{split}.json"));
                    std::fs::write(&out, serde_json::to_string_pretty(&w)? + "\n")?;
                    println!("  wrote {}", out.display());
                }
            }
        }
    }
    for (card, n) in &causes {
        println!("cause: {} ({card}) in {n} deck(s)", name_of(*card));
    }
    for path in &args.check_deck {
        let text = std::fs::read_to_string(path)?;
        let deck = HouseDeck::parse_any("check", &text)?;
        let bad = hazards(&deck, &roots);
        if bad.is_empty() {
            println!("deck ok: {}", path.display());
        } else {
            println!("DECK NOT REPRESENTED: {} {bad:?}", path.display());
        }
    }
    Ok(())
}
