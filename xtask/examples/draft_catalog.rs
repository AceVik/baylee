//! Import the booster layouts and print sheets of every draftable set.
//! Unpack <https://mtgjson.com/api/v5/AllSetFiles.tar.gz> under
//! `data/mtgjson-cache/sets/`, then run
//! `cargo run -p xtask --example draft_catalog` from the workspace root. An
//! argument names another folder that holds the unpacked files.
//! Source licensed under MIT (see NOTICE). No card text or artwork is
//! imported, only names, dates, weights and registry indices. Every set that
//! is left out is printed with the reason.

use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

const INPUT: &str = "data/mtgjson-cache/sets/AllSetFiles";
const OUTPUT: &str = "crates/baylee-draft/src/packs/catalog.tsv";
/// Cards that are never built, with the reason.
const UNPLAYABLE: &str = "data/unplayable.tsv";
/// The reasons a pack takes another card of the same sheet for. An Un-set
/// card stays missing: its set is not complete without it.
const REPLACED: [&str; 3] = ["ante", "dexterity", "subgame"];
/// Cards in a booster made for drafting, from 1993 to today.
const DRAFTED: std::ops::RangeInclusive<u64> = 8..=16;
/// A set with fewer known cards of its own is not worth a row.
const FEWEST: usize = 15;

const HEAD: &str = "\
# Written by xtask/examples/draft_catalog.rs, never by hand. Tab-separated:
# !  index, name, reason: a card no table can play as printed.
# =  code, name, release day, product, names the ledger does not know.
# s  one print sheet of the set above: its slot (c u r m, l land, a any rarity,
#    s special), then `f` fixed, `b` colours balanced or `-` neither, then its
#    groups. A group is a rarity in this set (c u r m, x from another set) with
#    a weight, a colon and its indices, each as the distance to the one before.
#    A card stands there once for every printing the sheet holds.
# l  one pack layout of the set above: weight, then `sheet`x`cards` pairs.
";

/// A card on a sheet: the ledger's index, or a name the ledger lacks.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Card {
    Known(u32),
    Unknown(String),
}

struct Archive {
    version: String,
    /// Every printing of every set by its MTGJSON id.
    prints: HashMap<String, Card>,
    sets: BTreeMap<String, Value>,
    /// Sets with other boosters than the ones people draft.
    undrafted: Vec<String>,
}

/// One set in the catalogue's words, or why it is not there.
enum Import {
    Rows(String),
    LeftOut(String),
}

fn main() -> Result<()> {
    let input = std::env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from(INPUT), PathBuf::from);
    let archive = Archive::read(&input)?;
    let mut sheets = String::new();
    let mut dealt = BTreeSet::new();
    for (code, set) in &archive.sets {
        match import(code, set, &archive.prints, &mut dealt)? {
            Import::Rows(text) => sheets.push_str(&text),
            Import::LeftOut(why) => println!("left out: {code} {}: {why}", text(set, "name")?),
        }
    }
    println!(
        "left out: {}: no draft, play or only booster",
        archive.undrafted.join(" ")
    );
    let mut out = format!("# MTGJSON {} (MIT, see NOTICE).\n{HEAD}", archive.version);
    append_replaced(&mut out, &dealt)?;
    out.push_str(&sheets);
    fs::write(OUTPUT, &out)?;
    println!("{OUTPUT}: {} KB", out.len() / 1024);
    Ok(())
}

impl Archive {
    fn read(input: &PathBuf) -> Result<Self> {
        let ledger: BTreeMap<_, _> = baylee_cards_index::ROWS
            .iter()
            .map(|r| (r.oracle_id, r.index.get()))
            .collect();
        let mut version: Option<String> = None;
        let mut prints = HashMap::new();
        let mut sets = BTreeMap::new();
        let mut undrafted = Vec::new();
        for entry in
            fs::read_dir(input).with_context(|| format!("no archive at {}", input.display()))?
        {
            let path = entry?.path();
            if path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            let mut file: Value = serde_json::from_slice(&fs::read(path)?)?;
            let current = text(&file["meta"], "version")?;
            ensure!(
                version.get_or_insert_with(|| current.to_owned()) == current,
                "mixed archives"
            );
            let set = file["data"].take();
            for card in set["cards"].as_array().context("missing cards")? {
                let known = card["identifiers"]["scryfallOracleId"]
                    .as_str()
                    .and_then(|oid| ledger.get(oid));
                let card_id = match known {
                    Some(&id) => Card::Known(id),
                    None => Card::Unknown(text(card, "name")?.to_owned()),
                };
                prints.insert(text(card, "uuid")?.to_owned(), card_id);
            }
            let code = text(&set, "code")?.to_owned();
            if product(&set).is_some() {
                ensure!(
                    sets.insert(code.clone(), set).is_none(),
                    "duplicate set {code}"
                );
            } else if set["booster"].is_object() {
                undrafted.push(code);
            }
        }
        undrafted.sort_unstable();
        Ok(Self {
            version: version.context("no sets")?,
            prints,
            sets,
            undrafted,
        })
    }
}

