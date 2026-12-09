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

mod records;
mod replay;
mod rollout;
mod situation;
mod stats;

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
    /// New report path; an existing report is never overwritten.
    #[arg(long)]
    out: PathBuf,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    rayon::ThreadPoolBuilder::new()
        .num_threads(args.threads)
        .build_global()?;
    let options = replay::Options {
        rollouts: args.rollouts,
        alternatives: args.alternatives,
        worlds: args.worlds,
    };
    let started = Instant::now();
    let mut runs = Vec::new();
    let mut total = stats::Stats::default();
    for root in &args.runs {
        for directory in records::directories(root)? {
            let entries = records::entries(&directory)?;
            let games: Vec<stats::Stats> = entries
                .par_iter()
                .take(args.max_games)
                .map(|entry| {
                    let mut stats = stats::Stats::default();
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
            let mut run = stats::Stats::default();
            for game in &games {
                run.add(game);
            }
            total.add(&run);
            runs.push(serde_json::json!({"directory": directory, "stats": run.report()}));
        }
    }
    let report = serde_json::json!({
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
