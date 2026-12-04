//! Verify and compare matched model evaluation jobs.
use anyhow::Result;
use baylee_train_ops::evaluation::{atomic_json, compare, outcome_neutral_options, read_verified};
use clap::Parser;
use std::path::PathBuf;
#[derive(Parser)]
#[command(about = "Compare policies on identical deals against fixed opponents")]
struct Args {
    candidate: PathBuf,
    reference: PathBuf,
    #[arg(long)]
    candidate_job: PathBuf,
    #[arg(long)]
    reference_job: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long)]
    allow_thinking_difference: bool,
    #[arg(long, default_value_t = 20000)]
    resamples: usize,
}
fn main() -> Result<()> {
    let a = Args::parse();
    let (c, cp, ch) = read_verified(&a.candidate, &a.candidate_job)?;
    let (r, rp, rh) = read_verified(&a.reference, &a.reference_job)?;
    let mut report = compare(&c, &r, &cp, &rp, a.resamples, a.allow_thinking_difference)?;
    report["evaluation_sha256"] = serde_json::json!({"candidate":ch,"reference":rh});
    // A trace block pairs with an untraced anchor: the report says which side wrote what.
    let candidate = outcome_neutral_options(&a.candidate_job)?;
    let reference = outcome_neutral_options(&a.reference_job)?;
    if candidate != serde_json::json!({}) || reference != serde_json::json!({}) {
        report["outcome_neutral_options"] = serde_json::json!({
            "candidate": candidate, "reference": reference,
            "allowed": "--decision-trace and --record-out only write the trace and records beside \
                the evaluation; they change no outcome and are not compared, so they may differ"});
    }
    atomic_json(&a.out, &report)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
