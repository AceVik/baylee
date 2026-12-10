//! Turns the decks played in a live export (`baylee-gateway records export`)
//! into eval4 deck manifests, one per format: Standard, Highlander, Commander.
//!
//! A record is `NNNNNN.jsonl.gz`, one game: a header line (`preset.format`,
//! `preset.seats[].deck[].card`, `preset.seats[].commanders[]`,
//! `execution.cards`, the card registry commit the game ran on) and the
//! `declared_mind` lines that follow it. Only that prefix is read.
//!
//! What it does:
//!
//! - Names cards through the `CardIndex` ledger (`crates/baylee-cards-index/
//!   src/generated.rs`) **as git has it** at every registry commit the export
//!   names, never through the compiled table: a live commit may be newer than
//!   this checkout. It then checks the ledger is append-only in practice, i.e.
//!   every revision agrees on the oracle id of every index it holds. A record
//!   whose index its own registry does not hold, or two revisions that
//!   disagree, are reported, and the latter is fatal.
//! - Takes Standard as `Freeform` with a 60-card deck and no commander;
//!   other Freeform decks are counted by size and left out.
//! - Merges decks to one per (card multiset, commanders), counts every seat
//!   that played it, and splits by the deck's identity hash (about 80/20).
//! - Writes the deck files, which `HouseDeck::parse_any` reads back (checked
//!   for every deck this build can parse), and two manifests per format: all
//!   decks, and the decks whose every card is in the card pool of
//!   `--catalog-rev`, from `crates/cards/pool/src/generated.rs` at that
//!   revision. Cards of a deck outside that pool are listed in `report.json`.
//! - Writes `--deck-weights` files (`weights.<variant>.<split>.json`): the
//!   raw `play_count` stays in the manifest entry, the weight is the count
//!   scaled so the heaviest deck gets `--weight-cap` (eval4 plays a deck as
//!   many times as its weight).
//!
//! Without `--write` nothing is written and only the summary is printed.
#![allow(
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    reason = "an operator's export reader: counts far below 2^52, one pass top to bottom"
)]

// Looks cards up, so this program holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::io::BufReader;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context as _, Result, bail, ensure};
use baylee_train::housedeck::HouseDeck;
use baylee_train::working::repo_root;
use clap::Parser;
use flate2::read::GzDecoder;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

const LEDGER: &str = "crates/baylee-cards-index/src/generated.rs";
const POOL: &str = "crates/cards/pool/src/generated.rs";

#[derive(Parser)]
#[command(about = "Builds eval4 deck manifests from the decks played in a live export")]
struct Args {
    /// The export directory of `NNNNNN.jsonl.gz` files.
    #[arg(long)]
    export: PathBuf,
    /// Where `standard/`, `highlander/` and `commander/` go.
    #[arg(long)]
    out: PathBuf,
    /// The checkout whose git history holds the card ledgers.
    #[arg(long)]
    repo: Option<PathBuf>,
    /// The engine revision a deck must be fully playable on for the
    /// `playable` manifests.
    #[arg(long, default_value = "8db69ee57b")]
    catalog_rev: String,
    /// What the manifest `path`s start with; the default is the absolute
    /// `--out`. Set it to where the files will lie on the machine eval4 runs
    /// on (eval4 joins a relative path onto its own repo root).
    #[arg(long)]
    path_prefix: Option<String>,
    /// The weight of the most-played deck in the weights files.
    #[arg(long, default_value_t = 20)]
    weight_cap: u64,
    /// Read only the first N files (a trial run).
    #[arg(long)]
    limit_files: Option<usize>,
    /// Write the files. Without it nothing is written.
    #[arg(long)]
    write: bool,
}

// ---------------------------------------------------------------- formats

/// The three eval4 shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Standard,
    Highlander,
    Commander,
}

impl Kind {
    const ALL: [Self; 3] = [Self::Standard, Self::Highlander, Self::Commander];
    /// The directory, and the manifest `rated_format`.
    fn rated(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Highlander => "highlander",
            Self::Commander => "commander",
        }
    }
    /// The manifest `format`, which eval4's `--shape` matches.
    fn shape(self) -> &'static str {
        match self {
            Self::Standard => "constructed",
            Self::Highlander => "highlander",
            Self::Commander => "commander",
        }
    }
}