/// The product people draft: a draft booster where the set has one, else
/// the play booster, else the only booster it was sold in.
fn product(set: &Value) -> Option<(&'static str, &Value)> {
    ["draft", "play", "default"]
        .into_iter()
        .find_map(|kind| Some((kind, set["booster"].get(kind)?)))
}

fn text<'v>(value: &'v Value, field: &str) -> Result<&'v str> {
    value[field]
        .as_str()
        .with_context(|| format!("missing {field}"))
}

/// Why nobody drafts what the set was sold in. A box of reprints is no
/// booster. Commander drafts deal twenty cards, two picks at a time, for
/// decks of sixty; an epilogue or beyond booster holds five or seven.
fn no_draft(set: &Value, layouts: &[Value]) -> Result<Option<String>> {
    if let Some(kind @ ("box" | "spellbook")) = set["type"].as_str() {
        return Ok(Some(format!("sold as a {kind}")));
    }
    for layout in layouts {
        let mut cards = 0;
        for held in layout["contents"]
            .as_object()
            .context("no contents")?
            .values()
        {
            cards += count(held)?;
        }
        if !DRAFTED.contains(&cards) {
            return Ok(Some(format!("no draft product, {cards} cards in a pack")));
        }
    }
    Ok(None)
}

fn count(value: &Value) -> Result<u64> {
    value.as_u64().context("not a count")
}

/// The cards on the sheets below that no table can play.
fn append_replaced(out: &mut String, dealt: &BTreeSet<u32>) -> Result<()> {
    let by_oracle: BTreeMap<_, _> = baylee_cards_index::ROWS
        .iter()
        .map(|r| (r.oracle_id, r))
        .collect();
    let unplayable = fs::read_to_string(UNPLAYABLE)?;
    let mut replaced = BTreeMap::new();
    for row in unplayable.lines().filter(|row| !row.starts_with('#')) {
        let mut fields = row.split('\t');
        let oracle = fields.next().context("oracle id")?;
        let reason = fields.nth(1).context("reason")?;
        if let Some(card) = by_oracle.get(oracle)
            && REPLACED.contains(&reason)
            && dealt.contains(&card.index.get())
        {
            replaced.insert(card.index.get(), (card.name, reason));
        }
    }
    for (id, (name, reason)) in &replaced {
        writeln!(out, "!\t{id}\t{name}\t{reason}")?;
    }
    Ok(())
}

fn import(
    code: &str,
    set: &Value,
    prints: &HashMap<String, Card>,
    dealt: &mut BTreeSet<u32>,
) -> Result<Import> {
    let (kind, booster) = product(set).context("no booster")?;
    let sheets = booster["sheets"].as_object().context("missing sheets")?;
    let layouts = booster["boosters"].as_array().context("missing layouts")?;
    if let Some(why) = no_draft(set, layouts)? {
        return Ok(Import::LeftOut(why));
    }
    let rarity = rarities(set, sheets, prints)?;
    if rarity.len() < FEWEST {
        return Ok(Import::LeftOut(format!(
            "the ledger knows {} of the cards printed in it",
            rarity.len()
        )));
    }
    // More than one card from a sheet asks how many printings it holds.
    let mut most: BTreeMap<&str, u64> = BTreeMap::new();
    for layout in layouts {
        for (name, cards) in layout["contents"].as_object().context("no contents")? {
            let most = most.entry(name).or_default();
            *most = (*most).max(count(cards)?);
        }
    }
    let mut rows: Vec<String> = Vec::new();
    let mut place = BTreeMap::new();
    let mut unknown = BTreeSet::new();
    for (name, sheet) in sheets {
        // Never part of a pack of this product.
        let Some(&most) = most.get(name.as_str()) else {
            continue;
        };
        let mut cards: BTreeMap<u32, Vec<u64>> = BTreeMap::new();
        for (uuid, weight) in sheet["cards"].as_object().context("missing sheet cards")? {
            let weight = count(weight)?;
            match prints
                .get(uuid)
                .with_context(|| format!("{code}: {uuid}"))?
            {
                _ if weight == 0 => {}
                Card::Unknown(name) => {
                    unknown.insert(name.clone());
                }
                Card::Known(id) => cards.entry(*id).or_default().push(weight),
            }
        }
        dealt.extend(cards.keys());
        let mark = if sheet["fixed"].as_bool() == Some(true) {
            'f'
        } else if sheet["balanceColors"].as_bool() == Some(true) {
            'b'
        } else {
            '-'
        };
        // A slot of several cards can hold two printings of one card, but
        // never the same place of the sheet twice.
        let apart = most > 1 && mark != 'f';
        let row = sheet_row(&format!("{}{mark}", slot(name)), &cards, apart, &rarity)?;
        // Foil and borderless sheets often hold the same cards.
        let at = rows
            .iter()
            .position(|have| *have == row)
            .unwrap_or_else(|| {
                rows.push(row);
                rows.len() - 1
            });
        place.insert(name.as_str(), at);
    }
    let mut out = format!(
        "=\t{code}\t{}\t{}\t{}\t{}\n",
        text(set, "name")?,
        text(set, "releaseDate")?,
        // MTGJSON does not mark the Japanese Chronicles.
        if set["isForeignOnly"].as_bool() == Some(true) || code == "BCHR" {
            "foreign"
        } else {
            kind
        },
        unknown.into_iter().collect::<Vec<_>>().join("|"),
    );
    for row in &rows {
        writeln!(out, "s\t{row}")?;
    }
    append_layouts(&mut out, layouts, &place)?;
    Ok(Import::Rows(out))
}

