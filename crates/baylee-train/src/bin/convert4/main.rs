//! Replays recorded games from one or more `selfplay` runs into Playernet v4
//! trajectory shards (`Step4`) + `meta.json` + `card_dsl.bin` +
//! `card_abilities.bin`.
//!
//! ```text
//! cargo run --release -p baylee-train --bin convert4 -- \
//!     --runs ~/baylee-data/runs/v4-pilot --out ~/baylee-data/datasets/v4-pilot
//! ```

// Looks cards up, so this program holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, BufWriter, Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use anyhow::{Context as _, bail};
use baylee_train::carddsl::{
    ABILITY_DSL_WIDTH, CARD_DSL_WIDTH, DSL_VERSION, MAX_ABILITIES, UNKNOWN_CARD,
    card_ability_table_at, card_back_summary_table_at, card_summary_table_at, token_summary_table,
};
use baylee_train::convert4::{ProducerEncoder, RolloutStepSidecar4, Step4, TeamHands};
use baylee_train::features4::{
    CoverageMatrix4, MAX_CANDIDATES, MAX_EDGES, MAX_ENTITIES, MAX_PAIRS, MAX_SEATS,
};
use baylee_train::features7::{
    CAND_FEAT_WIDTH7, ENTITY_FEAT_WIDTH7, GLOBAL_FEAT_WIDTH7, SEAT_FEAT_WIDTH7,
};
use baylee_train_ops::admission::ProbabilityContract;
use clap::Parser;
use flate2::Compression;
use flate2::read::GzDecoder;
use serde_json::{Value, json};

#[derive(Parser, Debug)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "Independent converter modes and observation inclusion are explicit CLI flags"
)]
#[command(about = "Converts selfplay runs into Playernet v4 trajectory shards")]
struct Args {
    /// Read every card as rules revision N plays it, for records that all
    /// played at N (`baylee_train::card_revision`): a fix written for a later
    /// revision is then read as the card was before it, as the records
    /// replay it. A record of another revision is refused by name. Unset,
    /// the current definitions, as before.
    #[arg(long)]
    rules_revision: Option<u16>,
    /// Explicit observation encoder. Archived conversion remains Encoder 7.
    #[arg(long, default_value_t = 7, value_parser = clap::value_parser!(u32).range(7..=11))]
    encoder_version: u32,
    /// Input selfplay run directories, comma-separated.
    #[arg(long, value_delimiter = ',')]
    runs: Vec<PathBuf>,
    /// Separate validation runs (for example games from held-out deck families).
    /// When supplied, every --runs game is training and every --val-runs game validation.
    #[arg(long, value_delimiter = ',')]
    val_runs: Vec<PathBuf>,
    /// The deck manifest whose train split a dataset may be played with
    /// (`manifest.v4.holdout2.json`): a game of `--runs` or `--val-runs` that
    /// seated a deck it puts in another split (test, val, holdout2), by key,
    /// cards or near, stops the conversion by name (`train_decks.rs`).
    #[arg(long)]
    train_manifest: PathBuf,
    /// Output dataset directory; must not exist yet.
    #[arg(long)]
    out: PathBuf,
    /// Worker threads (0 = available cores).
    #[arg(long, default_value_t = 0)]
    threads: usize,
    /// Reproducibly mix game scheduling across source runs (0 keeps input order).
    #[arg(long, default_value_t = 0)]
    schedule_seed: u64,
    /// Suggested frames per consumer package; games are never split.
    #[arg(
        long = "package-steps",
        alias = "shard-steps",
        default_value_t = 250_000
    )]
    shard_steps: usize,
    /// Validation fraction (`1 / val_every` games go to `val/`).
    #[arg(long, default_value_t = 10)]
    val_every: u64,
    /// Include passive observation frames when another seat acts.
    #[arg(long)]
    include_passive_obs: bool,
    /// On-policy runs: write here, outside the dataset, how many of the
    /// learner's own stochastic single choices the current collector's
    /// contract certifies and, for the rest, the first reason it does not
    /// (payment, casting, question kind, aliased menu), by question kind
    /// (`features4::probability_coverage`). A measurement: the dataset is
    /// unchanged.
    #[arg(long)]
    probability_coverage: Option<PathBuf>,
    /// On-policy runs: leave out, and record, every source game with fallback
    /// or refused answers, or that is capped or incomplete, instead of
    /// refusing the whole run. Each is listed in `rejected-games.json` and in
    /// `collection.json` (`excluded_games`), the counts are in `meta.json`.
    /// Without it one such game refuses the run.
    #[arg(long)]
    exclude_unclean_games: bool,
    /// On-policy runs: a game whose only blemish is runtime fallback answers
    /// (loop guard, unsupported choice) is kept. Those answers carry no
    /// log-probability and are not trained on; capped, refused, incomplete
    /// and undecided games stay unclean.
    #[arg(long)]
    keep_fallback_games: bool,
    /// On-policy runs: publish the collection although some games were
    /// rejected, as long as every rejection is an `unrepresented rule` (a
    /// card rule the encoder cannot read, so the game cannot be replayed
    /// faithfully) and they are at most this fraction of the games. Any other
    /// rejection still refuses the run. Default 0: none allowed.
    #[arg(long, default_value_t = 0.0)]
    on_policy_unrepresented_quota: f64,
    /// Build a separate BC-only dataset from verified shadow/*.jsonl advice.
    #[arg(long)]
    shadow_bc: bool,
    /// Verified executed external LLM labels only; all other policy weights zero.
    #[arg(long, conflicts_with = "shadow_bc")]
    llm_bc: bool,
    /// Publish only the complete history of this model's single seat per verified LLM game.
    #[arg(long, requires = "llm_bc")]
    llm_bc_focal_model: Option<String>,
    /// With `--llm-bc`: leave out the games a failed conversion of the same
    /// runs could not replay on this build (its `rejected-games.json`; every
    /// entry must be a replay-audit refusal). The dataset records them.
    #[arg(long, requires = "llm_bc")]
    llm_bc_skip_unreplayable: Option<PathBuf>,
    /// Build a BC-only dataset from exported live-server game records.
    #[arg(long, conflicts_with_all = ["shadow_bc", "llm_bc"])]
    live_bc: bool,
    /// With `--live-bc`: learn only from seats whose current declared mind is
    /// one of these models (`gpt-6-astra`, or `model@effort`; repeat the flag
    /// or comma-separate); every other seat weighs nothing.
    #[arg(long, requires = "live_bc", value_delimiter = ',')]
    live_bc_model: Vec<String>,
    /// With `--live-bc`: weight House seats, Baylee seats (declared no mind), persons and MCP
    /// seats too, each by its tier and outcome (`--outcome-weight`); off, only a person or a
    /// model of `--live-bc-model` weighs, at 1.
    #[arg(long, requires = "live_bc")]
    live_bc_tiers: bool,
    /// With `--live-bc-tiers`: the ladder `[tier.]outcome=weight,...` over the defaults
    /// `baylee.win=0.08,baylee.draw=0.04,baylee.loss=0.02,house.win=0.30,house.draw=0.20,
    /// house.loss=0.15,llm.win=3.0,llm.draw=1.5,llm.loss=1.0` (`llm` = model or person). `win=2`
    /// sets an outcome for every tier. Never 0.
    #[arg(long, requires = "live_bc_tiers", default_value = "")]
    outcome_weight: String,
    /// With `--live-bc-tiers`: factor of a game in which no seat was a model or a person.
    #[arg(long, requires = "live_bc_tiers", default_value_t = 0.25)]
    pure_ai_factor: f32,
    /// With `--live-bc-tiers`: `[format/]class=weight` (a trailing `*` in the class matches any
    /// suffix; 0 allowed), e.g. `highlander/llm:gpt-6.1-sol@*=0`. Repeatable.
    #[arg(long, requires = "live_bc_tiers")]
    class_weight: Vec<String>,
    /// BC-only self-imitation: keep only the net decisions of the seats a
    /// `train_ops group-weights` file lists, at their weights; games it does
    /// not list are skipped.
    #[arg(long, conflicts_with_all = ["shadow_bc", "llm_bc", "live_bc"])]
    game_weights: Option<PathBuf>,
    /// BC-only search distillation: the answers searched decisions played
    /// are the policy targets; every run must have been searched.
    #[arg(long, conflicts_with_all = ["shadow_bc", "llm_bc", "live_bc", "game_weights"])]
    search_targets: bool,
    /// Bundle distillation (`bundle_distillation_v1`): the tactical layer's
    /// answers that `eval4 --distill-labels` kept beside the games become the
    /// policy targets of the recorded seats' decisions; the net's own answer
    /// stays with each frame. Reads only runs that declare the contract, which
    /// every other conversion refuses.
    #[arg(long, conflicts_with_all = ["shadow_bc", "llm_bc", "live_bc", "game_weights", "search_targets"])]
    bundle_distill: bool,
    /// With `--bundle-distill`: writes here, beside the frames, every labelled
    /// priority frame's candidate classes (`coarse_class_v1`,
    /// `coarse_classes.rs`).
    #[arg(long, requires = "bundle_distill")]
    coarse_classes: Option<PathBuf>,
    /// With `--search-targets`: the policy weight of the net's own
    /// unsearched decisions (0 leaves them out).
    #[arg(long, requires = "search_targets", default_value_t = 0.0)]
    search_unsearched_weight: f32,
    /// With `--search-targets`: the policy weight of searched decisions whose
    /// chosen action kept the policy's own answer (default 1.0 keeps all
    /// searched decisions at full weight).
    #[arg(long, requires = "search_targets", default_value_t = 1.0)]
    search_unchanged_weight: f32,
    /// With `--search-targets`: replace each step's terminal game outcome
    /// with the dense next-turn value target (or next-turn value advantage
    /// mapped to `[0, 1]`) from the game's calibrated search events.
    #[arg(long, requires = "search_targets")]
    search_turn_value_target: bool,
    /// With `--search-targets`: which changed roots are set aside: `legacy`
    /// (every override with a mana tap as its answer, every pass over a play)
    /// or `no-pass` (only bare passes, bare mana taps and cancelled casts;
    /// a planned cast or activation is kept).
    #[arg(long, requires = "search_targets", value_enum, default_value_t = search_distill::RootClasses::Legacy)]
    search_target_classes: search_distill::RootClasses,
    /// With `--search-targets`: the policy weight of a kept changed root and
    /// of its followers.
    #[arg(long, requires = "search_targets", default_value_t = 1.0)]
    search_changed_weight: f32,
    /// With `--search-targets`: a factor on the weight of every follower step
    /// (a planned cast's taps and paid action, a target question); `0` leaves
    /// the roots the only weighted decisions. Default: followers inherit.
    #[arg(long, requires = "search_targets")]
    search_follower_weight: Option<f32>,
    /// With `--search-targets`: a changed root keeps its weight only if the
    /// search's paired improvement over the policy's answer is at least this
    /// many standard errors (z). Default: off.
    #[arg(long, requires = "search_targets")]
    search_min_z: Option<f64>,
    /// With `--search-targets`: convert only the games with at least one
    /// changed root that keeps its weight; the others are skipped, counted
    /// in the metadata, and not reported as rejected.
    #[arg(long, requires = "search_targets")]
    search_changed_games_only: bool,
    /// Search-advantage labels (`search_advantage_v1`): at each searched
    /// priority root of a recorded seat, the fork advantage of every answer the
    /// search tried, on the root's payable menu, beside the frames
    /// (`search-advantage/`) with each root's twin (`search-advantage-menus/`).
    /// Every frame keeps policy weight 0. Reads only searched runs whose decks
    /// `--train-manifest` puts in train.
    #[arg(
        long,
        conflicts_with_all = ["shadow_bc", "llm_bc", "live_bc", "game_weights", "search_targets", "bundle_distill"]
    )]
    search_advantage: bool,
    /// Converts only the first N games, in the runs' and their `games.jsonl`
    /// order, which is the order they ended in: a probe's subset, whose games
    /// are shorter than the run's, and no sample of it. Never on-policy.
    #[arg(long)]
    first_games: Option<usize>,
    /// With `--search-advantage`: a JSON receipt of how the converter was
    /// checked against the collection's own (the byte-identity check), kept in
    /// `meta.json`.
    #[arg(long, requires = "search_advantage")]
    search_advantage_receipt: Option<PathBuf>,
    /// With `--search-advantage`: each labelled root's afterstates
    /// (`search_afterstate_v1`): the position each searched candidate leads
    /// to, as the seat observes it, in the split `search-afterstate-frames` with the
    /// sidecar `search-afterstates/` (`baylee_train::convert4::afterstates`).
    /// Nothing else the conversion writes changes.
    #[arg(long, requires = "search_advantage")]
    search_afterstates: bool,
    /// Critic data: converts records of any producer (v10 PPO collections,
    /// eval4 measurement records, live records with `--live-bc`) into
    /// Encoder 11 frames that carry the game's outcome per seat and the answer
    /// each decision played (`single_idx`), and no policy: every decision
    /// weighs 0 and no behaviour probability, mixture or sampler mask is kept.
    /// Only the producer-encoder check is bypassed. Every record is still
    /// replayed against its hashes (the exact replay, or for a record of another
    /// build its public-table digests), and a record that fails is counted by
    /// source and reason, listed in `rejected-games.json` and `value-only.json`
    /// and named in a summary line, never skipped quietly. Needs
    /// `--include-passive-obs` and `--encoder-version 11`.
    #[arg(
        long,
        conflicts_with_all = ["shadow_bc", "llm_bc", "game_weights", "search_targets", "bundle_distill", "search_advantage"]
    )]
    value_only: bool,
    /// With `--value-only`: games seating a deck of these manifest splits pass
    /// the train-manifest guard (which refuses them otherwise), e.g. `test`
    /// for measurement records. Each ready marker then says every seat's split
    /// (`seated_splits`), so that the critic holds those decks out.
    #[arg(long, requires = "value_only", value_delimiter = ',')]
    admit_deck_splits: Vec<String>,
    /// With `--value-only`: a record whose replay audit diverges is not dropped; every
    /// frame before its first diverging input is kept (the prefix is held to its hashes
    /// exactly), none after. The value target stays the recorded outcome per seat (its `end`
    /// line). Each such ready marker says `value_prefix` (`kept_decisions`,
    /// `total_decisions`, `reason`). A recorded draw is still rejected: its share needs the
    /// survivors the replay cannot reach.
    #[arg(long, requires = "value_only")]
    value_prefix_on_divergence: bool,
}

