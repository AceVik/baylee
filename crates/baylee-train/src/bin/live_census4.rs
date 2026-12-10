//! Census of an anonymized live-record export, and the staging of one mind's
//! games for `convert4 --live-bc`.
//!
//! Per format and mind class (the target model, human, house, another language
//! model, undeclared) it counts the games a seat played, its decisions, wins
//! and losses, and the build distribution; it writes one JSON document to
//! stdout and never a player's name. The export is read only.
//!
//! With `--stage-root` it also stages, per format, one `convert4` run directory
//! of the complete games in which a seat of `--model` decided: `run.json`,
//! `games.jsonl` and `records/`, whose files are hard links to the export (each
//! file is one gzip member at offset 0). With `--manifest` a game that seats a
//! deck the manifest puts outside `train` (read as the `convert4` deck guard
//! reads it: by cards, or near) is left out, and counted by format and split.
//!
//! ```text
//! live_census4 census --export-dir EXPORT --model gpt-6-astra \
//!     --manifest manifest.combined.local.json --stage-root bc-astra/staged \
//!     --games-out games.table.jsonl
//! live_census4 weights --dataset DIR --run bc-astra/staged/FORMAT --table games.table.jsonl
//! ```
//!
//! `weights` reads a converted dataset back and says, by the class each seat
//! decided as most, how many decision frames the policy loss reads and their
//! total weight: the check that `convert4 --live-bc-model` weighs one model.
#![allow(
    clippy::cast_precision_loss,
    clippy::format_push_string,
    clippy::many_single_char_names,
    clippy::assigning_clones,
    clippy::too_many_lines,
    clippy::type_complexity,
    reason = "an operator's census report: counts far below 2^52, tables built as text"
)]

// Looks cards up, so this program holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::{Context as _, Result, ensure};
use baylee_train::decksplit::{Book, Cards, Match, Seat, header_seats};
use baylee_train::working::repo_root;
use clap::Parser;
use flate2::read::MultiGzDecoder;
use serde_json::{Value, json};

#[derive(Parser)]
#[command(about = "Census of a live-record export and staging of one model's games")]
enum Command {
    /// Count the export by mind class; optionally stage one model's games.
    Census(Args),
    /// Count a converted dataset's decision frames and their weights by seat class.
    Weights(WeightsArgs),
    /// Census of every language-model seat by model, effort and format.
    Teachers(TeachersArgs),
    /// Baylee net seats from the live runners' games.jsonl and journals.
    Baylee(BayleeArgs),
}

#[derive(clap::Args)]
struct BayleeArgs {
    /// Directory of `<instance>.<format>.jsonl` copies of `decks/<format>/games.jsonl`.
    #[arg(long)]
    games_dir: PathBuf,
    /// Directory of `<instance>.txt` journal lines carrying `{"match":...,"net":{"model":...}}`.
    #[arg(long)]
    journal_dir: PathBuf,
    #[arg(long)]
    md_out: PathBuf,
}

#[derive(clap::Args)]
struct TeachersArgs {
    /// The export: one `NNNNNN.jsonl.gz` record per game.
    #[arg(long)]
    export_dir: PathBuf,
    #[arg(long, default_value_t = 8)]
    threads: usize,
    /// Write the Markdown tables here.
    #[arg(long)]
    md_out: PathBuf,
}

#[derive(clap::Args)]
struct WeightsArgs {
    /// A `convert4 --live-bc` dataset.
    #[arg(long)]
    dataset: PathBuf,
    /// The staged run it converted (its `games.jsonl` order is the game id).
    #[arg(long)]
    run: PathBuf,
    /// The `--games-out` table of the census.
    #[arg(long)]
    table: PathBuf,
}

#[derive(clap::Args)]
struct Args {
    /// The export: one `NNNNNN.jsonl.gz` record per game.
    #[arg(long)]
    export_dir: PathBuf,
    /// The declared `mind.model` whose games are staged (an exact id).
    #[arg(long, default_value = "gpt-6-astra")]
    model: String,
    #[arg(long, default_value_t = 4)]
    threads: usize,
    /// A deck manifest; with it, games seating a deck outside `train` are not staged.
    #[arg(long, requires = "stage_root")]
    manifest: Option<PathBuf>,
    /// Stage the run directories (hard links, no copies) under this root.
    #[arg(long)]
    stage_root: Option<PathBuf>,
    /// Stage every complete game, whichever minds seated it, not only the
    /// model's: the games of a critic's data (`convert4 --value-only --live-bc`).
    #[arg(long, requires = "stage_root")]
    stage_all: bool,
    /// With `--stage-all`: stage games whatever their decks (no manifest guard; the default
    /// stays the guard when `--manifest` is given). A critic's value targets need no known
    /// deck: `convert4 --value-only --admit-deck-splits ...` reads them and refuses, by name,
    /// a card this build does not know or a table it cannot replay.
    #[arg(long, requires = "stage_all", conflicts_with = "manifest")]
    stage_any_deck: bool,
    /// With `--stage-all`: only this many games, evenly spread over the export's order.
    #[arg(long, requires = "stage_all")]
    stage_sample: Option<usize>,
    /// Write the per-game table (file stem, format, build, per-seat class) here.
    #[arg(long)]
    games_out: Option<PathBuf>,
}

/// Input actions the client sends for its own convenience, not decisions.
const AUTOMATION: &[&str] = &["SetPriorityHold", "SetAbilityYield", "SetAbilityPolicy"];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Class {
    Target,
    Human,
    House,
    OtherLlm,
    Undeclared,
}

