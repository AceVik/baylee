//! The showcase decks (`data/decks/showcase/`): what every picture we publish
//! is dealt from, and the proof that each of their printings may be shown.
//!
//! Universes Beyond cards are welcome in the client but never appear in a
//! picture we publish: the website, the README, a recording in this
//! repository (owner, 18.12.2026; `docs/legal/images.md` §3, "Recordings of
//! the game show its card images"). A row that names no printing is drawn in
//! the registry's own, and that is often a crossover one: every basic land
//! is Star Trek's or Marvel's, and Sol Ring, Lightning Bolt, Swords to
//! Plowshares and Giant Growth are Marvel's. So a published picture is dealt
//! from these decks, each row pinned to a printing by its Scryfall id, and
//! [`run`] holds every pin to Scryfall's bulk data: the printing is the
//! card's, it is not Universes Beyond by the one rule
//! ([`bulk::universes_beyond`]), it is no Secret Lair drop, and it is a
//! printed English card with its picture and artist. A card that makes a
//! token is refused as well, because a token is drawn in the token ledger's
//! printing, which no deck row pins.
//!
//! [`offline`] is the half that needs no bulk data (every row pinned, no
//! crossover or Secret Lair set code, every card in the ledger); `site check`
//! runs it, and so does a test.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::BufRead;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use baylee_core::deckrow;
use serde_json::Value;

use super::{bulk, catalog};

/// Where the showcase decks live, one `<key>.txt` per deck.
pub(super) const DIR: &str = "data/decks/showcase";

/// Secret Lair's set codes on Scryfall (18.12.2026). Its crossover drops are
/// not all marked Universes Beyond, so no showcase row takes a printing from
/// one; a later set Scryfall names "Secret Lair" is refused by its name.
pub(super) const SECRET_LAIR: [&str; 5] = ["pssc", "slc", "sld", "slp", "slu"];

/// Scryfall's set types that hold no playable printed card: tokens, art
/// series and gold-bordered memorabilia, minigames, Vanguard.
const NOT_A_CARD: [&str; 4] = ["memorabilia", "minigame", "token", "vanguard"];

/// The size of a Commander deck, its commander included.
const COMMANDER_DECK: u32 = 100;
/// The smallest constructed deck.
const DUEL_DECK: u32 = 60;

#[derive(clap::Args)]
pub(super) struct Args {
    /// Scryfall's `default-cards` bulk data, JSON lines, plain or gzip.
    #[arg(long)]
    bulk: Option<PathBuf>,
    /// Download Scryfall's current `default-cards` bulk data first (kept in
    /// `target/site-cache` for the next run).
    #[arg(long)]
    fetch_bulk: bool,
    /// Pin each row that names no printing to the best one this check
    /// allows (newest regular printing in a core or expansion set's modern
    /// frame), then check. Read the diff: a basic land wants a classic
    /// printing chosen by eye.
    #[arg(long)]
    pin: bool,
    /// List the printings this check allows for every card, best first.
    #[arg(long)]
    suggest: bool,
    /// The revision whose card pool the decks must play from.
    #[arg(long, default_value = "HEAD")]
    rev: String,
}

/// Where a row sits in its deck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Zone {
    /// The deck (a commander's own row included).
    Main,
    /// The sideboard.
    Sideboard,
}

/// One card row of a showcase deck.
#[derive(Clone, Debug)]
pub(super) struct Line {
    /// Line number in its file, from 1.
    pub at: usize,
    /// Which list it is in.
    pub zone: Zone,
    /// The row as `baylee_core::deckrow` reads it.
    pub row: deckrow::Row,
}

/// One showcase deck file.
#[derive(Clone, Debug)]
pub(super) struct Deck {
    /// The file's stem: what `BAYLEE_DEV_DECKS` names the deck by.
    pub key: String,
    /// The `[deck:Name]` header.
    pub name: String,
    /// Every card row, in file order.
    pub lines: Vec<Line>,
    /// The `[commander]` names, bare.
    pub commanders: Vec<String>,
}

impl Deck {
    /// Copies in the main list.
    fn main_count(&self) -> u32 {
        self.lines
            .iter()
            .filter(|l| l.zone == Zone::Main)
            .map(|l| l.row.count)
            .sum()
    }
}