#[derive(Clone, Debug)]
struct GameRef {
    game_id: u32,
    /// Self-imitation weight per seat (`--game-weights`).
    seat_weights: Option<[f32; MAX_SEATS]>,
    /// Whether the learner explored with rule proposals (`eval4
    /// --explore-rules`): its decisions weigh nothing supervised.
    explored: bool,
    producer_encoder: Option<ProducerEncoder>,
    /// What the run's producer says about teammates' hands.
    team_hands: TeamHands,
    on_policy: Option<on_policy::GameBinding>,
    shard_path: PathBuf,
    offset: u64,
    len: u64,
    sidecar: Option<Vec<RolloutStepSidecar4>>,
    search_events: Option<search_distill::GameSearchEvents>,
    /// `--bundle-distill`: the game's labels.
    distill: Option<bundle_distill::GameLabels>,
    /// `--search-advantage`: the game's roots.
    #[cfg(feature = "onnx")]
    search_roots: Option<search_advantage::GameRoots>,
    validation: bool,
    shadow: Option<shadow::Source>,
    llm: Option<llm::Source>,
    llm_focal_seat: Option<u8>,
    /// The deck keys the game's row gives its seats, if any.
    deck_keys: Vec<Option<String>>,
    /// Each seat's deck: the manifest deck the guard read it as, else the key its
    /// row or run gives it, else `None`; empty until the guard has run.
    seated_decks: Vec<Option<String>>,
    /// Each seat's manifest split (`--value-only` only; empty otherwise).
    seated_splits: Vec<Option<String>>,
    /// The run directory the game came from: the source of its account.
    source: String,
    /// What the game's source implies for a seat that declared no mind
    /// (`baylee_train::pilot`).
    pilot_fallback: baylee_train::pilot::Fallback,
}

fn read_member(path: &Path, offset: u64, len: u64) -> anyhow::Result<Vec<u8>> {
    let mut file = File::open(path).with_context(|| format!("opening {}", path.display()))?;
    file.seek(SeekFrom::Start(offset))?;
    let slice = file.take(len);
    let mut gz = GzDecoder::new(slice);
    let mut out = Vec::new();
    gz.read_to_end(&mut out)?;
    Ok(out)
}

fn journal_worker(path: &Path, game: &GameRef, status: &str) -> anyhow::Result<()> {
    let temporary = path.with_extension("partial");
    fs::write(
        &temporary,
        serde_json::to_vec(&json!({
            "status": status, "game_id": game.game_id, "shard": game.shard_path,
            "offset": game.offset, "len": game.len, "validation": game.validation,
        }))?,
    )?;
    fs::rename(temporary, path)?;
    Ok(())
}

#[cfg(feature = "onnx")]
mod afterstates;
mod boundary;
mod bundle_distill;
mod coarse_classes;
mod exploration;
mod llm;
mod on_policy;
mod output;
mod policy_provenance;
mod probes;
mod research;
#[cfg(feature = "onnx")]
mod search_advantage;
mod search_distill;
mod search_source;
mod self_imitation;
mod shadow;
#[cfg(feature = "onnx")]
mod sidecar;
mod train_decks;
mod unreplayable;
mod value_only;
use output::{GameWriter, publish_ready};

/// Why a record is refused under `--rules-revision`: it played at another
/// revision than the cards are read at (`baylee_train::card_revision`), so
/// the cards a fix changed would read as another game played them.
fn revision_refusal(record: &[u8]) -> Option<String> {
    let read = baylee_train::card_revision::revision()?;
    match baylee_gamehost::record::rules_revision(record) {
        Ok(played) if played == read => None,
        Ok(played) => Some(format!(
            "rules revision {played} differs from --rules-revision {read}"
        )),
        Err(error) => Some(format!("rules revision unreadable: {error:?}")),
    }
}

