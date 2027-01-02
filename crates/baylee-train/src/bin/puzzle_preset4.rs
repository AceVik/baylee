//! Check a versioned offline position. Only --opening starts a session.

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
    /// Also inspect the initial engine question without answering or loading a model.
    #[arg(long, requires = "expect")]
    opening: bool,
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
    if args.opening {
        let proof = prepared.first_priority()?;
        serde_json::to_writer(&mut out, &proof)?;
    } else {
        serde_json::to_writer(&mut out, prepared.identity())?;
    }
    writeln!(out)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Args, Parser as _};

    #[test]
    fn opening_is_explicit_and_needs_an_independent_identity() {
        let args = ["puzzle_preset4", "file"];
        assert!(!Args::try_parse_from(args).unwrap().opening);
        assert!(Args::try_parse_from(args.into_iter().chain(["--opening"])).is_err());
        assert!(
            Args::try_parse_from(args.into_iter().chain(["--expect", "pin", "--opening"]))
                .unwrap()
                .opening
        );
    }
}