/// Reads a deck in the house-deck format (`baylee_cards::decks::house_deck`,
/// `docs/play/precons.md` §"House decks"): a `[deck:Name]` header, one
/// `baylee_core::deckrow` row per line, then optional `[sideboard]` rows and
/// `[commander]` lines, where a commander is a bare card name named by a row
/// of the deck as well. `#` starts a comment.
///
/// # Errors
/// A row before the header, an unknown section, a row the grammar refuses,
/// or no header at all.
pub(super) fn parse(key: &str, text: &str) -> Result<Deck> {
    #[derive(PartialEq)]
    enum Section {
        Before,
        Main,
        Sideboard,
        Commander,
    }
    let mut section = Section::Before;
    let mut name = None;
    let mut lines = Vec::new();
    let mut commanders = Vec::new();
    for (at, raw) in text.lines().enumerate().map(|(i, l)| (i + 1, l.trim_end())) {
        if raw.trim().is_empty() || raw.starts_with('#') {
            continue;
        }
        if let Some(rest) = raw.strip_prefix('[') {
            let rest = rest.trim_end_matches(']');
            section = if let Some(deck) = rest.strip_prefix("deck:") {
                ensure!(name.is_none(), "{key}.txt:{at}: a second [deck:…] header");
                name = Some(deck.to_owned());
                Section::Main
            } else {
                match rest {
                    "sideboard" => Section::Sideboard,
                    "commander" => Section::Commander,
                    other => bail!("{key}.txt:{at}: unknown section [{other}]"),
                }
            };
            continue;
        }
        let zone = match section {
            Section::Before => bail!("{key}.txt:{at}: a card row before the [deck:Name] header"),
            Section::Commander => {
                commanders.push(raw.trim().to_owned());
                continue;
            }
            Section::Main => Zone::Main,
            Section::Sideboard => Zone::Sideboard,
        };
        let row =
            deckrow::parse(raw).map_err(|e| anyhow::anyhow!("{key}.txt:{at}: `{raw}`: {e:?}"))?;
        lines.push(Line { at, zone, row });
    }
    Ok(Deck {
        key: key.to_owned(),
        name: name.with_context(|| format!("{key}.txt: no [deck:Name] header"))?,
        lines,
        commanders,
    })
}

/// Every showcase deck under `root`, by file name.
///
/// # Errors
/// An unreadable directory or file, or a deck [`parse`] refuses.
pub(super) fn read_all(root: &Path) -> Result<Vec<Deck>> {
    let dir = root.join(DIR);
    let mut paths: Vec<_> = fs::read_dir(&dir)
        .with_context(|| format!("reading {DIR}"))?
        .filter_map(std::result::Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "txt"))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|path| {
            let key = path
                .file_stem()
                .and_then(|s| s.to_str())
                .context("a deck file has a name")?;
            parse(key, &fs::read_to_string(path)?)
        })
        .collect()
}

/// A complaint about one row, or about a deck when `at` is `None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Problem {
    /// The deck's key.
    pub deck: String,
    /// The row's line, if it is about a row.
    pub at: Option<usize>,
    /// What is wrong, in a sentence.
    pub why: String,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.at {
            Some(at) => write!(f, "{DIR}/{}.txt:{at}: {}", self.deck, self.why),
            None => write!(f, "{DIR}/{}.txt: {}", self.deck, self.why),
        }
    }
}

/// The ledger's oracle id for a row's name (`baylee_cards_index::row_by_name`).
fn oracle_of(name: &str) -> Option<&'static str> {
    baylee_cards_index::row_by_name(name).map(|r| r.oracle_id)
}

