//! Offline Baylee AI deck building. Nothing here writes into a ranked shelf.
mod design;
mod matches;
mod recent;
mod series;
mod synergy;
#[cfg(test)]
mod tests;

use anyhow::{Context as _, Result, ensure};
use baylee_account::ranked::Format;
use baylee_cards::deckgen::Pool;
use baylee_cards_pool as _;
use baylee_seat::deckbuild::{
    check::{Checker, Rows},
    exclude, facts, file,
};
use clap::Parser;
use design::plan::Plan;
use design::{Designer, List};
use recent::Feedback;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
enum ProbeMode {
    Summary,
    Trace,
    /// Also reconstruct every accepted neural input through Encoder 11 conversion.
    Replay,
}

impl ProbeMode {
    fn writes_trace(self) -> bool {
        matches!(self, Self::Trace | Self::Replay)
    }
}

/// Learn affinities, build or refine a legal deck and optionally play both versions.
#[derive(Parser)]
struct Args {
    /// Host snapshot from baylee-seat deck facts.
    #[arg(long)]
    facts: PathBuf,
    /// New research directory. Never use the ranked runner's version paths.
    #[arg(long)]
    out: PathBuf,
    /// standard, highlander or commander.
    #[arg(long)]
    format: String,
    /// Train/validation manifest with repository-relative deck paths.
    #[arg(long, default_value = "data/decks/manifest.v4.json")]
    manifest: PathBuf,
    /// Pilot-specific exclusion list, one name per line.
    #[arg(long)]
    exclude: Option<PathBuf>,
    /// Refine this list instead of drafting from the pool.
    #[arg(long, conflicts_with = "shelf")]
    base: Option<PathBuf>,
    /// Refine the latest version on this read-only ranked shelf using its recent results.
    #[arg(long)]
    shelf: Option<PathBuf>,
    /// Explore the next single swap from a completed trial without repeating earlier proposals.
    #[arg(long, conflicts_with_all = ["shelf","base","reference"])]
    next: Option<PathBuf>,
    /// Compare a fresh build to this independent existing deck instead of its own draft.
    #[arg(long, conflicts_with_all = ["shelf","base"])]
    reference: Option<PathBuf>,
    /// Number of legal scaffolds to seek for a new deck.
    #[arg(long, default_value_t = 4, value_parser = clap::value_parser!(u32).range(1..=64))]
    drafts: u32,
    /// Maximum number of one-for-one swaps.
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..=3))]
    swaps: u32,
    /// Also test a random legal alternative for the same single cut at the proposed mana value.
    #[arg(long, conflicts_with = "reference")]
    control: bool,
    /// Seed for deck construction and the first table.
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// Four games per table, or six with --control. Zero only proposes a list.
    #[arg(long, default_value_t = 0)]
    tables: u32,
    /// Extra independent tables on new opponent decks, only if the first comparison passes.
    #[arg(long, default_value_t = 0)]
    confirm_tables: u32,
    /// Optional fixed opponent list, repeat for rotation. Otherwise generate opponents.
    #[arg(long)]
    opponent: Vec<PathBuf>,
    /// Frozen ONNX pilot. Omit for a smoke test with a house proxy.
    #[arg(long)]
    model: Option<PathBuf>,
    /// Explicitly allow a mismatched model catalog under the evaluator's drift policy.
    #[arg(long, requires = "model")]
    catalog_drift: bool,
    /// Measure own-deck features in the pilot's view without changing its choices.
    #[arg(long, value_enum, num_args=0..=1, require_equals=true, default_missing_value="summary")]
    plan_probe: Option<ProbeMode>,
}

fn load(path: &Path, format: Format) -> Result<Rows> {
    file::load(path, format).map_err(anyhow::Error::msg)
}

fn save(dir: &Path, file_name: &str, design: &Designer<'_>, list: &List) -> Result<Rows> {
    let rows = list.rows();
    let path = dir.join(file_name);
    let text = file::text(&rows, design.format).map_err(anyhow::Error::msg)?;
    fs::write(&path, text)?;
    let back = load(&path, design.format)?;
    ensure!(
        design.checked(&back)?.hash() == list.hash(),
        "deck round trip changed its cards"
    );
    Ok(back)
}

