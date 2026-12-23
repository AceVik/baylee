//! Preselect one legal training list per format without observing games.
use super::support;
use crate::synergy::{Model, TrainingMain, training_mains};
use crate::{Checker, Designer, Format, List, Pool, facts, save};
use anyhow::{Result, ensure};
use baylee_cards::deckgen::strategy::compute_deck_hash;
use baylee_train_ops::files::{hex, sha256};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

fn registration(deck: &TrainingMain) -> List {
    let main = deck
        .main
        .iter()
        .flat_map(|(&id, &copies)| std::iter::repeat_n(id, copies as usize))
        .collect();
    List {
        name: format!("Subtype {}", deck.deck_hash),
        main,
        leaders: deck.leaders.clone(),
    }
}

fn screen(
    out: &Path,
    format: Format,
    source: &str,
    lists: &[TrainingMain],
    checker: &Checker<'_>,
    now: &str,
) -> Result<Value> {
    // Legality and the designer's supported card set only. No ranking,
    // proposal, validation, deck repair or replacement after selection.
    let available = baylee_cards::all()
        .map(|def| def.index)
        .filter(|id| checker.playable(format, *id, now));
    let pool = Pool::from_cards(available, &BTreeSet::new());
    let design = Designer {
        checker,
        format,
        now,
        model: &Model::default(),
        pool: &pool,
        cards: pool.entries.iter().map(|e| (e.card, &e.profile)).collect(),
    };
    let mut eligible = BTreeMap::new();
    let mut families = BTreeSet::new();
    let mut contrasts = 0;
    for deck in lists
        .iter()
        .filter(|d| d.format == source && support(&d.main)[3])
    {
        contrasts += 1;
        let list = registration(deck);
        ensure!(list.hash() == deck.deck_hash, "reconstructed list differs");
        let Ok(checked) = design.checked(&list.rows()) else {
            continue;
        };
        ensure!(checked.hash() == deck.deck_hash, "checked list differs");
        families.insert(deck.family);
        let key = (compute_deck_hash(&deck.main, &[]), &deck.deck_hash);
        ensure!(
            eligible.insert(key, (deck.family, checked)).is_none(),
            "duplicate candidate"
        );
    }
    let selected =
        if let Some(((main_hash, deck_hash), (family, list))) = eligible.first_key_value() {
            let name = format!("{}-base.txt", format.as_str());
            save(out, &name, &design, list)?;
            Some(
                json!({"main_hash":main_hash, "deck_hash":deck_hash, "family":family,
                    "file":name, "sha256":sha256(&out.join(&name))?}),
            )
        } else {
            None
        };
    Ok(json!({
        "format":format.as_str(), "source":source, "contrasts":contrasts,
        "eligible":eligible.len(), "families":families.len(), "selected":selected,
    }))
}

#[test]
#[ignore = "requires a catalog snapshot and a fresh output directory"]
fn select_training_lord_decks() -> Result<()> {
    let path = PathBuf::from(std::env::var("BAYLEE_DECK_FACTS")?);
    let out = PathBuf::from(std::env::var("BAYLEE_DECK_SCREEN_OUT")?);
    let digest = sha256(&path)?;
    let facts = facts::load(&path).map_err(anyhow::Error::msg)?;
    ensure!(digest == sha256(&path)?, "catalog changed while reading");
    let now = facts::now_utc();
    let checker = Checker::new(&facts);
    let (lists, manifest) = training_mains()?;
    ensure!(!lists.is_empty(), "no training lists");
    fs::create_dir(&out)?;
    fs::write(out.join("train.json"), &manifest)?;
    let mut formats = vec![];
    for (format, source) in [
        (Format::Standard, "constructed"),
        (Format::Highlander, "highlander"),
        (Format::Commander, "commander"),
    ] {
        let result = screen(&out, format, source, &lists, &checker, &now)?;
        println!("{result}");
        formats.push(result);
    }
    let receipt = json!({
        "schema":"subtype_screen_v1", "checked_at":now, "catalog":facts.version(),
        "fetched":facts.fetched, "facts_sha256":digest, "training_lists":lists.len(),
        "training_manifest_sha256":hex(&Sha256::digest(&manifest)), "formats":formats
    });
    fs::write(
        out.join("screen.json"),
        serde_json::to_vec_pretty(&receipt)?,
    )?;
    Ok(())
}