/// Which shape a seat's deck is, or why it is none.
fn classify(preset_format: &str, main: usize, commanders: usize) -> Result<Kind, String> {
    match preset_format {
        "Commander" if commanders > 0 => Ok(Kind::Commander),
        "Commander" => Err(format!("Commander with {main} cards, no commander")),
        "Highlander" => Ok(Kind::Highlander),
        "Freeform" if main == 60 && commanders == 0 => Ok(Kind::Standard),
        "Freeform" => Err(format!(
            "Freeform with {main} cards, {commanders} commanders"
        )),
        other => Err(format!("format {other}")),
    }
}

// ---------------------------------------------------------------- records

/// Who played a seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mind {
    /// No declared mind: a person at an open seat.
    Open,
    Llm,
    House,
}

#[derive(Debug)]
struct SeatDeck {
    cards: Vec<u32>,
    commanders: Vec<u32>,
    mind: Mind,
}

#[derive(Debug)]
struct Game {
    hash: String,
    /// The registry commit the game ran on.
    registry: String,
    format: String,
    seats: Vec<SeatDeck>,
}

fn card_of(v: &Value) -> Option<u32> {
    v.as_u64()
        .or_else(|| v["card"].as_u64())
        .and_then(|c| u32::try_from(c).ok())
}

/// `registry@<sha>` of `execution.cards`, else the commit in parentheses in
/// `build` (`0.1.0-beta.6+build.2974 (fa435eaf21)`), which older records
/// have instead.
fn registry_of(header: &Value) -> Option<String> {
    if let Some(r) = header["execution"]["cards"].as_str() {
        return r.strip_prefix("registry@").map(str::to_owned);
    }
    let build = header["build"].as_str()?;
    let open = build.rfind('(')?;
    let rev = build[open + 1..].strip_suffix(')')?;
    Some(rev.to_owned())
}

/// Reads the header and the `declared_mind` lines of one record.
fn read_game(reader: impl std::io::BufRead) -> Result<Game> {
    let mut lines = reader.lines();
    let first = lines.next().context("empty record")??;
    let header: Value = serde_json::from_str(&first).context("header line")?;
    let preset = &header["preset"];
    let seats_json = preset["seats"].as_array().context("preset.seats")?;
    let mut seats = Vec::new();
    for seat in seats_json {
        let cards = seat["deck"]
            .as_array()
            .context("seat.deck")?
            .iter()
            .map(|c| card_of(c).context("a deck entry has no card"))
            .collect::<Result<Vec<_>>>()?;
        let commanders = seat["commanders"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|c| card_of(c).context("a commander has no card"))
            .collect::<Result<Vec<_>>>()?;
        seats.push(SeatDeck {
            cards,
            commanders,
            mind: Mind::Open,
        });
    }
    for line in lines {
        let line = line?;
        let v: Value = serde_json::from_str(&line)?;
        match v["kind"].as_str() {
            Some("declared_mind") => {
                let at = v["seat"].as_u64().context("declared_mind.seat")? as usize;
                if let Some(seat) = seats.get_mut(at) {
                    seat.mind = match v["mind"]["kind"].as_str() {
                        Some("house") => Mind::House,
                        Some(k) if k.starts_with("llm") => Mind::Llm,
                        _ => Mind::Open,
                    };
                }
            }
            // Everything after the declarations is play.
            _ => break,
        }
    }
    Ok(Game {
        hash: header["hash"].as_str().unwrap_or_default().to_owned(),
        registry: registry_of(&header).context("neither execution.cards nor a build commit")?,
        format: preset["format"]
            .as_str()
            .context("preset.format")?
            .to_owned(),
        seats,
    })
}

// ----------------------------------------------------------------- ledger

#[derive(Clone, Debug, PartialEq, Eq)]
struct LedgerRow {
    oracle: String,
    /// The card's whole name, `A // B` for a two-faced card.
    name: String,
}

impl LedgerRow {
    /// The spelling the pool names the card by.
    fn front_face(&self) -> &str {
        self.name.split(" // ").next().unwrap_or(&self.name)
    }
}

