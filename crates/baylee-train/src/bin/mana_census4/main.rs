//! M0 of the Mana-AI (`MANA-AI-PLAN`): what the records hold for a net that
//! decides which mana sources pay a cost.
//!
//! Replays recorded games (every snapshot hash checked) and, at each **payment
//! situation** (a seat's first mana tap of a chain that ends in a spell cast
//! from its hand), enumerates the payments the planner accepts, reads each
//! one's afterstate as a weight-free vector, and counts how often the
//! planner's own choice and the recorded one are dominated. With `--rollouts`
//! it also plays the planner's payment and alternatives out in engine forks
//! with the house in every chair: fork throughput, whether forks merge by
//! snapshot hash at the seat's next turn, and the paired outcome difference.
//!
//! ```text
//! mana_census4 --runs ~/baylee-training/bc-astra/staged/highlander \
//!     --max-games 200 --rollouts 2 --out census.json
//! ```
//!
//! It measures and nothing else: no training data leaves it.

// Looks cards up, so this program holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

use std::path::PathBuf;
use std::time::Instant;

use anyhow::Context as _;
use clap::Parser;
use rayon::prelude::*;

mod agree;
#[cfg(test)]
mod harabaz;
mod labels3;
mod records;
mod replay;
mod rollout;
mod shards;
mod situation;
mod stats;
#[cfg(test)]
mod tests;

/// How a resolution's questions are answered (`--resolve`).
#[derive(Clone, Copy, clap::ValueEnum)]
enum Resolve {
    Strict,
    Default,
}