/// What can be said of a deck without Scryfall's bulk data: its shape, and
/// that every row pins a printing outside the crossover and Secret Lair sets
/// of a card the ledger knows.
pub(super) fn offline(deck: &Deck) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut say = |at: Option<usize>, why: String| {
        problems.push(Problem {
            deck: deck.key.clone(),
            at,
            why,
        });
    };
    if deck.lines.is_empty() {
        say(None, "holds no card".into());
    }
    for line in &deck.lines {
        let row = &line.row;
        let at = Some(line.at);
        if oracle_of(&row.name).is_none() {
            say(at, format!("`{}` is no card the ledger knows", row.name));
        }
        match row.print.scryfall_id.as_deref() {
            None => say(
                at,
                format!(
                    "`{}` pins no printing (`scryfall=`); without one it is drawn in the \
                     registry's, which may be Universes Beyond (`site showcase --pin`)",
                    row.name
                ),
            ),
            Some(id) if !bulk::valid_uuid(id) => {
                say(at, format!("`{id}` is no lower-case Scryfall id"));
            }
            Some(_) => {}
        }
        match (&row.print.set, &row.print.collector_number) {
            (Some(set), Some(_)) => {
                let set = set.to_ascii_lowercase();
                let name = &row.name;
                if bulk::UB_SETS.contains(&set.as_str()) {
                    say(
                        at,
                        format!("`{name}` ({set}) is from a Universes Beyond set"),
                    );
                }
                if SECRET_LAIR.contains(&set.as_str()) {
                    say(at, format!("`{name}` ({set}) is from a Secret Lair set"));
                }
            }
            _ if row.print.scryfall_id.is_some() => say(
                at,
                format!(
                    "`{}` names no (SET) and collector number beside its id",
                    row.name
                ),
            ),
            _ => {}
        }
        if row.print.lang.as_deref().is_some_and(|l| l != "en") {
            say(
                at,
                "the pinned printing is English; the row says another language".into(),
            );
        }
    }
    for commander in &deck.commanders {
        let own = deck
            .lines
            .iter()
            .any(|l| l.zone == Zone::Main && l.row.name == *commander && l.row.count == 1);
        if !own {
            say(
                None,
                format!(
                    "commander `{commander}` has no row of its own in the deck, so it \
                     would be seated in the registry's printing"
                ),
            );
        }
    }
    let main = deck.main_count();
    if deck.commanders.is_empty() {
        if main < DUEL_DECK {
            say(
                None,
                format!("holds {main} cards, a duel deck at least {DUEL_DECK}"),
            );
        }
    } else if main != COMMANDER_DECK {
        say(
            None,
            format!(
                "holds {main} cards, a Commander deck {COMMANDER_DECK} (its commander included)"
            ),
        );
    }
    problems
}

/// What makes a printing another world's than the game's own: Universes
/// Beyond, a Secret Lair drop, or a printed name other than the card's.
/// Empty when nothing does.
pub(super) fn crossover(c: &Value) -> Vec<String> {
    let mut why = Vec::new();
    let set = bulk::string(c, "set").unwrap_or_default();
    let number = bulk::string(c, "collector_number").unwrap_or_default();
    if bulk::universes_beyond(c) {
        why.push(format!("({set}) {number} is Universes Beyond"));
    }
    let lair =
        bulk::string(c, "set_name").is_some_and(|n| n.to_ascii_lowercase().contains("secret lair"));
    if SECRET_LAIR.contains(&set) || lair {
        why.push(format!("({set}) {number} is a Secret Lair printing"));
    }
    // A printed name other than the card's own is a crossover's or a
    // series' (Ikoria's Godzilla cards carry no Universes Beyond mark).
    let faces = c.get("card_faces").and_then(Value::as_array);
    if let Some(flavor) = std::iter::once(c)
        .chain(faces.into_iter().flatten())
        .find_map(|f| bulk::string(f, "flavor_name"))
    {
        why.push(format!(
            "({set}) {number} is printed as {flavor}, another name"
        ));
    }
    why
}

/// Why a printing may not appear in a published picture of the card whose
/// oracle id is `oracle`: an empty list when it may.
pub(super) fn refusals(oracle: &str, c: &Value) -> Vec<String> {
    let mut why = Vec::new();
    match bulk::oracle(c) {
        Some(o) if o == oracle => {}
        _ => why.push(format!(
            "is a printing of {}, another card",
            bulk::string(c, "name").unwrap_or("nothing")
        )),
    }
    why.extend(crossover(c));
    if !bulk::english(c) {
        why.push("is not English".into());
    }
    if c["digital"].as_bool().unwrap_or(false) {
        why.push("exists only online".into());
    }
    if c["oversized"].as_bool().unwrap_or(false)
        || bulk::string(c, "set_type").is_some_and(|t| NOT_A_CARD.contains(&t))
    {
        why.push("is no playable printed card (token, art series, memorabilia)".into());
    }
    if !bulk::scanned(c) {
        why.push("has no scanned picture on Scryfall".into());
    }
    if bulk::fact(c).artist.is_none() {
        why.push("names no artist".into());
    }
    if let Some(token) = token(c) {
        why.push(format!(
            "makes a token ({token}), drawn in the token ledger's printing, which no deck pins"
        ));
    }
    if copies(c) {
        why.push(
            "copies a card or spell, and a copy is drawn in the registry's printing of what \
             it copies (`images::ImageSource::Card`), which no deck pins"
                .into(),
        );
    }
    why
}

