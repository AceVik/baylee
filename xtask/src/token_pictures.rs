//! `xtask token-pictures`: choose a printed token card for each generated
//! token, by exact match only (`docs/client/copies.md` §"Where a token's picture
//! comes from").
//!
//! A token a reader wrote out of the card-script reference has no printing;
//! its `scryfall_id` stays empty in `generated_tokens.rs`, which only codegen
//! writes. This command holds every such token against the printed token
//! cards MTGJSON lists beside each product's deck (the same
//! `AllDeckFiles.tar.gz` `decks-import` reads, never downloaded here) and
//! writes the ones that match into
//! `crates/cards/src/tokens/printing_rows.rs`.
//!
//! A match is the name, the card types, supertypes and subtypes, the colours,
//! power and toughness, and a rules box that says exactly the token's own
//! rules (reminder text aside): its keywords, and for each ability of its own
//! the printed sentence the registry keeps for it
//! (`baylee_cards::tokens::ability_text`), word for word once case,
//! whitespace and the token's own name ("this creature", "this artifact",
//! the name itself: "this token") are normalised. An ability with no sentence
//! on record keeps the token without a picture: a wrong picture is worse than
//! the text face. Among printings that all match, the newest product's wins,
//! except that two definitions of one and the same token (every characteristic
//! and ability equal) share one printing. Rows an earlier run chose stay; a
//! run only adds. Every token left without one is listed with the reason.
//!
//! The local card catalog (`baylee-catalog`) is not a source: it keeps no
//! colours, so it cannot tell a green Saproling from a black one.

use crate::{BTreeMap, Path, write_verbatim};
use anyhow::{Context, bail};
use baylee_cards::dsl::{KeywordSet, TokenDef};
use baylee_cards::generated_tokens::GENERATED;
use baylee_cards::tokens::{ALL, token_id};
use baylee_core::color::ColorSet;
use baylee_core::generated::subtypes;
use baylee_core::types::{SubtypeSet, SupertypeSet, TypeSet};
use serde_json::Value;

/// The table this command writes, from the repository root.
pub(crate) const ROWS_FILE: &str = "crates/cards/src/tokens/printing_rows.rs";

/// One printed token card, as the source describes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Printed {
    pub(crate) name: String,
    pub(crate) layout: String,
    /// The whole type line, "Token Creature — Saproling".
    pub(crate) type_line: String,
    /// Colour letters, `W U B R G`.
    pub(crate) colors: Vec<String>,
    pub(crate) power: Option<String>,
    pub(crate) toughness: Option<String>,
    pub(crate) loyalty: Option<String>,
    pub(crate) defense: Option<String>,
    pub(crate) text: String,
    pub(crate) scryfall_id: String,
    pub(crate) set: String,
    pub(crate) number: String,
    /// The release date of the product the printing came in, ISO.
    pub(crate) released: String,
}

/// A chosen printing for one token.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Choice {
    pub(crate) token: u16,
    pub(crate) name: &'static str,
    pub(crate) printed: Printed,
}

/// What became of one generated token.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Matched(Box<Choice>),
    Unmatched {
        token: u16,
        name: &'static str,
        why: String,
    },
}

/// Every printed token card in an MTGJSON deck archive, one per Scryfall id,
/// and the archive's MTGJSON build, from the first file that names one.
fn printed_in_archive(archive: &Path) -> anyhow::Result<(Vec<Printed>, String)> {
    let mut by_id: BTreeMap<String, Printed> = BTreeMap::new();
    let mut build: Option<String> = None;
    for (file, bytes) in crate::precons::read_archive(archive)? {
        let json: Value =
            serde_json::from_slice(&bytes).with_context(|| format!("{file}: not JSON"))?;
        if build.is_none() {
            build = json["meta"]["version"].as_str().map(str::to_string);
        }
        let released = json["data"]["releaseDate"].as_str().unwrap_or_default();
        let Some(tokens) = json["data"]["tokens"].as_array() else {
            continue;
        };
        for token in tokens {
            let Some(printed) = printed_from_mtgjson(token, released) else {
                continue;
            };
            match by_id.get(&printed.scryfall_id) {
                Some(kept) if kept.released >= printed.released => {}
                _ => {
                    by_id.insert(printed.scryfall_id.clone(), printed);
                }
            }
        }
    }
    Ok((
        by_id.into_values().collect(),
        build.unwrap_or_else(|| "?".to_string()),
    ))
}

