//! Plays and records house-AI games for the trainer, on every core.
//!
//! ```text
//! cargo run --profile selfplay -p baylee-train --bin selfplay -- \
//!     --decks breya,kenrith --games 10000 --out ~/baylee-data/runs/r001
//! ```
//!
//! Writes into `--out`:
//!
//! - `run.json`: what was played and with what, stamped with the build and
//!   the working-card set's hash ([`baylee_train::working`]);
//! - `games.jsonl`: one line per game (seed, decks, profiles, outcome, where
//!   its record is);
//! - `records/w<worker>-<shard>.jsonl.gz`: the records, one gzip member per
//!   game, found by the `offset` and `len` its line in `games.jsonl` gives.
//!
//! A game is played by one thread from start to end, and which game gets
//! which seed, decks and profiles depends only on its number, so a run is the
//! same games however many threads play it.

// Looks cards up, so this program holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context as _, bail};
use baylee_cards::formats::Shape;
use baylee_core::ids::CardIndex;
use baylee_core::preset::AIProfile;
use baylee_train::deckgen::{self, Archetype, shape_name};
use baylee_train::housedeck::HouseDeck;
use baylee_train::selfplay::{
    Caps, Outcome, play_with_options, table, table_for, write_fault_bundle,
};
use baylee_train::working::{Working, repo_root};
use clap::Parser;
use flate2::Compression;
use flate2::write::GzEncoder;
use serde_json::{Value, json};