/// What a player finds in the slot, by the name MTGJSON gives its sheet. An
/// old sheet holds today's rare and uncommon cards at several weights, so its
/// cards cannot say it.
fn slot(sheet: &str) -> char {
    let name = sheet.to_ascii_lowercase();
    let starts = |words: &[&str]| words.iter().any(|word| name.starts_with(word));
    let named = |words: &[&str]| words.iter().any(|word| name.contains(word));
    if starts(&["commonuncommon", "wildcard"]) {
        'a'
    } else if starts(&["common", "sfccommon", "nonland", "nongainland", "nonbasic"]) {
        'c'
    } else if starts(&["foil", "dedicatedfoil"]) && !matches!(&*name, "foilland" | "foilbasic") {
        'a'
    } else if named(&["land", "basic"]) && !named(&["multicolor"]) {
        'l'
    } else if named(&["raremythic"]) {
        'm'
    } else if named(&["uncommon"]) {
        'u'
    } else if named(&["common"]) {
        'c'
    } else if named(&["rare"]) {
        'r'
    } else {
        's'
    }
}

/// The lowest rarity each card is printed at *in this set*. A bonus sheet
/// from another edition does not make its cards members.
fn rarities(
    set: &Value,
    sheets: &serde_json::Map<String, Value>,
    prints: &HashMap<String, Card>,
) -> Result<BTreeMap<u32, char>> {
    let mut dealt = BTreeSet::new();
    for sheet in sheets.values() {
        let cards = sheet["cards"].as_object().context("missing sheet cards")?;
        dealt.extend(cards.keys().map(String::as_str));
    }
    let mut rarity: BTreeMap<u32, usize> = BTreeMap::new();
    for card in set["cards"].as_array().context("missing cards")? {
        let uuid = text(card, "uuid")?;
        let Some(&Card::Known(id)) = prints.get(uuid).filter(|_| dealt.contains(uuid)) else {
            continue;
        };
        let slot = match card["rarity"].as_str() {
            Some("common") => 0,
            Some("uncommon") => 1,
            Some("mythic") => 3,
            _ => 2,
        };
        rarity
            .entry(id)
            .and_modify(|r| *r = (*r).min(slot))
            .or_insert(slot);
    }
    Ok(rarity
        .into_iter()
        .map(|(id, slot)| (id, ['c', 'u', 'r', 'm'][slot]))
        .collect())
}

/// `apart` keeps every printing a place of its own. A card that can only come
/// once needs one place with the weight of them all.
fn sheet_row(
    head: &str,
    cards: &BTreeMap<u32, Vec<u64>>,
    apart: bool,
    rarity: &BTreeMap<u32, char>,
) -> Result<String> {
    let mut groups: BTreeMap<(char, u64), Vec<u32>> = BTreeMap::new();
    let mut shared = 0;
    for (&id, weights) in cards {
        let letter = rarity.get(&id).copied().unwrap_or('x');
        let merged = [weights.iter().sum()];
        let entries: &[u64] = if apart { weights } else { &merged };
        for &weight in entries {
            shared = gcd(shared, weight);
            groups.entry((letter, weight)).or_default().push(id);
        }
    }
    if head.ends_with('f') {
        shared = 1;
    }
    let mut row = head.to_owned();
    for ((letter, weight), ids) in groups {
        write!(row, "\t{letter}{}:", weight / shared)?;
        let mut last = 0;
        for (i, id) in ids.into_iter().enumerate() {
            if i > 0 {
                row.push(' ');
            }
            write!(row, "{}", id - last)?;
            last = id;
        }
    }
    Ok(row)
}

