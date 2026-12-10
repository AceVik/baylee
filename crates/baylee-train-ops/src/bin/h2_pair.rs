//! Pair two nets' eval4 games by deal and report points, z and the H2 gate verdict.
//!
//! ```text
//! h2_pair --candidate DIR --reference DIR [--min-points 2.0 --min-z 2.5] [--out result.json]
//! ```
//! `DIR` holds chunk directories `c*/games.jsonl`.
use std::path::PathBuf;

use anyhow::Result;
use baylee_train_ops::h2_pair::{chunk_files, pair, read_games};
use clap::Parser;
use serde_json::json;

#[derive(Parser)]
struct Args {
    /// Chunk directories of the candidate net.
    #[arg(long)]
    candidate: PathBuf,
    /// Chunk directories of the reference net.
    #[arg(long)]
    reference: PathBuf,
    /// The candidate must be at least this many points ahead.
    #[arg(long)]
    min_points: Option<f64>,
    /// The candidate's z must be at least this.
    #[arg(long)]
    min_z: Option<f64>,
    /// The result file.
    #[arg(long)]
    out: Option<PathBuf>,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let result = pair(
        &read_games(&chunk_files(&args.candidate)?)?,
        &read_games(&chunk_files(&args.reference)?)?,
    );
    let passed = args.min_points.is_none_or(|p| result.points >= p) && args.min_z.is_none_or(|z| result.z >= z);
    let report = json!({"pairing": result, "min_points": args.min_points, "min_z": args.min_z, "passed": passed});
    let text = serde_json::to_string_pretty(&report)?;
    if let Some(out) = &args.out {
        std::fs::write(out, &text)?;
    }
    println!("{text}");
    Ok(())
}