#[derive(Parser, Debug)]
#[command(about = "Plays and records house-AI games for the trainer")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "Independent command-line switches"
)]
struct Args {
    /// House decks (`data/decks/<key>.txt`), comma-separated. Every ordered
    /// pair of two different decks is a matchup; games cycle through them.
    #[arg(long, value_delimiter = ',', default_value = "breya,kenrith")]
    decks: Vec<String>,
    /// House profiles the chairs are drawn from, per seat and game.
    #[arg(
        long,
        value_delimiter = ',',
        default_value = "novice,casual,steady,sharp,expert"
    )]
    profiles: Vec<String>,
    /// Games to play.
    #[arg(long, default_value_t = 1000)]
    games: u64,
    /// The first game's seed; game `i` is dealt with `first_seed + i`.
    #[arg(long, default_value_t = 1)]
    first_seed: u64,
    /// Threads; 0 = one per core.
    #[arg(long, default_value_t = 0)]
    threads: usize,
    /// Decisions a game may take, every seat's questions together
    /// (`Session::decision_seq`), before it is stopped, per two seats. The
    /// cap that shapes the data: it stops a game at the same move on every
    /// machine. In mac-d001's 50,000 house duels finished games took 619
    /// decisions at the median and 5,136 at the 99.9th percentile; the
    /// games a 15 s clock stopped had reached 10,018 at the median, loops
    /// rather than long games.
    #[arg(long, default_value_t = 6000)]
    max_answers: u64,
    /// Seconds a game may take, per two seats: only a guard against an
    /// engine that stops deciding. Where it stops a game depends on the
    /// machine, so such a game is reported as `time_cap`, which is a report
    /// and not data.
    #[arg(long, default_value_t = 600)]
    max_secs: u64,
    /// Games per record shard.
    #[arg(long, default_value_t = 1000)]
    shard_games: u64,
    /// Play decks with cards that do not work (the games are then no
    /// training data, and `run.json` says so).
    #[arg(long)]
    allow_failing: bool,
    /// Play each deck cut to its working cards
    /// (`HouseDeck::working_only`): what does not work becomes the deck's
    /// own basic lands. The games are training data.
    #[arg(long, conflicts_with = "allow_failing")]
    working_only: bool,
    /// Play only these game numbers (comma-separated) instead of
    /// `0..games`: with the same `--name` and arguments, each is the game
    /// that number was in that run, move for move.
    #[arg(long, value_delimiter = ',')]
    only: Vec<u64>,
    /// The run's name, which every game's id starts with and its agents are
    /// seeded from; defaults to the name of `--out`.
    #[arg(long)]
    name: Option<String>,
    /// Decks to generate from the working pool (`baylee_train::deckgen`),
    /// spread over `--shapes` and the four archetypes. With any, a game
    /// picks a shape, then two decks of it, a house pair `--house-share` of
    /// the time where the shape has two house decks.
    #[arg(long, default_value_t = 0)]
    generated: usize,
    /// Shapes of the generated decks, and the classes games are drawn from.
    #[arg(
        long,
        value_delimiter = ',',
        default_value = "constructed,highlander,commander"
    )]
    shapes: Vec<String>,
    /// Seed of the deck generator.
    #[arg(long, default_value_t = 1)]
    deck_seed: u64,
    /// One working card in this many is held out of every generated deck.
    #[arg(long, default_value_t = 20)]
    held_out_every: u64,
    /// Share of games played by two house decks, where the shape has them.
    #[arg(long, default_value_t = 0.2)]
    house_share: f64,
    /// Play only the held-out generated decks (every tenth), which training
    /// runs leave out: the decks a net was never trained on.
    #[arg(long)]
    held_out_decks: bool,
    /// Mirror matches, a deck against itself: `none`, `also` (among the
    /// pairings, a tenth of the generated-deck games) or `only`. In a mirror
    /// the deck says nothing about who wins, which is what makes it the
    /// cleanest check that a value net reads the game and not the decks.
    #[arg(long, default_value = "none")]
    mirrors: String,
    /// Seats at every table, 2 to 8. Above 2 a game draws that many decks
    /// (of one shape class with `--generated`; play Commander decks at four
    /// seats and more), and its caps grow with the table.
    #[arg(long, default_value_t = 2)]
    seats: usize,
    /// Each chair's side in seat order, `0` playing alone (`xtask dev-table
    /// --teams`); none = every seat for itself. Needs three seats or more.
    #[arg(long, value_delimiter = ',')]
    teams: Vec<u8>,
    /// Hold every house chair to its own submitted decklist, the level that
    /// peeks (`seer`) too. Every other level never sees an opponent's deck,
    /// hand or library order at any table (owner, 10.11.2026).
    #[arg(long)]
    fair_scouting: bool,
    /// Optional path to `data/decks/manifest.v4.json` to load real-world decks.
    #[arg(long)]
    decks_manifest: Option<PathBuf>,
    /// Split to filter when `--decks-manifest` is given (`train`, `val`, `test`).
    #[arg(long, default_value = "train")]
    deck_split: String,
    /// Directories of other runs (each with a `run.json`) whose decks are never
    /// seated here, by identical card list or by `decksplit::NEAR` of the
    /// distinct cards in common: test and gate decks, say.
    #[arg(long, num_args = 1..)]
    exclude_decks_of: Vec<PathBuf>,
    /// Where the run is written; must not exist yet.
    #[arg(long)]
    out: PathBuf,
}