/// Whether a card's rules text makes a copy ("copy target instant", "enter
/// as a copy of"): the client draws a copy as the copied card, in the
/// registry's printing.
fn copies(c: &Value) -> bool {
    let faces = c.get("card_faces").and_then(Value::as_array);
    std::iter::once(c)
        .chain(faces.into_iter().flatten())
        .filter_map(|f| bulk::string(f, "oracle_text"))
        .any(|t| t.to_ascii_lowercase().contains("copy"))
}

/// The first token a card makes, by Scryfall's related cards or, failing
/// those, its rules text ("create … token").
fn token(c: &Value) -> Option<String> {
    let parts = c.get("all_parts").and_then(Value::as_array);
    if let Some(part) = parts
        .into_iter()
        .flatten()
        .find(|p| p["component"] == "token")
    {
        return Some(bulk::string(part, "name").unwrap_or("a token").to_owned());
    }
    let faces = c.get("card_faces").and_then(Value::as_array);
    let texts = std::iter::once(c)
        .chain(faces.into_iter().flatten())
        .filter_map(|f| bulk::string(f, "oracle_text"));
    texts
        .map(str::to_ascii_lowercase)
        .any(|t| t.contains("create") && t.contains("token"))
        .then(|| "its text creates one".to_owned())
}

/// A printing the check allows, as a row would pin it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Candidate {
    /// Order: lower is better ([`preference`]).
    key: (u8, u8, u8, u8, u8, std::cmp::Reverse<String>, bulk::Number),
    /// Scryfall id.
    pub id: String,
    /// Set code, lower case.
    pub set: String,
    /// Collector number.
    pub number: String,
    /// Artist, for reading a suggestion.
    pub artist: String,
    /// Frame year, for reading a suggestion.
    pub frame: String,
    /// Release day.
    pub released: String,
}

/// How a printing [`refusals`] allows ranks for a row that names none, so a
/// table of them reads as one game: a regular printing before a promotional
/// one; a set somebody opens (core, expansion, masters, Commander, draft
/// innovation, duel or starter decks; The List's reprints, which wear its
/// mark, not among them) before any other; the modern frame before older
/// ones; core and expansion sets before the rest; a plain black-bordered
/// card before a borderless, full-art or showcase treatment; then the
/// newest, then the lowest collector number.
pub(super) fn preference(c: &Value) -> Candidate {
    let set_type = bulk::string(c, "set_type").unwrap_or_default();
    let set = bulk::string(c, "set").unwrap_or_default();
    let kind = match set_type {
        _ if set == "plst" => 3,
        "core" | "expansion" => 0,
        "masters" | "commander" | "draft_innovation" | "duel_deck" | "starter" => 1,
        _ => 3,
    };
    let frame = bulk::string(c, "frame").unwrap_or_default();
    let era = match frame {
        "2015" => 0,
        "2003" => 1,
        _ => 2,
    };
    let treated = c["full_art"].as_bool().unwrap_or(false)
        || c["textless"].as_bool().unwrap_or(false)
        || c["variation"].as_bool().unwrap_or(false)
        || bulk::string(c, "border_color") != Some("black")
        || c.get("frame_effects")
            .and_then(Value::as_array)
            .is_some_and(|e| {
                e.iter()
                    .filter_map(Value::as_str)
                    .any(|e| !matches!(e, "legendary" | "enchantment" | "nyxtouched"))
            });
    let released = bulk::string(c, "released_at").unwrap_or_default();
    let number = bulk::string(c, "collector_number").unwrap_or_default();
    Candidate {
        key: (
            u8::from(c["promo"].as_bool().unwrap_or(false)),
            u8::from(kind == 3),
            era,
            kind,
            u8::from(treated),
            std::cmp::Reverse(released.to_owned()),
            bulk::num_key(number),
        ),
        id: bulk::string(c, "id").unwrap_or_default().to_owned(),
        set: bulk::string(c, "set").unwrap_or_default().to_owned(),
        number: number.to_owned(),
        artist: bulk::fact(c).artist.unwrap_or_default(),
        frame: frame.to_owned(),
        released: released.to_owned(),
    }
}