fn initial(
    a: &Args,
    d: &Designer<'_>,
    series: &mut series::Series,
) -> Result<(List, Feedback, Vec<Value>)> {
    if let Some(path) = &a.next {
        let (list, recent) = series.resume(path, d)?;
        Ok((list, recent, Vec::new()))
    } else if let Some(path) = &a.shelf {
        let (rows, recent) = recent::load(path, d.format)?;
        Ok((d.checked(&rows)?, recent, Vec::new()))
    } else if let Some(path) = &a.base {
        Ok((
            d.checked(&load(path, d.format)?)?,
            Feedback::default(),
            Vec::new(),
        ))
    } else {
        let (list, drafts) = d.build(a.seed, a.drafts)?;
        Ok((list, Feedback::default(), drafts))
    }
}

fn opponents(a: &Args, d: &Designer<'_>, confirm: bool) -> Result<Vec<Rows>> {
    let lists = if confirm || a.opponent.is_empty() {
        let salt = if confirm {
            0x93ab_2381_901c_ebfa
        } else {
            0x7d25_7a23_f7b4_9910
        };
        let mut rng = baylee_cards::deckgen::Rng::new(a.seed ^ salt);
        let tables = if confirm { a.confirm_tables } else { a.tables };
        (0..tables.min(4))
            .map(|i| d.draft(rng.next(), 1, i as usize).map(|p| p.0))
            .collect::<Result<Vec<_>>>()?
    } else {
        ensure!(
            a.opponent.len() <= a.tables as usize,
            "give every opponent a table"
        );
        a.opponent
            .iter()
            .map(|p| d.checked(&load(p, d.format)?))
            .collect::<Result<Vec<_>>>()?
    };
    let prefix = if confirm { "confirmation" } else { "opponent" };
    lists
        .iter()
        .enumerate()
        .map(|(i, l)| save(&a.out, &format!("{prefix}-{i}.txt"), d, l))
        .collect()
}

fn validate(a: &Args) -> Result<Format> {
    ensure!(
        !a.plan_probe.is_some_and(ProbeMode::writes_trace)
            || (a.model.is_some() && a.confirm_tables == 0),
        "tracing requires a neural pilot and a separate diagnostic run"
    );
    ensure!(!a.out.try_exists()?, "choose a new research directory");
    ensure!(!a.control || a.swaps == 1, "--control requires --swaps 1");
    ensure!(
        a.next.is_none() || a.swaps == 1,
        "--next requires --swaps 1"
    );
    ensure!(
        a.tables > 0 || (a.model.is_none() && a.opponent.is_empty() && a.reference.is_none()),
        "pass --tables to play games"
    );
    ensure!(
        a.confirm_tables == 0 || a.model.is_some(),
        "confirmation requires a trained model"
    );
    a.format
        .parse::<Format>()
        .map_err(|_| anyhow::anyhow!("unknown format"))
}

fn should_compare(a: &Args, unchanged: bool) -> Result<bool> {
    let play = a.tables > 0 && !unchanged;
    ensure!(
        play || !a.plan_probe.is_some_and(ProbeMode::writes_trace),
        "no distinct decks to trace, see proposal.json"
    );
    Ok(play)
}