/// One Scryfall token card JSON record, if it carries a canonical Scryfall id
/// and scanned image URIs (`highres_scan` or `lowres`).
pub(crate) fn printed_from_scryfall(card: &Value) -> Option<Printed> {
    let image_status = card["image_status"].as_str().unwrap_or_default();
    if image_status != "highres_scan" && image_status != "lowres" {
        return None;
    }
    card["image_uris"].as_object()?;
    let text = |key: &str| card[key].as_str().map(str::to_string);
    let scryfall_id = text("id")?;
    Some(Printed {
        name: text("name")?,
        layout: text("layout").unwrap_or_default(),
        type_line: text("type_line").unwrap_or_default(),
        colors: card["colors"].as_array().map_or_default(|c| {
            c.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        }),
        power: text("power"),
        toughness: text("toughness"),
        loyalty: text("loyalty"),
        defense: text("defense"),
        text: text("oracle_text").unwrap_or_default(),
        scryfall_id,
        set: text("set").unwrap_or_default().to_ascii_lowercase(),
        number: text("collector_number").unwrap_or_default(),
        released: text("released_at").unwrap_or_default(),
    })
}

/// Every printed token card in a local Scryfall JSON array file, one per id.
fn printed_in_scryfall(path: &Path) -> anyhow::Result<Vec<Printed>> {
    let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let cards: Vec<Value> = serde_json::from_slice(&bytes)
        .with_context(|| format!("{}: expected JSON array of Scryfall cards", path.display()))?;
    let mut by_id: BTreeMap<String, Printed> = BTreeMap::new();
    for card in &cards {
        let Some(printed) = printed_from_scryfall(card) else {
            continue;
        };
        by_id.entry(printed.scryfall_id.clone()).or_insert(printed);
    }
    Ok(by_id.into_values().collect())
}

/// One MTGJSON token record, if it carries a Scryfall id.
pub(crate) fn printed_from_mtgjson(token: &Value, released: &str) -> Option<Printed> {
    let text = |key: &str| token[key].as_str().map(str::to_string);
    let scryfall_id = token["identifiers"]["scryfallId"].as_str()?.to_string();
    Some(Printed {
        name: text("name")?,
        layout: text("layout").unwrap_or_default(),
        type_line: text("type").unwrap_or_default(),
        colors: token["colors"].as_array().map_or_default(|c| {
            c.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        }),
        power: text("power"),
        toughness: text("toughness"),
        loyalty: text("loyalty"),
        defense: text("defense"),
        text: text("text").unwrap_or_default(),
        scryfall_id,
        set: text("setCode").unwrap_or_default().to_ascii_lowercase(),
        number: text("number").unwrap_or_default(),
        released: released.to_string(),
    })
}

/// A printed number as the registry stores one; `*` and `X` are no number.
fn number_of(printed: Option<&str>) -> Result<Option<i16>, ()> {
    match printed {
        None => Ok(None),
        Some(n) => n.parse().map(Some).map_err(|_| ()),
    }
}

