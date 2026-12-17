//! P4 of `MANA-V2-DECISION`: do the decks a training set seated also sit in
//! the gate or in the held-out (`t-*`) sets?
//!
//! `leakage` compares the decks of training sets with the decks of the gate
//!   and of the held-out sets (identical, or `decksplit::NEAR` of the distinct
//!   cards) and writes a report plus an exclusion list. It reads, and writes
//!   nothing under, any shard directory.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context as _, bail, ensure};
use baylee_train::decksplit::{Cards, Excluded};
use rayon::prelude::*;
use serde_json::{Value, json};

/// A deck key made by the generator (`g00042`), and its index.
fn generated_index(key: &str) -> Option<u64> {
    key.strip_prefix('g')?.parse().ok()
}

/// Whether a training run leaves the deck out: every tenth generated one.
fn held_out(key: &str, flagged: Option<bool>) -> bool {
    flagged.unwrap_or_else(|| generated_index(key).is_some_and(|n| n % 10 == 9))
}

#[allow(
    clippy::struct_excessive_bools,
    reason = "four independent findings about one deck"
)]
struct Deck {
    cards: Cards,
    leaks: bool,
    exact_gate: bool,
    near_gate: bool,
    exact_val: bool,
    near_val: bool,
    gate_share: f64,
    val_share: f64,
}

/// What a set seated, and how it is known.
struct SetDecks {
    /// `games` (a game log says what was seated) or `eligible` (the log is
    /// dropped: every deck a training run may seat, a bound from above).
    mode: &'static str,
    decks: BTreeMap<String, Vec<u32>>,
    /// Seats per deck key, from the games, where they are known.
    seats: BTreeMap<String, u64>,
    games: Vec<(u64, Vec<String>)>,
}

fn read_set(dir: &Path, shape_commander: bool) -> anyhow::Result<SetDecks> {
    let run: Value = serde_json::from_slice(&std::fs::read(dir.join("run.json"))?)
        .with_context(|| format!("reading {}/run.json", dir.display()))?;
    let mut all = BTreeMap::new();
    let mut flags = BTreeMap::new();
    for deck in run["decks"].as_array().into_iter().flatten() {
        let Some(key) = deck["key"].as_str() else {
            continue;
        };
        let mut cards: Cards = deck["cards"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| u32::try_from(c.as_u64()?).ok())
            .collect();
        cards.sort_unstable();
        all.insert(key.to_owned(), cards);
        flags.insert(key.to_owned(), deck["held_out"].as_bool());
    }
    let log = dir.join("games.jsonl");
    // A regenerated run (`selfplay --games 1`) has a log of one game that
    // says nothing about what the original seated.
    if log.exists() && run["games"].as_u64().unwrap_or(0) >= 10 {
        let mut seats = BTreeMap::new();
        let mut games = Vec::new();
        for line in std::fs::read_to_string(&log)?.lines() {
            // A cut-off log may end in half a line.
            let Ok(game) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let keys: Vec<String> = game["decks"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|k| k.as_str().map(str::to_owned))
                .collect();
            for key in &keys {
                *seats.entry(key.clone()).or_insert(0) += 1;
            }
            games.push((game["i"].as_u64().unwrap_or(0), keys));
        }
        let decks = all
            .into_iter()
            .filter(|(key, _)| seats.contains_key(key))
            .collect();
        return Ok(SetDecks {
            mode: "games",
            decks,
            seats,
            games,
        });
    }
    let decks = all
        .into_iter()
        .filter(|(key, _)| {
            let generated = generated_index(key).is_some();
            // House decks are Commander-shaped and seat only there.
            (generated || shape_commander) && !held_out(key, flags[key])
        })
        .collect();
    Ok(SetDecks {
        mode: "eligible",
        decks,
        seats: BTreeMap::new(),
        games: Vec::new(),
    })
}

fn judge(
    decks: &BTreeMap<String, Vec<u32>>,
    gate: &Excluded,
    val: &Excluded,
) -> BTreeMap<String, Deck> {
    decks
        .par_iter()
        .map(|(key, cards)| {
            let (gate_share, exact_gate) = gate.closest(cards);
            let (val_share, exact_val) = val.closest(cards);
            let near = |share: f64| share >= baylee_train::decksplit::NEAR;
            (
                key.clone(),
                Deck {
                    cards: cards.clone(),
                    leaks: exact_gate || exact_val || near(gate_share) || near(val_share),
                    exact_gate,
                    near_gate: !exact_gate && near(gate_share),
                    exact_val,
                    near_val: !exact_val && near(val_share),
                    gate_share,
                    val_share,
                },
            )
        })
        .collect()
}

/// The catalogue entries of a set (dominated situations with their game and
/// seat) as `(game index, seat)`.
fn catalogue(path: &Path) -> Vec<(u64, usize)> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let v: Value = serde_json::from_str(line).ok()?;
            Some((
                v["input"].as_u64()?,
                usize::try_from(v["seat"].as_u64()?).ok()?,
            ))
        })
        .collect()
}

#[allow(clippy::cast_precision_loss, reason = "counts")]
fn ratio(n: u64, d: u64) -> f64 {
    n as f64 / d.max(1) as f64
}

