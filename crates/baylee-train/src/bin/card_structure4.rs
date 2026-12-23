//! Export the public typed rules independently of recorded matches, or check
//! whether this build's catalog is a superset of the one a model was
//! exported with (`docs/trained-ai.md` §"Card catalog compatibility"), or
//! write what each face is, costs and does, the targets of the card stage
//! (`cardstructure::labels`).

// Looks cards up, so this program holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;
use baylee_train::cardstructure::{catalog, compat, digest, labels};
use clap::Parser;
use std::{fs, path::PathBuf};

#[derive(Parser)]
struct Args {
    /// Write this build's catalog here.
    #[arg(long, required_unless_present_any = ["check_model", "labels"])]
    out: Option<PathBuf>,
    /// Compare a model's `card_structure.json` (or the model directory
    /// holding it) with this build's catalog, print the comparison, and fail
    /// unless every rule the model knows is unchanged (the strict superset;
    /// what drift would withdraw is printed either way).
    #[arg(long, conflicts_with_all = ["out", "labels"])]
    check_model: Option<PathBuf>,
    /// Include current root and owner counts per new operator in the comparison.
    #[arg(long, requires = "check_model")]
    operator_coverage: bool,
    /// Measure new operators separately in training and validation face roots.
    #[arg(long, requires = "check_model")]
    card_stage_labels: Option<PathBuf>,
    /// Hold out cards whose index is divisible by this number (default 10).
    #[arg(long, requires = "card_stage_labels")]
    holdout_every: Option<u32>,
    /// With `--check-model`: write the name of every card this build has
    /// that the model does not read as it was trained, one a line, sorted:
    /// those drift withdraws and those appended since the export
    /// (`compat::Unread`). A deck for the model without them reads all its
    /// own cards as in training. Written, it is the answer: the program then
    /// succeeds whether or not the strict superset holds.
    #[arg(long, requires = "check_model")]
    unread_cards: Option<PathBuf>,
    /// Write the card-stage targets of this build's catalog here, keyed by
    /// its `c/<card>/<face>` roots and bound to its digest.
    #[arg(long, conflicts_with = "out")]
    labels: Option<PathBuf>,
    /// Read every card as rules revision N plays it
    /// (`baylee_train::card_revision`): the catalog of records that played at
    /// N, whose cards a later fix changed read as they were before it.
    /// Unset, the current definitions.
    #[arg(long)]
    rules_revision: Option<u16>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    if let Some(revision) = args.rules_revision {
        baylee_train::card_revision::read_at(revision)?;
    }
    let cards = baylee_cards::all()
        .map(|c| c.index.get())
        .collect::<Vec<_>>();
    if let Some(out) = &args.labels {
        anyhow::ensure!(!out.exists(), "output already exists");
        let mut forest = catalog(&cards)?;
        let labels = labels::labels(&mut forest, &cards)?;
        fs::write(out, serde_json::to_vec(&labels)?)?;
        println!(
            "faces={} subtypes={} ability_kinds={} effects={} catalog_sha256={}",
            labels.faces.len(),
            labels.subtypes.len(),
            labels.ability_kinds.len(),
            labels.effects.len(),
            labels.catalog_sha256
        );
        return Ok(());
    }
    if let Some(out) = &args.out {
        anyhow::ensure!(!out.exists(), "output already exists");
        let forest = catalog(&cards)?;
        fs::write(out, serde_json::to_vec(&forest)?)?;
        println!(
            "cards={} nodes={} roots={} sha256={}",
            cards.len(),
            forest.nodes.len(),
            forest.roots.len(),
            digest(&forest)?
        );
        return Ok(());
    }
    let path = args.check_model.expect("clap requires one mode");
    let compared = compat::compare(&path)?;
    let compat::Compared {
        model,
        compiled,
        report,
    } = &compared;
    let mut comparison = serde_json::json!({
        "model_structure_sha256": digest(model)?,
        "catalog_sha256": digest(compiled)?,
        "model_dsl_source_sha256": model.dsl_source_sha256,
        "catalog_dsl_source_sha256": compiled.dsl_source_sha256,
        "model_roots": report.model_roots,
        "catalog_roots": report.catalog_roots,
        "new_roots": report.new_roots.len(),
        "new_tags": report.new_tags,
        "appended": compat::appended(report, model).len(),
        "withdrawn_under_drift": compat::withdrawn(report, model)
            .iter()
            .map(|owner| format!("{owner} {}", compat::owner_name(owner).unwrap_or_default()))
            .collect::<Vec<_>>(),
        "changed": report.changed,
        "missing": report.missing,
        "superset": report.holds(),
    });
    if args.operator_coverage {
        comparison["operator_coverage"] = serde_json::to_value(compared.operator_coverage())?;
    }
    if let Some(path) = &args.card_stage_labels {
        comparison["card_stage_coverage"] = serde_json::to_value(
            compared.card_stage_coverage(&fs::read(path)?, args.holdout_every.unwrap_or(10))?,
        )?;
    }
    println!("{}", serde_json::to_string_pretty(&comparison)?);
    if let Some(out) = &args.unread_cards {
        let unread = compat::Unread::of(&compared);
        let mut text = unread.names().join("\n");
        text.push('\n');
        fs::write(out, text)?;
        eprintln!(
            "{} cards the model does not read as trained ({} withdrawn, {} appended): {}",
            unread.names().len(),
            unread.withdrawn.len(),
            unread.appended.len(),
            out.display()
        );
        return Ok(());
    }
    anyhow::ensure!(
        report.holds(),
        "{} rules the model knows changed and {} are gone",
        report.changed.len(),
        report.missing.len()
    );
    Ok(())
}