impl Class {
    fn name(self) -> &'static str {
        match self {
            Self::Target => "target",
            Self::Human => "human",
            Self::House => "house",
            Self::OtherLlm => "other_llm",
            Self::Undeclared => "undeclared",
        }
    }
}

/// Whether a declared mind is the target: a model id, or `model@effort` for one effort.
fn is_target(mind: &Value, target: &str) -> bool {
    // The one reading of the filter, shared with `convert4 --live-bc-model`.
    let declared = |key| mind[key].as_str().unwrap_or_default();
    mind["model"].is_string()
        && baylee_train::pilot::filter_matches(target, declared("model"), declared("effort"))
}

/// The class of a seat's declared mind (`declared_mind.mind`), or `Undeclared`.
fn class_of(mind: Option<&Value>, target: &str) -> Class {
    let Some(mind) = mind else {
        return Class::Undeclared;
    };
    match mind["kind"].as_str() {
        Some("human") => Class::Human,
        Some("house") => Class::House,
        _ if is_target(mind, target) => Class::Target,
        _ => Class::OtherLlm,
    }
}

/// `0.3.14-rc1` is of the family `0.3.x`.
fn build_family(build: &str) -> String {
    let mut parts = build.split(['.', '-', '+', ' ']);
    format!(
        "{}.{}.x",
        parts.next().unwrap_or("?"),
        parts.next().unwrap_or("?")
    )
}

/// The name of an input's action, a bare string or the key of a one-key object.
fn action_name(action: &Value) -> &str {
    match action {
        Value::String(name) => name,
        Value::Object(map) => map.keys().next().map_or("?", String::as_str),
        _ => "?",
    }
}

/// Decisions of one seat under one class.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Decisions {
    all: u64,
    pass_priority: u64,
}

/// What one record says.
struct Game {
    format: String,
    family: String,
    seats: usize,
    complete: bool,
    winners: Vec<u64>,
    /// Per seat, the seat's decisions by the class declared when it decided.
    per_seat: Vec<BTreeMap<Class, Decisions>>,
    /// Every seat's cards, from the header.
    decks: Vec<Cards>,
}

impl Game {
    /// The class a seat decided as most, if it decided at all.
    fn dominant(&self, seat: usize) -> Option<Class> {
        self.per_seat[seat]
            .iter()
            .max_by_key(|(_, decisions)| decisions.all)
            .map(|(class, _)| *class)
    }

    /// Whether a seat of the target model decided.
    fn has_target(&self) -> bool {
        self.per_seat
            .iter()
            .any(|seat| seat.contains_key(&Class::Target))
    }

    /// Each deciding seat's dominant class, `*`-marked when it decided as another too.
    fn seat_classes(&self) -> Vec<String> {
        (0..self.per_seat.len())
            .map(|seat| match self.dominant(seat) {
                Some(class) => {
                    let mixed = self.per_seat[seat].len() > 1;
                    format!("{}{}", class.name(), if mixed { "*" } else { "" })
                }
                None => "none".to_owned(),
            })
            .collect()
    }

    /// Every seat won (or the winners are not named): the game is drawn.
    fn drawn(&self) -> bool {
        self.winners.is_empty() || self.winners.len() >= self.seats
    }
}

/// Reads one record.
///
/// # Errors
/// A record without its header, or a line that is not JSON.
fn read_game(raw: &str, target: &str) -> Result<Game> {
    let mut lines = raw.lines().filter(|line| !line.trim().is_empty());
    let header: Value = serde_json::from_str(lines.next().context("empty record")?)?;
    let seat_count = header["preset"]["seats"].as_array().map_or(0, Vec::len);
    let slots = seat_count.max(2);
    let mut minds: Vec<Option<Value>> = vec![None; slots];
    let mut game = Game {
        format: header["preset"]["format"]
            .as_str()
            .unwrap_or("?")
            .to_owned(),
        family: build_family(header["build"].as_str().unwrap_or("?")),
        seats: seat_count,
        complete: false,
        winners: Vec::new(),
        per_seat: vec![BTreeMap::new(); slots],
        decks: header_seats(&header).unwrap_or_default(),
    };
    for line in lines {
        let line: Value = serde_json::from_str(line)?;
        match line["kind"].as_str() {
            Some("declared_mind") => {
                if let Some(slot) = line["seat"]
                    .as_u64()
                    .and_then(|seat| minds.get_mut(usize::try_from(seat).ok()?))
                {
                    *slot = Some(line["mind"].clone());
                }
            }
            Some("input") if line["by"] == "seat" => {
                let Some(seat) = line["seat"]
                    .as_u64()
                    .and_then(|seat| usize::try_from(seat).ok())
                    .filter(|seat| *seat < slots)
                else {
                    continue;
                };
                let name = action_name(&line["action"]);
                if AUTOMATION.contains(&name) {
                    continue;
                }
                let class = class_of(minds[seat].as_ref(), target);
                let decisions = game.per_seat[seat].entry(class).or_default();
                decisions.all += 1;
                decisions.pass_priority += u64::from(name == "PassPriority");
            }
            Some("end") => {
                game.complete = true;
                game.winners = line["winners"]
                    .as_array()
                    .map_or_default(|winners| winners.iter().filter_map(Value::as_u64).collect());
            }
            _ => {}
        }
    }
    Ok(game)
}

type CellKey = (String, Class, String); // format, class, build family

#[derive(Default, Clone, Copy)]
struct Cell {
    seat_games: u64,
    pure_seat_games: u64,
    decisions: u64,
    pass_priority: u64,
    wins: u64,
    losses: u64,
    draws: u64,
}

#[derive(Default)]
struct Tally {
    cells: BTreeMap<CellKey, Cell>,
    games: BTreeMap<(String, String), u64>,
    games_by_seats: BTreeMap<(String, usize), u64>,
    refused: BTreeMap<String, u64>,
    rows: Vec<Value>,
}