/// Compares `train` run directories with the gate and held-out runs.
///
/// `shards` is the directory holding `<set>/catalogue.jsonl` for the sets
/// whose games are kept (read only).
///
/// # Errors
/// An unreadable run directory.
#[allow(
    clippy::too_many_lines,
    reason = "one report, its sections in the order they are written"
)]
pub fn leakage(
    gate: &[PathBuf],
    val: &[PathBuf],
    train: &[PathBuf],
    shards: Option<&Path>,
    out_json: &Path,
    out_exclude: &Path,
) -> anyhow::Result<()> {
    let gate = Excluded::read(gate)?;
    let val = Excluded::read(val)?;
    eprintln!(
        "[leakage] gate decks {}, held-out decks {}",
        gate.len(),
        val.len()
    );
    let mut report = Vec::new();
    let mut exclude = serde_json::Map::new();
    for dir in train {
        let name = dir
            .file_name()
            .and_then(|n| n.to_str())
            .context("a run directory name")?
            .to_owned();
        let set = read_set(dir, name.contains("cmd"))?;
        let judged = judge(&set.decks, &gate, &val);
        let count = |f: &dyn Fn(&Deck) -> bool| judged.values().filter(|d| f(d)).count();
        let leaking_keys: Vec<&String> = judged
            .iter()
            .filter(|(_, d)| d.leaks)
            .map(|(k, _)| k)
            .collect();
        let generated_leaks = leaking_keys
            .iter()
            .filter(|k| generated_index(k).is_some())
            .count();
        let mut entry = json!({
            "set": name,
            "mode": set.mode,
            "decks": judged.len(),
            "identical_gate": count(&|d| d.exact_gate),
            "near_gate": count(&|d| d.near_gate),
            "identical_heldout": count(&|d| d.exact_val),
            "near_heldout": count(&|d| d.near_val),
            "leaking_decks": leaking_keys.len(),
            "leaking_generated_decks": generated_leaks,
            "leaking_house_decks": leaking_keys.len() - generated_leaks,
            "leaking_keys": leaking_keys,
            "closest_share_gate_generated": judged.iter().filter(|(k, _)| generated_index(k).is_some())
                .map(|(_, d)| d.gate_share).fold(0.0, f64::max),
            "closest_share_heldout_generated": judged.iter().filter(|(k, _)| generated_index(k).is_some())
                .map(|(_, d)| d.val_share).fold(0.0, f64::max),
            "decks_cards_checked": judged.values().map(|d| d.cards.len()).sum::<usize>(),
        });
        let mut game_ids: Vec<u64> = Vec::new();
        if set.mode == "games" {
            let seats: u64 = set.seats.values().sum();
            let leaking_seats: u64 = set
                .seats
                .iter()
                .filter(|(k, _)| judged.get(*k).is_some_and(|d| d.leaks))
                .map(|(_, n)| n)
                .sum();
            let leaks = |key: &String| judged.get(key).is_some_and(|d| d.leaks);
            let mut any = 0;
            for (i, keys) in &set.games {
                if keys.iter().any(leaks) {
                    any += 1;
                    game_ids.push(*i);
                }
            }
            let cat = shards.map_or_default(|s| catalogue(&s.join(&name).join("catalogue.jsonl")));
            let by_game: BTreeMap<u64, &Vec<String>> =
                set.games.iter().map(|(i, k)| (*i, k)).collect();
            let cat_leaking = cat
                .iter()
                .filter(|(input, seat)| {
                    by_game
                        .get(input)
                        .and_then(|keys| keys.get(*seat))
                        .is_some_and(&leaks)
                })
                .count();
            let object = entry.as_object_mut().context("object")?;
            object.insert("games".into(), json!(set.games.len()));
            object.insert("seats".into(), json!(seats));
            object.insert(
                "seat_share_leaking".into(),
                json!(ratio(leaking_seats, seats)),
            );
            object.insert(
                "game_share_with_leaking_seat".into(),
                json!(ratio(any, set.games.len() as u64)),
            );
            object.insert("catalogue_rows".into(), json!(cat.len()));
            object.insert(
                "catalogue_share_from_leaking_seats".into(),
                json!(ratio(cat_leaking as u64, cat.len() as u64)),
            );
        }
        if !leaking_keys.is_empty() {
            let level = if set.mode == "games" { "game" } else { "set" };
            exclude.insert(
                name.clone(),
                json!({
                    "level": level,
                    "leaking_deck_keys": entry["leaking_keys"],
                    "game_indices": game_ids,
                }),
            );
        }
        eprintln!(
            "[leakage] {name}: {} decks, {} leak ({generated_leaks} generated)",
            judged.len(),
            leaking_keys.len()
        );
        report.push(entry);
    }
    let all: BTreeSet<&str> = report.iter().filter_map(|r| r["set"].as_str()).collect();
    ensure!(all.len() == report.len(), "two training runs with one name");
    if let Some(parent) = out_json.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(
        out_json,
        serde_json::to_string_pretty(&json!({
            "near": baylee_train::decksplit::NEAR,
            "measure": "distinct cards in common over distinct cards in either deck",
            "gate_decks": gate.len(),
            "heldout_decks": val.len(),
            "sets": report,
        }))?,
    )?;
    std::fs::write(
        out_exclude,
        serde_json::to_string_pretty(&json!({
            "note": "Exclusion list only: no shard was changed. `set` level = the whole set (its games were dropped, rows cannot be mapped to seats); `game` level = drop rows of the listed game indices (games.jsonl `i`).",
            "sets": exclude,
        }))?,
    )?;
    if report.is_empty() {
        bail!("no training run given");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generator_keys_are_told_from_house_decks_and_every_tenth_is_held_out() {
        assert_eq!(generated_index("g00009"), Some(9));
        assert_eq!(generated_index("breya+working"), None);
        assert!(held_out("g00019", None));
        assert!(!held_out("g00018", None));
        assert!(!held_out("breya+working", None));
        assert!(!held_out("g00019", Some(false)));
    }
}
