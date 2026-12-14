//! `baylee-lab`: plays batches of lab tables (`docs/protocol.md` §"Lab
//! tables") from a job file on a gateway, and writes a manifest of every
//! table and a summary per pilot (`docs/dev-tools.md` §"baylee-lab").

mod api;
mod deck;
mod job;
mod mcp;
mod pilot;
mod run;
mod schedule;
mod session;
mod summary;

use anyhow::{Context as _, Result};
use clap::{ArgGroup, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Plays batches of lab tables from a job file")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Play a job and write its manifest and summary.
    #[command(group(ArgGroup::new("session").required(true).args(["session_file", "session_stdin"])))]
    Run {
        /// The job file.
        #[arg(long)]
        job: PathBuf,
        /// The manifest, a JSON line per table (appended to).
        #[arg(long)]
        out: PathBuf,
        /// A file holding the gateway session (mode 600 on Unix).
        #[arg(long)]
        session_file: Option<PathBuf>,
        /// Read the gateway session from the first line of stdin.
        #[arg(long)]
        session_stdin: bool,
    },
    /// Parse a job and print its schedule; no network.
    Check {
        /// The job file.
        #[arg(long)]
        job: PathBuf,
    },
}

fn main() -> std::process::ExitCode {
    match real_main() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("baylee-lab: {e:#}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn real_main() -> Result<()> {
    match Cli::parse().command {
        Command::Check { job } => check(&job),
        Command::Run {
            job,
            out,
            session_file,
            session_stdin,
        } => {
            let job = job::Job::load(&job)?;
            let session = match (session_file, session_stdin) {
                (Some(file), false) => session::Session::from_file(&file)?,
                (None, true) => session::Session::from_stdin()?,
                _ => anyhow::bail!("give the session once: --session-file or --session-stdin"),
            };
            play(&job, session, &out)
        }
    }
}

fn check(path: &std::path::Path) -> Result<()> {
    let job = job::Job::load(path)?;
    deck::load_all(job.seats.iter().flat_map(|s| s.decks.iter()), |p| {
        job.deck_file(p)
    })?;
    println!(
        "{}: {} deals of {} on {}, {} in parallel{}",
        job.tag,
        job.deals,
        job.format,
        job.gateway,
        job.parallel,
        if job.mirror { ", mirrored" } else { "" }
    );
    for deal in schedule::all(&job) {
        for table in deal {
            let seats: Vec<String> = table
                .seats
                .iter()
                .map(|s| format!("{}:{} [{}]", s.seat, s.pilot, s.deck))
                .collect();
            println!(
                "deal {} table {}: {}",
                table.deal,
                table.table,
                seats.join("  ")
            );
        }
    }
    Ok(())
}

fn play(job: &job::Job, session: session::Session, out: &std::path::Path) -> Result<()> {
    let gateway = api::Gateway::new(&job.gateway, session);
    let outcome = run::run(job, &gateway, out)?;
    let summary = summary::summarize(
        &job.tag,
        &outcome.results,
        job.mirror && job.seats.len() == 2,
    );
    print!("{}", summary.text());
    let mut name = out.as_os_str().to_owned();
    name.push(".summary.json");
    let path = PathBuf::from(name);
    let json = serde_json::to_string_pretty(&summary).context("writing the summary")?;
    std::fs::write(&path, json + "\n").with_context(|| format!("writing {}", path.display()))?;
    outcome.error.map_or(Ok(()), Err)
}