impl Tally {
    fn add(&mut self, stem: &str, game: &Game) {
        let (format, family) = (game.format.clone(), game.family.clone());
        *self
            .games
            .entry((format.clone(), family.clone()))
            .or_default() += 1;
        *self
            .games_by_seats
            .entry((format.clone(), game.seats))
            .or_default() += 1;
        if !game.complete {
            *self.refused.entry("no_end_line".into()).or_default() += 1;
        }
        for (seat, classes) in game.per_seat.iter().enumerate() {
            let dominant = game.dominant(seat);
            for (class, decisions) in classes {
                let cell = self
                    .cells
                    .entry((format.clone(), *class, family.clone()))
                    .or_default();
                cell.decisions += decisions.all;
                cell.pass_priority += decisions.pass_priority;
                if dominant != Some(*class) {
                    continue;
                }
                cell.seat_games += 1;
                cell.pure_seat_games += u64::from(classes.len() == 1);
                if !game.complete {
                    continue;
                }
                if game.drawn() {
                    cell.draws += 1;
                } else if game.winners.contains(&(seat as u64)) {
                    cell.wins += 1;
                } else {
                    cell.losses += 1;
                }
            }
        }
        self.rows
            .push(json!({"file": stem, "format": format, "build": family,
            "seats": game.seats, "classes": game.seat_classes(),
            "winners": game.winners, "complete": game.complete}));
    }

    fn merge(&mut self, other: Self) {
        for (key, cell) in other.cells {
            let into = self.cells.entry(key).or_default();
            into.seat_games += cell.seat_games;
            into.pure_seat_games += cell.pure_seat_games;
            into.decisions += cell.decisions;
            into.pass_priority += cell.pass_priority;
            into.wins += cell.wins;
            into.losses += cell.losses;
            into.draws += cell.draws;
        }
        for (key, n) in other.games {
            *self.games.entry(key).or_default() += n;
        }
        for (key, n) in other.games_by_seats {
            *self.games_by_seats.entry(key).or_default() += n;
        }
        for (key, n) in other.refused {
            *self.refused.entry(key).or_default() += n;
        }
        self.rows.extend(other.rows);
    }

    fn report(&self, files: usize) -> Value {
        let cells: Vec<Value> = self
            .cells
            .iter()
            .map(|((format, class, build), cell)| {
                json!({"format": format, "class": class.name(), "build": build,
                    "seat_games": cell.seat_games, "pure_seat_games": cell.pure_seat_games,
                    "decisions": cell.decisions, "pass_priority": cell.pass_priority,
                    "wins": cell.wins, "losses": cell.losses, "draws": cell.draws})
            })
            .collect();
        let games: Vec<Value> = self
            .games
            .iter()
            .map(|((format, build), n)| json!({"format": format, "build": build, "games": n}))
            .collect();
        let seats: Vec<Value> = self
            .games_by_seats
            .iter()
            .map(|((format, seats), n)| json!({"format": format, "seats": seats, "games": n}))
            .collect();
        json!({"files": files, "games": games, "games_by_seat_count": seats,
            "cells": cells, "refused": self.refused})
    }
}

/// The export's files, each read by one of `threads` workers.
fn read_export(args: &Args, files: &[PathBuf]) -> Tally {
    let next = AtomicUsize::new(0);
    let total = Mutex::new(Tally::default());
    std::thread::scope(|scope| {
        for _ in 0..args.threads.max(1) {
            scope.spawn(|| {
                let mut local = Tally::default();
                while let Some(path) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                    match read_file(path, &args.model) {
                        Ok((stem, game)) => local.add(&stem, &game),
                        Err(_) => *local.refused.entry("unreadable".into()).or_default() += 1,
                    }
                }
                total.lock().expect("tally lock").merge(local);
            });
        }
    });
    total.into_inner().expect("tally lock")
}

fn read_file(path: &Path, target: &str) -> Result<(String, Game)> {
    let mut raw = String::new();
    MultiGzDecoder::new(File::open(path)?).read_to_string(&mut raw)?;
    let stem = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .trim_end_matches(".jsonl.gz");
    Ok((stem.to_owned(), read_game(&raw, target)?))
}

/// The deck guard of staging: the manifest decks a seated deck is read as, by
/// cards or near, as `convert4 --train-manifest` reads them.
struct DeckGuard {
    book: Book,
    cache: Mutex<BTreeMap<Cards, Match>>,
}

impl DeckGuard {
    fn load(manifest: &Path) -> Result<Self> {
        let value: Value = serde_json::from_slice(
            &std::fs::read(manifest).with_context(|| manifest.display().to_string())?,
        )?;
        let book = Book::read(&value, &repo_root());
        ensure!(
            book.unreadable.is_empty(),
            "{} manifest decks cannot be read, so the guard would be blind to them: {}",
            book.unreadable.len(),
            book.unreadable.join(", ")
        );
        Ok(Self {
            book,
            cache: Mutex::default(),
        })
    }

    /// The split outside `train` of the first seated deck the manifest holds
    /// there, with how it was read.
    fn outside_train(&self, decks: &[Cards]) -> Option<(String, String)> {
        let mut cache = self.cache.lock().expect("deck cache lock");
        decks.iter().find_map(|cards| {
            let seat = Seat {
                key: None,
                cards: Some(cards.clone()),
            };
            let found = self
                .book
                .identify(&seat, baylee_train::decksplit::NEAR, &mut cache);
            let split = self.book.split(found.id.as_ref()?)?;
            (split != "train").then(|| {
                (
                    split.to_owned(),
                    found.how.split(' ').next().unwrap_or("").to_owned(),
                )
            })
        })
    }
}