/// Which game gets which chairs: a pure function of its number.
struct Schedule {
    first_seed: u64,
    seats: usize,
    /// Decks, for a table of more than two seats without shape classes.
    deck_count: usize,
    pairs: Vec<(usize, usize)>,
    profiles: Vec<(&'static str, AIProfile)>,
    /// With generated decks: per shape class, its decks, and which of them
    /// are house decks. Empty for a run of house decks alone.
    classes: Vec<(f64, Vec<usize>, Vec<usize>)>,
    house_share: f64,
    /// Share of drawn games that are mirrors.
    mirror_share: f64,
}

/// One game's assignment: a deck and a profile per seat.
struct Assigned {
    seed: u64,
    decks: Vec<usize>,
    profiles: Vec<usize>,
}

/// `SplitMix64`: spreads consecutive seeds over the profile pairs.
const fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Schedule {
    fn game(&self, i: u64) -> Assigned {
        let seed = self.first_seed + i;
        let n = self.profiles.len() as u64;
        let pick = mix(seed);
        if self.seats > 2 {
            return Assigned {
                seed,
                decks: self.table(seed),
                profiles: (0..self.seats as u64)
                    .map(|k| (mix(seed ^ (k + 1).wrapping_mul(0x51_7cc1_b727_220a)) % n) as usize)
                    .collect(),
            };
        }
        let decks = if self.classes.is_empty() {
            self.pairs[(i % self.pairs.len() as u64) as usize]
        } else {
            self.drawn(seed)
        };
        Assigned {
            seed,
            decks: vec![decks.0, decks.1],
            profiles: vec![(pick % n) as usize, ((pick >> 32) % n) as usize],
        }
    }

    /// A table's decks, drawn from the game's seed alone: of one shape
    /// class with generated decks, and each deck once where there are
    /// enough.
    fn table(&self, seed: u64) -> Vec<usize> {
        let mut rng = baylee_train::deckgen::Rng::new(mix(seed ^ 0x7ab1_e5ea_7500));
        let all: Vec<usize> = (0..self.deck_count).collect();
        let from: &[usize] = if self.classes.is_empty() {
            &all
        } else {
            let weights: Vec<f64> = self.classes.iter().map(|c| c.0).collect();
            let (_, decks, house) = &self.classes[rng.weighted(&weights)];
            if house.len() >= self.seats && rng.unit() < self.house_share {
                house
            } else {
                decks
            }
        };
        let mut left: Vec<usize> = from.to_vec();
        (0..self.seats)
            .map(|_| {
                if left.is_empty() {
                    left = from.to_vec();
                }
                left.swap_remove(rng.below(left.len()))
            })
            .collect()
    }

    /// Two decks of one shape class, drawn from the game's seed alone.
    fn drawn(&self, seed: u64) -> (usize, usize) {
        let mut rng = baylee_train::deckgen::Rng::new(mix(seed ^ 0xdec5_0f9a_3e00));
        let weights: Vec<f64> = self.classes.iter().map(|c| c.0).collect();
        let (_, decks, house) = &self.classes[rng.weighted(&weights)];
        let from = if house.len() >= 2 && rng.unit() < self.house_share {
            house
        } else {
            decks
        };
        let a = from[rng.below(from.len())];
        if rng.unit() < self.mirror_share {
            return (a, a);
        }
        let mut b = from[rng.below(from.len())];
        while b == a && from.len() > 1 {
            b = from[rng.below(from.len())];
        }
        (a, b)
    }
}

/// Per worker, the game it is playing and since when.
type Watch = Arc<Mutex<Vec<Option<(u64, Instant)>>>>;

/// A finished game, as a worker hands it to the writer.
struct Done {
    i: u64,
    line: Value,
    outcome: Outcome,
}

/// A shard of records a worker appends to.
struct Shard {
    path: PathBuf,
    file: BufWriter<File>,
    written: u64,
    games: u64,
}

impl Shard {
    fn open(dir: &Path, worker: usize, number: u64) -> anyhow::Result<Self> {
        let name = format!("w{worker:02}-{number:04}.jsonl.gz");
        let path = dir.join(&name);
        Ok(Self {
            file: BufWriter::new(File::create(&path)?),
            path,
            written: 0,
            games: 0,
        })
    }