#[allow(
    clippy::too_many_lines,
    clippy::collapsible_if,
    reason = "Conversion setup, workers and immutable output manifest"
)]
fn main() -> anyhow::Result<()> {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "research")
    {
        return research::run();
    }
    let args = Args::parse();
    if let Some(revision) = args.rules_revision {
        baylee_train::card_revision::read_at(revision)?;
    }
    #[cfg(not(feature = "onnx"))]
    if args.search_advantage || args.search_afterstates {
        bail!("--search-advantage and --search-afterstates require --features onnx");
    }
    if args.encoder_version == 9 && (args.shadow_bc || args.llm_bc) {
        bail!("Encoder9 shadow and LLM labels are not supported");
    }
    if args.llm_bc && !args.include_passive_obs {
        bail!("--llm-bc requires --include-passive-obs");
    }
    if args.shadow_bc && !args.include_passive_obs {
        bail!("--shadow-bc requires --include-passive-obs for complete recurrent history");
    }
    if args.game_weights.is_some() && (!args.include_passive_obs || !args.val_runs.is_empty()) {
        bail!("--game-weights requires --include-passive-obs and weighs --runs only");
    }
    if args.bundle_distill && !args.include_passive_obs {
        bail!("--bundle-distill requires --include-passive-obs for complete recurrent history");
    }
    if args.search_targets && (!args.include_passive_obs || !args.val_runs.is_empty()) {
        bail!("--search-targets requires --include-passive-obs and distills --runs only");
    }
    if args.search_advantage && !args.include_passive_obs {
        bail!("--search-advantage requires --include-passive-obs for complete recurrent history");
    }
    if args.search_afterstates && args.encoder_version != 10 {
        bail!("--search-afterstates encodes as encoder 10 (--encoder-version 10)");
    }
    if args.value_only && !args.include_passive_obs {
        bail!("--value-only requires --include-passive-obs for complete recurrent history");
    }
    if args.value_only && args.encoder_version != 11 {
        bail!("--value-only writes Encoder 11 data (--encoder-version 11)");
    }
    if args.out.exists() {
        bail!("{} already exists", args.out.display());
    }
    // Every game of a critic's conversion is counted: kept, or rejected by reason.
    let value_tally = Arc::new(Mutex::new(value_only::Tally::default()));
    let game_weights = args
        .game_weights
        .as_deref()
        .map(|path| self_imitation::Weights::load(path, &args.runs))
        .transpose()?;
    let mut excluded_games = Vec::<Value>::new();
    let mut unreplayable = args
        .llm_bc_skip_unreplayable
        .as_deref()
        .map(unreplayable::Skip::load)
        .transpose()?;
    let mut search_targets = args
        .search_targets
        .then(|| {
            search_distill::Targets::with_options(
                args.search_unsearched_weight,
                args.search_unchanged_weight,
                args.search_turn_value_target,
            )
            .and_then(|targets| {
                targets.with_roots(search_distill::RootOptions {
                    classes: args.search_target_classes,
                    changed_weight: args.search_changed_weight,
                    follower_weight: args.search_follower_weight,
                    min_z: args.search_min_z,
                    changed_games_only: args.search_changed_games_only,
                })
            })
        })
        .transpose()?;
    // Bundle distillation also checks every deck each run can seat (its
    // run.json pool) against the same manifest, before any game is read.
    let mut distill_runs = if args.bundle_distill {
        Some(bundle_distill::Runs::new(bundle_distill::TrainDecks::load(
            &args.train_manifest,
        )?))
    } else {
        None
    };
    // Search-advantage labels check every deck each run can seat against the
    // same manifest, as bundle distillation does.
    #[cfg(feature = "onnx")]
    let search_decks = args
        .search_advantage
        .then(|| bundle_distill::TrainDecks::load(&args.train_manifest))
        .transpose()?;
    #[cfg(feature = "onnx")]
    let mut search_sources = search_source::SearchSources::new(args.search_afterstates);
    // Read before any game converts: a receipt that cannot be read must not
    // cost the conversion.
    #[cfg(feature = "onnx")]
    let search_receipt = args
        .search_advantage_receipt
        .as_deref()
        .map(|path| -> anyhow::Result<Value> {
            let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
            Ok(json!({"path": path, "sha256": shadow::sha(&bytes),
                "receipt": serde_json::from_slice::<Value>(&bytes)?}))
        })
        .transpose()?;
    fs::create_dir_all(&args.out)?;

    let mut games: Vec<GameRef> = Vec::new();
    let mut policy_sources = Vec::new();
    let mut shadow_seen = BTreeSet::new();
    let mut llm_seen = BTreeSet::new();
    let mut house_refusals = llm::HouseRefusals::default();
    let mut explored_runs = Vec::new();
    let mut on_policy_contracts = BTreeSet::new();
    let mut vocab_set: BTreeSet<u32> = baylee_cards::all().map(|card| card.index.get()).collect();
    vocab_set.insert(UNKNOWN_CARD);

    let mut opened = 0;
    'runs: for run_dir in args.runs.iter().chain(&args.val_runs) {
        opened += 1;
        let run_json: Value = serde_json::from_slice(
            &fs::read(run_dir.join("run.json"))
                .with_context(|| format!("reading {}/run.json", run_dir.display()))?,
        )?;
        refuse_measurement(&run_json).with_context(|| run_dir.display().to_string())?;
        if let Some(runs) = &mut distill_runs {
            runs.admit(run_dir, &run_json)?;
        } else {
            admit_run(run_dir, &run_json)?;
        }
        #[cfg(feature = "onnx")]
        if let Some(decks) = &search_decks {
            let seated = decks.seated(run_dir, &run_json)?;
            search_sources
                .admit(run_dir, &run_json, seated.len())
                .with_context(|| run_dir.display().to_string())?;
        }
        // A critic reads a collection as the records it holds: no role binding,
        // no sealed collection, no refusal of the whole run for one game.
        let on_policy = if args.value_only {
            None
        } else {
            on_policy::RunBinding::load(run_dir, &run_json)?
                .map(|run| run.keeping_fallback_games(args.keep_fallback_games))
        };
        let run_exploration = exploration::run_contract(&run_json)?;
        anyhow::ensure!(
            !(args.value_only && run_exploration.is_some()),
            "{}: --value-only does not read exploration runs (rule proposals are actions taken)",
            run_dir.display()
        );
        if let Some(contract) = &run_exploration {
            exploration::refuse_supervised(&exploration::Modes {
                on_policy: on_policy.is_some(),
                shadow_bc: args.shadow_bc,
                llm_bc: args.llm_bc,
                live_bc: args.live_bc,
                self_imitation: args.game_weights.is_some(),
                search_targets: args.search_targets,
                bundle_distill: args.bundle_distill,
            })
            .with_context(|| format!("{}", run_dir.display()))?;
            explored_runs.push(contract.clone());
        }
        if let Some(binding) = &on_policy {
            // A dataset is of one action probability contract: collections
            // certified under two are converted apart, never together.
            on_policy_contracts.insert(binding.contract());
            anyhow::ensure!(
                on_policy_contracts.len() == 1,
                "on-policy collections under different action probability contracts ({}) cannot be converted together",
                on_policy_contracts
                    .iter()
                    .map(|contract| contract.name())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            anyhow::ensure!(
                args.first_games.is_none(),
                "an on-policy collection converts whole: no --first-games"
            );
            anyhow::ensure!(
                args.include_passive_obs
                    && args.val_every == 0
                    && args.val_runs.is_empty()
                    && !args.shadow_bc
                    && !args.llm_bc
                    && !args.live_bc,
                "on-policy collection requires complete unsplit passive histories and no BC relabelling"
            );
        }
        if !args.llm_bc
            && !args.live_bc
            && !args.value_only
            && run_json.get("model_identity").is_some()
        {
            anyhow::ensure!(
                run_json["model_identity"]["encoder_version"].as_u64()
                    == Some(u64::from(args.encoder_version)),
                "Neural producer/converter encoder mismatch; probabilities cannot migrate across encoders"
            );
        }
        if let Some(targets) = &mut search_targets {
            targets
                .admit(&run_json)
                .with_context(|| format!("{}", run_dir.display()))?;
        }
        policy_sources.push(run_json.clone());
        if let Some(decks) = run_json["decks"].as_array() {
            for d in decks {
                if let Some(cards) = d["cards"].as_array() {
                    for c in cards {
                        if let Some(cid) = c.as_u64() {
                            vocab_set.insert(cid as u32);
                        }
                    }
                }
            }
        }
        let games_file = File::open(run_dir.join("games.jsonl"))?;
        for line in BufReader::new(games_file).lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let v: Value = serde_json::from_str(&line)?;
            if args.exclude_unclean_games {
                if let Some(excluded_game) = on_policy
                    .as_ref()
                    .map(|run| run.exclusion(run_dir, &v))
                    .transpose()?
                    .flatten()
                {
                    eprintln!("[convert4] excluding unclean game: {excluded_game}");
                    excluded_games.push(excluded_game);
                    continue;
                }
            }
            let policy_game = on_policy.as_ref().map(|run| run.game(&v)).transpose()?;
            let kind = v["outcome"]["kind"].as_str().unwrap_or("");
            if !matches!(kind, "won" | "team_won" | "draw") {
                if args.value_only {
                    value_tally.lock().expect("value-only tally lock").rejected(
                        &run_dir.display().to_string(),
                        &format!("outcome {kind}"),
                        0,
                    );
                }
                continue;
            }
            let seat_weights = match &game_weights {
                Some(weights) => {
                    let record = v["record_sha256"]
                        .as_str()
                        .context("self-imitation needs record_sha256")?;
                    let Some(seats) = weights.seats(record) else {
                        continue;
                    };
                    anyhow::ensure!(
                        v.get("rollout_sidecar").is_some(),
                        "self-imitation needs the net's rollout sidecar"
                    );
                    Some(seats)
                }
                None => None,
            };
            anyhow::ensure!(
                search_targets.is_none() || v.get("rollout_sidecar").is_some(),
                "search distillation needs the rollout sidecar naming searched answers"
            );
            let shard_name = v["shard"]
                .as_str()
                .context("missing shard name in games.jsonl")?;
            let offset = v["offset"].as_u64().context("missing offset")?;
            let len = v["len"].as_u64().context("missing len")?;
            if let Some(skip) = &mut unreplayable {
                let shard = run_dir.join("records").join(shard_name).canonicalize()?;
                if skip.takes(&shard, offset, len) {
                    continue;
                }
            }
            let search_events = if let Some(targets) = &mut search_targets {
                let events = search_distill::GameSearchEvents::from_game(&v, targets.weighting());
                if !targets.note_game(&events) {
                    continue;
                }
                Some(events)
            } else {
                None
            };
            let seed = v["seed"].as_u64().unwrap_or(0);
            let sidecar: Option<Vec<RolloutStepSidecar4>> =
                match (&run_exploration, v.get("rollout_sidecar")) {
                    // An exploring game's records are read whole or not at all.
                    (Some(_), Some(sidecar)) => Some(
                        serde_json::from_value(sidecar.clone())
                            .context("an exploring game's sidecar")?,
                    ),
                    (Some(_), None) => bail!("an exploring game without its rollout sidecar"),
                    (None, sidecar) => {
                        sidecar.and_then(|sc| serde_json::from_value(sc.clone()).ok())
                    }
                };
            let llm = if args.llm_bc {
                anyhow::ensure!(
                    sidecar.is_none(),
                    "LLM BC must not fabricate neural rollout provenance"
                );
                let game = v["game"].as_str().context("LLM game key")?;
                let source = llm::Source::load(
                    run_dir,
                    game,
                    &run_dir.join("records").join(shard_name),
                    offset,
                    len,
                )?;
                anyhow::ensure!(
                    llm_seen.insert(source.record_sha().to_string()),
                    "Duplicate LLM record across source namespaces"
                );
                // The corpus rule: a game the house answered more than 5 % of
                // a seat's questions of is no teacher data.
                if !house_refusals.admits(run_dir, game, &source)? {
                    continue;
                }
                Some(source)
            } else {
                None
            };
            // An exploring game's coins, proposals and ln μ check against its
            // seeded stream and the run's ε; any other game carries none.
            let game_epsilon = if let Some(contract) = &run_exploration {
                let stream = serde_json::from_value(
                    v.get("exploration")
                        .cloned()
                        .context("an exploring game without its mixture stream")?,
                )?;
                exploration::verify_game(sidecar.as_deref().unwrap_or_default(), &stream, contract)
                    .with_context(|| format!("{} game {}", run_dir.display(), v["game"]))?;
                Some(contract.epsilon)
            } else {
                exploration::refuse_undeclared(&v, sidecar.as_deref())?;
                None
            };
            let policy_game = policy_game.map(|game| game.with_exploration(game_epsilon));
            let llm_focal_seat = match (&llm, &args.llm_bc_focal_model) {
                (Some(source), Some(model)) => Some(source.focal_seat(model)?),
                _ => None,
            };
            let game_id = (games.len() + 1) as u32;
            games.push(GameRef {
                llm_focal_seat,
                seat_weights,
                explored: game_epsilon.is_some(),
                on_policy: policy_game,
                producer_encoder: if matches!(args.encoder_version, 8..=11)
                    && sidecar.is_some()
                    && !args.value_only
                {
                    Some(ProducerEncoder::from_run(&run_json).map_err(anyhow::Error::msg)?)
                } else {
                    None
                },
                team_hands: TeamHands::from_run(&run_json),
                deck_keys: train_decks::row_keys(&v),
                seated_decks: Vec::new(),
                seated_splits: Vec::new(),
                source: run_dir.display().to_string(),
                pilot_fallback: if args.live_bc {
                    baylee_train::pilot::Fallback::Live
                } else {
                    baylee_train::pilot::Fallback::eval(&run_json, &v)
                },
                game_id,
                shard_path: if args.shadow_bc || args.llm_bc {
                    run_dir.join("records").join(shard_name).canonicalize()?
                } else {
                    run_dir.join("records").join(shard_name)
                },
                offset,
                len,
                shadow: if args.shadow_bc {
                    anyhow::ensure!(
                        sidecar.is_some(),
                        "Shadow BC requires original behavior sidecar"
                    );
                    let source = shadow::Source::load(
                        run_dir,
                        v["game"].as_str().context("Shadow game key")?,
                    )?;
                    anyhow::ensure!(
                        shadow_seen.insert(source.namespace_key()),
                        "Duplicate shadow source game"
                    );
                    Some(source)
                } else {
                    None
                },
                llm,
                sidecar,
                search_events,
                distill: if args.bundle_distill {
                    Some(
                        bundle_distill::GameLabels::from_game(&v)
                            .with_context(|| format!("{} {}", run_dir.display(), v["game"]))?,
                    )
                } else {
                    None
                },
                #[cfg(feature = "onnx")]
                search_roots: if args.search_advantage {
                    Some(
                        search_advantage::GameRoots::from_game(&v)
                            .with_context(|| format!("{} {}", run_dir.display(), v["game"]))?,
                    )
                } else {
                    None
                },
                validation: if args.val_runs.is_empty() {
                    args.val_every > 0 && seed.is_multiple_of(args.val_every)
                } else {
                    args.val_runs.contains(run_dir)
                },
            });
            // A probe's subset: the first games in the order they ended in.
            if args.first_games.is_some_and(|n| games.len() >= n) {
                break 'runs;
            }
        }
    }

    let (source_runs, validation_runs) = opened_runs(&args.runs, &args.val_runs, opened);
    if args.llm_bc {
        // Written before any game converts, so a conversion that fails later
        // still says which games the corpus rule left out.
        fs::write(
            args.out.join("llm-refused-house-share.json"),
            serde_json::to_vec_pretty(&house_refusals.metadata())?,
        )?;
        eprintln!(
            "[convert4] the corpus rule refused {} LLM games (house over {} % of a seat)",
            house_refusals.count(),
            baylee_train::convert4::llm_bc::house_share::MAX_HOUSE_SHARE_PERCENT
        );
    }
    if games.is_empty() {
        if args.value_only {
            for line in value_tally.lock().expect("value-only tally lock").lines() {
                eprintln!("{line}");
            }
        }
        bail!("no finished games found across {:?}", args.runs);
    }
    if args.schedule_seed != 0 {
        use sha2::{Digest as _, Sha256};
        games.sort_by_cached_key(|game| {
            let mut hash = Sha256::new();
            hash.update(args.schedule_seed.to_le_bytes());
            hash.update(game.game_id.to_le_bytes());
            <[u8; 32]>::from(hash.finalize())
        });
    }

    let threads = match args.threads {
        0 => std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get),
        n => n,
    };

    let structure = baylee_train::cardstructure::catalog(
        &baylee_cards::all()
            .map(|c| c.index.get())
            .collect::<Vec<_>>(),
    )?;
    let rule_roots = Arc::new(structure.roots.clone());
    // The proposer table an exploring dataset's frames index; empty otherwise.
    let proposers = Arc::new(if explored_runs.is_empty() {
        Vec::new()
    } else {
        exploration::proposer_table(&explored_runs)
    });
    let started = Instant::now();
    // No game of a training dataset seated a deck outside the train split.
    let train_guard = baylee_train::decksplit::TrainOnly::load(
        &args.train_manifest,
        &baylee_train::working::repo_root(),
    )?;
    let (seated, splits) =
        train_decks::check_admitting(&train_guard, &games, &args.admit_deck_splits)?;
    for ((game, decks), splits) in games.iter_mut().zip(seated).zip(splits) {
        game.seated_decks = decks;
        if args.value_only {
            game.seated_splits = splits;
        }
    }
    let is_on_policy = games.iter().any(|game| game.on_policy.is_some());
    anyhow::ensure!(
        !is_on_policy || games.iter().all(|game| game.on_policy.is_some()),
        "cannot mix certified on-policy and roleless sources"
    );
    let games_arc = Arc::new(games);
    let next_idx = Arc::new(AtomicUsize::new(0));
    let train_rows = Arc::new(Mutex::new(Vec::<(u32, String, u64)>::new()));
    let val_rows = Arc::new(Mutex::new(Vec::<(u32, String, u64)>::new()));
    let cov_total = Arc::new(Mutex::new(CoverageMatrix4::default()));
    let probability_coverage = Arc::new(Mutex::new(
        baylee_train::features4::probability_coverage::ProbabilityCoverage4::default(),
    ));
    let unencoded_total = Arc::new(AtomicUsize::new(0));
    let rejected = Arc::new(Mutex::new(Vec::<Value>::new()));
    let search_counts = Arc::new(Mutex::new(search_distill::Counts::default()));
    let search_misaligned = Arc::new(AtomicUsize::new(0));
    let converted = Arc::new(AtomicUsize::new(0));
    // `--live-bc`: the decision frames the policy loss reads, and their weights.
    let live_weight = Arc::new(Mutex::new((0_u64, 0.0_f64)));
    let ladder = baylee_train::convert4::pilot_weight::Ladder::parse(&args.outcome_weight)
        .map_err(anyhow::Error::msg)?;
    let class_weights =
        baylee_train::convert4::pilot_weight::ClassWeights::parse(&args.class_weight)
            .map_err(anyhow::Error::msg)?;
    anyhow::ensure!(
        args.pure_ai_factor.is_finite() && args.pure_ai_factor > 0.0,
        "--pure-ai-factor must be above 0"
    );
    let replay_checks = Arc::new(Mutex::new(std::collections::BTreeMap::<&str, u64>::new()));
    let worker_dir = args.out.join("workers");
    fs::create_dir_all(&worker_dir)?;

    let cards: Vec<u32> = vocab_set.into_iter().collect();

    // Write card_dsl.bin (front), card_dsl_back.bin (back), token_dsl.bin (tokens), and card_abilities.bin
    let read_at = baylee_train::card_revision::revision();
    let summary_table = card_summary_table_at(&cards, read_at);
    let back_summary_table = card_back_summary_table_at(&cards, read_at);
    let tok_table = token_summary_table();
    let ability_table = card_ability_table_at(&cards, read_at);
    write_f32_bin(&args.out.join("card_dsl.bin"), &summary_table)?;
    write_f32_bin(&args.out.join("card_dsl_back.bin"), &back_summary_table)?;
    write_f32_bin(&args.out.join("token_dsl.bin"), &tok_table)?;
    write_f32_bin(&args.out.join("card_abilities.bin"), &ability_table)?;

    let structure_sha256 = baylee_train::cardstructure::digest(&structure)?;
    fs::write(
        args.out.join("card_structure.json"),
        serde_json::to_vec(&structure)?,
    )?;

    // The one action probability contract every source was collected under,
    // where all are on-policy collections; none otherwise.
    let probability_contract = policy_sources
        .first()
        .and_then(|run| ProbabilityContract::of(&run["action_probability_contract"]))
        .filter(|contract| {
            policy_sources.iter().all(|run| {
                run["collection_contract"]["purpose"] == "on_policy_training"
                    && ProbabilityContract::of(&run["action_probability_contract"])
                        == Some(*contract)
            })
        });
    let mut meta = json!({
        "action_probability_contract": probability_contract.map_or(Value::Null, |contract| json!(contract.name())),
        "idle_pass_weighting_revision": baylee_train::convert4::IDLE_PASS_WEIGHTING_REVISION,
        "encoder_version": args.encoder_version,
        "ppo_eligible": policy_sources.iter().all(|r| r["collection_contract"]["purpose"] == "on_policy_training"),
        "policy_provenance_version": if policy_provenance::certified_dataset(&policy_sources) && policy_sources.iter().all(|r| r["model_identity"]["encoder_version"].as_u64() == Some(u64::from(args.encoder_version))) { json!(2) } else { Value::Null },
        "package_target_steps": args.shard_steps,
        "train_decks": train_guard.metadata(),
        "streaming_frames_per_worker": MAX_SEATS,
        "trajectory_version": if args.include_passive_obs { 2 } else { 1 },
        "sampling_version": 2,
        "dsl_version": DSL_VERSION,
        "structure_version": 1,
        "structure_sha256": structure_sha256,
        "card_dsl_width": CARD_DSL_WIDTH,
        "ability_dsl_width": ABILITY_DSL_WIDTH,
        "max_abilities": MAX_ABILITIES,
        "entity_feat_width": if args.encoder_version == 11 { baylee_train::features11::ENTITY_FEAT_WIDTH11 } else { ENTITY_FEAT_WIDTH7 },
        "seat_feat_width": SEAT_FEAT_WIDTH7,
        "global_feat_width": if args.encoder_version == 9 { baylee_train::features9::GLOBAL_FEAT_WIDTH9 } else { GLOBAL_FEAT_WIDTH7 },
        "cand_feat_width": if args.encoder_version == 11 { baylee_train::features11::CAND_FEAT_WIDTH11 } else { CAND_FEAT_WIDTH7 },
        "max_seats": MAX_SEATS,
        "max_entities": MAX_ENTITIES,
        "max_edges": MAX_EDGES,
        "max_candidates": MAX_CANDIDATES,
        "max_pairs": MAX_PAIRS,
        "cards": cards,
        "token_count": baylee_cards::tokens::ALL.len(),
        "games_requested": games_arc.len(),
        "games_converted": 0,
        "games_rejected": 0,
        "source_runs": source_runs,
        "validation_runs": validation_runs,
        "train_steps": 0,
        "val_steps": 0,
        "train_shards": [],
        "val_shards": [],
        "unencoded_decisions": 0,
        "coverage_matrix": CoverageMatrix4::default().counts,
        "elapsed_secs": 0.0,
    });
    if let Some(revision) = args.rules_revision {
        // Only a dataset read at a revision names it, so others' metadata
        // stays byte for byte.
        meta["rules_revision"] = json!(revision);
    }
    if let Some(n) = args.first_games {
        // Only a cut dataset names it, so that others' metadata stays; its
        // `source_runs` are the runs it opened.
        meta["first_games"] = json!(n);
    }
    if args.shadow_bc {
        meta["shadow_bc_version"] = json!(1);
        meta["shadow_bc_contract"] = json!("verified_view_only_teacher_v1");
        meta["shadow_bc_status"] = json!("in_progress");
        meta["ppo_eligible"] = json!(false);
        meta["policy_provenance_version"] = Value::Null;
        meta["shadow_bc_sources"] = json!(
            games_arc
                .iter()
                .filter_map(|game| game.shadow.as_ref().map(|source| source.metadata(
                    game.game_id,
                    &game.shard_path,
                    game.offset,
                    game.len
                )))
                .collect::<Vec<_>>()
        );
    }
    if args.llm_bc {
        anyhow::ensure!(!games_arc.is_empty(), "No completed LLM games selected");
        meta["llm_bc_version"] = json!(1);
        meta["llm_bc_contract"] = json!("verified_executed_llm_v1");
        meta["llm_bc_status"] = json!("in_progress");
        if let Some(model) = &args.llm_bc_focal_model {
            meta["llm_bc_focal_model"] = json!(model);
            meta["llm_bc_focal_seats"] = json!(
                games_arc
                    .iter()
                    .map(|game| json!({"game_id":game.game_id, "seat":game.llm_focal_seat}))
                    .collect::<Vec<_>>()
            );
        }
        meta["ppo_eligible"] = json!(false);
        meta["policy_provenance_version"] = Value::Null;
        meta["llm_bc_sources"] = json!(
            games_arc
                .iter()
                .filter_map(|g| g.llm.as_ref().map(|s| s.metadata(g.game_id)))
                .collect::<Vec<_>>()
        );
        if let Some(skip) = &unreplayable {
            // Before any game converts: a stale list stops the conversion.
            meta["llm_bc_skipped_unreplayable"] = skip.metadata()?;
        }
        meta["llm_bc_refused_house_share"] = house_refusals.metadata();
    }
    if args.live_bc {
        meta["live_bc_version"] = json!(1);
        if args.live_bc_tiers {
            meta["live_bc_tiers"] = json!({"ladder": ladder.to_json(), "pure_ai_factor": args.pure_ai_factor,
                "class_weights": class_weights.to_json()});
        }
        if !args.live_bc_model.is_empty() {
            meta["live_bc_model"] = json!(&args.live_bc_model);
        }
        meta["ppo_eligible"] = json!(false);
        meta["policy_provenance_version"] = Value::Null;
    }
    if let Some(weights) = &game_weights {
        meta["self_imitation"] = weights.metadata(games_arc.len());
        meta["ppo_eligible"] = json!(false);
    }
    let distill_counts = Arc::new(Mutex::new(bundle_distill::Counts::default()));
    // The JSON steps name the dataset's one contract.
    let distill_contract = distill_runs.as_ref().map_or(
        bundle_distill::DISTILL_CONTRACT,
        bundle_distill::Runs::contract,
    );
    let coarse_rows = Arc::new(Mutex::new(Vec::<coarse_classes::Row>::new()));
    let write_coarse = args.coarse_classes.is_some();
    // Runs that probed the layer's answers give the dataset its probe sidecar.
    let probe_rows = Arc::new(Mutex::new(Vec::<probes::Row>::new()));
    let write_probes = distill_runs
        .as_ref()
        .is_some_and(bundle_distill::Runs::probed);
    if let Some(runs) = &distill_runs {
        meta["bundle_distillation"] = runs.metadata(&bundle_distill::Counts::default());
        meta["bundle_distillation_status"] = json!("in_progress");
        meta["ppo_eligible"] = json!(false);
        meta["policy_provenance_version"] = Value::Null;
    }
    if let Some(targets) = &search_targets {
        meta["search_distillation"] = targets.metadata(games_arc.len());
        meta["ppo_eligible"] = json!(false);
    }
    if !proposers.is_empty() {
        // Exploration records: ln μ beside π for the learner, and no
        // supervised label in any frame.
        meta["behavior_mixture"] = exploration::metadata(&proposers);
        meta["supervised_eligible"] = json!(false);
    }
    // Search-advantage labels, gathered from every worker.
    #[cfg(feature = "onnx")]
    let search_labels = Arc::new(Mutex::new((
        Vec::<search_advantage::Row>::new(),
        search_advantage::Counts::default(),
        Vec::<String>::new(),
    )));
    // Search afterstates, gathered from every worker.
    #[cfg(feature = "onnx")]
    let after_labels = Arc::new(Mutex::new((
        Vec::<afterstates::AfterRow>::new(),
        afterstates::AfterCounts::default(),
        Vec::<String>::new(),
    )));
    #[cfg(feature = "onnx")]
    let with_afterstates = args.search_afterstates;
    #[cfg(feature = "onnx")]
    if args.search_advantage {
        meta["ppo_eligible"] = json!(false);
        meta["policy_provenance_version"] = Value::Null;
    }
    fs::write(
        args.out.join("dataset_header.json"),
        serde_json::to_vec_pretty(&meta)?,
    )?;
    fs::create_dir_all(args.out.join("ready"))?;

    let mut handles = Vec::new();
    for worker_id in 0..threads {
        let journal = worker_dir.join(format!("w{worker_id:02}.json"));
        let games_arc = games_arc.clone();
        let next_idx = next_idx.clone();
        let train_rows = train_rows.clone();
        let val_rows = val_rows.clone();
        let root = args.out.clone();
        let rule_roots = rule_roots.clone();
        let proposers = proposers.clone();
        let structure_sha256 = structure_sha256.clone();
        let cov_total = cov_total.clone();
        let probability_coverage = args
            .probability_coverage
            .is_some()
            .then(|| probability_coverage.clone());
        let unencoded_total = unencoded_total.clone();
        let rejected = rejected.clone();
        let search_counts = search_counts.clone();
        let search_misaligned = search_misaligned.clone();
        let converted = converted.clone();
        let live_weight = live_weight.clone();
        let replay_checks = replay_checks.clone();
        let distill_counts = distill_counts.clone();
        let coarse_rows = coarse_rows.clone();
        let probe_rows = probe_rows.clone();
        let include_passive = args.include_passive_obs;
        #[cfg(feature = "onnx")]
        let search_labels = search_labels.clone();
        #[cfg(feature = "onnx")]
        let after_labels = after_labels.clone();
        let live_bc = args.live_bc;
        let value_only = args.value_only;
        let value_prefix = args.value_prefix_on_divergence;
        let value_tally = value_tally.clone();
        let live_model = args.live_bc_model.clone();
        let live_tiers = args.live_bc_tiers;
        let ladder = ladder.clone();
        let class_weights = class_weights.clone();
        let pure_ai_factor = args.pure_ai_factor;
        let encoder_version = args.encoder_version;
        let search_weighting = search_targets
            .as_ref()
            .map(search_distill::Targets::weighting);

        handles.push(std::thread::spawn(move || -> anyhow::Result<()> {
            loop {
                let idx = next_idx.fetch_add(1, Ordering::Relaxed);
                let Some(gref) = games_arc.get(idx) else {
                    break;
                };
                // Persist the exact record member before replay: an abort or
                // memory deadline must still identify the in-flight game.
                journal_worker(&journal, gref, "replaying")?;
                let bytes = read_member(&gref.shard_path, gref.offset, gref.len)?;
                if let Some(reason) = revision_refusal(&bytes) {
                    eprintln!("[convert4] quarantining game {}: {reason}", gref.game_id);
                    rejected.lock().expect("rejection lock").push(json!({
                        "game_id": gref.game_id, "shard": gref.shard_path,
                        "offset": gref.offset, "len": gref.len, "reason": reason,
                    }));
                    journal_worker(&journal, gref, "rejected")?;
                    continue;
                }
                // Who played each seat, from the record's declared minds: for its ready marker.
                let pilots = match baylee_train::pilot::seated_pilots(&bytes, &gref.pilot_fallback) {
                    Ok(pilots) => pilots,
                    Err(e) => {
                        let reason = format!("pilot classes: {e}");
                        eprintln!("[convert4] quarantining game {}: {reason}", gref.game_id);
                        if value_only {
                            value_tally.lock().expect("value-only tally lock").rejected(&gref.source, &reason, baylee_train::convert4::decision_inputs(&bytes));
                        }
                        rejected.lock().expect("rejection lock").push(json!({
                            "game_id": gref.game_id, "shard": gref.shard_path, "source": gref.source,
                            "offset": gref.offset, "len": gref.len, "reason": reason,
                        }));
                        journal_worker(&journal, gref, "rejected")?;
                        continue;
                    }
                };
                if live_tiers
                    && let Some(reason) = baylee_train::convert4::pilot_weight::abnormal_end(&bytes)
                {
                    eprintln!("[convert4] dropping game {}: {reason}", gref.game_id);
                    rejected.lock().expect("rejection lock").push(json!({
                        "game_id": gref.game_id, "shard": gref.shard_path, "source": gref.source,
                        "offset": gref.offset, "len": gref.len, "reason": reason,
                        "dropped": "abnormal", "format": baylee_train::pilot::deal(&bytes).ok().map(|d| d["format"].clone()),
                        "decision_inputs": baylee_train::convert4::decision_inputs(&bytes),
                    }));
                    journal_worker(&journal, gref, "rejected")?;
                    continue;
                }
                let pilot_weights = baylee_train::convert4::pilot_weight::GameWeights::new(
                    &pilots,
                    baylee_train::pilot::deal(&bytes).ok().as_ref().and_then(|d| d["format"].as_str()).unwrap_or(""),
                    &ladder, &class_weights, pure_ai_factor);
                if let Some(binding)=&gref.on_policy {binding.verify(&bytes)?;}
                let mut writer = GameWriter::new(&root, gref.validation, gref.game_id, rule_roots.clone())?.with_proposers(proposers.clone());
                let mut frame_labels = gref.shadow.as_ref()
                    .map(|source| shadow::FrameLabels::new_with_encoder(&root,gref.game_id,source,encoder_version)).transpose()?;
                let mut llm_labels=gref.llm.as_ref().map(|source|llm::FrameLabels::new_with_encoder(&root,gref.game_id,source,encoder_version)).transpose()?;
                let mut distill_cursor = gref.distill.as_ref().map(bundle_distill::Cursor::new);
                let mut distill_steps = gref.distill.as_ref().map(|_| bundle_distill::JsonSteps::new(&root, gref.game_id, distill_contract)).transpose()?;
                let mut game_coarse = Vec::new();
                let mut game_probes = Vec::new();
                let mut search_cursor = search_weighting
                    .map(|weighting| weighting.cursor(gref.search_events.as_ref()));
                #[cfg(feature = "onnx")]
                let search_roots = gref.search_roots.as_ref().map(|roots| roots.roots(with_afterstates));
                #[cfg(not(feature = "onnx"))]
                let search_roots: Option<baylee_train::convert4::search_roots::Roots4> = None;
                #[cfg(feature = "onnx")]
                let mut search_game = gref.search_roots.as_ref()
                    .map(|roots| search_advantage::GameLabels::new(roots, &root, gref.game_id, rule_roots.clone(), &bytes, with_afterstates))
                    .transpose()?;
                let mut published_steps = 0;
                let mut game_live_weight = (0_u64, 0.0_f64);
                let emit = |mut step: Step4| {
                    #[cfg(feature = "onnx")]
                    if let Some(game) = &mut search_game { game.apply(&mut step)?; }
                    if gref.llm_focal_seat.is_some_and(|seat| seat != step.seat) {
                        return Ok(());
                    }
                    if let Some(seats) = &gref.seat_weights { self_imitation::apply(&mut step, seats); }
                    if gref.explored { exploration::apply(&mut step); }
                    if let Some(cursor) = &mut search_cursor { cursor.apply(&mut step); }
                    if let Some(cursor) = &mut distill_cursor { cursor.apply(&mut step)?; }
                    if let Some(steps) = &mut distill_steps { steps.push(&step)?; }
                    if write_coarse { game_coarse.extend(coarse_classes::Row::of(&step)); }
                    if write_probes { game_probes.extend(probes::Row::of(&step)); }
                    if let Some(labels) = &mut frame_labels { labels.push(&step)?; }
                    if let Some(labels)=&mut llm_labels {labels.push(&step)?;}
                    if live_tiers && step.is_decision && step.loss_weight > 0.0 {
                        step.loss_weight *= pilot_weights.factor(step.seat, step.outcome);
                    }
                    if live_bc && step.is_decision && step.loss_weight > 0.0 {
                        game_live_weight.0 += 1;
                        game_live_weight.1 += f64::from(step.loss_weight);
                    }
                    writer.push(&step).map_err(|e|e.to_string())?;
                    published_steps += 1;
                    Ok(())
                };
                // Every path shows teammates the hands the run's producer showed
                // them, and refuses a team game whose producer does not say.
                let result = if let Some(source)=&gref.llm {
                    source.verify(&bytes).and_then(|mut labels|baylee_train::convert4::stream_game4_with_encoder_and_producer(&bytes,gref.game_id,true,None,None,Some(&mut labels),false,encoder_version,None,gref.team_hands,emit))
                } else if let Some(source) = &gref.shadow {
                    source.verify(&bytes,&structure_sha256).and_then(|mut labels|
                        baylee_train::convert4::stream_game4_with_encoder_and_producer(&bytes,gref.game_id,true,
                            Some(gref.sidecar.as_deref().expect("checked behavior sidecar")),Some(&mut labels),None,false,encoder_version,None,gref.team_hands,emit))
                } else if live_bc {
                    baylee_train::convert4::stream_game4_asking(&bytes,gref.game_id,include_passive,None,None,None,true,encoder_version,None,gref.team_hands,
                        baylee_train::convert4::Asks4 { live_model: &live_model, live_tiers, value_only, value_prefix, ..Default::default() },emit)
                } else {
                    let asks = baylee_train::convert4::Asks4 { roots: search_roots.as_ref(), certified: gref.on_policy.is_some(),
                        contract: gref.on_policy.as_ref().map_or_else(ProbabilityContract::default, on_policy::GameBinding::contract),
                        probability_coverage: probability_coverage.as_deref().zip(gref.on_policy.as_ref().and_then(on_policy::GameBinding::learner_seat)), live_model: &[], live_tiers: false, value_only, value_prefix, probe: None };
                    baylee_train::convert4::stream_game4_asking(&bytes,gref.game_id,include_passive,gref.sidecar.as_deref(),None,None,false,encoder_version,gref.producer_encoder.as_ref(),gref.team_hands,asks,emit)
                };
                let extracted = match result {
                    Ok(ex) => {
                        if let Some(tally) = probability_coverage.as_deref()
                            && gref.on_policy.as_ref().and_then(on_policy::GameBinding::learner_seat).is_some()
                        {
                            tally.lock().expect("probability coverage lock").game();
                        }
                        ex
                    }
                    Err(e) => {
                        eprintln!("[convert4] quarantining game {}: {e}", gref.game_id);
                        if value_only {
                            value_tally.lock().expect("value-only tally lock").rejected(&gref.source, &e, baylee_train::convert4::decision_inputs(&bytes));
                        }
                        rejected.lock().expect("rejection lock").push(json!({
                            "game_id": gref.game_id, "shard": gref.shard_path, "source": gref.source,
                            "offset": gref.offset, "len": gref.len, "reason": e,
                        }));
                        journal_worker(&journal, gref, "rejected")?;
                        continue;
                    }
                };
                // The searched roots must have been answered one by one; a
                // game whose events do not align is rejected by name, and
                // the run publishes no dataset (below).
                let game_search_counts = match search_cursor.take().map(search_distill::GameCursor::finish).transpose() {
                    Ok(counts) => counts,
                    Err(e) => {
                        let reason = format!("{e:#}");
                        eprintln!("[convert4] quarantining game {}: {reason}", gref.game_id);
                        search_misaligned.fetch_add(1, Ordering::Relaxed);
                        rejected.lock().expect("rejection lock").push(json!({
                            "game_id": gref.game_id, "shard": gref.shard_path, "source": gref.source,
                            "offset": gref.offset, "len": gref.len, "reason": reason,
                        }));
                        journal_worker(&journal, gref, "rejected")?;
                        continue;
                    }
                };
                unencoded_total
                    .fetch_add(extracted.unencoded_decisions as usize, Ordering::Relaxed);
                {
                    let mut cov = cov_total.lock().expect("cov lock");
                    for pk in 0..extracted.coverage.counts.len() {
                        for sk in 0..cov.counts[pk].len() {
                            cov.counts[pk][sk] += extracted.coverage.counts[pk][sk];
                        }
                    }
                }
                if extracted.unencoded_decisions > 0 {
                    if value_only {
                        value_tally.lock().expect("value-only tally lock").rejected(&gref.source, "unencoded decisions", baylee_train::convert4::decision_inputs(&bytes));
                    }
                    rejected.lock().expect("rejection lock").push(json!({
                        "game_id": gref.game_id, "source": gref.source, "reason": "unencoded decisions", "count": extracted.unencoded_decisions,
                    }));
                    journal_worker(&journal, gref, "rejected")?;
                    continue;
                }
                if value_only && extracted.cut.is_some() && extracted.steps == 0 {
                    let reason = "cut before the first frame";
                    value_tally.lock().expect("value-only tally lock").rejected(&gref.source, reason, baylee_train::convert4::decision_inputs(&bytes));
                    rejected.lock().expect("rejection lock").push(json!({
                        "game_id": gref.game_id, "source": gref.source, "reason": reason,
                    }));
                    journal_worker(&journal, gref, "rejected")?;
                    continue;
                }
                if let Some(counts) = &game_search_counts {
                    search_counts.lock().expect("search count lock").add(counts);
                }
                if let Some(cursor) = &distill_cursor {
                    distill_counts.lock().expect("distillation count lock").add(&cursor.counts);
                }
                if let Some(steps) = distill_steps { steps.finish()?; }
                coarse_rows.lock().expect("coarse class lock").append(&mut game_coarse);
                probe_rows.lock().expect("probe lock").append(&mut game_probes);
                if let Some(labels) = frame_labels { labels.finish()?; }
                if let Some(labels)=llm_labels {labels.finish()?;}
                anyhow::ensure!(
                    gref.llm_focal_seat.is_none() || published_steps > 0,
                    "Verified replay published no focal seat frames"
                );
                let name = writer.finish()?;
                {
                    let mut total = live_weight.lock().expect("live weight lock");
                    total.0 += game_live_weight.0;
                    total.1 += game_live_weight.1;
                }
                let result = output::GameResult {
                    seat_outcomes: extracted.seat_outcomes.clone(),
                    deal: baylee_train::pilot::deal(&bytes).ok(),
                    value_prefix: extracted.cut.as_ref().map(|cut| json!({
                        "kept_decisions": cut.kept_decisions, "total_decisions": cut.total_decisions,
                        "reason": cut.reason})),
                };
                publish_ready(&root, gref, &name, published_steps, &structure_sha256, &pilots, &result)?;
                #[cfg(feature = "onnx")]
                if let Some(game) = search_game {
                    let (rows, counts, shard, after) = game.finish()?;
                    let mut labels = search_labels.lock().expect("search label lock");
                    labels.0.extend(rows);
                    labels.1.add(&counts);
                    labels.2.extend(shard);
                    if let Some((rows, counts, shard)) = after {
                        let mut after = after_labels.lock().expect("afterstate lock");
                        after.0.extend(rows);
                        after.1.add(&counts);
                        after.2.push(shard);
                    }
                }
                let rows = if gref.validation { &val_rows } else { &train_rows };
                rows.lock().expect("row lock").push((gref.game_id, name, published_steps));
                *replay_checks.lock().expect("replay check lock").entry(extracted.replay_check.name()).or_default() += 1;
                if value_only {
                    let mut tally = value_tally.lock().expect("value-only tally lock");
                    match &extracted.cut {
                        Some(cut) => tally.cut(&gref.source, extracted.replay_check.name(), cut.kept_decisions, cut.total_decisions),
                        None => tally.kept(&gref.source, extracted.replay_check.name(), baylee_train::convert4::decision_inputs(&bytes)),
                    }
                }
                journal_worker(&journal, gref, "complete")?;
                let complete = converted.fetch_add(1, Ordering::Relaxed) + 1;
                if complete.is_multiple_of(16) || complete == games_arc.len() {
                    eprintln!("[convert4] completed {complete}/{} games", games_arc.len());
                }
            }
            Ok(())
        }));
    }

    for h in handles {
        h.join().expect("worker panicked")?;
    }

    let finish_rows = |rows: &Mutex<Vec<(u32, String, u64)>>| {
        let mut rows = rows.lock().expect("rows lock");
        rows.sort_by_key(|row| row.0);
        (
            rows.iter().map(|row| row.2).sum::<u64>(),
            rows.iter().map(|row| row.1.clone()).collect::<Vec<_>>(),
        )
    };
    let (train_steps, train_shards) = finish_rows(&train_rows);
    let (val_steps, val_shards) = finish_rows(&val_rows);
    let cov = cov_total.lock().expect("cov lock").clone();
    if let Some(path) = &args.probability_coverage {
        let tally = probability_coverage
            .lock()
            .expect("probability coverage lock");
        fs::write(path, serde_json::to_vec_pretty(&tally.report())?)?;
    }
    let rejected = rejected.lock().expect("rejection lock");
    anyhow::ensure!(
        !args.exclude_unclean_games || is_on_policy,
        "--exclude-unclean-games applies to on-policy collections only"
    );
    // Explicit exclusions are listed beside the rejections, never instead of them.
    let listed: Vec<Value> = rejected.iter().chain(&excluded_games).cloned().collect();
    fs::write(
        args.out.join("rejected-games.json"),
        serde_json::to_vec_pretty(&listed)?,
    )?;
    // A critic's conversion counts the records from before a boundary like any
    // other rejection (by name, in its account) instead of stopping at them.
    if !args.value_only {
        boundary::refuse_records_before_it(&rejected)?;
    }

    if is_on_policy {
        let total = rejected.len() + games_arc.len();
        anyhow::ensure!(
            unrepresented_within_quota(&rejected, total, args.on_policy_unrepresented_quota),
            "on-policy conversion rejected games; no collection published"
        );
        if !rejected.is_empty() {
            meta["on_policy_rejected_unrepresented"] = json!({
                "count": rejected.len(), "of": total,
                "quota": args.on_policy_unrepresented_quota, "list": "rejected-games.json" });
        }
        meta["on_policy_collection_manifest"] = json!("collection.json");
        if args.exclude_unclean_games {
            meta["on_policy_excluded_games"] = json!({
                "flag": "exclude_unclean_games", "count": excluded_games.len(),
                "kept": games_arc.len(), "list": "rejected-games.json" });
        }
    }
    if args.shadow_bc {
        anyhow::ensure!(
            rejected.is_empty(),
            "Shadow BC conversion rejected games; no completed meta.json published"
        );
        meta["shadow_bc_status"] = json!("complete");
        let mut hashes = serde_json::Map::new();
        for game in games_arc.iter() {
            let name = format!("shadow-bc/game-{:06}.jsonl", game.game_id);
            hashes.insert(
                name.clone(),
                json!(shadow::sha(&fs::read(args.out.join(name))?)),
            );
        }
        meta["shadow_bc_label_sha256"] = Value::Object(hashes);
    }
    if args.value_only {
        let account = value_tally.lock().expect("value-only tally lock").report();
        fs::write(
            args.out.join("value-only.json"),
            serde_json::to_vec_pretty(&account)?,
        )?;
        meta["value_only"] = json!({"version": 1, "policy_weight": 0.0,
            "behavior_probabilities": false, "played_answer": "target.single_idx",
            "outcome": "per seat, as convert4 produces it",
            "producer_encoder_check": "bypassed",
            "replay_hash_check": "exact, else public-table digests (seen_across_builds)",
            "admitted_deck_splits": args.admit_deck_splits,
            "account": account, "account_file": "value-only.json"});
        meta["ppo_eligible"] = json!(false);
        meta["policy_provenance_version"] = Value::Null;
        meta["action_probability_contract"] = Value::Null;
    }
    meta["train_steps"] = json!(train_steps);
    meta["val_steps"] = json!(val_steps);
    meta["train_shards"] = json!(train_shards);
    meta["val_shards"] = json!(val_shards);
    meta["games_converted"] = json!(converted.load(Ordering::Relaxed));
    meta["games_rejected"] = json!(rejected.len());
    meta["replay_checks"] = json!(*replay_checks.lock().expect("replay check lock"));
    meta["unencoded_decisions"] = json!(unencoded_total.load(Ordering::Relaxed));
    meta["coverage_matrix"] = json!(cov.counts);
    if args.live_bc {
        let (decisions, sum) = *live_weight.lock().expect("live weight lock");
        meta["live_bc_weighted_decisions"] = json!(decisions);
        meta["live_bc_weight_sum"] = json!(sum);
        if args.live_bc_tiers {
            let dropped: Vec<Value> = rejected
                .iter()
                .filter(|r| r["dropped"] == "abnormal")
                .cloned()
                .collect();
            meta["live_bc_tiers"]["abnormal_games_dropped"] = json!(dropped.len());
            meta["live_bc_tiers"]["abnormal_decision_inputs_dropped"] = json!(
                dropped
                    .iter()
                    .filter_map(|r| r["decision_inputs"].as_u64())
                    .sum::<u64>()
            );
        }
    }
    if args.llm_bc {
        anyhow::ensure!(
            rejected.is_empty(),
            "LLM BC rejected games; no completed meta.json published"
        );
        llm::finish_metadata(&args.out, &mut meta)?;
    }
    if let Some(runs) = &distill_runs {
        anyhow::ensure!(
            rejected.is_empty(),
            "bundle distillation rejected games; no completed meta.json published"
        );
        meta["bundle_distillation"] =
            runs.metadata(&distill_counts.lock().expect("distillation count lock"));
        let mut hashes = serde_json::Map::new();
        for game in games_arc.iter() {
            let name = bundle_distill::steps_path(game.game_id);
            hashes.insert(
                name.clone(),
                json!(shadow::sha(&fs::read(args.out.join(name))?)),
            );
        }
        meta["bundle_distillation_steps_sha256"] = Value::Object(hashes);
        meta["bundle_distillation_status"] = json!("complete");
        if let Some(dir) = &args.coarse_classes {
            let rows = std::mem::take(&mut *coarse_rows.lock().expect("coarse class lock"));
            let source = json!({"runs": source_runs, "dataset": args.out,
                "steps_sha256": meta["bundle_distillation_steps_sha256"]});
            let header = coarse_classes::write(dir, rows, &source)?;
            meta["coarse_classes"] =
                json!({"dir": dir, "rows": header["rows"], "rule": header["rule"]});
        }
        if write_probes {
            let rows = std::mem::take(&mut *probe_rows.lock().expect("probe lock"));
            let dir = args.out.join("bundle-distill");
            let source = json!({"runs": source_runs, "val_runs": validation_runs, "dataset": args.out,
                "steps_sha256": meta["bundle_distillation_steps_sha256"]});
            let header = probes::write(&dir, rows, &source)?;
            meta["bundle_distillation"]["probe"] = json!({"dir": dir, "rows": header["rows"],
                "contract": header["contract"], "header": "probe.json",
                "index_sha256": header["index"]["sha256"]});
        }
    }
    #[cfg(feature = "onnx")]
    if args.search_advantage {
        anyhow::ensure!(
            rejected.is_empty(),
            "search-advantage conversion rejected games; no completed meta.json published"
        );
        let (rows, counts, mut shards) =
            std::mem::take(&mut *search_labels.lock().expect("search label lock"));
        shards.sort();
        let source = json!({"runs": search_sources.metadata(),
            "decks": search_decks.as_ref().map(bundle_distill::TrainDecks::describe),
            "converter_build": baylee_build::short(), "converter_check": search_receipt,
            "first_games": args.first_games});
        let sidecar =
            search_advantage::write(&args.out.join("search-advantage"), rows, &counts, &source)?;
        let header = &sidecar.header;
        meta["search_advantage"] = json!({
            "contract": header["contract"], "sidecar": "search-advantage/header.json",
            "files_sha256": sidecar.files_sha256,
            "twins": header["twins"], "counts": header["counts"], "source": source,
            "policy_weight": "0 on every frame: the search's answers are no policy targets",
        });
        meta[baylee_train_ops::search_advantage::MENUS_SHARDS_KEY] = json!(shards);
        if args.search_afterstates {
            let (rows, counts, mut shards) =
                std::mem::take(&mut *after_labels.lock().expect("afterstate lock"));
            shards.sort();
            let sidecar = afterstates::write(
                &args.out.join("search-afterstates"),
                rows,
                &counts,
                &json!({"converter_build": baylee_build::short(),
                    "search_advantage": "search-advantage/header.json"}),
            )?;
            let header = &sidecar.header;
            meta["search_afterstates"] = json!({
                "contract": header["contract"], "sidecar": "search-afterstates/header.json",
                "files_sha256": sidecar.files_sha256,
                "frames": header["frames"], "counts": header["counts"],
            });
            meta[afterstates::AFTER_SHARDS_KEY] = json!(shards);
        }
    }
    if let Some(targets) = &search_targets {
        let misaligned = search_misaligned.load(Ordering::Relaxed);
        anyhow::ensure!(
            misaligned == 0,
            "search distillation: {misaligned} games whose search events do not align with the replay (see rejected-games.json); no completed meta.json published"
        );
        meta["search_distillation"]["roots"] =
            targets.roots_metadata(&search_counts.lock().expect("search count lock"));
    }
    meta["elapsed_secs"] = json!(started.elapsed().as_secs_f64());
    fs::write(
        args.out.join("meta.json"),
        serde_json::to_vec_pretty(&meta)?,
    )?;

    if is_on_policy {
        // Games quarantined above (--on-policy-unrepresented-quota) have no
        // rows: the collection must not list them either.
        let quarantined: std::collections::BTreeSet<u64> = rejected
            .iter()
            .filter_map(|row| row["game_id"].as_u64())
            .collect();
        let bindings = games_arc
            .iter()
            .filter(|game| !quarantined.contains(&u64::from(game.game_id)))
            .map(|game| {
                (
                    game.game_id,
                    game.on_policy.as_ref().expect("checked role binding"),
                )
            })
            .collect::<Vec<_>>();
        on_policy::publish(&args.out, &meta, &bindings, &excluded_games)?;
    }

    eprintln!(
        "[convert4] converted {} games -> {} train steps + {} val steps ({} vocab cards, {} unencoded) in {:.1}s",
        converted.load(Ordering::Relaxed),
        train_steps,
        val_steps,
        cards.len(),
        unencoded_total.load(Ordering::Relaxed),
        started.elapsed().as_secs_f64()
    );
    if args.value_only {
        for line in value_tally.lock().expect("value-only tally lock").lines() {
            eprintln!("{line}");
        }
    }
    if args.llm_bc {
        eprintln!(
            "[convert4] LLM games refused by the corpus rule (house over {} % of a seat): {}",
            baylee_train::convert4::llm_bc::house_share::MAX_HOUSE_SHARE_PERCENT,
            house_refusals.count()
        );
    }
    Ok(())
}

