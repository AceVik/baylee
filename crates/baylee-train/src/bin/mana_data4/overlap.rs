//! P6: do the decks of the held-out half of the judged sets (`a-*` `val/`) also sit in the
//! training half of harvest 3? Read-only. Identical, or `decksplit::NEAR` of the distinct cards.
//!
//! The halves follow `mana_census4 --split-out`: a deck is held out when the SHA-256 of the
//! run's name, a zero byte and the deck's key, read as a little-endian `u64`, is below
//! `val_percent` modulo 100.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, ensure};
use baylee_train::decksplit::{Cards, Excluded, NEAR};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

/// Whether `deck` of `run` is in the held-out half.
pub fn held_out(run: &str, deck: &str, val_percent: u64) -> bool {
    let mut hash = Sha256::new();
    hash.update(run.as_bytes());
    hash.update([0]);
    hash.update(deck.as_bytes());
    let digest = hash.finalize();
    u64::from_le_bytes(digest[..8].try_into().expect("8 bytes")) % 100 < val_percent
}

fn sorted_cards(deck: &Value) -> Cards {
    let mut cards: Cards = deck["cards"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| u32::try_from(c.as_u64()?).ok())
        .collect();
    cards.sort_unstable();
    cards
}

/// Seats per deck key and the cards of each, over the first `first_games` games of a run.
fn seated(dir: &Path, first_games: u64) -> anyhow::Result<BTreeMap<String, (Cards, u64)>> {
    let run: Value = serde_json::from_slice(&std::fs::read(dir.join("run.json"))?)?;
    let cards: BTreeMap<String, Cards> = run["decks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|d| Some((d["key"].as_str()?.to_owned(), sorted_cards(d))))
        .collect();
    let mut seats: BTreeMap<String, (Cards, u64)> = BTreeMap::new();
    for line in std::fs::read_to_string(dir.join("games.jsonl"))?.lines() {
        let Ok(game) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if game["i"].as_u64().unwrap_or(u64::MAX) >= first_games {
            continue;
        }
        for key in game["decks"].as_array().into_iter().flatten() {
            let key = key.as_str().context("deck key")?;
            let own = cards.get(key).with_context(|| format!("deck {key} not in run.json"))?;
            seats.entry(key.to_owned()).or_insert_with(|| (own.clone(), 0)).1 += 1;
        }
    }
    Ok(seats)
}

/// `val` is `name=directory:first_games`; `reports` the `reports/` of harvest 3.
pub fn overlap(val: &[String], reports: &Path, val_percent: u64, out: &Path) -> anyhow::Result<()> {
    let mut train: Vec<Cards> = Vec::new();
    let mut train_sets = 0_usize;
    let mut files: Vec<PathBuf> = std::fs::read_dir(reports)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().ends_with(".decks.json")))
        .collect();
    files.sort();
    for file in &files {
        let name = file.file_name().expect("name").to_string_lossy().replace(".decks.json", "");
        let report: Value = serde_json::from_slice(&std::fs::read(file)?)?;
        train_sets += 1;
        for deck in report["decks"].as_array().into_iter().flatten() {
            if !held_out(&name, deck["key"].as_str().context("key")?, val_percent) {
                train.push(sorted_cards(deck));
            }
        }
    }
    ensure!(!train.is_empty(), "no training decks in {}", reports.display());
    let excluded = Excluded::from_lists(train.iter().cloned());
    let mut result = serde_json::Map::new();
    for spec in val {
        let (name, rest) = spec.split_once('=').context("name=dir:games")?;
        let (dir, games) = rest.rsplit_once(':').context("name=dir:games")?;
        let seats = seated(Path::new(dir), games.parse()?)?;
        let judged: Vec<(&String, f64, bool, u64)> = seats
            .iter()
            .filter(|(key, _)| held_out(name, key, val_percent))
            .map(|(key, (cards, n))| {
                let (share, exact) = excluded.closest(cards);
                (key, share, exact, *n)
            })
            .collect();
        let all_seats: u64 = judged.iter().map(|d| d.3).sum();
        let hit = |d: &&(&String, f64, bool, u64)| d.2 || d.1 >= NEAR;
        let leaking: Vec<_> = judged.iter().filter(hit).collect();
        result.insert(
            name.to_owned(),
            json!({
                "seated_decks": seats.len(), "held_out_decks": judged.len(), "held_out_seats": all_seats,
                "identical": judged.iter().filter(|d| d.2).count(),
                "near_or_identical": leaking.len(),
                "seats_of_those": leaking.iter().map(|d| d.3).sum::<u64>(),
                "closest_share_of_clean": judged.iter().filter(|d| !hit(d)).map(|d| d.1).fold(0.0_f64, f64::max),
                "leaking_keys": leaking.iter().map(|d| json!({"key": d.0, "share": d.1, "seats": d.3})).collect::<Vec<_>>(),
            }),
        );
    }
    let report = json!({"h3_sets": train_sets, "h3_train_decks": train.len(), "near": NEAR, "val": result});
    std::fs::write(out, serde_json::to_vec_pretty(&report)?)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