fn append_layouts(
    out: &mut String,
    layouts: &[Value],
    place: &BTreeMap<&str, usize>,
) -> Result<()> {
    let mut merged: BTreeMap<Vec<(usize, u64)>, u64> = BTreeMap::new();
    let mut shared = 0;
    for layout in layouts {
        let weight = count(&layout["weight"])?;
        if weight == 0 {
            continue;
        }
        let mut slots = Vec::new();
        for (name, cards) in layout["contents"].as_object().context("no contents")? {
            slots.push((
                *place.get(name.as_str()).context("no such sheet")?,
                count(cards)?,
            ));
        }
        slots.sort_unstable();
        *merged.entry(slots).or_default() += weight;
    }
    for &weight in merged.values() {
        shared = gcd(shared, weight);
    }
    for (slots, weight) in merged {
        write!(out, "l\t{}\t", weight / shared)?;
        for (i, (sheet, cards)) in slots.into_iter().enumerate() {
            let gap = if i > 0 { " " } else { "" };
            write!(out, "{gap}{sheet}x{cards}")?;
        }
        out.push('\n');
    }
    Ok(())
}

const fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b > 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A set of twenty common cards named `c1` to `c20`. `c1` has two pictures
    /// on the common sheet, `c3` two on the sheet a pack takes one card from.
    fn tiny() -> (Value, HashMap<String, Card>) {
        let mut cards = Vec::new();
        let mut prints = HashMap::new();
        let mut common = serde_json::Map::new();
        for id in 1..=20_u32 {
            cards.push(json!({"uuid": format!("c{id}"), "rarity": "common"}));
            prints.insert(format!("c{id}"), Card::Known(id));
            common.insert(format!("c{id}"), json!(2));
        }
        for (uuid, id) in [("c1b", 1), ("c3b", 3)] {
            cards.push(json!({"uuid": uuid, "rarity": "rare"}));
            prints.insert(uuid.into(), Card::Known(id));
        }
        prints.insert("new".into(), Card::Unknown("Not Yet Known".into()));
        common.insert("c1b".into(), json!(2));
        let set = json!({
            "name": "Tiny", "releaseDate": "1993-08-05", "type": "expansion",
            "cards": cards,
            "booster": {"default": {
                "boosters": [
                    {"weight": 30, "contents": {"common": 7, "rare": 1}},
                    {"weight": 10, "contents": {"common": 8}},
                    {"weight": 0, "contents": {"common": 8, "never": 0}},
                ],
                "sheets": {
                    "common": {"cards": common, "balanceColors": true, "foil": false},
                    "rare": {"cards": {"c2": 6, "c3": 3, "c3b": 6, "c4": 0, "new": 1}},
                    "never": {"cards": {"c5": 1}, "fixed": true},
                },
            }},
        });
        (set, prints)
    }

    fn rows(set: &Value, prints: &HashMap<String, Card>) -> Result<Vec<String>, String> {
        match import("TNY", set, prints, &mut BTreeSet::new()).unwrap() {
            Import::Rows(text) => Ok(text.lines().map(str::to_owned).collect()),
            Import::LeftOut(why) => Err(why),
        }
    }

    #[test]
    fn a_set_keeps_its_weights_and_every_printing_that_can_meet_another() {
        let (set, prints) = tiny();
        let ones = " 1".repeat(19);
        assert_eq!(
            rows(&set, &prints).unwrap(),
            [
                "=\tTNY\tTiny\t1993-08-05\tdefault\tNot Yet Known".to_owned(),
                // Twice card 1: one place for each picture.
                format!("s\tcb\tc1:1 0{ones}"),
                // No layout deals from it.
                "s\tsf\tc1:5".to_owned(),
                // One card a pack, so both pictures of card 3 are one place.
                "s\tr-\tc2:2\tc3:3".to_owned(),
                "l\t3\t0x7 2x1".to_owned(),
                "l\t1\t0x8".to_owned(),
            ]
        );
    }

    #[test]
    fn what_nobody_drafts_is_left_out_with_a_reason() {
        let (mut set, prints) = tiny();
        set["type"] = json!("box");
        assert_eq!(rows(&set, &prints).unwrap_err(), "sold as a box");

        let (mut set, prints) = tiny();
        set["booster"]["default"]["boosters"][1]["contents"]["common"] = json!(20);
        assert_eq!(
            rows(&set, &prints).unwrap_err(),
            "no draft product, 20 cards in a pack"
        );

        let (mut set, prints) = tiny();
        set["cards"].as_array_mut().unwrap().truncate(3);
        assert_eq!(
            rows(&set, &prints).unwrap_err(),
            "the ledger knows 3 of the cards printed in it"
        );
    }
}