/// Why `printed` is not `token`, or `Ok` when every characteristic agrees.
pub(crate) fn compare(token: &TokenDef, printed: &Printed) -> Result<(), String> {
    if printed.layout != "token" {
        return Err(format!("layout `{}`, not a plain token", printed.layout));
    }
    if printed.name != token.name {
        return Err(format!("named {}", printed.name));
    }
    let Some(line) = printed.type_line.strip_prefix("Token ") else {
        return Err(format!(
            "type line `{}` is not a token's",
            printed.type_line
        ));
    };
    let (front, back) = line.split_once(" \u{2014} ").unwrap_or((line, ""));
    let mut types = TypeSet::EMPTY;
    let mut supertypes = SupertypeSet::EMPTY;
    for word in front.split_whitespace() {
        if let Some(t) = TypeSet::from_word(word) {
            types = types.union(t);
        } else if let Some(s) = SupertypeSet::from_word(word) {
            supertypes = supertypes.union(s);
        } else {
            return Err(format!("type word `{word}` is unknown here"));
        }
    }
    let mut subtype_set = SubtypeSet::EMPTY;
    for word in back.split_whitespace() {
        let id = subtypes::by_name(word).ok_or_else(|| format!("subtype `{word}` is unknown"))?;
        subtype_set.insert(id);
    }
    if types != token.types || supertypes != token.supertypes {
        return Err(format!("type line `{}`", printed.type_line));
    }
    if subtype_set != SubtypeSet::from_slice(token.subtypes) {
        return Err(format!("subtypes `{back}`"));
    }
    let mut colors = Vec::new();
    for letter in &printed.colors {
        colors.push(
            crate::check_card::color_of_letter(letter)
                .ok_or_else(|| format!("colour `{letter}`"))?,
        );
    }
    if ColorSet::from_slice(&colors) != token.colors {
        return Err(format!("colours {}", printed.colors.join("")));
    }
    let body = (
        number_of(printed.power.as_deref()),
        number_of(printed.toughness.as_deref()),
    );
    if body != (Ok(token.power), Ok(token.toughness)) {
        return Err(format!(
            "body {}/{}",
            printed.power.as_deref().unwrap_or("-"),
            printed.toughness.as_deref().unwrap_or("-")
        ));
    }
    let counters = (
        printed.loyalty.as_deref().map(str::parse::<u16>),
        printed.defense.as_deref().map(str::parse::<u16>),
    );
    if counters != (token.loyalty.map(Ok), token.defense.map(Ok)) {
        return Err("loyalty or defense".to_string());
    }
    rules_match(token, printed)
}

/// A rules box split into the keywords it says and its other lines, each
/// line normalised (reminder text gone, case folded, whitespace collapsed,
/// the token called "this token").
///
/// Every line that is a list of keywords joined by commas, or one of the
/// sentences [`KeywordSet::from_printed`] knows, is keywords; any other line
/// is an ability's sentence.
fn split_rules(text: &str, token_name: &str) -> (KeywordSet, Vec<String>) {
    let mut said = KeywordSet::EMPTY;
    let mut lines = Vec::new();
    for line in crate::strip_reminders(text).lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        // The sentences `from_printed` knows ("This creature can't block.")
        // say "this creature"; the token's own name says the same.
        let normal = normalise_sentence(line, token_name);
        let mut capital = normal.clone();
        if let Some(first) = capital.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        if let Some(k) =
            KeywordSet::from_printed(line).or_else(|| KeywordSet::from_printed(&capital))
        {
            said = said.union(k);
            continue;
        }
        let words: Option<Vec<KeywordSet>> =
            line.split(", ").map(KeywordSet::from_printed).collect();
        if let Some(words) = words {
            for k in words {
                said = said.union(k);
            }
            continue;
        }
        lines.push(normal);
    }
    (said, lines)
}