/// The text of a Rust string literal that starts right after its opening
/// quote.
fn rust_string(rest: &str) -> Option<String> {
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

/// `Row { index: CardIndex::new(N), oracle_id: "…", …, name: "…" },` lines.
fn parse_ledger(text: &str) -> BTreeMap<u32, LedgerRow> {
    let mut rows = BTreeMap::new();
    for line in text.lines() {
        let Some(at) = line.find("CardIndex::new(") else {
            continue;
        };
        let rest = &line[at + "CardIndex::new(".len()..];
        let Some((index, rest)) = rest.split_once(')') else {
            continue;
        };
        let (Ok(index), Some(o), Some(n)) = (
            index.parse::<u32>(),
            rest.find("oracle_id: \""),
            rest.find("name: \""),
        ) else {
            continue;
        };
        let (Some(oracle), Some(name)) = (
            rust_string(&rest[o + "oracle_id: \"".len()..]),
            rust_string(&rest[n + "name: \"".len()..]),
        ) else {
            continue;
        };
        rows.insert(index, LedgerRow { oracle, name });
    }
    rows
}

/// The oracle ids of the pool's `ALL` table.
fn parse_pool(text: &str) -> HashSet<String> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim().strip_prefix('"')?.strip_suffix("\",")?;
            (l.len() == 36 && l.bytes().filter(|b| *b == b'-').count() == 4).then(|| l.to_owned())
        })
        .collect()
}

fn git_show(repo: &Path, rev: &str, path: &str) -> Result<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .arg("show")
        .arg(format!("{rev}:{path}"))
        .output()
        .context("running git")?;
    ensure!(
        out.status.success(),
        "git show {rev}:{path}: {}",
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(String::from_utf8(out.stdout)?)
}

/// What the ledgers of several revisions say, and whether they agree.
struct Ledgers {
    by_rev: BTreeMap<String, BTreeMap<u32, LedgerRow>>,
}

impl Ledgers {
    /// Index by index, every revision that holds it must name the same oracle
    /// id. Returns what disagrees, and the names that changed.
    fn check(&self) -> (Vec<String>, Vec<String>) {
        let mut oracle_conflicts = Vec::new();
        let mut renames = Vec::new();
        let mut seen: BTreeMap<u32, (&str, &LedgerRow)> = BTreeMap::new();
        for (rev, rows) in &self.by_rev {
            for (index, row) in rows {
                match seen.get(index) {
                    None => {
                        seen.insert(*index, (rev, row));
                    }
                    Some((other, prior)) => {
                        if prior.oracle != row.oracle {
                            oracle_conflicts.push(format!(
                                "index {index}: {} at {other}, {} at {rev}",
                                prior.oracle, row.oracle
                            ));
                        } else if prior.name != row.name {
                            renames.push(format!(
                                "index {index}: {:?} at {other}, {:?} at {rev}",
                                prior.name, row.name
                            ));
                        }
                    }
                }
            }
        }
        (oracle_conflicts, renames)
    }

    /// The row of `index`, from the revision with the longest ledger that
    /// holds it (the newest spelling).
    fn row(&self, index: u32) -> Option<&LedgerRow> {
        self.by_rev
            .values()
            .filter_map(|rows| rows.get(&index).map(|r| (rows.len(), r)))
            .max_by_key(|(len, _)| *len)
            .map(|(_, r)| r)
    }
}

// ------------------------------------------------------------------ decks

/// A deck: the main cards (with copies) and the commanders.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct DeckKey {
    cards: BTreeMap<u32, u32>,
    commanders: BTreeSet<u32>,
}

impl DeckKey {
    fn new(cards: &[u32], commanders: &[u32]) -> Self {
        let mut m = BTreeMap::new();
        for c in cards {
            *m.entry(*c).or_default() += 1;
        }
        Self {
            cards: m,
            commanders: commanders.iter().copied().collect(),
        }
    }

    /// SHA-256 over the JSON `(index, count)` pairs and the commander indices.
    fn identity(&self) -> String {
        let pairs: Vec<(u32, u32)> = self.cards.iter().map(|(c, k)| (*c, *k)).collect();
        let bytes = serde_json::to_vec(&json!([pairs, self.commanders])).expect("json");
        hex(&Sha256::digest(bytes))
    }