/// The runs a conversion opened: all of `runs` and `val_runs`, or with
/// `--first-games` the ones it had opened when it had its games, the first
/// `opened` of both lists.
fn opened_runs<'a>(
    runs: &'a [PathBuf],
    val_runs: &'a [PathBuf],
    opened: usize,
) -> (&'a [PathBuf], &'a [PathBuf]) {
    let train = opened.min(runs.len());
    let val = opened.saturating_sub(runs.len()).min(val_runs.len());
    (&runs[..train], &val_runs[..val])
}

/// A run that measured something other than the policy it records makes no
/// dataset: `eval4 --memory-reset` forgot the net's memory, so no replay
/// reproduces what it read.
fn refuse_measurement(run: &Value) -> anyhow::Result<()> {
    anyhow::ensure!(
        run.get("memory_reset").is_none_or(Value::is_null),
        "a --memory-reset run is a measurement, never data"
    );
    Ok(())
}

fn write_f32_bin(path: &Path, data: &[f32]) -> anyhow::Result<()> {
    let mut f = BufWriter::new(File::create(path)?);
    for &v in data {
        f.write_all(&v.to_le_bytes())?;
    }
    f.flush()?;
    Ok(())
}

/// Refuses a run convert4 may not read: one keeping the tactical layer's
/// answers as the tactician's imitation labels (`tactician_imitation_v1`),
/// which teach the tactician and nothing else.
fn admit_run(run_dir: &Path, run_json: &Value) -> anyhow::Result<()> {
    baylee_train_ops::tactician_labels::refuse_imitation(run_json)
        .with_context(|| format!("convert4 refuses {}", run_dir.display()))
}