/// A sentence with the case folded, whitespace collapsed and the token's own
/// name, "this creature", "this artifact" and the like all said "this token".
fn normalise_sentence(line: &str, token_name: &str) -> String {
    let mut text = line.to_lowercase();
    let name = token_name.to_lowercase();
    if !name.is_empty() {
        text = replace_word(&text, &name, "this token");
    }
    for own in [
        "this creature",
        "this artifact",
        "this permanent",
        "this enchantment",
        "this land",
    ] {
        text = text.replace(own, "this token");
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `text` with each whole-word occurrence of `word` replaced (never the same
/// letters inside another word: "rat" in "separate").
fn replace_word(text: &str, word: &str, with: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(word) {
        let (before, after) = (&rest[..at], &rest[at + word.len()..]);
        let is_word = |c: char| c.is_alphanumeric();
        let open = !before.chars().next_back().is_some_and(is_word);
        let close = !after.chars().next().is_some_and(is_word);
        out.push_str(before);
        out.push_str(if open && close { with } else { word });
        rest = after;
    }
    out.push_str(rest);
    out
}

/// Whether the printed rules box says exactly the token's rules: its
/// keywords, and for each ability of its own the printed sentence the
/// registry keeps for it ([`baylee_cards::tokens::ability_text`]), compared
/// word for word. An ability with no sentence on record cannot be compared,
/// and keeps the token pictureless.
fn rules_match(token: &TokenDef, printed: &Printed) -> Result<(), String> {
    let mismatch = || {
        Err(format!(
            "rules text `{}`",
            printed.text.replace('\n', " / ")
        ))
    };
    let (said, lines) = split_rules(&printed.text, token.name);
    let id = token_id(token);
    let mut expected_keywords = token.keywords;
    let mut expected = Vec::new();
    for index in 0..token.abilities.len() {
        let sentence = u32::try_from(index)
            .ok()
            .and_then(|i| baylee_cards::tokens::ability_text(id, i))
            .ok_or_else(|| format!("ability {index} has no printed sentence on record"))?;
        let (kw, rest) = split_rules(sentence, token.name);
        expected_keywords = expected_keywords.union(kw);
        expected.extend(rest);
    }
    if said != expected_keywords {
        return mismatch();
    }
    let mut got_sorted = lines.clone();
    got_sorted.sort();
    let mut want_sorted = expected.clone();
    want_sorted.sort();
    if lines.join(" ") == expected.join(" ") || got_sorted == want_sorted {
        Ok(())
    } else {
        mismatch()
    }
}

/// Every generated token's outcome against `printed`, in ledger order.
pub(crate) fn choose(printed: &[Printed]) -> Vec<Outcome> {
    let mut by_name: BTreeMap<&str, Vec<&Printed>> = BTreeMap::new();
    for p in printed {
        by_name.entry(p.name.as_str()).or_default().push(p);
    }
    let mut used_ids: BTreeMap<String, &'static TokenDef> = ALL
        .iter()
        .filter(|t| !t.scryfall_id.is_empty())
        .map(|t| (t.scryfall_id.to_string(), *t))
        .collect();
    let mut generated: Vec<(u16, &'static TokenDef)> =
        GENERATED.iter().map(|t| (token_id(t), *t)).collect();
    generated.sort_by_key(|(id, _)| *id);
    generated
        .into_iter()
        .map(|(id, token)| {
            outcome(
                id,
                token,
                by_name.get(token.name).map(Vec::as_slice),
                &mut used_ids,
            )
        })
        .collect()
}

/// Whether two definitions are one token: every characteristic, ability and
/// back face equal, whatever picture each carries.
fn same_token(a: &TokenDef, b: &TokenDef) -> bool {
    let bare = |t: &TokenDef| TokenDef {
        scryfall_id: "",
        ..*t
    };
    bare(a) == bare(b)
}

fn outcome(
    id: u16,
    token: &'static TokenDef,
    named: Option<&[&Printed]>,
    used_ids: &mut BTreeMap<String, &'static TokenDef>,
) -> Outcome {
    let unmatched = |why: String| Outcome::Unmatched {
        token: id,
        name: token.name,
        why,
    };
    let Some(named) = named else {
        return unmatched("no printed token of that name in the source".to_string());
    };
    let mut fits: Vec<&Printed> = Vec::new();
    let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
    for p in named {
        match compare(token, p) {
            Ok(()) => fits.push(p),
            Err(why) => *reasons.entry(why).or_default() += 1,
        }
    }
    // Newest product first; then a fixed order, so a rerun writes the same.
    fits.sort_by(|a, b| {
        b.released
            .cmp(&a.released)
            .then_with(|| a.set.cmp(&b.set))
            .then_with(|| a.number.cmp(&b.number))
            .then_with(|| a.scryfall_id.cmp(&b.scryfall_id))
    });
    // A printing the very same token already wears (the hand-written Servo
    // and the generated one) is shared first; else the newest unclaimed one.
    let shared = fits.iter().copied().find(|p| {
        used_ids
            .get(&p.scryfall_id)
            .is_some_and(|claimed| same_token(claimed, token))
    });
    let free = || {
        fits.iter()
            .copied()
            .find(|p| !used_ids.contains_key(&p.scryfall_id))
    };
    match shared.or_else(free) {
        Some(best) => {
            used_ids.entry(best.scryfall_id.clone()).or_insert(token);
            Outcome::Matched(Box::new(Choice {
                token: id,
                name: token.name,
                printed: best.clone(),
            }))
        }
        None if !fits.is_empty() => {
            unmatched("every matching printing is already claimed by another token".to_string())
        }
        None => unmatched(format!(
            "{} printed {}, none matches: {}",
            named.len(),
            token.name,
            reasons
                .iter()
                .map(|(why, n)| format!("{why} ×{n}"))
                .collect::<Vec<_>>()
                .join("; ")
        )),
    }
}

/// The table's source text for the chosen rows.
pub(crate) fn render(choices: &[&Choice], source: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::from(
        "// Written by `cargo xtask token-pictures --write` — change it through the\n\
         // tool, never by hand (`docs/client.md` §\"Where a token's picture comes\n\
         // from\").\n//\n\
         // Source: exact-characteristic token printing identifiers from MTGJSON's\n\
         // `AllDeckFiles.tar.gz` (MIT; `NOTICE`) and/or Scryfall token metadata\n\
         // (`docs/legal.md`). Only the Scryfall identifier, set code and collector\n\
         // number are kept: no image, rules text or other field.\n",
    );
    let _ = writeln!(out, "// Source build: {source}\n");
    out.push_str("&[\n");
    for choice in choices {
        let p = &choice.printed;
        let _ = writeln!(
            out,
            "    TokenPrinting {{ token: {}, name: {:?}, scryfall_id: {:?}, set: {:?}, number: {:?} }},",
            choice.token, choice.name, p.scryfall_id, p.set, p.number
        );
    }
    out.push_str("]\n");
    out
}

/// The rows of the table as compiled, as choices (only the identifier, set
/// and number are kept in it).
fn kept_rows() -> Vec<Choice> {
    baylee_cards::tokens::printings::PRINTINGS
        .iter()
        .map(|row| Choice {
            token: row.token,
            name: row.name,
            printed: Printed {
                name: row.name.to_string(),
                layout: "token".to_string(),
                type_line: String::new(),
                colors: Vec::new(),
                power: None,
                toughness: None,
                loyalty: None,
                defense: None,
                text: String::new(),
                scryfall_id: row.scryfall_id.to_string(),
                set: row.set.to_string(),
                number: row.number.to_string(),
                released: String::new(),
            },
        })
        .collect()
}

/// The `Source build:` line of the table, with this run's source added when
/// the earlier table did not name it.
fn merged_source(rows_file: &Path, now: &str) -> String {
    let old = std::fs::read_to_string(rows_file)
        .ok()
        .and_then(|text| {
            text.lines()
                .find_map(|l| l.strip_prefix("// Source build: ").map(str::to_string))
        })
        .unwrap_or_default();
    if old.is_empty() || now.contains(&old) {
        now.to_string()
    } else if old.contains(now) {
        old
    } else {
        format!("{old} + {now}")
    }
}

/// `xtask token-pictures`: report, and with `write` rewrite the table.
///
/// # Errors
/// When the archive is missing or unreadable, or the table cannot be written.
pub(crate) fn run(
    root: &Path,
    archive: Option<&Path>,
    scryfall: Option<&Path>,
    write: bool,
) -> anyhow::Result<()> {
    let mut by_id: BTreeMap<String, Printed> = BTreeMap::new();
    let mut sources: Vec<String> = Vec::new();
    let archive_path = archive.map_or_else(
        || root.join(crate::precons::ARCHIVE_CACHE),
        Path::to_path_buf,
    );
    if archive.is_some() || scryfall.is_none() || archive_path.exists() {
        if !archive_path.exists() {
            bail!(
                "{} is missing: run `cargo xtask decks-import` once to cache it, pass --archive, or pass --scryfall",
                archive_path.display()
            );
        }
        let (arch_printed, build) = printed_in_archive(&archive_path)?;
        for p in arch_printed {
            by_id.insert(p.scryfall_id.clone(), p);
        }
        sources.push(format!("MTGJSON {build}"));
    }
    if let Some(scry_path) = scryfall {
        for p in printed_in_scryfall(scry_path)? {
            by_id.entry(p.scryfall_id.clone()).or_insert(p);
        }
        sources.push("Scryfall layout:token".to_string());
    }
    let printed: Vec<Printed> = by_id.into_values().collect();
    let build = sources.join(" + ");
    let outcomes = choose(&printed);
    let choices: Vec<&Choice> = outcomes
        .iter()
        .filter_map(|o| match o {
            Outcome::Matched(c) => Some(&**c),
            Outcome::Unmatched { .. } => None,
        })
        .collect();
    for outcome in &outcomes {
        match outcome {
            Outcome::Matched(c) => println!(
                "matched   {:>4} {:<28} {} {}/{} ({})",
                c.token,
                c.name,
                c.printed.scryfall_id,
                c.printed.set,
                c.printed.number,
                c.printed.released
            ),
            Outcome::Unmatched { token, name, why } => {
                println!("unmatched {token:>4} {name:<28} {why}");
            }
        }
    }
    println!(
        "token-pictures: {} printed token cards read; {} of {} generated tokens matched, {} left to their text face",
        printed.len(),
        choices.len(),
        outcomes.len(),
        outcomes.len() - choices.len()
    );
    // The table only grows: a row an earlier run chose (from a source not on
    // hand now, such as a Scryfall token list) stays, and wins over a fresh
    // match for the same token.
    let kept = kept_rows();
    let mut all: Vec<&Choice> = kept
        .iter()
        .chain(
            choices
                .iter()
                .copied()
                .filter(|c| !kept.iter().any(|k| k.token == c.token)),
        )
        .collect();
    all.sort_by_key(|c| c.token);
    println!(
        "token-pictures: table of {} rows ({} kept from the earlier table, {} new)",
        all.len(),
        kept.len(),
        all.len() - kept.len()
    );
    let build = merged_source(&root.join(ROWS_FILE), &build);
    let content = render(&all, &build);
    let mut changed = Vec::new();
    write_verbatim(!write, &root.join(ROWS_FILE), &content, &mut changed)?;
    if !write && !changed.is_empty() {
        println!("{ROWS_FILE} would change; rerun with --write");
    }
    Ok(())
}

/// Writes Scryfall's token printings (`layout:token`, every printing) to
/// `path` as the JSON array [`printed_in_scryfall`] reads, unless `path`
/// already exists: the cache is kept, and `--fetch` again refetches nothing.
/// Only metadata is fetched (the owner allowed it, 06.12.2026); the client
/// fetches a picture itself when it draws one.
pub(crate) fn fetch_scryfall(path: &Path) -> anyhow::Result<()> {
    if path.exists() {
        return Ok(());
    }
    let agent = ureq::Agent::new_with_defaults();
    let cards = baylee_cards_codegen::scryfall::fetch_search(&agent, "layout:token")
        .map_err(|e| anyhow::anyhow!("fetching Scryfall's token printings: {e}"))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("creating {}", parent.display()))?;
    }
    std::fs::write(path, serde_json::to_vec(&cards)?)
        .with_context(|| format!("writing {}", path.display()))?;
    eprintln!(
        "token-pictures: {} Scryfall token printings in {}",
        cards.len(),
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn printed(
        name: &str,
        type_line: &str,
        colors: &[&str],
        pt: (&str, &str),
        text: &str,
    ) -> Printed {
        Printed {
            name: name.into(),
            layout: "token".into(),
            type_line: type_line.into(),
            colors: colors.iter().map(|c| (*c).to_string()).collect(),
            power: Some(pt.0.into()),
            toughness: Some(pt.1.into()),
            loyalty: None,
            defense: None,
            text: text.into(),
            scryfall_id: "4fb8f4f1-6372-41ea-802c-4b952a78a08b".into(),
            set: "tddh".into(),
            number: "2".into(),
            released: "2011-09-02".into(),
        }
    }

    fn generated(name: &str, flying: bool) -> &'static TokenDef {
        GENERATED
            .iter()
            .copied()
            .find(|t| {
                t.name == name
                    && t.abilities.is_empty()
                    && t.keywords.contains(KeywordSet::FLYING) == flying
            })
            .expect("the ledger holds it")
    }

    /// The Bat the ledger holds is the black 1/1 flier; the printed card that
    /// says so, reminder text and all, is its picture.
    #[test]
    fn a_token_matches_the_card_that_prints_every_characteristic() {
        let bat = generated("Bat", true);
        let card = printed(
            "Bat",
            "Token Creature \u{2014} Bat",
            &["B"],
            ("1", "1"),
            "Flying (This creature can't be blocked except by creatures with flying or reach.)",
        );
        assert_eq!(compare(bat, &card), Ok(()));
    }

    /// Scryfall prints the Wilds of Eldraine Roles as flip cards that carry
    /// two Roles at once ("Wicked // Cursed", layout `flip`, 17.12.2026), so
    /// neither Role token may wear one: the card would stand for two tokens.
    #[test]
    fn a_flip_card_with_two_roles_is_no_token_picture() {
        let cursed = GENERATED
            .iter()
            .copied()
            .find(|t| t.name == "Cursed" && t.types == TypeSet::ENCHANTMENT)
            .expect("the ledger holds the Cursed Role");
        let mut card = printed(
            "Wicked // Cursed",
            "Token Enchantment \u{2014} Aura Role // Token Enchantment \u{2014} Aura Role",
            &[],
            ("0", "0"),
            "",
        );
        card.layout = "flip".into();
        card.power = None;
        card.toughness = None;
        assert!(compare(cursed, &card).is_err());
    }

    /// Each characteristic on its own keeps a picture off the token: a wrong
    /// picture is worse than the text face.
    #[test]
    fn one_differing_characteristic_is_no_match() {
        let bat = generated("Bat", true);
        let good = printed(
            "Bat",
            "Token Creature \u{2014} Bat",
            &["B"],
            ("1", "1"),
            "Flying",
        );
        let mut wrong = Vec::new();
        let mut card = good.clone();
        card.colors = vec!["R".into()];
        wrong.push(card);
        let mut card = good.clone();
        card.power = Some("2".into());
        wrong.push(card);
        let mut card = good.clone();
        card.text = "Flying, haste".into();
        wrong.push(card);
        let mut card = good.clone();
        card.text = "Flying\nWhen this token dies, draw a card.".into();
        wrong.push(card);
        let mut card = good.clone();
        card.type_line = "Token Artifact Creature \u{2014} Bat".into();
        wrong.push(card);
        let mut card = good.clone();
        card.type_line = "Token Creature \u{2014} Bat Spirit".into();
        wrong.push(card);
        let mut card = good.clone();
        card.layout = "double_faced_token".into();
        wrong.push(card);
        let mut card = good;
        card.power = Some("*".into());
        wrong.push(card);
        for card in wrong {
            assert!(compare(bat, &card).is_err(), "{card:?}");
        }
    }

    /// Of several printings that all match, the newest product's is chosen;
    /// and a token with abilities is matched only through sentences on record.
    #[test]
    fn the_newest_match_wins_and_abilities_are_only_matched_by_their_sentences() {
        let mut old = printed(
            "Bat",
            "Token Creature \u{2014} Bat",
            &["B"],
            ("1", "1"),
            "Flying",
        );
        let mut new = old.clone();
        new.released = "2024-01-01".into();
        new.scryfall_id = "00000000-0000-7000-8000-000000000001".into();
        old.released = "2010-01-01".into();
        let outcomes = choose(&[old, new.clone()]);
        let bat = token_id(generated("Bat", true));
        let chosen = outcomes.iter().find_map(|o| match o {
            Outcome::Matched(c) if c.token == bat => Some(c),
            _ => None,
        });
        assert_eq!(chosen.map(|c| &c.printed), Some(&new));
        assert!(outcomes.iter().all(|o| match o {
            Outcome::Matched(c) => (0..ALL[usize::from(c.token)].abilities.len()).all(|i| {
                u32::try_from(i)
                    .ok()
                    .and_then(|i| baylee_cards::tokens::ability_text(c.token, i))
                    .is_some()
            }),
            Outcome::Unmatched { .. } => true,
        }));
    }

    /// A token with an ability of its own matches the card that prints the
    /// same sentence (the token called "this creature" there), and no card
    /// that prints another, a further or no sentence.
    #[test]
    fn an_ability_matches_only_its_own_printed_sentence() {
        use baylee_cards::generated_tokens::RAT_1_1_BLACK_AA6F088A4 as rat;
        let line = "Token Creature \u{2014} Rat";
        let good = printed(
            "Rat",
            line,
            &["B"],
            ("1", "1"),
            "This creature can't block.",
        );
        assert_eq!(compare(&rat, &good), Ok(()));
        let spaced = printed("Rat", line, &["B"], ("1", "1"), "Rat  can't   block.");
        assert_eq!(compare(&rat, &spaced), Ok(()));
        for text in [
            "",
            "Deathtouch",
            "This creature can't block.\nDeathtouch",
            "This creature can't attack.",
            "This creature gets +1/+1 for each other Rat you control.",
        ] {
            let card = printed("Rat", line, &["B"], ("1", "1"), text);
            assert!(compare(&rat, &card).is_err(), "{text}");
        }
    }

    /// Two definitions of one token are one token; two tokens that differ in
    /// any characteristic or ability are not.
    #[test]
    fn identical_definitions_are_one_token() {
        use baylee_cards::generated_tokens::{
            RAT_1_1_BLACK_AA6F088A4, RAT_1_1_BLACK_DEATHTOUCH, SERVO_ARTIFACT_1_1,
        };
        assert!(same_token(
            &baylee_cards::tokens::SERVO_1_1,
            &SERVO_ARTIFACT_1_1
        ));
        assert!(!same_token(
            &RAT_1_1_BLACK_AA6F088A4,
            &RAT_1_1_BLACK_DEATHTOUCH
        ));
    }

    /// The written table is what the client compiles: one row per choice.
    #[test]
    fn the_table_names_each_row_once() {
        let card = printed(
            "Bat",
            "Token Creature \u{2014} Bat",
            &["B"],
            ("1", "1"),
            "Flying",
        );
        let choice = Choice {
            token: 7,
            name: "Bat",
            printed: card,
        };
        let text = render(&[&choice], "5.x");
        assert!(text.contains(
            "TokenPrinting { token: 7, name: \"Bat\", scryfall_id: \"4fb8f4f1-6372-41ea-802c-4b952a78a08b\", set: \"tddh\", number: \"2\" },"
        ));
        assert!(text.trim_end().ends_with(']'));
    }
}