    /// Appends one record as its own gzip member; `(offset, len)`.
    fn append(&mut self, record: &[u8]) -> anyhow::Result<(u64, u64)> {
        let mut gz = GzEncoder::new(Vec::with_capacity(record.len() / 6), Compression::new(6));
        gz.write_all(record)?;
        let bytes = gz.finish()?;
        let at = self.written;
        self.file.write_all(&bytes)?;
        self.written += bytes.len() as u64;
        self.games += 1;
        Ok((at, bytes.len() as u64))
    }
}

/// `n / d` for the progress line, with an empty `d` counted as one. Game
/// counts stay far below 2^52, past which an `f64` skips integers.
#[allow(clippy::cast_precision_loss)]
fn ratio(n: u64, d: u64) -> f64 {
    n as f64 / d.max(1) as f64
}

fn unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[allow(clippy::too_many_lines)] // setup, workers and the writer read best in one place
fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    if args.out.exists() {
        bail!("{} exists; a run is never written over", args.out.display());
    }
    let working = Working::for_training(&repo_root()).context("reading the training card pool")?;
    let mut decks: Vec<HouseDeck> = if args.decks_manifest.is_some() {
        Vec::new()
    } else {
        // Self-play games are training data: no house deck held out of train.
        let held_out = baylee_train::decksplit::house_files_outside_train()?;
        args.decks
            .iter()
            .map(|key| {
                let path = baylee_train::housedeck::dir().join(format!("{key}.txt"));
                baylee_train::decksplit::ensure_train_house_deck(key, &path, &held_out)?;
                HouseDeck::named(key)
            })
            .collect::<anyhow::Result<_>>()?
    };
    if let Some(manifest_path) = &args.decks_manifest {
        let raw = fs::read(manifest_path)
            .with_context(|| format!("reading manifest {}", manifest_path.display()))?;
        let val: Value = serde_json::from_slice(&raw)?;
        let root = repo_root();
        if let Some(entries) = val["decks"].as_array() {
            for entry in entries {
                let entry_split = entry["split"].as_str().unwrap_or("");
                if !args.deck_split.is_empty()
                    && args.deck_split != "all"
                    && entry_split != args.deck_split
                {
                    continue;
                }
                let entry_fmt = entry["format"].as_str().unwrap_or("");
                if !args.shapes.is_empty()
                    && !entry_fmt.is_empty()
                    && !args.shapes.iter().any(|s| s == entry_fmt)
                {
                    continue;
                }
                let Some(rel_path) = entry["path"].as_str() else {
                    continue;
                };
                let full_path = root.join(rel_path);
                let Ok(text) = fs::read_to_string(&full_path) else {
                    continue;
                };
                let key = entry["id"].as_str().unwrap_or(rel_path).to_owned();
                let Ok(hd) = HouseDeck::parse_any(&key, &text) else {
                    continue;
                };
                if !decks.iter().any(|d| d.key == key) {
                    decks.push(hd);
                }
            }
        }
    }
    if decks.len() < 2 && args.generated == 0 {
        bail!("a duel needs two decks");
    }
    let mut replaced = Vec::new();
    if args.working_only {
        for deck in &mut decks {
            let (cut, removed) = deck.working_only(&working)?;
            eprintln!(
                "[selfplay] {}: {} cards ({} copies) that do not work replaced by the deck's basics",
                deck.key,
                removed.len(),
                removed.iter().map(|(_, n)| n).sum::<u32>()
            );
            replaced.push(
                removed
                    .iter()
                    .map(|(c, n)| json!({"card": c.get(), "copies": n}))
                    .collect::<Vec<_>>(),
            );
            *deck = cut;
        }
    }
    let mut deck_json = Vec::new();
    let mut failing_any = false;
    for (at, deck) in decks.iter().enumerate() {
        let failing = deck.failing(&working);
        for (card, why) in &failing {
            let name = baylee_cards::by_index(*card).map_or("?", |d| d.name());
            eprintln!("[selfplay] {}: {name} ({card}) {why}", deck.key);
        }
        failing_any |= !failing.is_empty();
        deck_json.push(json!({
            "key": deck.key,
            "name": deck.deck.name,
            "cards": deck.cards().map(CardIndex::get).collect::<Vec<_>>(),
            "failing": failing.iter().map(|(c, why)| json!({"card": c.get(), "why": why.to_string()})).collect::<Vec<_>>(),
            "replaced": replaced.get(at),
        }));
    }
    if failing_any && !args.allow_failing {
        bail!("a deck holds cards that do not work (above); --allow-failing plays it anyway");
    }
    // Generated decks, and the shape classes a game draws its two decks from.
    let mut classes: Vec<(f64, Vec<usize>, Vec<usize>)> = Vec::new();
    let mut held_cards: Vec<u32> = Vec::new();
    if args.generated > 0 || args.decks_manifest.is_some() {
        let shapes: Vec<Shape> = args
            .shapes
            .iter()
            .map(|s| match s.as_str() {
                "constructed" | "limited" => Ok(Shape::Constructed),
                "highlander" => Ok(Shape::Highlander),
                "commander" => Ok(Shape::Commander),
                other => Err(anyhow::anyhow!("unknown shape {other}")),
            })
            .collect::<anyhow::Result<_>>()?;
        let held = deckgen::held_out(&working, args.held_out_every);
        held_cards = held.iter().map(|c| c.get()).collect();
        let pool = deckgen::pool_for_working(&working, &held);
        let house_count = decks.len();
        let mut shape_of: Vec<(Shape, bool)> = decks
            .iter()
            .map(|d| {
                let shape = if !d.deck.commanders.is_empty() {
                    Shape::Commander
                } else if d.deck.main.len() >= baylee_cards::formats::SINGLETON_SIZE {
                    Shape::Highlander
                } else {
                    Shape::Constructed
                };
                (shape, false)
            })
            .collect();
        let mut attempt = 0_u64;
        while decks.len() - house_count < args.generated && attempt < args.generated as u64 * 4 {
            let n = decks.len() - house_count;
            let shape = shapes[n % shapes.len()];
            let archetype = Archetype::ALL[(n / shapes.len()) % Archetype::ALL.len()];
            let seed = args.deck_seed.wrapping_mul(1_000_003).wrapping_add(attempt);
            attempt += 1;
            let Ok(g) = deckgen::generate(&pool, shape, archetype, seed) else {
                continue;
            };
            let held_out_deck = n % 10 == 9;
            let key = format!("g{n:05}");
            deck_json.push(json!({
                "key": key,
                "name": g.name,
                "source": "generated",
                "shape": shape_name(shape),
                "archetype": archetype.name(),
                "held_out": held_out_deck,
                "size": g.main.len() + g.leaders.len(),
                "text": g.text(),
                "cards": g.main.iter().chain(&g.leaders).map(|c| c.get()).collect::<Vec<_>>(),
            }));
            decks.push(HouseDeck {
                key,
                deck: g.loaded(),
            });
            shape_of.push((shape, held_out_deck));
        }
        let exclusions = baylee_train::decksplit::Excluded::read(&args.exclude_decks_of)?;
        let excluded: Vec<bool> = decks
            .iter()
            .map(|deck| {
                !exclusions.is_empty() && exclusions.hits(&baylee_train::decksplit::cards_of(deck))
            })
            .collect();
        if !exclusions.is_empty() {
            eprintln!(
                "[selfplay] {} decks held out of play by the {} decks of {} runs: {:?}",
                excluded.iter().filter(|e| **e).count(),
                exclusions.len(),
                args.exclude_decks_of.len(),
                decks
                    .iter()
                    .zip(&excluded)
                    .filter(|(_, e)| **e)
                    .map(|(d, _)| d.key.as_str())
                    .collect::<Vec<_>>()
            );
        }
        for shape in &shapes {
            let (mut members, mut house) = (Vec::new(), Vec::new());
            for (i, (s, held_out_deck)) in shape_of.iter().enumerate() {
                let generated = i >= house_count;
                // A training run plays the house decks and the generated
                // decks not held out; a held-out run the held-out ones alone.
                let plays = if args.held_out_decks {
                    generated && *held_out_deck
                } else {
                    !generated || !*held_out_deck
                };
                if s == shape && plays && !excluded[i] {
                    members.push(i);
                    if !generated {
                        house.push(i);
                    }
                }
            }
            if members.len() >= 2 {
                let weight = match shape {
                    Shape::Constructed | Shape::Commander => 0.4,
                    Shape::Highlander => 0.2,
                };
                classes.push((weight, members, house));
            }
        }
        if classes.is_empty() {
            bail!("no shape has two decks to play");
        }
        eprintln!(
            "[selfplay] {} decks generated; {} working cards held out of them",
            decks.len() - house_count,
            held_cards.len()
        );
    }
    let profiles: Vec<(&'static str, AIProfile)> = args
        .profiles
        .iter()
        .map(|key| AIProfile::lookup(key).with_context(|| format!("unknown profile {key}")))
        .collect::<anyhow::Result<_>>()?;
    let pairs: Vec<(usize, usize)> = (0..decks.len())
        .flat_map(|a| (0..decks.len()).map(move |b| (a, b)))
        .filter(|(a, b)| match args.mirrors.as_str() {
            "only" => a == b,
            "also" => true,
            _ => a != b,
        })
        .collect();
    let threads = match args.threads {
        0 => std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get),
        n => n,
    };
    if !(2..=8).contains(&args.seats) {
        bail!("--seats is 2 to 8");
    }
    if !args.teams.is_empty() && (args.seats < 3 || args.teams.len() != args.seats) {
        bail!("--teams needs three seats or more, and one side per seat");
    }
    // A bigger table plays longer: caps grow with it past two seats.
    let scale = args.seats.max(2) as u64 / 2;
    let caps = Caps {
        answers: args.max_answers * scale,
        wall: Duration::from_secs(args.max_secs * scale),
    };
    let run = match &args.name {
        Some(name) => name.clone(),
        None => args
            .out
            .file_name()
            .and_then(|n| n.to_str())
            .context("--out names a directory")?
            .to_owned(),
    };
    // The game numbers this run plays, in the order workers take them.
    let order: Arc<Vec<u64>> = Arc::new(if args.only.is_empty() {
        (0..args.games).collect()
    } else {
        args.only.clone()
    });
    let total = order.len() as u64;
    let records = args.out.join("records");
    fs::create_dir_all(&records)?;