/// What one pass over the bulk data keeps: the payload of every pinned
/// printing, and every allowed printing of every card, best first.
#[derive(Default)]
pub(super) struct Scan {
    /// Payloads by Scryfall id, for the pinned ids.
    pub pinned: BTreeMap<String, Value>,
    /// Allowed printings by oracle id, best first.
    pub allowed: BTreeMap<String, Vec<Candidate>>,
}

/// Reads the bulk data once.
///
/// # Errors
/// A line that is not JSON, or a read error.
pub(super) fn scan(
    reader: impl BufRead,
    ids: &BTreeSet<String>,
    oracles: &BTreeSet<String>,
) -> Result<Scan> {
    let mut out = Scan::default();
    for (line_number, line) in reader.lines().enumerate() {
        let Some(c) = bulk::payload(&line?, line_number)? else {
            continue;
        };
        if let Some(id) = bulk::string(&c, "id").filter(|id| ids.contains(*id)) {
            out.pinned.insert(id.to_owned(), c.clone());
        }
        if let Some(oracle) = bulk::oracle(&c).filter(|o| oracles.contains(*o))
            && refusals(oracle, &c).is_empty()
        {
            out.allowed
                .entry(oracle.to_owned())
                .or_default()
                .push(preference(&c));
        }
    }
    for list in out.allowed.values_mut() {
        list.sort_by(|a, b| a.key.cmp(&b.key));
    }
    Ok(out)
}

/// Everything wrong with the decks: [`offline`], a card the pool at the
/// checked revision does not play in full, and every pin held to its
/// printing's payload by [`refusals`] and to the set and number the row
/// says.
pub(super) fn problems(
    decks: &[Deck],
    pool: &BTreeMap<String, String>,
    scan: &Scan,
) -> Vec<Problem> {
    let mut problems = Vec::new();
    for deck in decks {
        problems.extend(offline(deck));
        for line in &deck.lines {
            let row = &line.row;
            let mut say = |why: String| {
                problems.push(Problem {
                    deck: deck.key.clone(),
                    at: Some(line.at),
                    why: format!("`{}` {why}", row.name),
                });
            };
            let Some(oracle) = oracle_of(&row.name) else {
                continue;
            };
            match pool.get(oracle).map(String::as_str) {
                Some("implemented") => {}
                Some(status) => say(format!(
                    "is {status} in the pool, so it does not play as printed"
                )),
                None => say("is not in the pool".into()),
            }
            let Some(id) = row.print.scryfall_id.as_deref() else {
                continue;
            };
            let Some(c) = scan.pinned.get(id) else {
                say(format!("pins {id}, which is not in Scryfall's bulk data"));
                continue;
            };
            for why in refusals(oracle, c) {
                say(why);
            }
            let set = bulk::string(c, "set").unwrap_or_default();
            let number = bulk::string(c, "collector_number").unwrap_or_default();
            let says_set = row.print.set.as_deref().map(str::to_ascii_lowercase);
            if says_set.as_deref() != Some(set)
                || row.print.collector_number.as_deref() != Some(number)
            {
                say(format!(
                    "says ({}) {}, but {id} is ({}) {number}",
                    row.print.set.as_deref().unwrap_or("?"),
                    row.print.collector_number.as_deref().unwrap_or("?"),
                    set.to_ascii_uppercase()
                ));
            }
        }
    }
    problems
}

/// Writes the best allowed printing into each row of `text` (the file of
/// `deck`) that pins none. Returns the new text and how many rows changed;
/// a row whose card has no allowed printing is left as it is, for the
/// check to name.
pub(super) fn pin(text: &str, deck: &Deck, scan: &Scan) -> (String, usize) {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let mut changed = 0;
    for line in &deck.lines {
        if line.row.print.scryfall_id.is_some() {
            continue;
        }
        let Some(best) = oracle_of(&line.row.name)
            .and_then(|o| scan.allowed.get(o))
            .and_then(|list| list.first())
        else {
            continue;
        };
        let mut row = line.row.clone();
        row.print.set = Some(best.set.to_ascii_uppercase());
        row.print.collector_number = Some(best.number.clone());
        row.print.scryfall_id = Some(best.id.clone());
        lines[line.at - 1] = row.to_string();
        changed += 1;
    }
    let mut out = lines.join("\n");
    if text.ends_with('\n') {
        out.push('\n');
    }
    (out, changed)
}