#[cfg(test)]
mod admission_tests {
    use super::*;

    /// A dataset cut by `--first-games` names the runs it opened and no other.
    #[test]
    fn the_runs_opened_are_the_first_of_both_lists() {
        let paths = |names: &[&str]| -> Vec<PathBuf> { names.iter().map(PathBuf::from).collect() };
        let (runs, val) = (paths(&["a", "b"]), paths(&["c"]));
        for (opened, train, validation) in [(3, 2, 1), (2, 2, 0), (1, 1, 0), (0, 0, 0)] {
            assert_eq!(
                opened_runs(&runs, &val, opened),
                (&runs[..train], &val[..validation]),
                "{opened}"
            );
        }
    }

    #[test]
    fn imitation_runs_are_refused_and_ordinary_runs_read() {
        let dir = Path::new("runs/r");
        let ordinary = serde_json::json!({"run": "eval4-rollout", "choice_guard": "off",
            "tactician": {"record_contract": "tactician_records_v1"}});
        admit_run(dir, &ordinary).unwrap();
        let imitation = serde_json::json!({"run": "eval4-rollout", "labels": "tactician_imitation_v1",
            "tactician": {"record_contract": "tactician_imitation_v1"}});
        let error = format!("{:#}", admit_run(dir, &imitation).unwrap_err());
        assert!(error.contains("convert4 refuses runs/r"), "{error}");
        assert!(
            error.contains("train the tactician and nothing else"),
            "{error}"
        );
        // Without --bundle-distill a distillation run is refused too.
        let distill = serde_json::json!({"distill": {"contract": "bundle_distillation_v1"}});
        let error = format!("{:#}", admit_run(dir, &distill).unwrap_err());
        assert!(error.contains("convert4 --bundle-distill"), "{error}");
        // The flag is its own mode: not with another BC mode.
        assert!(
            Args::try_parse_from(["convert4", "--out", "o", "--bundle-distill", "--shadow-bc"])
                .is_err()
        );
        assert!(
            Args::try_parse_from([
                "convert4",
                "--out",
                "o",
                "--train-manifest",
                "m.json",
                "--bundle-distill"
            ])
            .is_ok()
        );
    }
}