    let mut manifest = json!({
        "run": run,
        "record_version": baylee_gamehost::record::RECORD_VERSION,
        "build": baylee_build::short(),
        "commit": baylee_build::COMMIT,
        "dirty": baylee_build::DIRTY,
        "working": {
            "rule": "Fully read catalog cards: Coverage::Implemented or Coverage::Generated (baylee_train::working)",
            "pool": working.pool,
            "implemented": working.implemented,
            "tested": working.tested.len(),
            "works": working.cards.len(),
            "hash": working.hash(),
            "unknown_test_ids": working.unknown,
        },
        "training_data": !failing_any,
        "decks": deck_json,
        "held_out_cards": held_cards,
        "house_share": args.house_share,
        "held_out_decks": args.held_out_decks,
        "mirrors": args.mirrors,
        "profiles": profiles.iter().map(|(n, p)| json!({"name": n, "profile": p})).collect::<Vec<_>>(),
        "games": total,
        "only": args.only,
        "first_seed": args.first_seed,
        "caps": {"answers": caps.answers, "secs": caps.wall.as_secs()},
        "seats": args.seats,
        "teams": args.teams,
        "fair_scouting": args.fair_scouting,
        "threads": threads,
        "started": unix_secs(),
    });
    fs::write(
        args.out.join("run.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    eprintln!(
        "[selfplay] {run}: {total} games on {threads} threads · build {} · {} of {} pool cards work (hash {})",
        baylee_build::short(),
        working.cards.len(),
        working.pool,
        &working.hash()[..12],
    );

    let deck_count = decks.len();
    let schedule = Arc::new(Schedule {
        first_seed: args.first_seed,
        seats: args.seats,
        deck_count,
        pairs,
        profiles,
        classes,
        house_share: args.house_share,
        mirror_share: match args.mirrors.as_str() {
            "only" => 1.0,
            "also" => 0.1,
            _ => 0.0,
        },
    });
    let decks = Arc::new(decks);
    let next = Arc::new(AtomicU64::new(0));
    // What each worker is playing and since when, for the stuck-game watch.
    let playing: Watch = Arc::new(Mutex::new(vec![None; threads]));
    let (tx, rx) = mpsc::channel::<anyhow::Result<Done>>();
    for worker in 0..threads {
        let (schedule, decks, next, playing, tx, order) = (
            schedule.clone(),
            decks.clone(),
            next.clone(),
            playing.clone(),
            tx.clone(),
            order.clone(),
        );
        let (records, run, shard_games) = (records.clone(), run.clone(), args.shard_games);
        let faults_dir = args.out.join("faults");
        let fair_scouting = args.fair_scouting;
        let teams = args.teams.clone();
        std::thread::spawn(move || {
            let mut shard: Option<Shard> = None;
            let mut shards = 0;
            loop {
                let taken = next.fetch_add(1, Ordering::Relaxed);
                let Some(&i) = order.get(taken as usize) else {
                    break;
                };
                playing.lock().expect("the watch lock")[worker] = Some((i, Instant::now()));
                let result = (|| -> anyhow::Result<Done> {
                    let game = schedule.game(i);
                    let table_decks: Vec<&HouseDeck> =
                        game.decks.iter().map(|d| &decks[*d]).collect();
                    let chairs: Vec<(&str, AIProfile)> = game
                        .profiles
                        .iter()
                        .map(|p| schedule.profiles[*p])
                        .collect();
                    let preset = if let ([a, b], [pa, pb], true) =
                        (table_decks.as_slice(), chairs.as_slice(), teams.is_empty())
                    {
                        // Two seats keep the duel's own preset, so a run made
                        // before tables grew replays game for game.
                        table(game.seed, a, b, [pa.1, pb.1])
                    } else {
                        let profiles: Vec<AIProfile> = chairs.iter().map(|c| c.1).collect();
                        table_for(game.seed, &table_decks, &profiles, &teams)
                    };
                    let id = format!("{run}-{i:07}");
                    let played = play_with_options(&preset, &id, caps, fair_scouting);
                    if !played.outcome.finished() {
                        let _ = write_fault_bundle(&faults_dir, &id, &preset, &played);
                    }
                    if shard.as_ref().is_none_or(|s| s.games >= shard_games) {
                        shard = Some(Shard::open(&records, worker, shards)?);
                        shards += 1;
                    }
                    let shard = shard.as_mut().expect("opened above");
                    let (offset, len) = shard.append(&played.record)?;
                    let line = json!({
                        "game": id,
                        "i": i,
                        "seed": game.seed,
                        "decks": table_decks.iter().map(|d| d.key.as_str()).collect::<Vec<_>>(),
                        "profiles": chairs.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
                        "teams": teams.as_slice(),
                        "outcome": played.outcome,
                        "answers": played.answers,
                        "turn": played.turn,
                        "ms": played.elapsed.as_millis() as u64,
                        "shard": shard.path.file_name().and_then(|n| n.to_str()),
                        "offset": offset,
                        "len": len,
                    });
                    Ok(Done {
                        i,
                        line,
                        outcome: played.outcome,
                    })
                })();
                playing.lock().expect("the watch lock")[worker] = None;
                if tx.send(result).is_err() {
                    break;
                }
            }
            if let Some(mut shard) = shard {
                let _ = shard.file.flush();
            }
        });
    }
    drop(tx);

    let mut index = BufWriter::new(File::create(args.out.join("games.jsonl"))?);
    let mut kinds: BTreeMap<&'static str, u64> = BTreeMap::new();
    let mut seat0_wins = 0_u64;
    // Wins of each deck as seat 0 and as seat 1, over decided games.
    let mut deck_wins: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    let mut received = 0_u64;
    let started = Instant::now();
    let mut last_report = Instant::now();
    let mut stuck: Vec<u64> = Vec::new();
    let stuck_after = caps.wall.saturating_mul(10).max(Duration::from_secs(60));
    while received + (stuck.len() as u64) < total {
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(done) => {
                let done = done?;
                received += 1;
                let kind = match &done.outcome {
                    Outcome::Won { seat, .. } => {
                        seat0_wins += u64::from(*seat == 0);
                        "won"
                    }
                    Outcome::TeamWon { seats, .. } => {
                        seat0_wins += u64::from(seats.contains(&0));
                        "team_won"
                    }
                    Outcome::Draw { .. } => "draw",
                    Outcome::AnswerCap => "answer_cap",
                    Outcome::TimeCap => "time_cap",
                    Outcome::Panicked { .. } => "panicked",
                };
                let winners: &[u8] = match &done.outcome {
                    Outcome::Won { seat, .. } => std::slice::from_ref(seat),
                    Outcome::TeamWon { seats, .. } => seats,
                    _ => &[],
                };
                if !winners.is_empty() {
                    let decks_played = done.line["decks"].as_array().cloned().unwrap_or_default();
                    for (s, deck) in decks_played.iter().enumerate() {
                        let entry = deck_wins
                            .entry(deck.as_str().unwrap_or("?").to_owned())
                            .or_default();
                        entry.1 += 1;
                        if winners.iter().any(|w| usize::from(*w) == s) {
                            entry.0 += 1;
                        }
                    }
                }
                *kinds.entry(kind).or_default() += 1;
                serde_json::to_writer(&mut index, &done.line)?;
                index.write_all(b"\n")?;
                if !done.outcome.finished() {
                    eprintln!(
                        "[selfplay] game {} seed {}: {}",
                        done.i, done.line["seed"], done.line["outcome"]
                    );
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
        for (i, since) in playing.lock().expect("the watch lock").iter().flatten() {
            if since.elapsed() > stuck_after && !stuck.contains(i) {
                let seed = schedule.game(*i).seed;
                eprintln!(
                    "[selfplay] game {i} (seed {seed}) has been inside one answer past every cap for {}s; counted as stuck",
                    since.elapsed().as_secs()
                );
                stuck.push(*i);
            }
        }
        if last_report.elapsed() >= Duration::from_secs(5)
            || received + (stuck.len() as u64) == total
        {
            last_report = Instant::now();
            let secs = started.elapsed().as_secs_f64();
            let decided = kinds.get("won").copied().unwrap_or(0);
            let pct = |n: u64| 100.0 * ratio(n, received);
            eprintln!(
                "[selfplay] {received}/{} games · {:.1} games/s · seat 0 wins {:.1}% of decided · draw {:.1}% · answer cap {:.1}% · time cap {:.1}% · panics {} · stuck {}",
                total,
                ratio(received, 1) / secs.max(1e-9),
                100.0 * ratio(seat0_wins, decided),
                pct(kinds.get("draw").copied().unwrap_or(0)),
                pct(kinds.get("answer_cap").copied().unwrap_or(0)),
                pct(kinds.get("time_cap").copied().unwrap_or(0)),
                kinds.get("panicked").copied().unwrap_or(0),
                stuck.len(),
            );
        }
    }
    index.flush()?;
    for i in &stuck {
        let game = schedule.game(*i);
        eprintln!("[selfplay] stuck: game {i}, seed {}", game.seed);
    }
    let decks_report: BTreeMap<&String, Value> = deck_wins
        .iter()
        .map(|(deck, (won, played))| (deck, json!({"won": won, "decided": played})))
        .collect();
    manifest["finished"] = json!(unix_secs());
    manifest["seconds"] = json!(started.elapsed().as_secs_f64());
    manifest["totals"] = json!({
        "played": received,
        "outcomes": kinds,
        "seat0_wins": seat0_wins,
        "decks": decks_report,
        "stuck": stuck.iter().map(|i| json!({"i": i, "seed": schedule.game(*i).seed})).collect::<Vec<_>>(),
    });
    fs::write(
        args.out.join("run.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    eprintln!(
        "[selfplay] done: {received} games in {:.1}s → {}",
        started.elapsed().as_secs_f64(),
        args.out.display()
    );
    // A thread stuck inside one answer never returns; the process ends
    // without waiting for it, its game already counted.
    std::process::exit(0);
}
