//! Strict readers for v4 deck files and historical numeric lists. Preserve
//! each row, even when two historical runs reuse the same key.
use super::{CardIndex, Copies, Deck, Source};
use anyhow::{Context as _, Result, ensure};
use baylee_cards::deckgen::strategy::compute_multiset;
use baylee_cards::formats::{Shape, is_basic_land, shape_of};
use baylee_train::housedeck::HouseDeck;
use baylee_train_ops::files::hex;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Manifest,
    Catalog,
    Run,
}

fn text<'a>(value: &'a Value, field: &str) -> Result<&'a str> {
    value[field]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .with_context(|| format!("missing or invalid {field}"))
}

fn digest(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn manifest_deck(row: &Value, root: &Path) -> Result<(Copies, Vec<CardIndex>)> {
    let path = root.join(text(row, "path")?);
    let raw = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    if let Some(expected) = row.get("sha256") {
        ensure!(
            expected.as_str() == Some(digest(raw.as_bytes()).as_str()),
            "deck file sha256 mismatch"
        );
    }
    // HouseDeck::parse_any accepts a deckio import with skipped lines. Here
    // an incomplete list could falsely qualify a deck as unseen.
    if !raw
        .lines()
        .any(|line| line.trim_start().starts_with("[deck:"))
    {
        let baylee_deckio::Import::Read { read, .. } = baylee_deckio::import(&raw)? else {
            anyhow::bail!("expected a local deck file");
        };
        ensure!(read.skipped.is_empty(), "deck import skipped lines");
    }
    let deck = HouseDeck::parse_any(text(row, "id")?, &raw)?.deck;
    let main: Vec<_> = deck.main.iter().map(|card| card.index).collect();
    let mut commanders: Vec<_> = deck.commanders.iter().map(|card| card.index).collect();
    commanders.sort_unstable();
    if let Some(list) = row.get("commanders") {
        let mut declared = list
            .as_array()
            .context("invalid commanders")?
            .iter()
            .map(|name| {
                name.as_str()
                    .and_then(baylee_cards::decks::by_name)
                    .context("unknown commander in manifest")
            })
            .collect::<Result<Vec<_>>>()?;
        declared.sort_unstable();
        ensure!(
            commanders == declared,
            "commander list differs from manifest"
        );
    }
    Ok((compute_multiset(&main, &[]), commanders))
}

fn catalog_deck(row: &Value) -> Result<(Copies, Vec<CardIndex>)> {
    let mut copies = Copies::new();
    for (key, value) in row["main"].as_object().context("missing main counts")? {
        let card = CardIndex::new(key.parse()?);
        ensure!(card.get().to_string() == *key, "invalid card index {key}");
        let n = u32::try_from(value.as_u64().context("invalid copy count")?)?;
        ensure!(n > 0, "zero copies");
        copies.insert(card, n);
    }
    let leaders =
        serde_json::from_value(row["commanders"].clone()).context("invalid commanders")?;
    Ok((copies, leaders))
}

impl Deck {
    fn parse(row: &Value, kind: Kind, root: &Path) -> Result<Self> {
        let flat = kind == Kind::Run;
        let id = text(row, if flat { "key" } else { "id" })?.to_owned();
        let format = if kind == Kind::Manifest || row.get("format").is_some() {
            Some(text(row, "format")?.to_owned())
        } else {
            None
        };
        let (main, mut commanders) = match kind {
            Kind::Manifest => manifest_deck(row, root)?,
            Kind::Catalog => catalog_deck(row)?,
            Kind::Run => {
                ensure!(row.get("commanders").is_none(), "ambiguous flat deck");
                let cards: Vec<CardIndex> = serde_json::from_value(row["cards"].clone())?;
                (compute_multiset(&cards, &[]), vec![])
            }
        };
        let count = main.values().map(|&n| u64::from(n)).sum::<u64>();
        ensure!(
            count > 0 && count <= u64::from(u32::MAX) - 2,
            "invalid main count"
        );
        if let Some(expected) = row.get("main_count") {
            ensure!(
                expected.as_u64() == Some(count),
                "main_count differs from list"
            );
        }
        commanders.sort_unstable();
        ensure!(
            commanders.len() <= 2 && !commanders.windows(2).any(|p| p[0] == p[1]),
            "invalid commander list"
        );
        if let Some(name) = &format {
            let shape = shape_of(name);
            ensure!(
                shape.is_some() || matches!(name.as_str(), "constructed" | "starter_limited"),
                "unknown format {name}"
            );
            ensure!(
                flat || (shape == Some(Shape::Commander)) != commanders.is_empty(),
                "commanders disagree with format {name}"
            );
        }
        let mut all = main.clone();
        for &leader in &commanders {
            *all.entry(leader).or_default() += 1;
        }
        for &card in all.keys() {
            ensure!(
                baylee_cards::by_index(card).is_some(),
                "unknown card index {card}"
            );
        }
        let distinct = all.keys().map(|c| c.get()).collect();
        let mut nonbasic = main;
        nonbasic.retain(|&card, _| !is_basic_land(card));
        ensure!(
            !nonbasic.is_empty(),
            "no nonbasic main deck cards to compare"
        );
        Ok(Self {
            id,
            format,
            commanders: (!flat).then_some(commanders),
            all,
            nonbasic,
            distinct,
        })
    }
}

pub(super) fn read(
    path: &Path,
    root: &Path,
    split: Option<&str>,
    candidate: bool,
) -> Result<Source> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let data: Value =
        serde_json::from_slice(&bytes).with_context(|| format!("parsing {}", path.display()))?;
    let (kind, rows) = if let Some(catalog) = data.get("existing_decks") {
        ensure!(
            data.get("decks").is_none()
                && data["manifest_rejected"]
                    .as_array()
                    .is_some_and(Vec::is_empty),
            "{}: ambiguous or incomplete catalog",
            path.display()
        );
        (Kind::Catalog, catalog)
    } else {
        let rows = &data["decks"];
        if rows[0].get("cards").is_some() {
            ensure!(!candidate, "candidates need format and commander roles");
            (Kind::Run, rows)
        } else {
            (Kind::Manifest, rows)
        }
    };
    let rows = rows
        .as_array()
        .with_context(|| format!("{} missing decks", path.display()))?;
    if kind == Kind::Run {
        if let Some(count) = data.get("accepted_deck_count") {
            ensure!(
                *count == rows.len(),
                "{}: incomplete run deck list",
                path.display()
            );
        }
        if let Some(keys) = data.get("accepted_deck_keys") {
            let keys = keys.as_array().context("invalid accepted_deck_keys")?;
            ensure!(
                keys.iter().eq(rows.iter().map(|row| &row["key"])),
                "{}: run deck keys differ from accepted_deck_keys",
                path.display()
            );
        }
    }
    let split = split.filter(|_| candidate || kind == Kind::Manifest);
    let mut manifest_rows = (candidate && kind == Kind::Manifest).then(Vec::new);
    let mut decks = Vec::new();
    let mut ids = BTreeSet::new();
    let mut seal = Sha256::new();
    for (i, row) in rows.iter().enumerate() {
        let label = || format!("{} deck {i}", path.display());
        if candidate {
            let id = text(row, "id").with_context(label)?;
            ensure!(ids.insert(id), "duplicate candidate key {id}");
        }
        if kind != Kind::Run {
            let name = text(row, "split").with_context(label)?;
            if split.is_some_and(|s| s != name) {
                continue;
            }
        }
        let deck = Deck::parse(row, kind, root)
            .with_context(|| format!("{} ({})", label(), row.get("id").unwrap_or(&row["key"])))?;
        // A manifest hash alone does not seal the contents of its external deck files.
        seal.update(serde_json::to_vec(&(
            &deck.id,
            &deck.format,
            &deck.all,
            &deck.commanders,
        ))?);
        if let Some(selected) = &mut manifest_rows {
            selected.push(row.clone());
        }
        decks.push(deck);
    }
    ensure!(
        !decks.is_empty(),
        "{} no decks for selected split",
        path.display()
    );
    let receipt = json!({"path": path, "sha256": digest(&bytes), "kind": kind, "split": split,
        "entries": rows.len(), "compared": decks.len(), "normalized_decks_sha256": hex(&seal.finalize())});
    Ok(Source {
        receipt,
        decks,
        manifest_rows,
    })
}