/// The directory name a record's `preset.format` stages under.
fn stage_name(format: &str) -> String {
    match format {
        "Freeform" => "standard".to_owned(),
        other => other.to_lowercase(),
    }
}

/// What staging did, by format.
#[derive(Default)]
struct Staged {
    games: BTreeMap<String, u64>,
    /// format -> (split, how the deck was read) -> games left out.
    excluded: BTreeMap<String, BTreeMap<(String, String), u64>>,
    /// Games of the model that were not complete.
    incomplete: BTreeMap<String, u64>,
    /// Export files that did not read as a game record.
    unreadable: u64,
}

impl Staged {
    fn report(&self) -> Value {
        let excluded: BTreeMap<_, _> = self
            .excluded
            .iter()
            .map(|(format, by)| {
                let by: BTreeMap<String, u64> = by
                    .iter()
                    .map(|((split, how), n)| (format!("{split} by {how}"), *n))
                    .collect();
                (
                    format.clone(),
                    json!({"total": by.values().sum::<u64>(), "by": by}),
                )
            })
            .collect();
        json!({"staged": self.games, "excluded_for_decks": excluded, "incomplete": self.incomplete,
            "unreadable": self.unreadable})
    }
}

/// One game staged: the export file (a hard link) and its `games.jsonl` row.
fn stage_game(dir: &Path, export: &Path, stem: &str, game: &Game) -> Result<Value> {
    let name = format!("{stem}.jsonl.gz");
    let source = export.join(&name);
    let link = dir.join("records").join(&name);
    if !link.exists() {
        std::fs::hard_link(&source, &link)
            .with_context(|| format!("linking {}", source.display()))?;
    }
    Ok(
        json!({"game": stem, "seed": stem.parse::<u64>().unwrap_or(0), "shard": name,
        "offset": 0, "len": std::fs::metadata(&source)?.len(),
        "outcome": {"kind": if game.drawn() { "draw" } else { "won" }}}),
    )
}

/// `n` of the games, evenly spread over their order; all of them without `n`.
fn sample<T>(games: Vec<T>, n: Option<usize>) -> Vec<T> {
    let Some(n) = n.filter(|n| *n < games.len()) else {
        return games;
    };
    let total = games.len();
    let picks: std::collections::BTreeSet<usize> = (0..n).map(|i| i * total / n).collect();
    games
        .into_iter()
        .enumerate()
        .filter_map(|(index, game)| picks.contains(&index).then_some(game))
        .collect()
}

/// Stages every complete game of the model's, except those seating a deck the
/// manifest holds outside `train`, as one run directory per format.
fn stage(args: &Args, root: &Path, files: &[PathBuf]) -> Result<Staged> {
    let guard = args.manifest.as_deref().map(DeckGuard::load).transpose()?;
    let mut staged = Staged::default();
    let mut rows: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    // The games complete and seating train decks only (the model's, or with
    // `--stage-all` every one), then the sample of them.
    let mut eligible = Vec::new();
    for path in files {
        let Ok((stem, game)) = read_file(path, &args.model) else {
            staged.unreadable += 1;
            continue;
        };
        if !args.stage_all && !game.has_target() {
            continue;
        }
        let format = stage_name(&game.format);
        if !game.complete {
            *staged.incomplete.entry(format).or_default() += 1;
            continue;
        }
        if let Some(reading) = guard.as_ref().and_then(|g| g.outside_train(&game.decks)) {
            *staged
                .excluded
                .entry(format)
                .or_default()
                .entry(reading)
                .or_default() += 1;
            continue;
        }
        eligible.push((stem, game, format));
    }
    for (stem, game, format) in sample(eligible, args.stage_sample) {
        let dir = root.join(&format);
        std::fs::create_dir_all(dir.join("records"))?;
        rows.entry(format.clone()).or_default().push(stage_game(
            &dir,
            &args.export_dir,
            &stem,
            &game,
        )?);
        *staged.games.entry(format).or_default() += 1;
    }
    for (format, rows) in rows {
        let dir = root.join(&format);
        std::fs::write(
            dir.join("run.json"),
            json!({"run": "live-bc", "team_hand_sharing": false}).to_string(),
        )?;
        let mut games = File::create(dir.join("games.jsonl"))?;
        for row in rows {
            writeln!(games, "{row}")?;
        }
    }
    Ok(staged)
}

/// The frames of a dataset by the class of the seat that played them:
/// (decision frames, decision frames of weight, total weight).
type ByClass = BTreeMap<String, (u64, u64, f64)>;

