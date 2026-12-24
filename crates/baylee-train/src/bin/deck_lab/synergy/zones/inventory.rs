//! Inventory only. Do not select, compare or score a card here.
use super::{TrainingMain, Zones, checked};
use crate::synergy::{Corpus, training_only};
use anyhow::{Context as _, Result, ensure};
use baylee_train::working::repo_root;
use baylee_train_ops::files::hex;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;

#[derive(Deserialize)]
struct Manifest {
    decks: Vec<Sections>,
}

#[derive(Deserialize)]
struct Sections {
    deck_hash: String,
    sideboard_supported: bool,
    sideboard_count: usize,
}

struct Inventory {
    available: Vec<(TrainingMain, Zones)>,
    omitted: usize,
    held_side: usize,
    digest: String,
}

pub(crate) fn available() -> Result<Vec<(TrainingMain, Zones)>> {
    Ok(inventory()?.available)
}

fn inventory() -> Result<Inventory> {
    let root = repo_root();
    let raw = fs::read(root.join("data/decks/manifest.v4.json"))?;
    ensure!(
        hex(&Sha256::digest(&raw))
            == "97892f5a86a5c1708a9bf82de040c5ae7415cec8034e81318a73e518fcb4cdf9"
    );
    let (lists, training) = training_only(serde_json::from_slice(&raw)?, &root)?;
    let train_digest = Sha256::digest(&training);
    ensure!(
        hex(&train_digest) == "6c33e238ed1ad2cd31ac9b1d9d8898578e952fa3bf854beb0f29e633e25336a3"
    );
    let active: Corpus = serde_json::from_slice(&training)?;
    ensure!(lists.len() == 963 && lists.len() == active.decks.len());
    let sections = serde_json::from_slice::<Manifest>(&raw)?
        .decks
        .into_iter()
        .map(|r| (r.deck_hash.clone(), r))
        .collect::<BTreeMap<_, _>>();
    let mut digest = Sha256::new();
    digest.update(b"deck_lab_train_zones_v1");
    digest.update(train_digest);
    let mut available = Vec::new();
    let mut omitted = 0;
    let mut held_side = 0;
    for (entry, list) in active.decks.iter().zip(lists) {
        ensure!(entry.deck_hash == list.deck_hash && entry.similarity_group_id == list.family);
        let side = sections.get(&list.deck_hash).context("missing sections")?;
        // import_decks drops a broken sideboard before writing the house file.
        // An empty saved sideboard in that case cannot establish absence.
        if !side.sideboard_supported {
            omitted += 1;
            continue;
        }
        let text = fs::read_to_string(root.join(&entry.path))?;
        let Some(zones) = checked(&text, &list, side.sideboard_count, active.held_out_every)
            .with_context(|| format!("checking {}", entry.id))?
        else {
            held_side += 1;
            continue;
        };
        digest.update(Sha256::digest(entry.id.as_bytes()));
        digest.update(zones.file_digest);
        available.push((list, zones));
    }
    let digest = hex(&digest.finalize());
    ensure!(
        digest == "a376d55759a09f529f1a5adfdacd4ddade97fe7ac1ce2f22e7851d1adad5131a",
        "eligible registrations changed"
    );
    ensure!((available.len(), omitted, held_side) == (952, 4, 7));
    Ok(Inventory {
        available,
        omitted,
        held_side,
        digest,
    })
}

#[test]
#[ignore = "read only verified training registrations and check their zones"]
fn training_zone_inventory() -> Result<()> {
    let data = inventory()?;
    ensure!(data.available.len() + data.omitted + data.held_side == 963);
    println!(
        "available={} unsupported_sideboard={} held_side={} digest={}",
        data.available.len(),
        data.omitted,
        data.held_side,
        data.digest
    );
    Ok(())
}