fn run(a: &Args) -> Result<Value> {
    let format = validate(a)?;
    let facts = facts::load(&a.facts).map_err(anyhow::Error::msg)?;
    let exclusion = a
        .exclude
        .as_deref()
        .map(exclude::load)
        .transpose()
        .map_err(anyhow::Error::msg)?;
    let mut checker = Checker::new(&facts);
    if let Some(ex) = &exclusion {
        checker = checker.excluding(&ex.cards);
    }
    let now = facts::now_utc();
    let model = synergy::train(&a.manifest)?;
    let available = baylee_cards::all()
        .map(|def| def.index)
        .filter(|id| checker.playable(format, *id, &now));
    let pool = Pool::from_cards(available, &std::collections::BTreeSet::new());
    let cards = pool.entries.iter().map(|e| (e.card, &e.profile)).collect();
    let d = Designer {
        checker: &checker,
        format,
        now: &now,
        model: &model,
        pool: &pool,
        cards,
    };
    let mut series = series::Series::default();
    let (parent, feedback, drafts) = initial(a, &d, &mut series)?;
    let (child, changes) = d.improve(&parent, a.swaps, feedback.early_pressure(), &series)?;
    let alternative = if a.control && !changes.is_empty() {
        Some(d.control(&parent, &child, a.seed)?)
    } else {
        None
    };
    fs::create_dir(&a.out).context("creating a fresh research directory")?;
    let reference = a
        .reference
        .as_deref()
        .map(|p| d.checked(&load(p, format)?))
        .transpose()?;
    if reference.is_some() {
        save(&a.out, "draft.txt", &d, &parent)?;
    }
    let baseline = reference.as_ref().unwrap_or(&parent);
    let unchanged = baseline.hash() == child.hash();
    let base = save(&a.out, "base.txt", &d, baseline)?;
    let proposal = save(&a.out, "proposal.txt", &d, &child)?;
    let control = alternative
        .as_ref()
        .map(|(list, _)| save(&a.out, "control.txt", &d, list))
        .transpose()?;
    let plans = a.plan_probe.map(|mode| matches::Plans {
        trace: mode.writes_trace().then(|| (a.out.clone(), mode)),
        base: Plan::build(&d, baseline),
        challenger: Plan::build(&d, &child),
        control: alternative.as_ref().map(|(list, _)| Plan::build(&d, list)),
    });
    let mut report = json!({
        "schema":"deck_lab_v1","build":baylee_build::short(),"format":format.as_str(),
        "seed":a.seed,"facts_version":facts.version(),"facts_fetched":facts.fetched,"checked_at":now,
        "normalized_facts_sha256":baylee_train_ops::files::hex(&Sha256::digest(serde_json::to_vec(&facts)?)),
        "exclusion_sha256":exclusion.map(|e|e.sha256),"pool":pool.entries.len(),"learning":model.report(),
        "recent":feedback,"early_pressure":feedback.early_pressure(),"drafts":drafts,
        "series":series,
        "source":if a.next.is_some(){"next"}else if a.base.is_some(){"base"}else if a.shelf.is_some(){"shelf"}else{"build"},
        "base":d.describe(baseline),"proposal":d.describe(&child),"swaps":changes,
        "draft_hash":parent.hash(),"comparison_kind":if reference.is_some(){"new_build"}else{"edits"},
        "decision":if unchanged{"keep_no_change"}else{"untested"}
    });
    if let Some(p) = &plans {
        report["plan_probe"] = p.report();
    }
    if let Some((list, add)) = alternative {
        report["control"] =
            json!({"method":"same_cut_and_mana_value","add":add,"list":d.describe(&list)});
    }
    write_report(&a.out, "proposal.json", &report)?;
    if should_compare(a, unchanged)? {
        compare(
            a,
            &d,
            &base,
            &proposal,
            control.as_ref(),
            plans.as_ref(),
            &mut report,
        )?;
    }
    // This file is the only input to carry forward. An exploratory result
    // or a failed confirmation leaves the previous list in place.
    let selected = if report["decision"] == "confirmed_offline" {
        &child
    } else {
        baseline
    };
    save(&a.out, "selected.txt", &d, selected)?;
    report["selected_hash"] = json!(selected.hash());
    write_report(&a.out, "result.json", &report)?;
    Ok(report)
}

fn compare(
    a: &Args,
    d: &Designer<'_>,
    base: &Rows,
    proposal: &Rows,
    control: Option<&Rows>,
    plans: Option<&matches::Plans>,
    report: &mut Value,
) -> Result<()> {
    let opposing = opponents(a, d, false)?;
    let play = |foes: &[Rows], seed, tables| {
        matches::evaluate(
            base,
            proposal,
            control,
            foes,
            d.format,
            seed,
            tables,
            a.model.as_deref(),
            a.catalog_drift,
            plans,
        )
    };
    let result = play(&opposing, a.seed, a.tables)?;
    report["decision"] = json!(if result.favored() {
        "candidate_for_confirmation"
    } else {
        "keep_unconfirmed"
    });
    report["comparison"] = serde_json::to_value(&result)?;
    if result.favored() && a.confirm_tables > 0 {
        write_report(&a.out, "screen.json", report)?;
        let fresh = opponents(a, d, true)?;
        ensure!(
            fresh.iter().all(|r| !opposing
                .iter()
                .any(|old| r.main == old.main && r.commanders == old.commanders)),
            "confirmation opponent already seen"
        );
        let seed = a
            .seed
            .checked_add(u64::from(a.tables))
            .context("confirmation seed overflow")?;
        let second = play(&fresh, seed, a.confirm_tables)?;
        ensure!(
            result.same_pilot(&second),
            "the export or catalog changed during confirmation"
        );
        report["decision"] = json!(if second.favored() {
            "confirmed_offline"
        } else {
            "keep_unconfirmed"
        });
        report["confirmation"] = serde_json::to_value(second)?;
    }
    Ok(())
}

fn write_report(dir: &Path, name: &str, report: &Value) -> Result<()> {
    let path = dir.join(name);
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(report)?)?;
    fs::rename(tmp, path)?;
    Ok(())
}

fn main() -> Result<()> {
    let a = Args::parse();
    let report = run(&a)?;
    println!(
        "{}  {}  {}",
        a.out.display(),
        report["decision"],
        report["swaps"]
    );
    Ok(())
}