#[cfg(test)]
mod encoder_cli_tests {
    use super::*;

    #[test]
    fn a_memory_reset_run_makes_no_dataset() {
        refuse_measurement(&json!({"policy_mode": "raw"})).unwrap();
        refuse_measurement(&json!({"memory_reset": null})).unwrap();
        assert!(refuse_measurement(&json!({"memory_reset": "decision"})).is_err());
        assert!(refuse_measurement(&json!({"memory_reset": "turn"})).is_err());
    }

    #[test]
    fn encoder_selection_is_explicit_and_unsupported_versions_fail() {
        let base = ["convert4", "--out", "dataset", "--train-manifest", "m.json"];
        let with = |extra: &[&'static str]| Args::try_parse_from(base.iter().chain(extra));
        let default = with(&[]).unwrap();
        assert_eq!(default.encoder_version, 7);
        let payment = with(&["--encoder-version", "8"]).unwrap();
        assert_eq!(payment.encoder_version, 8);
        let announcement = with(&["--encoder-version", "9"]).unwrap();
        assert_eq!(announcement.encoder_version, 9);
        assert_eq!(
            with(&["--encoder-version", "11"]).unwrap().encoder_version,
            11
        );
        assert!(with(&["--encoder-version", "12"]).is_err());
    }

    /// No training conversion runs without the manifest that guards its decks.
    #[test]
    fn a_conversion_names_its_train_manifest() {
        assert!(Args::try_parse_from(["convert4", "--out", "dataset"]).is_err());
    }
}

#[cfg(test)]
mod value_only_cli_tests {
    use super::*;