/// `site showcase`: pin, suggest and check.
///
/// # Errors
/// Missing bulk data, an unreadable deck, or any [`Problem`].
pub(super) fn run(root: &Path, args: Args) -> Result<()> {
    let from_root = |p: PathBuf| if p.is_absolute() { p } else { root.join(p) };
    let bulk = match (args.bulk, args.fetch_bulk) {
        (Some(path), _) => from_root(path),
        (None, true) => bulk::fetch_bulk(&root.join("target/site-cache"))?,
        (None, false) => bail!(
            "the check reads Scryfall's bulk data: --bulk <default-cards.jsonl[.gz]> or --fetch-bulk"
        ),
    };
    let (_, files) = catalog::tree(root, &args.rev)?;
    let catalog = catalog::parse(&files)?;
    let pool: BTreeMap<String, String> = catalog
        .pool
        .into_iter()
        .map(|(oracle, card)| (oracle, card.status))
        .collect();
    let mut decks = read_all(root)?;
    ensure!(!decks.is_empty(), "no deck in {DIR}");
    let scan_of = |decks: &[Deck]| -> Result<Scan> {
        let ids = decks
            .iter()
            .flat_map(|d| &d.lines)
            .filter_map(|l| l.row.print.scryfall_id.clone())
            .collect();
        let oracles = decks
            .iter()
            .flat_map(|d| &d.lines)
            .filter_map(|l| oracle_of(&l.row.name).map(str::to_owned))
            .collect();
        scan(bulk::open(&bulk)?, &ids, &oracles)
    };
    let mut scanned = scan_of(&decks)?;
    if args.pin {
        let mut pinned = 0;
        for deck in &decks {
            let path = root.join(DIR).join(format!("{}.txt", deck.key));
            let (text, changed) = pin(&fs::read_to_string(&path)?, deck, &scanned);
            if changed > 0 {
                fs::write(&path, text)?;
                println!("{DIR}/{}.txt: pinned {changed} row(s)", deck.key);
                pinned += changed;
            }
        }
        if pinned > 0 {
            decks = read_all(root)?;
            scanned = scan_of(&decks)?;
        }
    }
    if args.suggest {
        suggest(&decks, &scanned);
    }
    let problems = problems(&decks, &pool, &scanned);
    if !problems.is_empty() {
        for p in &problems {
            eprintln!("{p}");
        }
        bail!(
            "{} problem(s): a published picture dealt from these decks could show a card it may not",
            problems.len()
        );
    }
    summary(&decks, &bulk);
    Ok(())
}

/// Every allowed printing of each card, best first, as rows to paste.
fn suggest(decks: &[Deck], scanned: &Scan) {
    let mut seen = BTreeSet::new();
    for line in decks.iter().flat_map(|d| &d.lines) {
        let Some(oracle) = oracle_of(&line.row.name).filter(|o| seen.insert(*o)) else {
            continue;
        };
        println!("{}", line.row.name);
        for c in scanned.allowed.get(oracle).into_iter().flatten().take(8) {
            println!(
                "  1 {} ({}) {} scryfall={}    # {}, {} frame, {}",
                line.row.name,
                c.set.to_ascii_uppercase(),
                c.number,
                c.id,
                c.artist,
                c.frame,
                c.released
            );
        }
    }
}

/// One line per deck and what the check proved, once it passed.
fn summary(decks: &[Deck], bulk: &Path) {
    let rows: usize = decks.iter().map(|d| d.lines.len()).sum();
    let cards: u32 = decks
        .iter()
        .flat_map(|d| &d.lines)
        .map(|l| l.row.count)
        .sum();
    for deck in decks {
        let kind = if deck.commanders.is_empty() {
            "duel".to_owned()
        } else {
            format!("Commander, led by {}", deck.commanders.join(" and "))
        };
        println!(
            "{:<28} {:>3} cards  {kind}  ({})",
            deck.key,
            deck.main_count(),
            deck.name
        );
    }
    println!(
        "showcase: {} decks, {cards} cards in {rows} rows; every card plays in full and every \
         printing is its own, English, scanned with its artist, makes no token or copy, and is \
         neither Universes Beyond nor Secret Lair ({})",
        decks.len(),
        bulk.file_name()
            .map_or_default(|n| n.to_string_lossy().into_owned())
    );
}