#[derive(Parser)]
#[command(about = "Census of payment situations in recorded games (Mana-AI M0)")]
struct Args {
    /// Recorded runs: a directory with `games.jsonl`, or a parent of such.
    #[arg(long, required = true, num_args = 1..)]
    runs: Vec<PathBuf>,
    /// At most this many games of each run directory.
    #[arg(long, default_value_t = usize::MAX)]
    max_games: usize,
    /// Worker threads.
    #[arg(long, default_value_t = 8)]
    threads: usize,
    /// Situations of each game played out in forks (0: none).
    #[arg(long, default_value_t = 0)]
    rollouts: usize,
    /// Alternatives played beside the planner's payment in a rollout.
    #[arg(long, default_value_t = 2)]
    alternatives: usize,
    /// Worlds (re-deals of what the seat cannot see) a rollout plays each in.
    #[arg(long, default_value_t = 2)]
    worlds: usize,
    /// Where the situations are written as training shards and catalogue
    /// cases (`mana4-shard-v2`); none without it. Must hold no run yet.
    #[arg(long)]
    shards_out: Option<PathBuf>,
    /// Where the situations are written as `mana4-shard-v2` rows, split by the
    /// seat's deck: per run `train/` and `val/`. Must hold no run yet.
    #[arg(long)]
    split_out: Option<PathBuf>,
    /// Share of decks held out for `val/`, in percent.
    #[arg(long, default_value_t = 15)]
    val_percent: u64,
    /// Rows of one shard.
    #[arg(long, default_value_t = 50_000)]
    shard_rows: usize,
    /// A `BMN2` net each situation's row is also given to; the report then holds the
    /// time of a situation (static path, row, pick) as `situation_timing_with_net`.
    #[arg(long)]
    net: Option<PathBuf>,
    /// Also asks the client's own path (`baylee_ai::mana::Engine`) about each
    /// situation, with the built-in model or `--net`'s: the report then holds
    /// its time (`runtime_path_timing`) and how its row compares with the
    /// census's (`runtime_*` counts).
    #[arg(long)]
    runtime: bool,
    /// Continue every payment through the resolution of its spell and write
    /// `mana4-shard-v3` rows (`baylee_mana_net::shape3`): `strict` stops at any
    /// question the resolution asks, `default` answers every payment alike.
    #[arg(long, value_enum)]
    resolve: Option<Resolve>,
    /// Writes the format byte the client sends at runtime, by the shape the
    /// run was planned as (`a-hl2` and `h-hl2-*` carry Highlander, 1), not the
    /// byte of the record's preset (Freeform for those). On for `--resolve`
    /// (v3 rows); for v2 rows only with this flag, so a plain census stays
    /// byte for byte what it was (#609).
    #[arg(long)]
    planned_format: bool,
    /// Also reads spells cast from outside the hand: a commander from the
    /// command zone (its tax in the price), flashback, exile and other casts the
    /// table offers. Their rows carry the source in the v3 header. On for
    /// `--resolve`; off, the census is what it was.
    #[arg(long)]
    outside: bool,
    /// New report path; an existing report is never overwritten.
    #[arg(long)]
    out: PathBuf,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    rayon::ThreadPoolBuilder::new()
        .num_threads(args.threads)
        .build_global()?;
    let resolve = args.resolve.map(|how| match how {
        Resolve::Strict => baylee_train::mana4::Answers::Strict,
        Resolve::Default => baylee_train::mana4::Answers::Default,
    });
    let mut writer = args
        .shards_out
        .as_deref()
        .map(|directory| shards::Writer::new(directory, args.shard_rows, resolve.is_some()))
        .transpose()?;
    let mut paired = args
        .split_out
        .as_deref()
        .map(|directory| {
            shards::Split::new(
                directory,
                args.shard_rows,
                args.val_percent,
                resolve.is_some(),
            )
        })
        .transpose()?;
    let options = replay::Options {
        resolve,
        format: None,
        outside: false,
        emit: writer.is_some() || paired.is_some(),
        rollouts: args.rollouts,
        alternatives: args.alternatives,
        worlds: args.worlds,
    };
    if let Some(path) = &args.net {
        let net = baylee_mana_net::net2::Net::from_bytes(&std::fs::read(path)?)
            .map_err(|error| anyhow::anyhow!("{}: {error:?}", path.display()))?;
        situation::set_net(net);
    }
    if args.runtime {
        let model = args.net.as_deref().map(std::fs::read).transpose()?;
        situation::set_runtime(model);
    }
    let started = Instant::now();
    let mut runs = Vec::new();
    let mut total = stats::Stats::default();
    for root in &args.runs {
        for directory in records::directories(root)? {
            let entries = records::entries(&directory)?;
            let set = directory
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
            let options = replay::Options {
                format: (args.planned_format || resolve.is_some())
                    .then(|| replay::planned_format(&set))
                    .flatten(),
                outside: args.outside || resolve.is_some(),
                ..options
            };
            let mut run = stats::Stats::default();
            let entries = &entries[..entries.len().min(args.max_games)];
            // In chunks, so that rows reach the disk as they are made.
            for chunk in entries.chunks(512) {
                let games: Vec<stats::Stats> = chunk
                    .par_iter()
                    .map(|entry| {
                        let mut stats = stats::Stats::default();
                        stats.emit = options.emit;
                        stats.outside = options.outside;
                        stats.resolve = options.resolve;
                        match records::record(&directory, entry)
                            .and_then(|lines| replay::game(&lines, options, &mut stats))
                        {
                            Ok(()) => {
                                stats.games += 1;
                                stats.close_game();
                            }
                            Err(error) => {
                                stats = stats::Stats::default();
                                stats.rejected += 1;
                                stats.reject(&format!("{error:#}"));
                            }
                        }
                        stats
                    })
                    .collect();
                for (game, entry) in games.iter().zip(chunk) {
                    run.add(game);
                    if let Some(paired) = &mut paired {
                        let name = directory
                            .file_name()
                            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                        paired.add(&name, &entry.decks, &game.rows, &game.row_seats)?;
                    }
                    if let Some(writer) = &mut writer {
                        let of = serde_json::json!({"directory": directory, "shard": entry.shard,
                        "offset": entry.offset, "len": entry.len});
                        writer.add(&game.rows, &game.catalogue, &of)?;
                    }
                }
            }
            total.add(&run);
            runs.push(serde_json::json!({"directory": directory, "stats": run.report()}));
        }
    }
    let rows = writer.map(shards::Writer::finish).transpose()?;
    let paired_report = paired.map(shards::Split::finish).transpose()?;
    let report = serde_json::json!({
        "rows_written": rows,
        "paired": paired_report,
        "schema_version": 1,
        "engine_revision": baylee_build::COMMIT,
        "engine_dirty": baylee_build::DIRTY,
        "threads": args.threads,
        "wall_seconds": started.elapsed().as_secs_f64(),
        "total": total.report(),
        "runs": runs,
    });
    if let Some(parent) = args.out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args.out)
        .with_context(|| args.out.display().to_string())?;
    serde_json::to_writer_pretty(file, &report)?;
    println!("{}", serde_json::to_string_pretty(&report["total"])?);
    Ok(())
}
