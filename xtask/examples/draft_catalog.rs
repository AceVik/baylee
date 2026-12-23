//! Import the booster layouts and print sheets of every draftable set.
//! Unpack <https://mtgjson.com/api/v5/AllSetFiles.tar.gz> under
//! `data/mtgjson-cache/sets/`, then run
//! `cargo run -p xtask --example draft_catalog` from the workspace root. An
//! argument names another folder that holds the unpacked files.
//! Source licensed under MIT (see NOTICE). No card text or artwork is
//! imported, only names, dates, weights and registry indices.

use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

const INPUT: &str = "data/mtgjson-cache/sets/AllSetFiles";
const OUTPUT: &str = "crates/cards/src/draft/packs/catalog.tsv";
/// Cards with a file in the registry, one name per line.
const POOL: &str = "data/card-pool.txt";
/// Cards that are never built, with the reason.
const UNPLAYABLE: &str = "data/unplayable.tsv";
/// The reasons a pack takes another card of the same sheet for. An Un-set
/// card stays missing: its set is not complete without it.
const REPLACED: [&str; 3] = ["ante", "dexterity", "subgame"];

const HEAD: &str = "\
# Written by xtask/examples/draft_catalog.rs, never by hand. Tab-separated:
# !  index, name, reason: a card no table can play as printed.
# ?  index, name: a card on a sheet below without a file in the registry.
# =  code, name, release day, product, names the ledger does not know.
# s  one print sheet of the set above: its slot (c u r m, l land, a any rarity,
#    s special), then `f` fixed, `b` colours balanced or `-` neither, then its
#    groups. A group is a rarity in this set (c u r m, x from another set) with
#    a weight, a colon and its indices, each as the distance to the one before.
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
}

fn main() -> Result<()> {
    let input = std::env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from(INPUT), PathBuf::from);
    let archive = Archive::read(&input)?;
    let mut sheets = String::new();
    let mut dealt = BTreeSet::new();
    for (code, set) in &archive.sets {
        if let Some(text) = import(code, set, &archive.prints, &mut dealt)? {
            sheets.push_str(&text);
        }
    }
    let mut out = format!("# MTGJSON {} (MIT, see NOTICE).\n{HEAD}", archive.version);
    append_names(&mut out, &dealt)?;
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
        for entry in fs::read_dir(input).with_context(|| format!("no archive at {input:?}"))? {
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
            if product(&set).is_some() {
                let code = text(&set, "code")?.to_owned();
                ensure!(
                    sets.insert(code.clone(), set).is_none(),
                    "duplicate set {code}"
                );
            }
        }
        Ok(Self {
            version: version.context("no sets")?,
            prints,
            sets,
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

fn count(value: &Value) -> Result<u64> {
    value.as_u64().context("not a count")
}

/// The cards the sheets below name and no card file does, and the ones no
/// table can play.
fn append_names(out: &mut String, dealt: &BTreeSet<u32>) -> Result<()> {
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
    let pool = fs::read_to_string(POOL)?;
    let pool: BTreeSet<_> = pool.lines().map(str::trim).collect();
    for row in baylee_cards_index::ROWS {
        let id = row.index.get();
        if dealt.contains(&id)
            && !replaced.contains_key(&id)
            && !pool.contains(row.name)
            && !pool.contains(row.front_face())
        {
            writeln!(out, "?\t{id}\t{}", row.name)?;
        }
    }
    Ok(())
}

fn import(
    code: &str,
    set: &Value,
    prints: &HashMap<String, Card>,
    dealt: &mut BTreeSet<u32>,
) -> Result<Option<String>> {
    let (kind, booster) = product(set).context("no booster")?;
    let sheets = booster["sheets"].as_object().context("missing sheets")?;
    let layouts = booster["boosters"].as_array().context("missing layouts")?;
    let rarity = rarities(set, sheets, prints)?;
    if rarity.len() < 15 {
        return Ok(None);
    }
    // More than one card from a sheet asks how many printings it holds.
    let mut most: BTreeMap<&str, u64> = BTreeMap::new();
    for layout in layouts {
        for (name, cards) in layout["contents"].as_object().context("no contents")? {
            let most = most.entry(name).or_default();
            *most = (*most).max(count(cards)?);
        }
    }
    let basics = basics(set)?;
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
        let row = sheet_row(
            &format!("{}{mark}", slot(name)),
            &cards,
            // Old sheets hold a basic land in several pictures, and one pack
            // can hold two of them. No other card comes twice from a sheet.
            |id| most > 1 && basics.contains(&id),
            &rarity,
        )?;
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
        if set["isForeignOnly"].as_bool() == Some(true) {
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
    Ok(Some(out))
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

fn basics(set: &Value) -> Result<BTreeSet<u32>> {
    let names: BTreeSet<_> = set["cards"]
        .as_array()
        .context("missing cards")?
        .iter()
        .filter(|card| {
            card["supertypes"]
                .as_array()
                .is_some_and(|types| types.iter().any(|kind| kind == "Basic"))
        })
        .filter_map(|card| card["identifiers"]["scryfallOracleId"].as_str())
        .collect();
    Ok(baylee_cards_index::ROWS
        .iter()
        .filter(|row| names.contains(row.oracle_id))
        .map(|row| row.index.get())
        .collect())
}

fn sheet_row(
    head: &str,
    cards: &BTreeMap<u32, Vec<u64>>,
    keeps_printings: impl Fn(u32) -> bool,
    rarity: &BTreeMap<u32, char>,
) -> Result<String> {
    let mut groups: BTreeMap<(char, u64), Vec<u32>> = BTreeMap::new();
    let mut shared = 0;
    for (&id, weights) in cards {
        let letter = rarity.get(&id).copied().unwrap_or('x');
        let merged = [weights.iter().sum()];
        let entries: &[u64] = if keeps_printings(id) {
            weights
        } else {
            &merged
        };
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