/// Reads the dataset's `train` and `val` shards (BS4S: frames, then an index of
/// 32-byte rows, then a footer) and tallies decision frames by seat class.
fn weigh(args: &WeightsArgs) -> Result<ByClass> {
    use flate2::read::ZlibDecoder;
    let table = classes_by_game(&args.run, &args.table)?;
    let mut by_class = ByClass::new();
    for split in ["train", "val"] {
        let Ok(dir) = std::fs::read_dir(args.dataset.join(split)) else {
            continue;
        };
        for entry in dir {
            let path = entry?.path();
            if path.extension().is_none_or(|ext| ext != "bst4") {
                continue;
            }
            let raw = std::fs::read(&path)?;
            let end = raw.len();
            ensure!(
                end > 32 && &raw[end - 8..] == b"BS4S_END",
                "{}: bad footer",
                path.display()
            );
            let word =
                |at: usize| -> Result<u64> { Ok(u64::from_le_bytes(raw[at..at + 8].try_into()?)) };
            let (index, records) = (
                usize::try_from(word(end - 24)?)?,
                usize::try_from(word(end - 16)?)?,
            );
            for row in raw[index..index + records * 32].as_chunks::<32>().0 {
                let le32 =
                    |at: usize| u32::from_le_bytes(row[at..at + 4].try_into().expect("four bytes"));
                let (game, seat, flags) = (le32(0), le32(4), le32(28));
                if flags & 1 == 0 {
                    continue;
                }
                let offset = usize::try_from(u64::from_le_bytes(row[16..24].try_into()?))? + 8;
                let mut head = [0_u8; 56];
                ZlibDecoder::new(&raw[offset..offset + le32(24) as usize]).read_exact(&mut head)?;
                let weight = f64::from(f32::from_le_bytes(head[52..56].try_into()?));
                let class = usize::try_from(game)?
                    .checked_sub(1)
                    .and_then(|game| table.get(game))
                    .and_then(|seats| seats.get(seat as usize))
                    .cloned()
                    .unwrap_or_else(|| "unknown".to_owned());
                let cell = by_class.entry(class).or_default();
                cell.0 += 1;
                if weight > 0.0 {
                    cell.1 += 1;
                    cell.2 += weight;
                }
            }
        }
    }
    Ok(by_class)
}

/// Per game of the run (in `games.jsonl` order, the dataset's game id), each
/// seat's dominant class from the census table, `*` dropped.
fn classes_by_game(run: &Path, table: &Path) -> Result<Vec<Vec<String>>> {
    let mut by_file: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in std::fs::read_to_string(table)?.lines() {
        let row: Value = serde_json::from_str(line)?;
        let classes = row["classes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|class| class.trim_end_matches('*').to_owned())
            .collect();
        by_file.insert(row["file"].as_str().unwrap_or("").to_owned(), classes);
    }
    std::fs::read_to_string(run.join("games.jsonl"))?
        .lines()
        .map(|line| {
            let row: Value = serde_json::from_str(line)?;
            Ok(by_file
                .get(row["game"].as_str().unwrap_or(""))
                .cloned()
                .unwrap_or_default())
        })
        .collect()
}

fn weights_report(by_class: &ByClass) -> Value {
    let total = by_class.values().fold((0, 0, 0.0), |sum, cell| {
        (sum.0 + cell.0, sum.1 + cell.1, sum.2 + cell.2)
    });
    let mut classes: serde_json::Map<String, Value> = by_class
        .iter()
        .map(|(class, (frames, weighted, sum))| {
            (class.clone(), json!({"decision_frames": frames, "weighted_decisions": weighted, "weight_sum": sum}))
        })
        .collect();
    classes.insert(
        "total".to_owned(),
        json!({"decision_frames": total.0, "weighted_decisions": total.1, "weight_sum": total.2}),
    );
    Value::Object(classes)
}

fn main() -> Result<()> {
    match Command::parse() {
        Command::Census(args) => census(&args),
        Command::Teachers(args) => teachers(&args),
        Command::Baylee(args) => baylee(&args),
        Command::Weights(args) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&weights_report(&weigh(&args)?))?
            );
            Ok(())
        }
    }
}

/// One JSON value per line.
fn jsonl(rows: &[Value]) -> String {
    use std::fmt::Write as _;
    rows.iter().fold(String::new(), |mut out, row| {
        let _ = writeln!(out, "{row}");
        out
    })
}

fn census(args: &Args) -> Result<()> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(&args.export_dir)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<_>>()?;
    files.sort();
    let tally = read_export(args, &files);
    let mut report = tally.report(files.len());
    if let Some(root) = &args.stage_root {
        report["staging"] = stage(args, root, &files)?.report();
    }
    println!("{}", serde_json::to_string_pretty(&report)?);
    if let Some(path) = &args.games_out {
        let mut rows = tally.rows;
        rows.sort_by_key(|row| row["file"].as_str().unwrap_or("").to_owned());
        std::fs::write(path, jsonl(&rows))?;
    }
    Ok(())
}

/// Seconds since the epoch of `YYYY-MM-DDTHH:MM:SS` plus an offset in minutes.
fn epoch(text: &str, offset_minutes: i64) -> Option<i64> {
    let n = |range: std::ops::Range<usize>| text.get(range)?.parse::<i64>().ok();
    let (y, m, d) = (n(0..4)?, n(5..7)?, n(8..10)?);
    let (h, mi, s) = (n(11..13)?, n(14..16)?, n(17..19)?);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + h * 3600 + mi * 60 + s - offset_minutes * 60)
}

/// The opponent class of a games.jsonl label.
fn opponent_class(label: &str) -> String {
    if let Some(level) = label.strip_prefix("Haus-KI") {
        let _ = level;
        "house".to_owned()
    } else if label.starts_with("GPT-6.1 Terra") {
        "gpt-6.1-terra".to_owned()
    } else if label.starts_with("GPT-6.1 Sol") {
        "gpt-6.1-sol".to_owned()
    } else if label.starts_with("Baylee AI") {
        "baylee seat".to_owned()
    } else {
        "other llm".to_owned()
    }
}

