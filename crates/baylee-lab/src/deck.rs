//! Deck files, read as `baylee-seat` reads them and sent as the gateway's
//! deck body takes them.

use anyhow::{Context as _, Result, anyhow, bail};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

/// A deck document's text as `{name, cards, sideboard, commanders}`; `name`
/// falls back to `fallback` when the document names itself nothing.
///
/// # Errors
/// When the text is a link rather than a deck, is not a deck, or holds lines
/// the reader could not read.
pub fn body(text: &str, fallback: &str) -> Result<Value> {
    let read = match baylee_deckio::import(text).map_err(|e| anyhow!("the deck: {e:?}"))? {
        baylee_deckio::Import::Read { read, .. } => read,
        baylee_deckio::Import::Source(_) | baylee_deckio::Import::UnknownLink(_) => {
            bail!("that is a link to a deck; export the deck as text and pass the file")
        }
    };
    if !read.skipped.is_empty() {
        let lines: Vec<String> = read
            .skipped
            .iter()
            .map(|skipped| format!("line {}: {}", skipped.line, skipped.text))
            .collect();
        bail!(
            "lines the deck reader could not read: {}",
            lines.join(" | ")
        );
    }
    let stored = read.document.stored();
    // A stored document lists its commanders among its cards; the gateway
    // takes them by name, once.
    let mut leaders = stored.commanders.clone();
    let mut cards = Vec::new();
    for row in &stored.cards {
        let mut row = row.clone();
        if let Some(at) = leaders.iter().position(|name| *name == row.name) {
            leaders.remove(at);
            row.count = row.count.saturating_sub(1);
        }
        if row.count > 0 {
            cards.push(row.to_string());
        }
    }
    let sideboard: Vec<String> = stored.sideboard.iter().map(ToString::to_string).collect();
    Ok(json!({
        "name": stored.name.clone().unwrap_or_else(|| fallback.to_owned()),
        "cards": cards,
        "sideboard": sideboard,
        "commanders": stored.commanders,
    }))
}

/// Every deck file a job names, read once, by the path as the job gave it.
///
/// # Errors
/// When a file cannot be read or is not a deck; the error names the file.
pub fn load_all<'a>(
    paths: impl IntoIterator<Item = &'a String>,
    resolve: impl Fn(&str) -> std::path::PathBuf,
) -> Result<BTreeMap<String, Value>> {
    let mut decks = BTreeMap::new();
    for given in paths {
        if decks.contains_key(given) {
            continue;
        }
        let file = resolve(given);
        let text = std::fs::read_to_string(&file)
            .with_context(|| format!("reading {}", file.display()))?;
        let fallback = Path::new(given)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("Deck");
        let deck = body(&text, fallback).with_context(|| format!("the deck {given}"))?;
        decks.insert(given.clone(), deck);
    }
    Ok(decks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_deck_becomes_a_body() {
        let deck = body("4 Lightning Bolt\n20 Mountain\n", "Red").unwrap();
        assert_eq!(deck["name"], "Red");
        assert_eq!(deck["cards"].as_array().unwrap().len(), 2);
        assert!(deck["sideboard"].as_array().unwrap().is_empty());
        assert!(deck["commanders"].as_array().unwrap().is_empty());
    }

    #[test]
    fn a_link_is_refused() {
        assert!(body("https://moxfield.com/decks/abc", "x").is_err());
    }

    #[test]
    fn load_all_names_the_missing_file() {
        let paths = vec!["nope.txt".to_owned()];
        let err = load_all(&paths, |p| std::path::PathBuf::from(p)).unwrap_err();
        assert!(format!("{err:#}").contains("nope.txt"));
    }
}
