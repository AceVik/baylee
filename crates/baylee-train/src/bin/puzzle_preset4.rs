//! Check a versioned offline position without running the engine or a model.

use anyhow::{Context as _, Result};
use baylee_cards_pool as _;
use baylee_train::authored::scenario;
use clap::Parser;
use std::io::Write as _;
use std::path::PathBuf;

#[derive(Parser)]
#[command(about = "Validate a sol_scenario_v1 document and print its identity as JSON")]
struct Args {
    /// Versioned JSON document. Legacy positions are not accepted here.
    input: PathBuf,
    /// Require the identity from a previous check before returning any result.
    #[arg(long)]
    expect: Option<PathBuf>,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let bytes = std::fs::read(&args.input).context("reading the scenario")?;
    let prepared = if let Some(path) = args.expect {
        let binding = std::fs::read(path).context("reading the expected identity")?;
        scenario::parse_bound(&bytes, &binding)?
    } else {
        scenario::parse(&bytes)?
    };
    let mut out = std::io::stdout().lock();
    serde_json::to_writer(&mut out, prepared.identity())?;
    writeln!(out)?;
    Ok(())
}