/// Counts Baylee seats per instance, format and net model: wins, losses and
/// the rest (draws, unrated) overall and by opponent class. A game's model is
/// the one of the last journal result at or before its time (plus a margin).
fn baylee(args: &BayleeArgs) -> Result<()> {
    type Counts = BTreeMap<String, (u64, u64, u64)>;
    let mut table: BTreeMap<(String, String, String), Counts> = BTreeMap::new();
    let mut games: Vec<_> = std::fs::read_dir(&args.games_dir)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<_>>()?;
    games.sort();
    for path in games {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .trim_end_matches(".jsonl");
        let Some((instance, format)) = name.rsplit_once('.') else {
            continue;
        };
        let mut journal: Vec<(i64, String)> = Vec::new();
        if let Ok(text) = std::fs::read_to_string(args.journal_dir.join(format!("{instance}.txt")))
        {
            for line in text.lines() {
                let Some(brace) = line.find('{') else {
                    continue;
                };
                let Ok(row) = serde_json::from_str::<Value>(&line[brace..]) else {
                    continue;
                };
                if let (Some(model), Some(at)) = (row["net"]["model"].as_str(), epoch(line, 60)) {
                    journal.push((at, model.to_owned()));
                }
            }
        }
        journal.sort();
        for line in std::fs::read_to_string(&path)?
            .lines()
            .filter(|l| !l.trim().is_empty())
        {
            let row: Value = serde_json::from_str(line)?;
            let at = row["at"].as_str().and_then(|at| epoch(at, 0)).unwrap_or(0);
            let index = journal.partition_point(|(t, _)| *t <= at + 20);
            let model = if index == 0 {
                journal.first().map_or("(no journal)", |(_, m)| m.as_str())
            } else {
                journal[index - 1].1.as_str()
            };
            let class = opponent_class(row["opponent"].as_str().unwrap_or("(none)"));
            let cells = table
                .entry((instance.to_owned(), format.to_owned(), model.to_owned()))
                .or_default();
            for key in ["all".to_owned(), class] {
                let cell = cells.entry(key).or_default();
                match row["result"].as_str() {
                    Some("won") => cell.0 += 1,
                    Some("lost") => cell.1 += 1,
                    _ => cell.2 += 1,
                }
            }
        }
    }
    let mut out = String::from(
        "| instance | format | net model (by game time) | all W-L-other | vs house | vs gpt-6.1-terra (low) | vs gpt-6.1-sol (medium) | vs other LLM | vs Baylee seat |\n|---|---|---|---|---|---|---|---|---|\n",
    );
    for ((instance, format, model), cells) in &table {
        let show = |key: &str| {
            cells.get(key).map_or("-".to_owned(), |&(w, l, o)| {
                let rate = if w + l > 0 {
                    format!(" {:.0}%", 100.0 * w as f64 / (w + l) as f64)
                } else {
                    String::new()
                };
                format!("{w}-{l}-{o}{rate}")
            })
        };
        out += &format!(
            "| {instance} | {format} | {model} | {} | {} | {} | {} | {} | {} |\n",
            show("all"),
            show("house"),
            show("gpt-6.1-terra"),
            show("gpt-6.1-sol"),
            show("other llm"),
            show("baylee seat")
        );
    }
    std::fs::write(&args.md_out, out)?;
    Ok(())
}

/// What a seat is called in the teacher census: `model@effort`, `house`,
/// `human`, or `undeclared` (the net).
fn identity(mind: Option<&Value>) -> String {
    let Some(mind) = mind else {
        return "undeclared".to_owned();
    };
    match mind["kind"].as_str() {
        Some("human") => "human".to_owned(),
        Some("house") => "house".to_owned(),
        _ => format!(
            "{}@{}",
            mind["model"].as_str().unwrap_or("?"),
            mind["effort"].as_str().unwrap_or("-")
        ),
    }
}

/// One record: format, completeness, winners and each seat's dominant identity.
struct TeacherGame {
    format: String,
    family: String,
    complete: bool,
    winners: Vec<u64>,
    seats: Vec<Option<String>>,
}

fn read_teacher_game(raw: &str) -> Result<TeacherGame> {
    let mut lines = raw.lines().filter(|line| !line.trim().is_empty());
    let header: Value = serde_json::from_str(lines.next().context("empty record")?)?;
    let count = header["preset"]["seats"].as_array().map_or(0, Vec::len);
    let slots = count.max(2);
    let mut minds: Vec<Option<Value>> = vec![None; slots];
    let mut by_seat: Vec<BTreeMap<String, u64>> = vec![BTreeMap::new(); slots];
    let mut game = TeacherGame {
        format: header["preset"]["format"]
            .as_str()
            .unwrap_or("?")
            .to_owned(),
        family: build_family(header["build"].as_str().unwrap_or("?")),
        complete: false,
        winners: Vec::new(),
        seats: Vec::new(),
    };
    for line in lines {
        let line: Value = serde_json::from_str(line)?;
        match line["kind"].as_str() {
            Some("declared_mind") => {
                if let Some(slot) = line["seat"]
                    .as_u64()
                    .and_then(|seat| minds.get_mut(usize::try_from(seat).ok()?))
                {
                    *slot = Some(line["mind"].clone());
                }
            }
            Some("input") if line["by"] == "seat" => {
                let Some(seat) = line["seat"]
                    .as_u64()
                    .and_then(|seat| usize::try_from(seat).ok())
                    .filter(|seat| *seat < slots)
                else {
                    continue;
                };
                if AUTOMATION.contains(&action_name(&line["action"])) {
                    continue;
                }
                *by_seat[seat]
                    .entry(identity(minds[seat].as_ref()))
                    .or_default() += 1;
            }
            Some("end") => {
                game.complete = true;
                game.winners = line["winners"]
                    .as_array()
                    .map_or_default(|winners| winners.iter().filter_map(Value::as_u64).collect());
            }
            _ => {}
        }
    }
    game.seats = by_seat
        .into_iter()
        .map(|ids| ids.into_iter().max_by_key(|(_, n)| *n).map(|(id, _)| id))
        .collect();
    Ok(game)
}