    const BASE: [&str; 5] = ["convert4", "--out", "dataset", "--train-manifest", "m.json"];

    fn parse(extra: &[&'static str]) -> Result<Args, clap::Error> {
        Args::try_parse_from(BASE.iter().chain(extra))
    }

    /// `--value-only` is its own mode, and the deck splits it admits are no
    /// flag of any other.
    #[test]
    fn value_only_is_a_mode_of_its_own() {
        let args = parse(&[
            "--value-only",
            "--include-passive-obs",
            "--encoder-version",
            "11",
            "--admit-deck-splits",
            "test,val",
        ])
        .unwrap();
        assert!(args.value_only && args.include_passive_obs);
        assert_eq!(args.admit_deck_splits, ["test", "val"]);
        // Live records are read value-only with --live-bc.
        assert!(parse(&["--value-only", "--live-bc"]).is_ok());
        for other in [
            "--shadow-bc",
            "--llm-bc",
            "--search-targets",
            "--bundle-distill",
            "--search-advantage",
        ] {
            assert!(parse(&["--value-only", other]).is_err(), "{other}");
        }
        assert!(parse(&["--admit-deck-splits", "test"]).is_err());
        // The prefix of a diverging record is a mode of --value-only only.
        assert!(parse(&["--value-prefix-on-divergence"]).is_err());
        assert!(
            parse(&["--value-only", "--value-prefix-on-divergence"])
                .unwrap()
                .value_prefix_on_divergence
        );
        assert!(!parse(&[]).unwrap().value_only);
    }

    /// The search-root options are modes of `--search-targets` only, and
    /// their defaults are the original behaviour.
    #[test]
    fn search_root_options_belong_to_search_targets() {
        for option in [
            &["--search-target-classes", "no-pass"][..],
            &["--search-changed-weight", "0.5"],
            &["--search-follower-weight", "0"],
            &["--search-min-z", "2"],
            &["--search-changed-games-only"],
        ] {
            assert!(parse(option).is_err(), "{option:?}");
            let mut with = vec!["--search-targets"];
            with.extend_from_slice(option);
            assert!(parse(&with).is_ok(), "{option:?}");
        }
        let args = parse(&["--search-targets"]).unwrap();
        assert_eq!(
            args.search_target_classes,
            search_distill::RootClasses::Legacy
        );
        assert!((args.search_changed_weight - 1.0).abs() < f32::EPSILON);
        assert!(args.search_follower_weight.is_none() && args.search_min_z.is_none());
        assert!(!args.search_changed_games_only);
        assert!(parse(&["--search-targets", "--search-target-classes", "all"]).is_err());
    }
}

/// Whether an on-policy collection may still be published: no rejections, or
/// only `unrepresented rule` ones within `quota` of `total` games.
fn unrepresented_within_quota(rejected: &[Value], total: usize, quota: f64) -> bool {
    if rejected.is_empty() {
        return true;
    }
    let all_unrepresented = rejected.iter().all(|row| {
        row["reason"]
            .as_str()
            .is_some_and(|reason| reason.starts_with("unrepresented rule "))
    });
    #[allow(clippy::cast_precision_loss, reason = "game counts")]
    let share = rejected.len() as f64 / total.max(1) as f64;
    all_unrepresented && share <= quota
}

#[cfg(test)]
mod unrepresented_quota_tests {
    use super::unrepresented_within_quota;
    use serde_json::json;

    #[test]
    fn only_unrepresented_rules_within_the_quota_pass() {
        let rule = json!({"reason": "unrepresented rule a/1/0/1 in game 2 cursor 3"});
        let other = json!({"reason": "replay hash mismatch in game 4"});
        assert!(unrepresented_within_quota(&[], 10, 0.0));
        assert!(!unrepresented_within_quota(&[rule.clone()], 8000, 0.0));
        assert!(unrepresented_within_quota(&[rule.clone()], 8000, 0.001));
        assert!(!unrepresented_within_quota(
            &[rule.clone(), rule.clone()],
            1000,
            0.001
        ));
        assert!(!unrepresented_within_quota(&[rule, other], 8000, 0.01));
    }
}
