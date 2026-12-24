//! Preselect one legal training list per format without observing games.
use super::support;
use crate::synergy::{Model, TrainingMain, training_mains};
use crate::{Checker, Designer, Format, List, Pool, facts, save};
use anyhow::{Result, ensure};
use baylee_cards::deckgen::strategy::{compute_deck_hash, compute_multiset};
use baylee_train_ops::files::{hex, sha256};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

mod census;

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

fn with_pool<T>(
    format: Format,
    checker: &Checker<'_>,
    now: &str,
    check: impl FnOnce(&Designer<'_>) -> Result<T>,
) -> Result<T> {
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
    check(&design)
}

fn screen(
    out: &Path,
    design: &Designer<'_>,
    source: &str,
    lists: &[TrainingMain],
) -> Result<Value> {
    let format = design.format;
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
            save(out, &name, design, list)?;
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
        let result = with_pool(format, &checker, &now, |d| screen(&out, d, source, &lists))?;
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

fn pinned(path: &Path, key: &str) -> Result<Value> {
    let bytes = fs::read(path)?;
    ensure!(
        hex(&Sha256::digest(&bytes)) == std::env::var(key)?,
        "digest mismatch for {key}"
    );
    Ok(serde_json::from_slice(&bytes)?)
}

#[test]
#[ignore = "requires a pinned training screen and unplayed proposal"]
fn check_training_lord_proposal() -> Result<()> {
    checked_lists(false, |_, _, _| Ok(()))
}

fn checked_lists(
    historical: bool,
    inspect: impl FnOnce(&Designer<'_>, &Value, &[List; 3]) -> Result<()>,
) -> Result<()> {
    let catalog = PathBuf::from(std::env::var("BAYLEE_DECK_FACTS")?);
    let root = PathBuf::from(std::env::var("BAYLEE_DECK_SCREEN_OUT")?);
    let dir = PathBuf::from(std::env::var("BAYLEE_DECK_PROPOSAL")?);
    let screen = pinned(&root.join("screen.json"), "BAYLEE_SCREEN_SHA256")?;
    let report = pinned(&dir.join("result.json"), "BAYLEE_PROPOSAL_SHA256")?;
    let facts = facts::load(&catalog).map_err(anyhow::Error::msg)?;
    let (_, manifest) = training_mains()?;
    let learning = &report["learning"];
    ensure!(
        screen["schema"] == "subtype_screen_v1"
            && report["schema"] == "deck_lab_v1"
            && screen["facts_sha256"] == sha256(&catalog)?
            && screen["catalog"] == facts.version()
            && report["facts_version"] == screen["catalog"]
            && report["normalized_facts_sha256"]
                == hex(&Sha256::digest(serde_json::to_vec(&facts)?))
            && screen["training_manifest_sha256"] == hex(&Sha256::digest(&manifest))
            && learning["manifest_sha256"] == screen["training_manifest_sha256"]
            && learning["train_decks"] == screen["training_lists"]
            && learning["validation"]["val_decks"] == 0,
        "catalog or training input differs"
    );
    let format = [Format::Standard, Format::Highlander, Format::Commander]
        .into_iter()
        .find(|f| report["format"] == f.as_str())
        .ok_or_else(|| anyhow::anyhow!("unknown format"))?;
    let selected = &screen["formats"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("missing format list"))?
        .iter()
        .find(|f| f["format"] == format.as_str())
        .ok_or_else(|| anyhow::anyhow!("unscreened format"))?["selected"];
    ensure!(
        report["source"] == "base"
            && report["decision"] == "untested"
            && report["swaps"].as_array().is_some_and(|s| s.len() == 1)
            && report["control"]["method"] == "same_cut_and_mana_value"
            && report["plan_probe"]["affects_policy"] == false
            && report["selected_hash"] == selected["deck_hash"]
            && report["base"]["deck_hash"] == selected["deck_hash"]
            && sha256(&dir.join("base.txt"))? == selected["sha256"]
            && sha256(&dir.join("selected.txt"))? == selected["sha256"],
        "expected unplayed edits to screened base"
    );
    let now = if historical {
        ensure!(matches!(format, Format::Highlander | Format::Commander));
        report["checked_at"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| anyhow::anyhow!("missing historical check time"))?
            .to_owned()
    } else {
        facts::now_utc()
    };
    with_pool(format, &Checker::new(&facts), &now, |d| {
        let mut distinct = BTreeSet::new();
        let mut lists = Vec::new();
        for (file, role, description) in [
            ("base.txt", "base", &report["base"]),
            ("proposal.txt", "challenger", &report["proposal"]),
            ("control.txt", "control", &report["control"]["list"]),
        ] {
            let list = d.checked(&crate::load(&dir.join(file), format)?)?;
            let hash = list.hash();
            ensure!(
                description["deck_hash"] == hash
                    && report["plan_probe"][role]["deck_hash"] == hash
                    && distinct.insert(hash.clone()),
                "wrong or duplicate {role} list"
            );
            let counts = compute_multiset(&list.main, &[]);
            let flags = support(&counts);
            if !historical {
                println!(
                    "{} {role} {hash} total/source/matching/contrast {flags:?}",
                    format.as_str()
                );
            }
            ensure!(role != "base" || flags[3], "screened contrast missing");
            lists.push(list);
        }
        let lists = lists
            .try_into()
            .map_err(|_| anyhow::anyhow!("expected three lists"))?;
        inspect(d, &report, &lists)
    })
}

fn edit_name(id: super::CardIndex) -> String {
    baylee_cards::decks::whole_name(id)
        .map_or_else(|| baylee_seat::deckbuild::check::name_of(id), str::to_owned)
}

fn checked_edits(report: &Value, lists: &[List; 3]) -> Result<[super::swaps::Measurement; 2]> {
    let edits = super::swaps::measure(lists)?;
    ensure!(
        report["swaps"][0]["remove"] == edit_name(edits[0].cut)
            && report["swaps"][0]["add"] == edit_name(edits[0].add)
            && report["control"]["add"] == edit_name(edits[1].add),
        "recorded edit names differ from the main-deck differences"
    );
    Ok(edits)
}

#[test]
#[ignore = "requires the pinned historical screen and one unplayed proposal"]
fn check_training_lord_swap_delta() -> Result<()> {
    checked_lists(true, |d, report, lists| {
        let edits = checked_edits(report, lists)?;
        let cut = edit_name(edits[0].cut);
        for (role, edit) in ["proposal", "control"].into_iter().zip(edits) {
            println!(
                "{} {role} cut={cut:?} add={:?} before={} after={} outgoing={:+} incoming={:+} total={:+}",
                d.format.as_str(),
                edit_name(edit.add),
                edit.before,
                edit.after,
                edit.outgoing,
                edit.incoming,
                edit.after - edit.before
            );
        }
        Ok(())
    })
}