#[derive(Default)]
struct TeacherCell {
    /// Games with a seat of this identity that decided.
    games: u64,
    /// Complete two-seat games against another seat.
    complete2: u64,
    /// Against house AIs: wins, losses.
    house: (u64, u64),
    /// Against everyone else (other language models, the net, humans): wins, losses.
    others: (u64, u64),
    /// Against the same model at the same effort: games counted in `others`.
    mirror: u64,
}

/// Counts every language-model seat by model@effort and format, and writes
/// Markdown tables (one per model) to `--md-out`.
fn teachers(args: &TeachersArgs) -> Result<()> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(&args.export_dir)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<_>>()?;
    files.sort();
    let next = AtomicUsize::new(0);
    let total: Mutex<BTreeMap<(String, String), TeacherCell>> = Mutex::new(BTreeMap::new());
    let unreadable = AtomicUsize::new(0);
    let heads_total: Mutex<BTreeMap<(String, String, String), (u64, u64, u64)>> =
        Mutex::new(BTreeMap::new());
    std::thread::scope(|scope| {
        for _ in 0..args.threads.max(1) {
            scope.spawn(|| {
                let mut local: BTreeMap<(String, String), TeacherCell> = BTreeMap::new();
                let mut local_heads: BTreeMap<(String, String, String), (u64, u64, u64)> =
                    BTreeMap::new();
                while let Some(path) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let read = (|| -> Result<TeacherGame> {
                        let mut raw = String::new();
                        MultiGzDecoder::new(File::open(path)?).read_to_string(&mut raw)?;
                        read_teacher_game(&raw)
                    })();
                    let Ok(game) = read else {
                        unreadable.fetch_add(1, Ordering::Relaxed);
                        continue;
                    };
                    let format = stage_name(&game.format);
                    for (seat, id) in game.seats.iter().enumerate() {
                        let Some(id) = id else { continue };
                        if matches!(id.as_str(), "house" | "human") {
                            continue;
                        }
                        let label = if id == "undeclared" {
                            format!("undeclared net or unlabelled human ({})", game.family)
                        } else {
                            id.clone()
                        };
                        let cell = local.entry((label.clone(), format.clone())).or_default();
                        cell.games += 1;
                        if !game.complete || game.seats.len() != 2 {
                            continue;
                        }
                        let Some(other) = game.seats[1 - seat].as_deref() else {
                            continue;
                        };
                        cell.complete2 += 1;
                        let won = game.winners == [seat as u64];
                        let lost = game.winners == [(1 - seat) as u64];
                        let bucket = if other == "house" {
                            &mut cell.house
                        } else {
                            cell.mirror += u64::from(other == id);
                            &mut cell.others
                        };
                        bucket.0 += u64::from(won);
                        bucket.1 += u64::from(lost);
                        if id == "undeclared" && other.contains('@') {
                            let row = local_heads
                                .entry((label.clone(), other.to_owned(), format.clone()))
                                .or_default();
                            row.0 += u64::from(won);
                            row.1 += u64::from(lost);
                            row.2 += u64::from(!won && !lost);
                        }
                    }
                }
                let mut total = total.lock().expect("lock");
                let mut heads_total = heads_total.lock().expect("lock");
                for (key, row) in local_heads {
                    let into = heads_total.entry(key).or_default();
                    into.0 += row.0;
                    into.1 += row.1;
                    into.2 += row.2;
                }
                for (key, cell) in local {
                    let into = total.entry(key).or_default();
                    into.games += cell.games;
                    into.complete2 += cell.complete2;
                    into.house.0 += cell.house.0;
                    into.house.1 += cell.house.1;
                    into.others.0 += cell.others.0;
                    into.others.1 += cell.others.1;
                    into.mirror += cell.mirror;
                }
            });
        }
    });
    let total = total.into_inner().expect("lock");
    let rate = |(w, l): (u64, u64)| {
        if w + l == 0 {
            "-".to_owned()
        } else {
            format!("{:.1}%", 100.0 * w as f64 / (w + l) as f64)
        }
    };
    let mut out = format!(
        "Export files: {}; unreadable: {}. Seat identity = the mind a seat declared when it decided most.\n\n",
        files.len(),
        unreadable.load(Ordering::Relaxed)
    );
    let mut last = String::new();
    for ((id, format), cell) in &total {
        let model = id.split('@').next().unwrap_or(id);
        if model != last {
            out += &format!(
                "\n### {model}\n\n| model@effort | format | seat-games | complete 2-seat | vs house W-L (rate) | vs others W-L (rate) | of which mirror |\n|---|---|---|---|---|---|---|\n"
            );
            last = model.to_owned();
        }
        out += &format!(
            "| {id} | {format} | {} | {} | {}-{} ({}) | {}-{} ({}) | {} |\n",
            cell.games,
            cell.complete2,
            cell.house.0,
            cell.house.1,
            rate(cell.house),
            cell.others.0,
            cell.others.1,
            rate(cell.others),
            cell.mirror
        );
    }
    out += "\n### Head-to-head: undeclared seat (W) vs language-model seat (L), complete 2-seat games\n\n| undeclared seat | opponent | format | W-L-other | undeclared win rate (excl. other) |\n|---|---|---|---|---|\n";
    for ((a, b, format), (w, l, o)) in heads_total.into_inner().expect("lock") {
        out += &format!(
            "| {a} | {b} | {format} | {w}-{l}-{o} | {} |\n",
            rate((w, l))
        );
    }
    std::fs::write(&args.md_out, out)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TARGET: &str = "gpt-6-astra";

    fn record(lines: &[Value]) -> String {
        jsonl(lines)
    }

    fn header(format: &str, build: &str) -> Value {
        json!({"kind": "header", "build": build,
            "preset": {"format": format, "seats": [{"deck": [{"card": 7}]}, {"deck": [{"card": 9}]}]}})
    }

    fn mind(seat: u8, kind: &str, model: &str) -> Value {
        json!({"kind": "declared_mind", "seat": seat, "mind": {"kind": kind, "model": model}})
    }

    #[allow(
        clippy::needless_pass_by_value,
        reason = "a test builder takes json! literals"
    )]
    fn input(seat: u8, by: &str, action: Value) -> Value {
        json!({"kind": "input", "seat": seat, "by": by, "action": action})
    }

    #[test]
    fn classes_follow_the_declared_mind() {
        let llm = |model: &str| json!({"kind": "llm_cli", "model": model});
        assert_eq!(class_of(Some(&llm(TARGET)), TARGET), Class::Target);
        assert_eq!(
            class_of(Some(&llm("gpt-6-astra-mini")), TARGET),
            Class::OtherLlm
        );
        assert_eq!(
            class_of(Some(&json!({"kind": "human"})), TARGET),
            Class::Human
        );
        assert_eq!(
            class_of(Some(&json!({"kind": "house"})), TARGET),
            Class::House
        );
        assert_eq!(class_of(None, TARGET), Class::Undeclared);
    }

    #[test]
    fn build_families_keep_two_parts() {
        assert_eq!(build_family("0.3.14-rc1"), "0.3.x");
        assert_eq!(build_family("0.2"), "0.2.x");
        assert_eq!(build_family("7"), "7.?.x");
    }

    /// Decisions count by the class declared when they were made; automation
    /// and the house's own inputs do not count; a re-declared seat is mixed.
    #[test]
    fn a_record_counts_decisions_by_the_class_declared_then() {
        let raw = record(&[
            header("Highlander", "0.3.2"),
            input(0, "seat", json!("PassPriority")),
            mind(0, "llm_cli", TARGET),
            mind(1, "house", ""),
            input(0, "seat", json!("PassPriority")),
            input(0, "seat", json!({"CastSpell": {"card": 1}})),
            input(0, "seat", json!({"SetPriorityHold": true})),
            input(1, "house", json!("PassPriority")),
            input(1, "seat", json!("PassPriority")),
            json!({"kind": "end", "winners": [0]}),
        ]);
        let game = read_game(&raw, TARGET).unwrap();
        assert_eq!(
            (game.format.as_str(), game.family.as_str()),
            ("Highlander", "0.3.x")
        );
        assert!(game.complete && game.has_target() && !game.drawn());
        assert_eq!(
            game.per_seat[0][&Class::Target],
            Decisions {
                all: 2,
                pass_priority: 1
            }
        );
        assert_eq!(game.per_seat[0][&Class::Undeclared].all, 1);
        assert_eq!(game.dominant(0), Some(Class::Target));
        assert_eq!(game.seat_classes(), ["target*", "house"]);
        assert_eq!(game.decks, [vec![7], vec![9]]);

        let mut tally = Tally::default();
        tally.add("000001", &game);
        let cell = tally.cells[&("Highlander".to_owned(), Class::Target, "0.3.x".to_owned())];
        assert_eq!(
            (cell.seat_games, cell.pure_seat_games, cell.wins),
            (1, 0, 1)
        );
        assert_eq!(
            tally.cells[&("Highlander".to_owned(), Class::House, "0.3.x".to_owned())].losses,
            1
        );
    }

    #[test]
    fn a_record_without_an_end_is_incomplete_and_everyone_winning_is_a_draw() {
        let open = read_game(&record(&[header("Commander", "0.2.0")]), TARGET).unwrap();
        assert!(!open.complete && !open.has_target());
        let drawn = read_game(
            &record(&[
                header("Commander", "0.2.0"),
                json!({"kind": "end", "winners": [0, 1]}),
            ]),
            TARGET,
        )
        .unwrap();
        assert!(drawn.drawn());
        assert!(read_game("", TARGET).is_err());
    }

    #[test]
    fn a_sample_is_spread_evenly_over_the_games() {
        let games: Vec<u32> = (0..100).collect();
        assert_eq!(sample(games.clone(), None).len(), 100);
        assert_eq!(sample(games.clone(), Some(500)).len(), 100);
        assert_eq!(sample(games.clone(), Some(4)), [0, 25, 50, 75]);
        assert_eq!(sample(games, Some(0)), Vec::<u32>::new());
    }

    #[test]
    fn formats_stage_under_their_own_names() {
        assert_eq!(stage_name("Freeform"), "standard");
        assert_eq!(stage_name("Commander"), "commander");
        assert_eq!(stage_name("Highlander"), "highlander");
    }

    #[test]
    fn staging_links_the_record_and_names_it_in_the_row() {
        let dir = tempfile::tempdir().unwrap();
        let export = dir.path().join("export");
        let run = dir.path().join("run");
        std::fs::create_dir_all(&export).unwrap();
        std::fs::create_dir_all(run.join("records")).unwrap();
        std::fs::write(export.join("000042.jsonl.gz"), b"gz").unwrap();
        let game = read_game(
            &record(&[
                header("Freeform", "0.3.0"),
                json!({"kind": "end", "winners": [1]}),
            ]),
            TARGET,
        )
        .unwrap();
        let row = stage_game(&run, &export, "000042", &game).unwrap();
        assert_eq!(
            row,
            json!({"game": "000042", "seed": 42, "shard": "000042.jsonl.gz",
            "offset": 0, "len": 2, "outcome": {"kind": "won"}})
        );
        assert_eq!(
            std::fs::read(run.join("records/000042.jsonl.gz")).unwrap(),
            b"gz"
        );
    }
}
