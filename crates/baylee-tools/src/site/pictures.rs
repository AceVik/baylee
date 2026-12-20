//! Holds the card pictures a client had loaded while a scene was filmed to
//! the rule of the showcase decks: no Universes Beyond printing, no Secret
//! Lair one, no name other than the card's own.
//!
//! [`super::showcase`] proves the decks a picture is dealt from. That does
//! not cover a screen that draws a card nobody dealt: the deck builder's
//! pool, a search, a preview. So the scene asks its client for every card
//! picture it holds (`POST /images {"pictures":true}`, a superset of what is
//! on screen), writes the answer down, and this check reads it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::BufRead;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;

use super::{bulk, showcase};

#[derive(clap::Args)]
pub(super) struct Args {
    /// The scenes' `pictures.json` files, as the harness answered them.
    #[arg(required = true)]
    files: Vec<PathBuf>,
    /// Scryfall's `default-cards` bulk data, JSON lines, plain or gzip.
    #[arg(long)]
    bulk: Option<PathBuf>,
    /// Download Scryfall's current `default-cards` bulk data first (kept in
    /// `target/site-cache` for the next run).
    #[arg(long)]
    fetch_bulk: bool,
}

/// The Scryfall id in a picture's address, its file name without extension
/// (`https://cards.scryfall.io/normal/front/8/e/<id>.jpg?<when>`).
fn printing(address: &str) -> Option<&str> {
    let path = address.split(['?', '#']).next()?;
    let id = path.rsplit('/').next()?.split('.').next()?;
    bulk::valid_uuid(id).then_some(id)
}

/// Every printing one answer names, and whether the client was still
/// waiting for a picture when it answered.
fn read(text: &str) -> Result<(BTreeSet<String>, u64)> {
    let answer: Value = serde_json::from_str(text)?;
    let pictures = answer["pictures"]
        .as_array()
        .context("no `pictures` in the answer: ask `/images` with {\"pictures\":true}")?;
    let mut ids = BTreeSet::new();
    for address in pictures {
        let address = address.as_str().context("a picture has an address")?;
        // The printed card back belongs to no printing.
        if address.contains("backs.scryfall.io") {
            continue;
        }
        ids.insert(
            printing(address)
                .with_context(|| format!("{address} names no printing"))?
                .to_owned(),
        );
    }
    Ok((ids, answer["waiting"].as_u64().unwrap_or(u64::MAX)))
}

/// One line per printing shown, or why it may not be.
fn judge(id: &str, card: Option<&Value>) -> Result<String, String> {
    let Some(card) = card else {
        return Err(format!("{id}: not in the bulk data, so nobody can vouch"));
    };
    let name = bulk::string(card, "name").unwrap_or(id);
    let why = showcase::crossover(card);
    if !why.is_empty() {
        return Err(format!("{name}: {}", why.join("; ")));
    }
    let field = |key| bulk::string(card, key).unwrap_or("?");
    Ok(format!(
        "{name} ({}) {}, {}",
        field("set").to_ascii_uppercase(),
        field("collector_number"),
        field("artist"),
    ))
}

pub(super) fn run(root: &Path, args: &Args) -> Result<()> {
    let data = match (&args.bulk, args.fetch_bulk) {
        (Some(path), _) => root.join(path),
        (None, true) => bulk::fetch_bulk(&root.join("target/site-cache"))?,
        (None, false) => {
            bail!("name the bulk data: --bulk <default-cards.jsonl[.gz]> or --fetch-bulk")
        }
    };
    let mut scenes = Vec::new();
    for path in &args.files {
        let text = fs::read_to_string(path).with_context(|| path.display().to_string())?;
        let (ids, waiting) = read(&text).with_context(|| path.display().to_string())?;
        scenes.push((path, ids, waiting));
    }
    let wanted: BTreeSet<&String> = scenes.iter().flat_map(|(_, ids, _)| ids).collect();
    let mut cards = BTreeMap::new();
    for (number, line) in bulk::open(&data)?.lines().enumerate() {
        let Some(card) = bulk::payload(&line?, number + 1)? else {
            continue;
        };
        if let Some(id) = bulk::string(&card, "id").map(str::to_owned)
            && wanted.contains(&id)
        {
            cards.insert(id, card);
        }
    }
    let mut refused = 0;
    for (path, ids, waiting) in &scenes {
        println!("{}: {} printing(s)", path.display(), ids.len());
        if *waiting != 0 {
            eprintln!("  {waiting} picture(s) had not arrived");
            refused += 1;
        }
        for id in ids {
            match judge(id, cards.get(id)) {
                Ok(line) => println!("  {line}"),
                Err(why) => {
                    eprintln!("  REFUSED {why}");
                    refused += 1;
                }
            }
        }
    }
    ensure!(
        refused == 0,
        "{refused} problem(s): these scenes may not be published"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SOL_RING: &str = "8ee443cc-e17a-493b-9c93-1f9e141a30e4";

    #[test]
    fn an_answer_names_its_printings_and_what_it_still_waits_for() {
        let answer = json!({
            "waiting": 1,
            "pictures": [
                format!("https://cards.scryfall.io/normal/front/8/e/{SOL_RING}.jpg?1699"),
                "https://backs.scryfall.io/normal/0/a/0aeebaf5-8c7d-4636-9e82-8c27447861f7.jpg",
            ],
        });
        let (ids, waiting) = read(&answer.to_string()).unwrap();
        assert_eq!(ids.into_iter().collect::<Vec<_>>(), [SOL_RING]);
        assert_eq!(waiting, 1);
        assert!(read(r#"{"images":3}"#).is_err(), "the short answer is none");
        let nameless = json!({"waiting": 0, "pictures": ["https://example.org/cat.jpg"]});
        assert!(read(&nameless.to_string()).is_err());
    }

    #[test]
    fn a_crossover_and_an_unknown_printing_are_refused() {
        let card = json!({
            "id": SOL_RING, "name": "Sol Ring", "set": "frc", "collector_number": "21",
            "artist": "Mike Bierek", "set_name": "Commander", "lang": "en",
        });
        assert!(
            judge(SOL_RING, Some(&card))
                .unwrap()
                .contains("Sol Ring (FRC) 21")
        );
        let mut marvel = card.clone();
        marvel["promo_types"] = json!(["universesbeyond"]);
        assert!(
            judge(SOL_RING, Some(&marvel))
                .unwrap_err()
                .contains("Universes Beyond")
        );
        let mut named = card;
        named["flavor_name"] = json!("The One Ring");
        assert!(judge(SOL_RING, Some(&named)).is_err());
        assert!(judge(SOL_RING, None).is_err());
    }
}