    fn all_cards(&self) -> impl Iterator<Item = u32> + '_ {
        self.cards.keys().chain(&self.commanders).copied()
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// Test for the first two of ten residues of the identity's first eight hex
/// digits: about 20 per cent.
fn split_of(identity: &str) -> &'static str {
    let n = u32::from_str_radix(&identity[..8], 16).expect("hex");
    if n % 10 < 2 { "test" } else { "train" }
}

/// The deck file: `[deck:id]`, one `N Name` row per card, `[commander]`.
fn deck_text(id: &str, key: &DeckKey, ledgers: &Ledgers) -> Result<String> {
    let name = |c: u32| -> Result<&str> {
        Ok(ledgers
            .row(c)
            .with_context(|| format!("card index {c} is in no ledger"))?
            .front_face())
    };
    let mut rows = BTreeMap::new();
    for (c, k) in &key.cards {
        *rows.entry(name(*c)?).or_insert(0) += k;
    }
    let mut out = format!("[deck:{id}]\n");
    for (n, k) in rows {
        let _ = writeln!(out, "{k} {n}");
    }
    if !key.commanders.is_empty() {
        out.push_str("\n[commander]\n");
        let mut names = key
            .commanders
            .iter()
            .map(|c| name(*c))
            .collect::<Result<Vec<_>>>()?;
        names.sort_unstable();
        for n in names {
            let _ = writeln!(out, "{n}");
        }
    }
    Ok(out)
}

/// The weight of each deck: `play_count` scaled so the most played gets `cap`,
/// at least 1.
fn scaled_weights(counts: &[(String, u64)], cap: u64) -> BTreeMap<String, u64> {
    let max = counts.iter().map(|(_, c)| *c).max().unwrap_or(1).max(1);
    counts
        .iter()
        .map(|(id, c)| (id.clone(), (c * cap).div_ceil(max).max(1)))
        .collect()
}

#[derive(Default)]
struct Plays {
    seats: u64,
    games: BTreeSet<String>,
    open: u64,
    llm: u64,
    house: u64,
    registries: BTreeSet<String>,
}

struct Deck {
    key: DeckKey,
    plays: Plays,
}

// ------------------------------------------------------------------- main

fn mkdir_private(path: &Path) -> Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
        .with_context(|| format!("creating {}", path.display()))
}

fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write as _;
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)
        .with_context(|| format!("writing {}", path.display()))?;
    f.write_all(bytes)?;
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();
    let repo = args.repo.clone().unwrap_or_else(repo_root);

    // 1. Read every record.
    let mut files: Vec<PathBuf> = fs::read_dir(&args.export)
        .with_context(|| format!("reading {}", args.export.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.to_string_lossy().ends_with(".jsonl.gz"))
        .collect();
    files.sort();
    if let Some(n) = args.limit_files {
        files.truncate(n);
    }
    let mut decks: BTreeMap<Kind, BTreeMap<DeckKey, Plays>> = BTreeMap::new();
    let mut registries: BTreeMap<String, u64> = BTreeMap::new();
    let mut max_index: BTreeMap<String, u32> = BTreeMap::new();
    let mut left_out: BTreeMap<String, u64> = BTreeMap::new();
    let mut unreadable = Vec::new();
    let mut seen_hashes = HashSet::new();
    let mut duplicate_games = 0_u64;
    let mut games = 0_u64;
    for (n, path) in files.iter().enumerate() {
        let name = path
            .file_name()
            .map_or_else(String::new, |f| f.to_string_lossy().into_owned());
        let game = fs::File::open(path)
            .map_err(anyhow::Error::from)
            .and_then(|f| read_game(BufReader::new(GzDecoder::new(f))));
        let game = match game {
            Ok(g) => g,
            Err(e) => {
                unreadable.push(format!("{name}: {e:#}"));
                continue;
            }
        };
        if !game.hash.is_empty() && !seen_hashes.insert(game.hash.clone()) {
            duplicate_games += 1;
            continue;
        }
        games += 1;
        *registries.entry(game.registry.clone()).or_default() += 1;
        for seat in &game.seats {
            let top = seat.cards.iter().chain(&seat.commanders).max().copied();
            if let Some(top) = top {
                let m = max_index.entry(game.registry.clone()).or_default();
                *m = (*m).max(top);
            }
            match classify(&game.format, seat.cards.len(), seat.commanders.len()) {
                Err(why) => *left_out.entry(why).or_default() += 1,
                Ok(kind) => {
                    let p = decks
                        .entry(kind)
                        .or_default()
                        .entry(DeckKey::new(&seat.cards, &seat.commanders))
                        .or_default();
                    p.seats += 1;
                    p.games.insert(name.clone());
                    match seat.mind {
                        Mind::Open => p.open += 1,
                        Mind::Llm => p.llm += 1,
                        Mind::House => p.house += 1,
                    }
                    p.registries.insert(game.registry.clone());
                }
            }
        }
        if (n + 1) % 3000 == 0 {
            eprintln!("[live_decks4] read {} / {} records", n + 1, files.len());
        }
    }

    // 2. The ledgers at every registry commit, and at the catalog revision.
    let mut ledgers = Ledgers {
        by_rev: BTreeMap::new(),
    };
    let mut ledger_errors = Vec::new();
    for rev in registries.keys().chain(std::iter::once(&args.catalog_rev)) {
        if ledgers.by_rev.contains_key(rev) {
            continue;
        }
        match git_show(&repo, rev, LEDGER) {
            Ok(text) => {
                ledgers.by_rev.insert(rev.clone(), parse_ledger(&text));
            }
            Err(e) => ledger_errors.push(format!("{rev}: {e:#}")),
        }
    }
    let (oracle_conflicts, renames) = ledgers.check();
    ensure!(
        oracle_conflicts.is_empty(),
        "card indices are NOT stable across registry commits: {oracle_conflicts:?}"
    );
    // A record's own registry must hold every index it uses.
    let mut beyond_own_registry = Vec::new();
    for (rev, top) in &max_index {
        match ledgers.by_rev.get(rev) {
            Some(rows) if rows.contains_key(top) => {}
            Some(rows) => beyond_own_registry.push(format!(
                "{rev}: index {top} used, ledger ends at {:?}",
                rows.keys().next_back()
            )),
            None => {}
        }
    }

    // 3. The pool of the catalog revision.
    let pool = parse_pool(&git_show(&repo, &args.catalog_rev, POOL)?);
    ensure!(
        pool.len() > 1000,
        "pool at {} has {} cards",
        args.catalog_rev,
        pool.len()
    );
    let playable_label = format!("playable-{}", args.catalog_rev);

    // 4. Decks per format.
    let prefix = args.path_prefix.clone().unwrap_or_else(|| {
        args.out
            .canonicalize()
            .unwrap_or_else(|_| args.out.clone())
            .to_string_lossy()
            .into_owned()
    });
    let mut summary = serde_json::Map::new();
    let mut report = serde_json::Map::new();
    let mut unparsable_here = Vec::new();
    for kind in Kind::ALL {
        let Some(found) = decks.remove(&kind) else {
            continue;
        };
        let mut list: Vec<Deck> = found
            .into_iter()
            .map(|(key, plays)| Deck { key, plays })
            .collect();
        list.sort_by(|a, b| {
            b.plays
                .seats
                .cmp(&a.plays.seats)
                .then_with(|| a.key.cmp(&b.key))
        });
        let dir = args.out.join(kind.rated());
        let total_plays: u64 = list.iter().map(|d| d.plays.seats).sum();
        let mut entries = Vec::new();
        let mut counts: Vec<(String, u64, bool, &str)> = Vec::new();
        let mut deck_files = Vec::new();
        let mut taken_ids = BTreeSet::new();
        let mut unknown: BTreeMap<u32, (String, u64)> = BTreeMap::new();
        let mut irregular = BTreeMap::<String, u64>::new();
        for deck in &list {
            let identity = deck.key.identity();
            let mut len = 8;
            while !taken_ids.insert(format!("live-{}-{}", kind.rated(), &identity[..len])) {
                len += 2;
            }
            let id = format!("live-{}-{}", kind.rated(), &identity[..len]);
            let split = split_of(&identity);
            let text = deck_text(&id, &deck.key, &ledgers)?;
            let sha = hex(&Sha256::digest(text.as_bytes()));
            // Playable on the catalog revision: every card's oracle id is in its pool.
            let missing: Vec<u32> = deck
                .key
                .all_cards()
                .filter(|c| ledgers.row(*c).is_none_or(|r| !pool.contains(&r.oracle)))
                .collect();
            for c in &missing {
                let e = unknown.entry(*c).or_insert_with(|| {
                    (
                        ledgers
                            .row(*c)
                            .map_or_else(|| "?".to_owned(), |r| r.name.clone()),
                        0,
                    )
                });
                e.1 += 1;
            }
            // Round trip through this build's reader.
            let mut readable = true;
            match HouseDeck::parse_any(&id, &text) {
                Ok(back) => {
                    let mut got: BTreeMap<u32, u32> = BTreeMap::new();
                    for c in &back.deck.main {
                        *got.entry(c.index.get()).or_default() += 1;
                    }
                    let cmd: BTreeSet<u32> =
                        back.deck.commanders.iter().map(|c| c.index.get()).collect();
                    ensure!(
                        got == deck.key.cards && cmd == deck.key.commanders,
                        "{id}: the deck file reads back as another deck"
                    );
                }
                Err(e) => {
                    readable = false;
                    unparsable_here.push(format!("{id}: {e:#}"));
                }
            }
            let (main_n, cmd_n) = (
                deck.key.cards.values().sum::<u32>(),
                deck.key.commanders.len(),
            );
            let regular = match kind {
                Kind::Standard => main_n == 60,
                Kind::Highlander => main_n == 100,
                Kind::Commander => main_n + u32::try_from(cmd_n)? == 100,
            };
            if !regular {
                *irregular
                    .entry(format!("{main_n} main + {cmd_n} commanders"))
                    .or_default() += 1;
            }
            counts.push((id.clone(), deck.plays.seats, missing.is_empty(), split));
            entries.push(json!({
                "id": id,
                "format": kind.shape(),
                "rated_format": kind.rated(),
                "path": format!("{prefix}/{}/decks/{id}.txt", kind.rated()),
                "sha256": sha,
                "split": split,
                "deck_hash": identity,
                "play_count": deck.plays.seats,
                "game_count": deck.plays.games.len(),
                "plays_open": deck.plays.open,
                "plays_llm": deck.plays.llm,
                "plays_house": deck.plays.house,
                "registries": deck.plays.registries,
                "main_count": main_n,
                "commanders": deck.key.commanders.iter().filter_map(|c| ledgers.row(*c).map(|r| r.front_face().to_owned())).collect::<Vec<_>>(),
                "playable_on": if missing.is_empty() { json!([args.catalog_rev]) } else { json!([]) },
                "cards_outside_catalog": missing.iter().filter_map(|c| ledgers.row(*c).map(|r| r.name.clone())).collect::<Vec<_>>(),
                "readable_by_this_build": readable,
            }));
            deck_files.push((id, text));
        }

        let share = |n: usize| -> f64 {
            list.iter().take(n).map(|d| d.plays.seats).sum::<u64>() as f64
                / total_plays.max(1) as f64
        };
        let by_split = |split: &str, playable_only: bool| {
            counts
                .iter()
                .filter(|c| c.3 == split && (!playable_only || c.2))
                .count()
        };
        summary.insert(
            kind.rated().to_owned(),
            json!({
                "decks": list.len(),
                "train": by_split("train", false),
                "test": by_split("test", false),
                "playable_decks": counts.iter().filter(|c| c.2).count(),
                "playable_train": by_split("train", true),
                "playable_test": by_split("test", true),
                "seat_plays": total_plays,
                "top1_share": share(1),
                "top10_share": share(10),
                "top100_share": share(100),
                "irregular_sizes": irregular,
                "readable_by_this_build": entries.iter().filter(|e| e["readable_by_this_build"] == json!(true)).count(),
            }),
        );
        report.insert(
            kind.rated().to_owned(),
            json!({
                "cards_outside_catalog": unknown.iter().map(|(c, (n, decks))| json!({"index": c, "name": n, "decks": decks})).collect::<Vec<_>>(),
            }),
        );

        if args.write {
            mkdir_private(&dir.join("decks"))?;
            for (id, text) in &deck_files {
                write_private(
                    &dir.join("decks").join(format!("{id}.txt")),
                    text.as_bytes(),
                )?;
            }
            for (variant, only_playable) in [("all", false), (playable_label.as_str(), true)] {
                let chosen: Vec<&Value> = entries
                    .iter()
                    .filter(|e| !only_playable || e["playable_on"] != json!([]))
                    .collect();
                let manifest = json!({
                    "decks": chosen,
                    "source": "live export",
                    "catalog_rev": args.catalog_rev,
                    "variant": variant,
                });
                write_private(
                    &dir.join(format!("manifest.{variant}.json")),
                    &serde_json::to_vec_pretty(&manifest)?,
                )?;
                for split in ["train", "test"] {
                    let chosen: Vec<(String, u64)> = counts
                        .iter()
                        .filter(|c| c.3 == split && (!only_playable || c.2))
                        .map(|c| (c.0.clone(), c.1))
                        .collect();
                    write_private(
                        &dir.join(format!("weights.{variant}.{split}.json")),
                        &serde_json::to_vec_pretty(&scaled_weights(&chosen, args.weight_cap))?,
                    )?;
                }
            }
        }
    }

    let full = json!({
        "records_read": games,
        "records_unreadable": unreadable,
        "duplicate_game_hashes_skipped": duplicate_games,
        "registries": registries,
        "ledger_revisions": ledgers.by_rev.iter().map(|(r, l)| (r.clone(), l.len())).collect::<BTreeMap<_, _>>(),
        "ledger_errors": ledger_errors,
        "ledger_oracle_conflicts": oracle_conflicts,
        "ledger_name_changes": renames,
        "index_beyond_own_registry": beyond_own_registry,
        "seats_left_out": left_out,
        "catalog_rev": args.catalog_rev,
        "pool_cards_at_catalog_rev": pool.len(),
        "unparsable_by_this_build": unparsable_here,
        "per_format": summary,
        "outside_catalog": report,
    });
    if args.write {
        mkdir_private(&args.out)?;
        write_private(
            &args.out.join("report.json"),
            &serde_json::to_vec_pretty(&full)?,
        )?;
    }
    println!("{}", serde_json::to_string_pretty(&full)?);
    if !args.write {
        eprintln!("dry run: nothing written (pass --write)");
    }
    if !full["ledger_errors"].as_array().is_none_or(Vec::is_empty) {
        bail!("some registry commits have no readable ledger; see ledger_errors");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEDGER_TEXT: &str = r#"
    Row { index: CardIndex::new(0), oracle_id: "aaaaaaaa-0000-0000-0000-000000000000", constant: "ONE", set: "lea", name: "Card One" },
    Row { index: CardIndex::new(1), oracle_id: "bbbbbbbb-0000-0000-0000-000000000000", constant: "TWO", set: "lea", name: "Fire // Ice" },
    Row { index: CardIndex::new(2), oracle_id: "cccccccc-0000-0000-0000-000000000000", constant: "THR", set: "lea", name: "Say \"Hi\"" },
    "#;

    fn ledgers_of(text: &str) -> Ledgers {
        Ledgers {
            by_rev: BTreeMap::from([("rev".to_owned(), parse_ledger(text))]),
        }
    }

    fn record(format: &str, extra_header: &str, tail: &str) -> String {
        let deck = |cards: &[u32]| {
            cards
                .iter()
                .map(|c| format!(r#"{{"card":{c}}}"#))
                .collect::<Vec<_>>()
                .join(",")
        };
        format!(
            r#"{{"kind":"header","hash":"h1",{extra_header}"preset":{{"format":"{format}","seats":[{{"deck":[{}],"commanders":[]}},{{"deck":[{}],"commanders":[{{"card":2}}]}}]}}}}
{tail}"#,
            deck(&[0, 0, 1]),
            deck(&[1, 1])
        )
    }

    #[test]
    fn ledger_rows_keep_two_faces_and_escapes() {
        let rows = parse_ledger(LEDGER_TEXT);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[&1].name, "Fire // Ice");
        assert_eq!(rows[&1].front_face(), "Fire");
        assert_eq!(rows[&2].name, "Say \"Hi\"");
    }

    #[test]
    fn pool_lines_are_oracle_ids() {
        let text = "    (\n        \"0004ebd0-dfd6-4276-b4a6-de0003e94237\",\n        &x::CARD,\n    ),\n  \"short\",";
        assert_eq!(parse_pool(text).len(), 1);
    }

    #[test]
    fn disagreeing_ledgers_are_caught_and_renames_are_not_conflicts() {
        let mut l = ledgers_of(LEDGER_TEXT);
        let same = LEDGER_TEXT.replace("Card One", "Card 1");
        l.by_rev.insert("rev2".into(), parse_ledger(&same));
        let (conflicts, renames) = l.check();
        assert!(conflicts.is_empty());
        assert_eq!(renames.len(), 1);
        let moved = LEDGER_TEXT.replace("aaaaaaaa", "dddddddd");
        l.by_rev.insert("rev3".into(), parse_ledger(&moved));
        assert_eq!(l.check().0.len(), 1);
    }

    #[test]
    fn classify_follows_the_task() {
        assert_eq!(classify("Freeform", 60, 0), Ok(Kind::Standard));
        assert!(classify("Freeform", 40, 0).is_err());
        assert!(classify("Freeform", 60, 1).is_err());
        assert_eq!(classify("Commander", 99, 1), Ok(Kind::Commander));
        assert!(classify("Commander", 60, 0).is_err());
        assert_eq!(classify("Highlander", 100, 0), Ok(Kind::Highlander));
        assert_eq!(Kind::Standard.shape(), "constructed");
        assert_eq!(Kind::Standard.rated(), "standard");
    }

    #[test]
    fn identity_ignores_order_and_separates_commanders() {
        let a = DeckKey::new(&[3, 1, 1], &[]);
        let b = DeckKey::new(&[1, 3, 1], &[]);
        assert_eq!(a, b);
        assert_eq!(a.identity(), b.identity());
        assert_ne!(a.identity(), DeckKey::new(&[1, 3], &[]).identity());
        assert_ne!(a.identity(), DeckKey::new(&[1, 1], &[3]).identity());
        assert_eq!(a.identity().len(), 64);
    }

    #[test]
    fn split_is_deterministic_and_about_a_fifth() {
        let test = (0..2000_u32)
            .filter(|i| split_of(&DeckKey::new(&[*i, i + 1], &[]).identity()) == "test")
            .count();
        assert!((300..500).contains(&test), "{test} test decks of 2000");
        assert_eq!(split_of("00000001ff"), "test");
        assert_eq!(split_of("00000002ff"), "train");
    }

    #[test]
    fn deck_text_has_rows_and_commanders() {
        let key = DeckKey::new(&[0, 0, 1], &[2]);
        let text = deck_text("id", &key, &ledgers_of(LEDGER_TEXT)).unwrap();
        assert_eq!(
            text,
            "[deck:id]\n2 Card One\n1 Fire\n\n[commander]\nSay \"Hi\"\n"
        );
        assert!(deck_text("id", &DeckKey::new(&[9], &[]), &ledgers_of(LEDGER_TEXT)).is_err());
    }

    #[test]
    fn weights_scale_to_the_cap_and_stay_whole() {
        let counts = vec![
            ("a".to_owned(), 400),
            ("b".to_owned(), 1),
            ("c".to_owned(), 200),
        ];
        let w = scaled_weights(&counts, 20);
        assert_eq!((w["a"], w["b"], w["c"]), (20, 1, 10));
    }

    #[test]
    fn a_record_reads_seats_minds_and_stops_at_play() {
        let text = record(
            "Commander",
            r#""execution":{"cards":"registry@abc123"},"#,
            "{\"kind\":\"declared_mind\",\"seat\":0,\"mind\":{\"kind\":\"house\"}}\n{\"kind\":\"declared_mind\",\"seat\":1,\"mind\":{\"kind\":\"llm_cli\"}}\n{\"kind\":\"input\"}\nnot json at all\n",
        );
        let g = read_game(text.as_bytes()).unwrap();
        assert_eq!(g.registry, "abc123");
        assert_eq!(g.seats[0].cards, [0, 0, 1]);
        assert_eq!(g.seats[0].mind, Mind::House);
        assert_eq!(g.seats[1].mind, Mind::Llm);
        assert_eq!(g.seats[1].commanders, [2]);
    }

    #[test]
    fn an_old_record_names_its_registry_by_build() {
        let text = record(
            "Freeform",
            r#""build":"0.1.0-beta.6+build.2974 (fa435eaf21)","#,
            "",
        );
        let g = read_game(text.as_bytes()).unwrap();
        assert_eq!(g.registry, "fa435eaf21");
        assert_eq!(g.seats[0].mind, Mind::Open);
        assert!(read_game("".as_bytes()).is_err());
    }
}
