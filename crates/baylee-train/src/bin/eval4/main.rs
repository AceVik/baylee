//! Multi-format duplicate evaluator and multi-seat RL rollout generator for
//! Playernet v4 (`NetPlayer4`).
//!
//! Supports:
//! - Any table size `2..=8` (`--seats`) and team configuration (`--teams`);
//! - Duplicate deal evaluation: compares `NetPlayer4` on Side A against a
//!   matched `House` baseline on Side A with the exact same deal seed and decks;
//! - Export-specific thinking depth `--thinking-steps`;
//! - Zero-shot unseen card evaluation (`--held-out-cards`), generating decks
//!   that include the 5% held-out card pool excluded from training runs;
//! - Multi-seat RL rollout recording (`--record-out <dir>`), writing `run.json`,
//!   `games.jsonl`, and `records/*.jsonl.gz` ready for `convert4` and `train_rl4.py`.

// Looks cards up, so this program holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{BufWriter, Write as _};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use anyhow::{Context as _, bail};
use baylee_cards::formats::Shape;
use baylee_core::ids::PlayerId;
use baylee_core::preset::AIProfile;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::Session;
use baylee_train::convert4::RolloutStepSidecar4;
use baylee_train::deals4::{Deal, DeckSchedule};
use baylee_train::deckgen::{self, Archetype};
use baylee_train::features4::{
    CoverageMatrix4, SourceKind4, StepProvenance4, view_only_state_hash,
};
use baylee_train::housedeck::HouseDeck;
use baylee_train::netplay4::search::{
    KnownDecks, PriorDecks, ScriptFollow4, SearchConfig4, SearchedAnswer4, Selection4,
    follow_decision, follow_script, search_decision_avoiding, terminal_utility,
};
use baylee_train::netplay4::{
    BatchLimits4, BatchedNet4, CatalogPolicy4, CatalogRead4, ChoiceGuard4, CriticSemantics4,
    GuardArm, ModelIdentity, NetPlayer4, PolicyMode4, inspect_catalog, inspect_model_identity,
    valid_raw_temperature,
};
use baylee_train::selfplay::table_for;
use baylee_train::working::{Working, repo_root};
use baylee_train_ops::evaluation::games;
use clap::{CommandFactory as _, FromArgMatches as _, Parser};
use flate2::Compression;
use flate2::write::GzEncoder;
use serde_json::{Value, json};

include!("options.rs");
mod attempts;
mod collector;
mod deadline;
mod diagnostics;
mod failure_terminal;
mod foresight;
mod house_seat;
mod house_teacher;
mod inference;
mod lookahead;
mod precision;
mod profile_spec;
mod random_seat;
mod rollout_seat;
mod seat_players;
mod select;
mod shadow;
mod tactician;
#[cfg(test)]
mod team_games;

include!("runtime.rs");
include!("game.rs");
include!("decks.rs");

/// Points the models of this run at the export `--precision` means. Archived
/// v3 nets have no FP16 export.
fn choose_exports(args: &mut Args) -> anyhow::Result<()> {
    let gpu = precision::on_gpu();
    if !args.legacy_v3 {
        args.model = precision::resolve(&args.model, args.precision, args.collection_purpose, gpu)?;
    }
    if !args.opponent_legacy_v3
        && let Some(opponent) = &args.opponent_model
    {
        let chosen = precision::resolve(opponent, args.precision, args.collection_purpose, gpu)?;
        args.opponent_model = Some(chosen);
    }
    if let Some(rollout) = &args.rollout_net {
        let chosen = precision::resolve(rollout, args.precision, args.collection_purpose, gpu)?;
        args.rollout_net = Some(chosen);
    }
    Ok(())
}

#[allow(
    clippy::too_many_lines,
    reason = "Evaluation setup, workers and aggregate report"
)]
#[allow(
    clippy::cast_precision_loss,
    reason = "Floating-point statistical rates and latency quantiles"
)]
fn main() -> anyhow::Result<()> {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "audit-failure-terminal")
    {
        return failure_terminal::audit::run();
    }
    let matches = Args::command().get_matches();
    let mut args = Args::from_arg_matches(&matches)?;
    // Reports name the model as asked for; its identity says which graphs ran.
    let given_model = args.model.clone();
    choose_exports(&mut args)?;
    if args.random_policy
        && (args.record_out.is_some()
            || args.shadow_teacher.is_some()
            || args.search.is_some()
            || args.choice_guard != "off"
            || !args.tactics_rules.is_empty()
            || args.menu_payable
            || args.legacy_v3
            || args.collection_purpose != collector::Purpose::Evaluation)
    {
        bail!(
            "--random-policy is a floor for numbers only: no records, shadow, search, guard, \
             tactics rules, menu or collection"
        );
    }
    if args.shadow_teacher.is_some()
        && (!args.raw_policy || args.record_out.is_none() || args.legacy_v3)
    {
        bail!("--shadow-teacher requires --raw-policy and --record-out");
    }
    if args.raw_policy
        && (args.legacy_v3
            || !(args.dev_free_temperature || valid_raw_temperature(args.temperature)))
    {
        bail!("--raw-policy requires v4 and temperature 0 or >0.35");
    }
    if args.thinking_steps == 0 && args.legacy_v3 {
        bail!("--legacy-v3 has no thinking steps to leave out");
    }
    let model_identity = if args.legacy_v3 {
        None
    } else {
        let model = inspect_model_identity(&args.model)?;
        if model.uses_g3_depths()
            && matches.value_source("thinking_steps")
                == Some(clap::parser::ValueSource::DefaultValue)
        {
            args.thinking_steps = 3;
        }
        model.validate_thinking_steps(args.thinking_steps)?;
        Some(model)
    };
    let think_adaptive = args
        .think_adaptive
        .as_deref()
        .map(|text| baylee_train::netplay4::AdaptiveThinking4::parse(text, args.thinking_steps))
        .transpose()?;
    if let (Some(model), Some(adaptive)) = (&model_identity, think_adaptive) {
        model.validate_thinking_steps(adaptive.deep)?;
    }
    let grouped_decode = args.grouped_decode;
    if grouped_decode
        && (args.legacy_v3
            || args.random_policy
            || args.collection_purpose != collector::Purpose::Evaluation)
    {
        bail!(
            "--grouped-decode is an evaluation of a v4/v5 net: no legacy model, random policy \
             or collection (a recorded behaviour probability is the plain policy's)"
        );
    }
    if think_adaptive.is_some()
        && (args.legacy_v3
            || args.random_policy
            || args.search.is_some()
            || args.collection_purpose != collector::Purpose::Evaluation)
    {
        bail!(
            "--think-adaptive is an evaluation of a v5 net: no legacy model, random policy, \
             search or collection (a recorded behaviour policy plays one depth)"
        );
    }
    let policy_mode = if args.raw_policy {
        PolicyMode4::Raw
    } else {
        PolicyMode4::Tactical
    };
    if let Some(refusal) = catalog_refusal(&args) {
        bail!(refusal);
    }
    let collection = collector::Contract::new(&args, model_identity.as_ref())?;
    let strict_raw = args.strict_raw_policy;
    if strict_raw {
        anyhow::ensure!(
            collection.purpose == collector::Purpose::Evaluation
                && args.temperature == 0.0
                && catalog_read(&args) == CatalogRead4::default()
                && model_identity
                    .as_ref()
                    .is_some_and(|model| matches!(model.encoder_version, 10 | 11))
                && collection
                    .opponent_identity
                    .as_ref()
                    .is_some_and(|model| matches!(model.encoder_version, 10 | 11))
                && collection.opponent_mode.unwrap_or(policy_mode) == PolicyMode4::Raw
                && args.choice_guard == "off"
                && args.tactics_rules.is_empty()
                && !args.tactics_shadow,
            "--strict-raw-policy requires two raw E10 nets, exact catalogs and greedy evaluation without tactics"
        );
    }
    let ranked_format = args
        .ranked_duel_format
        .as_deref()
        .map(|format| -> anyhow::Result<_> {
            use baylee_core::preset::FormatId;
            anyhow::ensure!(
                collection.purpose == collector::Purpose::Evaluation
                    && args.seats == 2
                    && args.teams.is_empty(),
                "--ranked-duel-format is for a two-seat evaluation"
            );
            Ok(match format {
                "standard" => FormatId::Freeform,
                "highlander" => FormatId::Highlander,
                "commander" => FormatId::Commander,
                _ => anyhow::bail!("unknown ranked duel format {format}"),
            })
        })
        .transpose()?;
    if let Some(refusal) = search_refusal(&args, &collection, model_identity.as_ref()) {
        bail!(refusal);
    }
    let rollout_identity = args
        .rollout_net
        .as_deref()
        .map(inspect_model_identity)
        .transpose()?;
    if let Some(refusal) = rollout_refusal(&args, &collection, rollout_identity.as_ref()) {
        bail!(refusal);
    }
    if let Some(refusal) = deadline_refusal(&args, &collection) {
        bail!(refusal);
    }
    if let Some(refusal) = house_as_seat_refusal(&args, &collection) {
        bail!(refusal);
    }
    if let Some(refusal) = memory_reset_refusal(&args, &collection) {
        bail!(refusal);
    }
    let memory_reset = memory_reset(&args);
    let exploration = exploration_setup(&args, &collection)?;
    let mut choice_guard = parse_choice_guard(&args.choice_guard)?;
    if choice_guard.is_some()
        && (!args.raw_policy
            || (args.temperature != 0.0 && !args.dev_free_temperature)
            || args.legacy_v3
            || (args.search.is_some() && !args.search_fair)
            || args.shadow_teacher.is_some()
            || collection.purpose != collector::Purpose::Evaluation)
    {
        bail!(
            "--choice-guard is a measurement: it needs --raw-policy at temperature 0 \
             and no search (but a fair one, --search-fair), shadow or collection, and its \
             records are no training data"
        );
    }
    let tactic_rules = if args.tactics_shadow {
        anyhow::ensure!(
            args.temperature == 0.0 && args.tactics_rules.is_empty(),
            "--tactics-shadow reads the games of greedy play with no group on"
        );
        baylee_train::netplay4::TacticRules4::shadow()
    } else {
        baylee_train::netplay4::TacticRules4::parse(&args.tactics_rules)?
    };
    let only_deals: Option<Arc<std::collections::BTreeSet<u64>>> = args
        .only_deals
        .as_ref()
        .map(|path| anyhow::Ok(Arc::new(serde_json::from_slice(&std::fs::read(path)?)?)))
        .transpose()?;
    if tactic_rules.any()
        && (args.raw_policy && choice_guard.is_none()
            || args.legacy_v3
            || args.shadow_teacher.is_some()
            || collection.purpose != collector::Purpose::Evaluation)
    {
        bail!(
            "--tactics-rules plays through the tactical layer in an evaluation measurement: \
             no shadow or collection, and its records are no training data"
        );
    }
    if args.tactician_windows.is_some()
        && (!args.raw_policy
            || args.temperature != 0.0
            || args.seats != 2
            || args.legacy_v3
            || args.search.is_some()
            || args.shadow_teacher.is_some()
            || args.random_policy
            || (collection.opponent_path.is_some()
                && args.tactician_imitate.is_none()
                && args.tactician_relabel.is_none())
            || args.decks_manifest.is_none()
            || collection.purpose != collector::Purpose::Evaluation)
    {
        bail!(
            "--tactician-windows plays the seat under test against the house (a labelling \
             collection also against itself): --raw-policy at temperature 0, two seats, \
             --decks-manifest, no search, shadow, random seat or collection purpose; its records \
             train only the tactician"
        );
    }
    if args.tactician_imitate.is_some()
        && !choice_guard.as_ref().is_some_and(|guard| {
            guard.tactical.single && guard.tactical.subset && guard.tactical.pair
        })
    {
        bail!(
            "--tactician-imitate keeps the tactical layer's answers: it needs --choice-guard \
             tactical (the layer plays the windows' heads)"
        );
    }
    if (args.tactician_imitate.is_some() || args.tactician_relabel.is_some())
        && collection.opponent_path.is_some()
        && collection.opponent_role != collector::OpponentRole::SelfPlay
    {
        bail!(
            "--tactician-imitate and --tactician-relabel play against the house or a self-play \
             copy of the seat"
        );
    }
    let distill_rules = args
        .distill_labels
        .as_deref()
        .map(baylee_train::netplay4::TacticRules4::parse)
        .transpose()?;
    if distill_rules.is_some()
        && (!args.raw_policy
            || args.temperature != 0.0
            || args.legacy_v3
            || (args.search.is_some() && !distill_probe(&args))
            || args.shadow_teacher.is_some()
            || args.random_policy
            || args.menu_payable
            || collection.purpose != collector::Purpose::Evaluation
            || (collection.opponent_path.is_some()
                && collection.opponent_role != collector::OpponentRole::SelfPlay))
    {
        bail!(
            "--distill-labels labels the net's own answers: --raw-policy at temperature 0, against \
             the house or a self-play copy, no search (but a measuring one with the layer for a \
             rival, --search-select measure --search-rival distill), shadow, random seat, \
             payable menu or collection purpose"
        );
    }
    let distill_teacher = args
        .distill_teacher
        .as_deref()
        .map(house_teacher::TeacherSpec::parse)
        .transpose()?;
    if distill_teacher.is_some()
        && (!args.raw_policy
            || args.temperature != 0.0
            || args.legacy_v3
            || args.search.is_some()
            || args.shadow_teacher.is_some()
            || args.random_policy
            || args.menu_payable
            || args.dev_free_temperature
            || args.house_as_seat
            || collection.purpose != collector::Purpose::Evaluation
            || (collection.opponent_path.is_some()
                && collection.opponent_role != collector::OpponentRole::SelfPlay))
    {
        bail!(
            "--distill-teacher labels the net's own answers: --raw-policy at temperature 0, \
             against the house or a self-play copy, no search, shadow, random seat, seated \
             house, payable menu, free temperature or collection purpose"
        );
    }
    // The teacher's labels are training data: they are collected on train
    // decks only, which convert4 checks again against its --train-manifest.
    if distill_teacher.is_some()
        && (args.decks_manifest.is_none()
            || args.deck_split != "train"
            || args.generated != 0
            || args.held_out_cards
            || !args.holdout_tier.is_empty()
            || args.shape == "all")
    {
        bail!(
            "--distill-teacher collects on train decks only: --decks-manifest with --deck-split \
             train, --generated 0, no held-out cards, holdout tier or expanded decks"
        );
    }
    let dev_arm = args.dev_free_temperature || args.menu_payable;
    if dev_arm
        && (args.legacy_v3
            || args.search.is_some()
            || args.shadow_teacher.is_some()
            || args.opponent_model.is_some()
            || collection.purpose != collector::Purpose::Evaluation)
    {
        bail!(
            "--dev-free-temperature and --menu-payable are measurements: no search, shadow, \
             neural opponent or collection, and their records are no training data"
        );
    }
    if args.dev_free_temperature {
        choice_guard.get_or_insert_default().free_temperature = true;
    }
    if args.search_student.is_some()
        && (args.legacy_v3
            || args.random_policy
            || args.search.is_some()
            || args.menu_payable
            || args.tactician_windows.is_some()
            || args.shadow_teacher.is_some()
            || collection.purpose != collector::Purpose::Evaluation)
    {
        bail!(
            "--search-student plays the seat under test for a measurement: no search, payable \
             menu, tactician, shadow, random or v3 seat, and no collection"
        );
    }
    let student_head = args
        .search_student
        .as_deref()
        .map(baylee_train::netplay4::student::AdvantageHead4::load)
        .transpose()?
        .map(std::sync::Arc::new);
    let search_config = search_config(&args)?;
    // The export that answers at the deadline seat, and what the run says of it.
    let cpu_identity = args
        .offline_deadline_seat
        .then(|| {
            deadline::cpu_identity(
                &given_model,
                model_identity
                    .as_ref()
                    .context("deadline rollout identity")?,
            )
        })
        .transpose()?;
    let deadline_seat = cpu_identity
        .as_ref()
        .map(|identity| deadline::metadata(identity, search_config.is_some()));
    let search = search_metadata(
        &args,
        search_config,
        model_identity.as_ref(),
        rollout_identity.as_ref(),
    );
    let catalog = catalog_metadata(&args, &collection)?;
    if args.shadow_teacher.is_some()
        && model_identity
            .as_ref()
            .is_none_or(|identity| !matches!(identity.encoder_version, 7 | 8))
    {
        bail!("--shadow-teacher requires encoder 7 or 8");
    }
    let shadow_spec = args
        .shadow_teacher
        .as_deref()
        .map(|teacher| shadow::Spec::parse(teacher, args.llm_profiles.as_deref()))
        .transpose()?
        .map(Arc::new);
    if args.legacy_v3
        && (args.record_out.is_some() || args.temperature != 0.0 || args.thinking_steps != 1)
    {
        bail!("--legacy-v3 supports greedy K=1 evaluation only, without rollout recording");
    }
    if args.legacy_v3 && args.inference_batch > 0 {
        bail!("--inference-batch needs a v4/v5 model");
    }
    if args.rollout_net.is_some()
        && (args.inference_batch == 0 || args.legacy_v3 || args.random_policy)
    {
        bail!("--rollout-net plays the rollouts of a net on --inference-batch lanes");
    }
    if let Some(why) = inference::refusal(&args) {
        bail!("{why}");
    }
    if args.search_lockstep && args.inference_batch == 0 {
        bail!("--search-lockstep sends its groups to the --inference-batch lanes; give it a batch");
    }
    if !(2..=8).contains(&args.seats) {
        bail!("--seats must be between 2 and 8");
    }
    let teams: Vec<Option<u8>> = if args.teams.is_empty() {
        vec![None; args.seats]
    } else {
        if args.teams.len() != args.seats {
            bail!("--teams length must equal --seats");
        }
        args.teams.iter().map(|&t| (t != 0).then_some(t)).collect()
    };

    let opp_profile = parse_profile(&args.against)?;
    let base_profile = parse_profile(&args.baseline)?;

    let shape = match args.shape.as_str() {
        "constructed" | "limited" | "all" => Shape::Constructed,
        "highlander" => Shape::Highlander,
        "commander" => Shape::Commander,
        other => bail!("unknown shape {other}"),
    };

    let generation_pool = || -> anyhow::Result<_> {
        let working = Working::scan(&repo_root())?;
        let held = deckgen::held_out(&working, 20);
        let pool = if args.held_out_cards {
            deckgen::pool_for_working(&working, &BTreeSet::new())
        } else {
            deckgen::pool_for_working(&working, &held)
        };
        Ok((working, held, pool))
    };

    let tactician_setup = {
        let train = match (&args.decks_manifest, &args.tactician_windows) {
            (Some(manifest), Some(_)) => {
                load_manifest_decks(manifest, "train", &args.shape, "", false)?.0
            }
            _ => Vec::new(),
        };
        tactician::TacticianSetup::from_args(
            &tactician::TacticianArgs {
                windows: args.tactician_windows.as_deref(),
                explore: args.tactician_explore,
                imitate: args.tactician_imitate,
                head: args.tactician.as_deref(),
                margin: args.tactician_margin,
                confidence: args.tactician_confidence,
                relabel: args.tactician_relabel.as_deref(),
                out: args.tactician_out.as_deref(),
            },
            &train,
        )?
        .map(Arc::new)
    };

    let seed_base = if args.held_out_cards {
        99_999_u64
    } else {
        7_777_u64
    };
    let manifest_only = args.decks_manifest.is_some() && args.generated == 0;
    let use_expanded_training_variance = !manifest_only
        && ((collection.purpose == collector::Purpose::OnPolicyTraining
            && !args.held_out_cards
            && args.holdout_tier.is_empty())
            || args.shape == "all");
    let deck_weights = args
        .deck_weights
        .as_ref()
        .map(|path| -> anyhow::Result<Value> {
            anyhow::ensure!(
                args.decks_manifest.is_some() && !use_expanded_training_variance,
                "--deck-weights weighs --decks-manifest decks, not the expanded training decks"
            );
            Ok(serde_json::from_slice(&fs::read(path).with_context(
                || format!("reading --deck-weights {}", path.display()),
            )?)?)
        })
        .transpose()?;

    let (decks, manifest_accepted_deck_count, manifest_skipped_decks) =
        if use_expanded_training_variance {
            let (working, held, pool) = generation_pool()?;
            load_expanded_training_decks(
                args.decks_manifest.as_ref(),
                &args.deck_split,
                &working,
                &held,
                &pool,
                args.seats,
                args.first_seed,
                seed_base,
                args.generated,
            )?
        } else {
            let mut decks: Vec<HouseDeck> = Vec::new();
            let mut manifest_skipped_decks = Vec::new();
            if let Some(manifest_path) = &args.decks_manifest {
                let (loaded, skipped) = load_manifest_decks(
                    manifest_path,
                    &args.deck_split,
                    &args.shape,
                    &args.holdout_tier,
                    args.held_out_cards,
                )?;
                decks.extend(match &deck_weights {
                    Some(weights) => weighted_decks(loaded, weights)?,
                    None => loaded,
                });
                manifest_skipped_decks = skipped;
            }
            if manifest_only && collection.purpose == collector::Purpose::OnPolicyTraining {
                anyhow::ensure!(
                    manifest_skipped_decks.is_empty(),
                    "on-policy manifest-only collection has unusable decks: {manifest_skipped_decks:?}"
                );
            }
            let manifest_accepted_deck_count = decks.len();
            if !manifest_only {
                let (_, held, pool) = generation_pool()?;
                let mut attempt = 0_u64;
                let target_decks = decks.len() + args.generated.max(args.seats * 2);
                while decks.len() < target_decks && attempt < 2000 {
                    let arch = Archetype::ALL[decks.len() % Archetype::ALL.len()];
                    let s = seed_base.wrapping_mul(1_000_003).wrapping_add(attempt);
                    attempt += 1;
                    let Ok(g) = deckgen::generate(&pool, shape, arch, s) else {
                        continue;
                    };
                    if args.held_out_cards
                        && !g.main.iter().chain(&g.leaders).any(|c| held.contains(c))
                    {
                        continue;
                    }
                    decks.push(HouseDeck {
                        key: format!("eval-d{:03}", decks.len()),
                        deck: g.loaded(),
                    });
                }
            }
            (decks, manifest_accepted_deck_count, manifest_skipped_decks)
        };
    if decks.len() < args.seats {
        bail!(
            "could not load/generate enough decks ({} < {})",
            decks.len(),
            args.seats
        );
    }
    args.deck_schedule.check(args.seats, decks.len())?;
    if let (Some(path), Some(pilots)) = (&args.write_deals, &args.pilot_decks) {
        let pilots = select::pilot_keys(pilots)?;
        let selection = select::select(
            &decks,
            args.deck_schedule,
            args.seats,
            args.deal_offset,
            args.deals,
            &pilots,
        )?;
        return select::write(path, &selection, decks.len());
    }
    let out = args.out.clone().context("--out names the summary")?;

    let accepted_deck_keys: Vec<_> = decks.iter().map(|deck| deck.key.clone()).collect();
    let accepted_deck_count = decks.len();
    let generated_deck_count = accepted_deck_count - manifest_accepted_deck_count;
    if let Some(rec_dir) = &args.record_out {
        anyhow::ensure!(
            !rec_dir.exists() || fs::read_dir(rec_dir)?.next().is_none(),
            "--record-out must be new or empty; existing records cannot acquire new provenance"
        );
        fs::create_dir_all(rec_dir.join("records"))?;
        let deck_json: Vec<_> = decks
            .iter()
            .map(|d| {
                let cards: Vec<u32> = d
                    .deck
                    .main
                    .iter()
                    .chain(&d.deck.commanders)
                    .map(|c| c.index.get())
                    .collect();
                json!({"key": d.key, "cards": cards})
            })
            .collect();
        let mut run = json!({
            "run": "eval4-rollout",
            "policy_mode": policy_mode,
            "policy_contract": policy_mode.contract(),
            "choice_guard": args.choice_guard,
            "tactics_rules": args.tactics_rules,
            "model_family": model_identity.as_ref().map(|identity|identity.model_family),
            "model_identity": model_identity,
            "evaluator_build": baylee_build::short(),
            "evaluator_revision": baylee_build::COMMIT,
            "evaluator_dirty": baylee_build::DIRTY,
            "record_version": baylee_gamehost::record::RECORD_VERSION,
            "training_data": collection.purpose == collector::Purpose::OnPolicyTraining,
            "numbers_only": args.numbers_only,
            "dev_arms": {"free_temperature": args.dev_free_temperature,
                "menu_payable": args.menu_payable, "menu_payable_bias": args.menu_payable_bias},
            "opponent_policy": args.opponent_policy,
            "random_policy": args.random_policy,
            "opponent_legacy_v3": args.opponent_legacy_v3,
            "collection_contract": collection.metadata(),
            "planned_deals": args.deals,"deal_offset": args.deal_offset,
            // The seeds name the deals and draws: runs that differ only in them
            // would otherwise share one `run.json`, and so one source run identity.
            "first_seed": args.first_seed, "policy_seed": args.policy_seed,
            "deck_split":args.deck_split,"decks_manifest":args.decks_manifest,
            "deck_weights": args.deck_weights.as_ref().map(|path| json!({"path": path, "weights": deck_weights})),
            "held_out_cards":args.held_out_cards,"holdout_tier":args.holdout_tier,
            "decks": deck_json,
            "seats": args.seats,
            "accepted_deck_keys": accepted_deck_keys,
            "accepted_deck_count": accepted_deck_count,
            "generated_deck_count": generated_deck_count,
            "manifest_skipped_decks": manifest_skipped_decks,
        });
        run.as_object_mut().context("run metadata object")?.extend(
            collector_policy_metadata(
                policy_mode,
                args.temperature,
                args.thinking_steps,
                model_identity
                    .as_ref()
                    .map_or("v4", |identity| identity.model_family),
            )
            .as_object()
            .context("policy metadata object")?
            .clone(),
        );
        // Every recorded game is a net's table, where `play_one_table` shares
        // each team's hands (`Session::apply_team_hand_sharing`). The record
        // cannot say so; convert4 shows them in a replay only on this word.
        run[baylee_train::convert4::TeamHands::RUN_KEY] = json!(true);
        if collection.purpose == collector::Purpose::OnPolicyTraining {
            // This collector certifies under the combat contract: its attackers'
            // subsets and exact blocker assignments carry their probability.
            run["action_probability_contract"] =
                json!(baylee_train_ops::admission::ProbabilityContract::COLLECTED.name());
        }
        if args.inference_batch > 0 {
            // Only batched runs name it, so unbatched records stay as they were.
            run["inference_batch_rows"] = json!(args.inference_batch);
        }
        if args.inference_servers > 1 {
            run["inference_servers"] = json!(args.inference_servers);
        }
        if args.inference_threads > 1 {
            run["inference_threads"] = json!(args.inference_threads);
        }
        if args.deck_schedule != DeckSchedule::Fixed {
            // Only another seating names it, so the records of every run before stay as they were.
            run["deck_schedule"] = json!(args.deck_schedule.name());
        }
        if let Some(search) = &search {
            // Only searched runs name it; convert4 certifies no policy-gradient
            // dataset from a run that does.
            run["search"] = search.clone();
        }
        if let Some(seat) = &deadline_seat {
            // Only a run with the deadline seat names it: the net that
            // answers there is this export, `model_identity` the one its
            // worlds are played on.
            run["offline_deadline_seat"] = seat.clone();
        }
        if let Some(catalog) = &catalog {
            // Only runs that accept another catalog than this build's name it.
            run["catalog"] = catalog.clone();
        }
        if let Some(groups) = &args.distill_labels {
            // convert4 reads this run only with --bundle-distill; every other
            // reader refuses the contract.
            run["distill"] = json!({
                "contract": baylee_train::netplay4::distill::DISTILL_CONTRACT,
                "label_rules": groups,
                "label": "the tactical layer's answer R under label_rules, read on copies; N the net's raw greedy answer",
                "sidecar": "games.jsonl distill_sidecar, one entry per rollout_sidecar step",
                "players": {"choice_guard": args.choice_guard, "tactics_rules": args.tactics_rules},
            });
            if distill_probe(&args) {
                // A measuring search with the layer for a rival: N is played,
                // R only in the worlds; the label keeps both scores.
                run["distill"]["probe"] = json!({
                    "contract": baylee_train::convert4::distill_labels::DISTILL_PROBE_CONTRACT,
                    "where": "the label's probe, at priority decisions where R differs from N \
                              (run.json search: rival distill, selection measure, fair worlds)",
                    "advantage": "worlds[p][1] - worlds[p][0], R over N in the same world",
                });
            }
        }
        if let Some(teacher) = &distill_teacher {
            // The same reader, the house's answer in the layer's place.
            run["distill"] = json!({
                "contract": baylee_train::netplay4::distill::HOUSE_DISTILL_CONTRACT,
                "teacher": teacher.metadata(),
                "label": "a fair house level's answer H at the same question, asked before the \
                          net answered; N the net's raw greedy answer; no rule group fires",
                "sidecar": "games.jsonl distill_sidecar, one entry per rollout_sidecar step",
                "costs": "games.jsonl house_teacher, one entry per game",
                "players": {"choice_guard": args.choice_guard, "tactics_rules": args.tactics_rules},
            });
        }
        if let Some(setup) = &tactician_setup {
            run["tactician"] = setup.metadata();
            if setup.keeps_labels() {
                // convert4 and every other reader of a run refuse this word.
                run["labels"] =
                    json!(baylee_train::netplay4::tactician::imitate::IMITATION_CONTRACT);
            }
        }
        if memory_reset != baylee_train::netplay4::MemoryReset4::Off {
            // Only runs that forget name it: no replay of their records
            // reproduces what the seat under test read.
            run["memory_reset"] = json!(memory_reset);
        }
        if let Some(format) = &args.ranked_duel_format {
            run["ranked_duel_format"] = json!(format);
        }
        if strict_raw {
            run["strict_raw_policy"] = json!(true);
        }
        if let Some((_, contract)) = &exploration {
            // Only exploring runs name it: their records are exploration
            // records, outcomes their only labels.
            run["exploration"] = json!(contract);
        }
        if let Some(spec) = &shadow_spec {
            let metadata_path = if args.model.is_dir() {
                args.model.join("model.onnx.json")
            } else {
                args.model.with_extension("onnx.json")
            };
            let metadata = fs::read(&metadata_path).with_context(|| {
                format!("reading the model metadata {}", metadata_path.display())
            })?;
            anyhow::ensure!(
                Some(shadow::sha(&metadata))
                    == model_identity.as_ref().map(|i| i.metadata_sha256.clone()),
                "Shadow model metadata changed"
            );
            let metadata: Value = serde_json::from_slice(&metadata)?;
            anyhow::ensure!(
                metadata["structure_sha256"]
                    .as_str()
                    .is_some_and(|v| v.len() == 64),
                "Shadow requires catalog identity"
            );
            run["shadow_teacher"] = spec.contract();
            run["shadow_structure_sha256"] = metadata["structure_sha256"].clone();
        }
        fs::write(rec_dir.join("run.json"), serde_json::to_vec_pretty(&run)?)?;
        if collection.purpose == collector::Purpose::FailureTerminalResearchV1 {
            File::open(rec_dir.join("run.json"))?.sync_all()?;
        }
    }
    if let Some(setup) = &tactician_setup {
        setup.write_run(&json!({
            "run": "eval4-tactician-labels",
            "model": args.model, "model_identity": model_identity,
            "evaluator_build": baylee_build::short(),
            "evaluator_revision": baylee_build::COMMIT, "evaluator_dirty": baylee_build::DIRTY,
            "choice_guard": args.choice_guard, "tactics_rules": args.tactics_rules,
            "against": against_label(&args),
            "opponent": collection.opponent_path, "opponent_role": collection.opponent_role,
            "deck_split": args.deck_split, "decks_manifest": args.decks_manifest,
            "planned_deals": args.deals, "deal_offset": args.deal_offset,
            "first_seed": args.first_seed, "policy_seed": args.policy_seed,
            "thinking_steps": args.thinking_steps, "temperature": args.temperature,
            "catalog": catalog,
        }))?;
    }

    let run_metadata_sha = args
        .record_out
        .as_ref()
        .map(|directory| fs::read(directory.join("run.json")).map(|bytes| shadow::sha(&bytes)))
        .transpose()?;

    let threads = match args.threads {
        0 => std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get),
        n => n,
    };
    let max_decisions = args.max_decisions * (args.seats.max(2) as u64 / 2);

    let decks_arc = Arc::new(decks);
    let teams_u8_arc = Arc::new(args.teams.clone());
    let teams_arc = Arc::new(teams);
    let end_deal = args
        .deal_offset
        .checked_add(args.deals)
        .context("deal offset plus count overflows")?;
    let next_deal = Arc::new(AtomicU64::new(args.deal_offset));
    let stats_arc = Arc::new(Mutex::new(EvalStats::default()));
    let games_lines = Arc::new(Mutex::new(
        args.record_out
            .as_ref()
            .map(|dir| File::create(dir.join("games.jsonl")).map(BufWriter::new))
            .transpose()?,
    ));
    let baseline_lines = Arc::new(Mutex::new(
        args.record_baseline
            .as_ref()
            .map(|dir| -> anyhow::Result<_> {
                anyhow::ensure!(
                    !dir.exists() || fs::read_dir(dir)?.next().is_none(),
                    "--record-baseline must be new or empty"
                );
                anyhow::ensure!(
                    !args.no_baseline,
                    "--record-baseline needs the baseline game"
                );
                fs::create_dir_all(dir.join("records"))?;
                Ok(BufWriter::new(File::create(dir.join("games.jsonl"))?))
            })
            .transpose()?,
    ));
    let value_log = args
        .value_log
        .as_ref()
        .map(|path| File::create(path).map(|file| Arc::new(Mutex::new(BufWriter::new(file)))))
        .transpose()?;
    let decision_trace = args
        .record_out
        .as_ref()
        .filter(|_| args.decision_trace)
        .map(|dir| {
            File::create(dir.join(baylee_train_ops::divergence::TRACE_FILE))
                .map(|file| Arc::new(Mutex::new(BufWriter::new(file))))
        })
        .transpose()?;
    let attempts = attempts::prepare(&args, &decks_arc)?;
    let shared_nets = SharedNets::open(
        args.inference_batch,
        args.inference_servers,
        args.inference_threads,
        &args.model,
        collection
            .opponent_path
            .as_deref()
            .filter(|_| !args.opponent_legacy_v3)
            .map(|path| (path, collection.opponent_identity.as_ref())),
        args.rollout_net.as_deref(),
        catalog_read(&args),
    )?;
    let cpu_deadline_seat = cpu_identity
        .as_ref()
        .map(|identity| deadline::open_cpu_backend(&given_model, catalog_read(&args), identity))
        .transpose()?;

    let started = Instant::now();
    let mut handles = Vec::new();
    for worker_id in 0..threads {
        let shared_nets = shared_nets.clone();
        let cpu_deadline_seat = cpu_deadline_seat.clone();
        let decks_arc = decks_arc.clone();
        let teams_u8_arc = teams_u8_arc.clone();
        let teams_arc = teams_arc.clone();
        let next_deal = next_deal.clone();
        let only_deals = only_deals.clone();
        let one_deal_per_game = args.one_deal_per_game;
        let stats_arc = stats_arc.clone();
        let games_lines = games_lines.clone();
        let baseline_lines = baseline_lines.clone();
        let baseline_out = args.record_baseline.clone();
        let baseline_name = args.baseline.clone();
        let against_name = args.against.clone();
        let model_path = args.model.clone();
        let rec_out = args.record_out.clone();
        let shadow_spec = shadow_spec.clone();
        let distill_teacher = distill_teacher.clone();
        let deals = end_deal;
        let seats = args.seats;
        let deck_schedule = args.deck_schedule;
        let first_seed = args.first_seed;
        let policy_seed = args.policy_seed;
        let k_steps = args.thinking_steps;
        let temp = args.temperature;
        foresight::configure(
            args.house_foresight,
            args.random_policy,
            args.foresight_work,
            args.foresight_nodes,
        );
        if let Some(path) = &args.leaf_log {
            foresight::open_leaf_log(path)?;
        }
        if let Some(path) = &args.foresight_questions {
            foresight::open_question_log(
                path,
                &args.foresight_question_kinds,
                !args.foresight_questions_all,
            )?;
        }
        if let Some(path) = &args.foresight_probe {
            foresight::open_probe_log(path, args.foresight_probe_every)?;
        }
        let fair = args.fair_scouting && !args.seer_peeks;
        let house_as_seat = args.house_as_seat;
        let no_base = args.no_baseline;
        let catalog = catalog_read(&args);
        let format = if args.legacy_v3 {
            ModelFormat::LegacyV3
        } else {
            ModelFormat::Net(catalog)
        };
        let expected_identity = model_identity.clone();
        let collection = collection.clone();
        let run_metadata_sha = run_metadata_sha.clone();
        let attempts = attempts.clone();
        let search_max = args.search_max_decisions_per_game;
        let search_min_turn = args.search_min_turn;
        let value_log = value_log.clone();
        let decision_trace = decision_trace.clone();
        let menu_payable = args.menu_payable.then_some(args.menu_payable_bias);
        let random_policy = args.random_policy;
        let tactician_setup = tactician_setup.clone();
        let student_head = student_head.clone();
        let student_candidates = args.search_student_candidates;
        let explore = exploration
            .as_ref()
            .map(|(rules, contract)| (*rules, contract.epsilon));
        let rollout_leaf = args.rollout_leaf;
        let rollout_compare = args.rollout_compare.clone();

        handles.push(std::thread::spawn(move || -> anyhow::Result<()> {
            let mut net:Box<dyn EvaluationPlayer> = if collection.uses_seat_pool() {
                let mut seats = seat_players::SeatPlayers::load(&model_path,&collection,policy_mode,&shared_nets,catalog)?;
                if random_policy {
                    seats.replace_learner(Box::new(random_seat::RandomPlayer::new()));
                }
                Box::new(seats)
            } else if random_policy {
                Box::new(random_seat::RandomPlayer::new())
            } else if let Some(cpu) = &cpu_deadline_seat {
                load_player(&model_path, format, k_steps, temp, policy_mode, Some(cpu.model_identity()), Some(cpu))?
            } else if let (Some(learner), Some(rollout)) = (&shared_nets.learner, &shared_nets.rollout) {
                Box::new(rollout_seat::load(learner, rollout, k_steps, temp, policy_mode, expected_identity.as_ref(), rollout_leaf, rollout_compare.clone())?)
            } else {
                load_player(&model_path,format,k_steps,temp,policy_mode,expected_identity.as_ref(),shared_nets.learner.as_ref())?
            };

            if let Some(guard) = choice_guard {
                anyhow::ensure!(net.set_choice_guard(&guard), "--choice-guard needs a net");
            }
            if grouped_decode {
                anyhow::ensure!(net.set_grouped_decode(), "--grouped-decode needs a net");
            }
            if let Some(adaptive) = think_adaptive {
                anyhow::ensure!(
                    net.set_adaptive_thinking(adaptive)?,
                    "--think-adaptive needs a net"
                );
            }
            if tactic_rules.any() {
                anyhow::ensure!(net.set_tactic_rules(tactic_rules), "--tactics-rules needs a net");
            }
            if let Some(bias) = menu_payable {
                anyhow::ensure!(net.set_payable_menu(bias), "--menu-payable needs a net");
            }
            if let Some(head) = &student_head {
                let head: std::sync::Arc<dyn baylee_train::netplay4::student::StudentHead4> =
                    std::sync::Arc::<baylee_train::netplay4::student::AdvantageHead4>::clone(head);
                let student = baylee_train::netplay4::student::SearchStudent4::new(
                    head,
                    student_candidates,
                )?;
                anyhow::ensure!(
                    net.set_search_student(student)?,
                    "--search-student needs a net"
                );
            }
            if memory_reset != baylee_train::netplay4::MemoryReset4::Off {
                anyhow::ensure!(net.set_memory_reset(memory_reset), "--memory-reset needs a net");
            }
            if decision_trace.is_some() {
                anyhow::ensure!(net.keep_menus(), "--decision-trace needs a net");
            }
            if let Some((rules, epsilon)) = explore {
                let explorer = baylee_train::netplay4::RuleExplorer4::new(rules, epsilon)?;
                anyhow::ensure!(net.set_explorer(explorer), "--explore-rules needs a net");
            }
            let mut tactician_sink = None;
            if let Some(rules) = distill_rules {
                anyhow::ensure!(
                    net.set_distill(&baylee_train::netplay4::distill::Distill4::new(rules)),
                    "--distill-labels needs a net"
                );
            }
            if distill_teacher.is_some() {
                anyhow::ensure!(
                    net.set_distill(&baylee_train::netplay4::distill::Distill4::house()),
                    "--distill-teacher needs a net"
                );
            }
            if let Some(setup) = &tactician_setup {
                anyhow::ensure!(
                    net.set_tactician(setup.tactician()?),
                    "--tactician-windows needs a net"
                );
                tactician_sink = setup.sink(worker_id)?;
            }
            let shard_name = format!("w{worker_id:02}-0000.jsonl.gz");
            let mut shard_file = match &rec_out {
                Some(dir) => Some((
                    BufWriter::new(File::create(dir.join("records").join(&shard_name))?),
                    0_u64,
                )),
                None => None,
            };
            let mut baseline_shard = match &baseline_out {
                Some(dir) => Some((
                    BufWriter::new(File::create(dir.join("records").join(&shard_name))?),
                    0_u64,
                )),
                None => None,
            };

            loop {
                let d = next_deal.fetch_add(1, Ordering::Relaxed);
                if d >= deals {
                    break;
                }
                if only_deals.as_ref().is_some_and(|only| !only.contains(&d)) {
                    continue;
                }
                if one_deal_per_game && !leads_its_side((d as usize) % seats, &teams_arc) {
                    continue;
                }
                // A watching model that said a limit teaches no further game.
                if shadow_spec.as_ref().is_some_and(|spec| spec.spent()) {
                    break;
                }
                if let Some(ledger) = &attempts { ledger.claim(d, worker_id)?; }
                let deal = Deal::of(deck_schedule, d, seats, decks_arc.len());
                let (table_idx, focal_seat) = (deal.table, deal.focal_seat);
                let seed = first_seed + (table_idx as u64);
                let table_decks: Vec<&HouseDeck> =
                    deal.decks.iter().map(|&index| &decks_arc[index]).collect();
                let mut profiles = vec![opp_profile; seats];
                for (s, profile) in profiles.iter_mut().enumerate() {
                    if is_net_seat(s, focal_seat, &teams_arc) {
                        *profile = base_profile;
                    }
                }

                let deal_game_id = format!("eval4-deal-{table_idx:05}");
                let rec_game_id = format!("eval4-{d:05}");
                if let Some(dir) = &rec_out {
                    // Written before entering the engine, so aborts/hangs have
                    // a reproducible deal even without a completed record.
                    fs::write(
                        dir.join(format!("worker-{worker_id:02}.json")),
                        serde_json::to_vec_pretty(&json!({"status": "running", "deal": d,
                            "seed": seed, "focal_seat": focal_seat,
                            "decks": table_decks.iter().map(|deck| &deck.key).collect::<Vec<_>>(),
                            "policy_seed": policy_seed, "model": model_path}))?,
                    )?;
                }
                let mut shadow = match (&rec_out, &shadow_spec) {
                    (Some(dir), Some(spec)) => Some(spec.game(
                        dir,
                        &rec_game_id,
                        d,
                        policy_seed ^ d.rotate_left(29),
                    )?),
                    _ => None,
                };
                // `--distill-teacher`: the house's teachers of this game.
                let mut game_teacher = distill_teacher
                    .as_ref()
                    .map(|spec| house_teacher::GameTeacher::new(spec, &deal_game_id, &teams_arc));
                let unencodable_before = net.distill_unencodable();
                let mut game_search = search_config.map(|config| {
                    let mut search = lookahead::GameSearch::new(config, search_max);
                    search.min_turn = search_min_turn;
                    search
                });
                if cpu_deadline_seat.is_some()
                    && let Some(search) = game_search.as_mut()
                {
                    search.deadline = Some(deadline::Probe::new(
                        shared_nets
                            .learner
                            .as_ref()
                            .context("deadline rollout backend")?
                            .clone(),
                    ));
                }
                let (
                    net_u,
                    net_capped,
                    n_ans,
                    fb,
                    ref_cnt,
                    st_cnt,
                    lats,
                    rec_bytes,
                    outcome_json,
                    rollout_sidecar,
                    mut fallback_events,
                ) = play_one_table(
                    &deal_game_id,
                    d,
                    focal_seat,
                    seed,
                    policy_seed,
                    &table_decks,
                    &profiles,
                    &teams_u8_arc,
                    &teams_arc,
                    Some(net.as_mut()),
                    fair,
                    house_as_seat,
                    max_decisions,
                    shard_file.is_some(),
                    shadow.as_mut(),
                    if collection.purpose == collector::Purpose::FailureTerminalResearchV1 {
                        Some(collection.learner_identity.as_ref().context("research learner")?.encoder_version)
                    } else {None},
                    game_search.as_mut(),
                    DecisionLogs { value: value_log.as_deref(), trace: decision_trace.as_deref(), offline_deadline: cpu_deadline_seat.is_some(), ranked_format, strict_raw },
                    game_teacher.as_mut(),
                )?;
                // The learner's mixture stream this game: its seed and draws.
                let game_exploration = net.exploration_game();

                if let Some(probe) = game_search.as_mut().and_then(|search| search.deadline.as_mut()) {
                    probe.finish(&rec_bytes)?;
                }

                // `--distill-labels`: one entry per rollout step of the net's seats.
                let distill_steps = net.take_distill_steps();
                let teacher_counts = game_teacher.map(|teacher| {
                    teacher.finish(
                        distill_steps.as_deref(),
                        net.distill_unencodable() - unencodable_before,
                    )
                });
                let strict_abort = outcome_json["kind"] == "strict_abort";
                let unscored = strict_raw && (strict_abort || net_capped);
                if let Some((f, offset)) = &mut shard_file {
                    diagnostics::bind_fallback_events(&mut fallback_events, &rec_bytes)?;
                    if let Some(search) = game_search.as_mut() {
                        diagnostics::bind_fallback_events(&mut search.events, &rec_bytes)?;
                    }
                    let mut gz = GzEncoder::new(Vec::new(), Compression::fast());
                    gz.write_all(&rec_bytes)?;
                    let compressed = gz.finish()?;
                    let len = compressed.len() as u64;
                    f.write_all(&compressed)?;
                    f.flush()?;
                    if attempts.is_some() { f.get_ref().sync_all()?; }
                    let mut entry = json!({
                        "game": rec_game_id,
                        "i": d,
                        "seed": seed,
                        "policy_seed": policy_seed,
                        "outcome": outcome_json,
                        "shard": shard_name,
                        "offset": *offset,
                        "len": len,
                        "source_run_sha256": run_metadata_sha,
                        "focal_seat": focal_seat,
                        "record_sha256": shadow::sha(&rec_bytes),
                        "complete": !net_capped && !strict_abort && (collection.purpose != collector::Purpose::FailureTerminalResearchV1
                            || outcome_json["termination_kind"] == "mtg_terminal"),
                        "research_episode": if collection.purpose == collector::Purpose::FailureTerminalResearchV1 {Some(&outcome_json)}else{None},
                        "capped": net_capped,
                        "fallback_answers": fb,
                        "refused_answers": ref_cnt,
                        "actor_roles": if collection.purpose == collector::Purpose::Evaluation {None}else{
                            Some(collection.seats(seats,focal_seat,&teams_arc)?)
                        },
                        "rollout_sidecar": rollout_sidecar,
                        "fallback_events": fallback_events,
                    });
                    if let Some(search) = &game_search {
                        // Only searched runs name it, as run.json does.
                        entry["search_events"] = json!(search.events);
                    }
                    if let Some(counts) = &teacher_counts {
                        // Only house-teacher runs name it: what the teacher
                        // answered and cost in this game.
                        entry["house_teacher"] = counts.clone();
                    }
                    if let Some(steps) = &distill_steps {
                        // Only labelling runs name it; aligned step for step with
                        // `rollout_sidecar`, which convert4 checks.
                        anyhow::ensure!(
                            entry["rollout_sidecar"].as_array().map(Vec::len) == Some(steps.len()),
                            "distillation steps out of step with the rollout sidecar"
                        );
                        entry["distill_sidecar"] = json!(steps);
                    }
                    if let Some(game) = &game_exploration {
                        // Only exploring runs name it, as run.json does.
                        entry["exploration"] = json!(game);
                    }
                    let line = serde_json::to_string(&entry)?;
                    *offset += len;
                    if let Some(index) = games_lines.lock().expect("games lock").as_mut() {
                        writeln!(index, "{line}")?;
                        index.flush()?;
                        if attempts.is_some() { index.get_ref().sync_all()?; }
                    }
                    if let Some(ledger) = &attempts { ledger.completed(&serde_json::from_str::<Value>(&line)?)?; }
                }

                if let Some(shadow) = shadow {
                    shadow.finish(&rec_bytes, net_capped)?;
                }

                let (base_u, base_capped) = if no_base {
                    (0.0, false)
                } else {
                    let (bu, bc, _, _, _, _, _, base_bytes, base_outcome, _, _) = play_one_table(
                        &deal_game_id,
                        d,
                        focal_seat,
                        seed,
                        policy_seed,
                        &table_decks,
                        &profiles,
                        &teams_u8_arc,
                        &teams_arc,
                        None,
                        fair,
                        false,
                        max_decisions,
                        baseline_shard.is_some(),
                        None,
                        None,
                        None,
                        DecisionLogs::default(),
                        None,
                    )?;
                    // The house against the house, laid out as a `selfplay`
                    // run: no focal seat and no sidecar, so `gamelog4 show`
                    // follows the chair its `--seat` names.
                    if let Some((f, offset)) = &mut baseline_shard {
                        let mut gz = GzEncoder::new(Vec::new(), Compression::fast());
                        gz.write_all(&base_bytes)?;
                        let compressed = gz.finish()?;
                        f.write_all(&compressed)?;
                        f.flush()?;
                        let line = json!({
                            "game": deal_game_id,
                            "i": d,
                            "seed": seed,
                            "decks": table_decks.iter().map(|deck| &deck.key).collect::<Vec<_>>(),
                            "profiles": (0..seats).map(|s| if is_net_seat(s, focal_seat, &teams_arc) {
                                &baseline_name
                            } else {
                                &against_name
                            }).collect::<Vec<_>>(),
                            "baseline_seat": focal_seat,
                            "outcome": base_outcome,
                            "baseline_utility": bu,
                            "capped": bc,
                            "shard": shard_name,
                            "offset": *offset,
                            "len": compressed.len(),
                        });
                        *offset += compressed.len() as u64;
                        if let Some(index) = baseline_lines.lock().expect("baseline lock").as_mut() {
                            writeln!(index, "{}", serde_json::to_string(&line)?)?;
                            index.flush()?;
                        }
                    }
                    (bu, bc)
                };

                let tactician_records = net.take_tactician_records();
                if let Some(sink) = &mut tactician_sink {
                    sink.write(
                        &tactician::DealKey {
                            game: &rec_game_id,
                            deal: d,
                            seed,
                            policy_seed,
                            focal_seat,
                            utility: net_u,
                            capped: net_capped,
                        },
                        &tactician_records,
                    )?;
                }
                let guard_fired = net.take_choice_guard_fired();
                let rules_fired = net.take_tactic_rules_fired();
                let menu_stats = net.take_menu_stats();
                let student_stats = net.take_student_stats();
                let thinking_use = net.take_thinking_use();
                let grouped_use = net.take_grouped_use();
                let mut st = stats_arc.lock().expect("stats lock");
                st.thinking.add(&thinking_use);
                st.grouped.add(&grouped_use);
                if let Some(deal_menu) = &menu_stats {
                    st.menu.get_or_insert_default().add(deal_menu);
                }
                if let Some(deal_student) = &student_stats {
                    st.student.get_or_insert_default().add(deal_student);
                }
                tactician::count(&mut st.tactician, &tactician_records);
                st.deals_completed += 1;
                // The game this row is one seat of (`evaluation::games`).
                let game = games::game_key(table_idx as u64, &games::side(focal_seat, &teams_arc));
                let mut detail = json!({"deal": d, "table": table_idx,
                    "choice_guard_fired": guard_fired,
                    "tactic_rules_fired": rules_fired,
                    "menu": menu_stats,
                    "search_student": student_stats,
                    "thinking": think_adaptive.map(|_| thinking_use.report()),
                    "grouped_decode": grouped_decode.then(|| grouped_use.report()),
                    "seed": seed, "focal_seat": focal_seat, "game": game,
                    "net_utility": if unscored || collection.purpose == collector::Purpose::FailureTerminalResearchV1 {None}else{Some(net_u)},
                    "research_episode": if collection.purpose == collector::Purpose::FailureTerminalResearchV1 {Some(&outcome_json)}else{None},
                    "base_utility": if no_base { None } else { Some(base_u) },
                    "net_capped": net_capped, "base_capped": base_capped,
                    "refused": ref_cnt, "stalls": st_cnt, "house_fallbacks": fb,
                    "fallback_events": fallback_events,
                    "search": game_search.as_ref().map(|search| search.tally.report()),
                    "decks": table_decks.iter().map(|deck| &deck.key).collect::<Vec<_>>()});
                if strict_abort {
                    detail["strict_abort"] = outcome_json.clone();
                }
                if let Some(probe) = game_search.as_ref().and_then(|search| search.deadline.as_ref()) {
                    detail["offline_deadline"] = probe.report();
                }
                st.deal_details.push(detail);
                if let Some(search) = &game_search {
                    st.search.add(&search.tally);
                }
                if let Some(game) = &game_exploration {
                    st.exploration_draws += u64::from(game.draws);
                    st.exploration_played += u64::from(game.played);
                    if let Some(deal) = st.deal_details.last_mut() {
                        deal["exploration"] = json!(game);
                    }
                }
                if !unscored {
                    st.net_utility_sum += f64::from(net_u);
                }
                st.base_utility_sum += f64::from(base_u);
                if strict_abort {
                    st.net_strict_aborts += 1;
                } else if net_capped {
                    st.net_answer_caps += 1;
                } else if net_u >= 0.99 {
                    st.net_wins += 1;
                } else if net_u > 0.01 {
                    st.net_draws += 1;
                }
                if !no_base {
                    if base_capped {
                        st.base_answer_caps += 1;
                    } else if base_u >= 0.99 {
                        st.base_wins += 1;
                    } else if base_u > 0.01 {
                        st.base_draws += 1;
                    }
                }
                st.net_answers += n_ans;
                st.house_fallbacks += fb;
                st.refused += ref_cnt;
                st.stalls += st_cnt;
                st.latencies_ms.extend(lats);
            }

            let mut st = stats_arc.lock().expect("stats lock");
            let coverage = net.coverage();
            for pk in 0..coverage.counts.len() {
                for sk in 0..coverage.counts[pk].len() {
                    st.coverage.counts[pk][sk] += coverage.counts[pk][sk];
                }
            }
            st.rule_refs_left_out += net.rule_refs_left_out();
            Ok(())
        }));
    }

    if let Some(ledger) = &attempts {
        attempts::join_workers(handles, ledger)?;
    } else {
        for h in handles {
            h.join().expect("worker panicked")?;
        }
    }

    if let Some(log) = &value_log {
        log.lock().expect("value log lock").flush()?;
    }
    let mut st = stats_arc.lock().expect("stats lock");
    st.deal_details.sort_by_key(|deal| deal["deal"].as_u64());
    st.latencies_ms.sort_by(f64::total_cmp);
    let n_lat = st.latencies_ms.len();
    let pct = |q: f64| -> f64 {
        if n_lat == 0 {
            0.0
        } else {
            let idx = ((n_lat as f64 - 1.0) * q).round() as usize;
            st.latencies_ms[idx.min(n_lat - 1)]
        }
    };
    let mean_ms = if n_lat == 0 {
        0.0
    } else {
        st.latencies_ms.iter().sum::<f64>() / (n_lat as f64)
    };
    let deals_f = (st.deals_completed.max(1)) as f64;
    let scored_net_rows =
        st.deals_completed - st.net_strict_aborts - if strict_raw { st.net_answer_caps } else { 0 };
    let net_u_mean = st.net_utility_sum / scored_net_rows.max(1) as f64;
    let base_u_mean = if args.no_baseline {
        None
    } else {
        Some(st.base_utility_sum / deals_f)
    };
    let delta = base_u_mean.map(|bu| net_u_mean - bu);
    let net_win_rate = (st.net_wins as f64) / scored_net_rows.max(1) as f64;
    let base_win_rate = if args.no_baseline {
        None
    } else {
        Some((st.base_wins as f64) / deals_f)
    };
    let net_losses = st
        .deals_completed
        .saturating_sub(st.net_wins + st.net_draws + st.net_answer_caps + st.net_strict_aborts);
    let base_losses = if args.no_baseline {
        None
    } else {
        Some(
            st.deals_completed
                .saturating_sub(st.base_wins + st.base_draws + st.base_answer_caps),
        )
    };
    let fb_rate = (st.coverage.fallback_decisions() as f64)
        / ((st.coverage.neural_decisions() + st.coverage.fallback_decisions()).max(1) as f64);

    let mut summary = json!({
        "model": given_model,
        "precision": model_identity.as_ref().and_then(|identity| identity.precision.as_deref()).unwrap_or("float32"),
        "seats": args.seats,
        "teams": args.teams,
        "shape": args.shape,
        "decks_manifest": args.decks_manifest,
        "deck_split": args.deck_split,
        "held_out_cards": args.held_out_cards,
        "against": against_label(&args),
        "baseline": if args.no_baseline { Value::Null } else { json!(args.baseline) },
        "no_baseline": args.no_baseline,
        "thinking_steps": args.thinking_steps,
        "temperature": args.temperature,
        "first_seed": args.first_seed,
        "deal_offset": args.deal_offset,
        "policy_seed": args.policy_seed,
        "deals": st.deals_completed,
        "net_win_rate": net_win_rate,
        "base_win_rate": base_win_rate,
        "net_utility_mean": net_u_mean,
        "base_utility_mean": base_u_mean,
        "duplicate_delta": delta,
        "advantage_vs_baseline": delta,
        "net_wins": st.net_wins,
        "net_losses": net_losses,
        "net_draws": st.net_draws,
        "net_answer_caps": st.net_answer_caps,
        "base_wins": if args.no_baseline { Value::Null } else { json!(st.base_wins) },
        "base_losses": base_losses,
        "base_draws": if args.no_baseline { Value::Null } else { json!(st.base_draws) },
        "base_answer_caps": if args.no_baseline { Value::Null } else { json!(st.base_answer_caps) },
        "net_answers": st.net_answers,
        "house_fallbacks": st.house_fallbacks,
        "fallback_rate": fb_rate,
        "refused": st.refused,
        "stalls": st.stalls,
        "latency_ms": {
            "mean": mean_ms,
            "p50": pct(0.50),
            "p95": pct(0.95),
            "p99": pct(0.99),
        },
        "elapsed_secs": started.elapsed().as_secs_f64(),
    });
    summary["policy_mode"] = if args.legacy_v3 {
        json!("legacy_v3")
    } else {
        json!(policy_mode)
    };
    summary["policy_contract"] = if args.legacy_v3 {
        Value::Null
    } else {
        json!(policy_mode.contract())
    };
    summary["policy_provenance_version"] = if args.legacy_v3 {
        Value::Null
    } else {
        json!(2)
    };
    summary["house_counts_include_tactical_demonstrations"] =
        json!(!args.legacy_v3 && policy_mode == PolicyMode4::Tactical);
    summary["sampling_version"] = json!(2);
    summary["one_deal_per_game"] = json!(args.one_deal_per_game);
    summary["deal_details"] = json!(st.deal_details);
    // A deal is a row, one per focal seat. A game is one table and the side
    // the net controls: in 1v1 and free-for-all every row, in a team format
    // the rows of every seat of the net's team, which replay one game at
    // temperature 0 (`baylee_train_ops::evaluation::games`).
    let game_counts = games::game_counts(&summary)?;
    for (key, value) in game_counts.as_object().context("game counts")? {
        summary[key] = value.clone();
    }
    summary["counted_as"] = json!({
        "rows": ["deals", "net_wins", "net_draws", "net_losses", "net_answer_caps",
            "net_win_rate", "net_utility_mean", "base_wins", "base_draws", "base_losses",
            "base_answer_caps", "base_win_rate", "base_utility_mean"],
        "games": ["games", "game_wins", "game_draws", "game_losses", "game_answer_caps",
            "game_splits", "game_utility_mean"],
        "game": "one table and the side the net controls, the `game` of each row: in 1v1 \
            and free-for-all every row is a game; in a team format the rows of every seat \
            of the net's team are one game, scored at their mean"});
    summary["accepted_deck_keys"] = json!(accepted_deck_keys);
    summary["accepted_deck_count"] = json!(accepted_deck_count);
    summary["generated_deck_count"] = json!(generated_deck_count);
    summary["manifest_skipped_decks"] = json!(manifest_skipped_decks);
    summary["shadow_teacher"] = json!(shadow_spec.as_ref().map(|spec| spec.contract()));
    summary["coverage_matrix"] = json!(st.coverage.counts);
    summary["numbers_only"] = json!(args.numbers_only);
    summary["dev_arms"] = json!({"free_temperature": args.dev_free_temperature,
        "menu_payable": args.menu_payable, "menu_payable_bias": args.menu_payable_bias,
        "choice_guard": args.choice_guard, "tactics_rules": args.tactics_rules});
    summary["menu"] = json!(st.menu);
    summary["search_student"] = student_head.as_ref().map_or(Value::Null, |head| {
        json!({
            "contract": baylee_train::netplay4::student::HEAD_CONTRACT,
            "head": head.identity(),
            "margin": head.margin(),
            "candidates": args.search_student_candidates,
            "counts": st.student,
        })
    });
    summary["grouped_decode"] = if grouped_decode {
        st.grouped.report()
    } else {
        Value::Null
    };
    summary["think_adaptive"] = json!(think_adaptive);
    summary["thinking"] = match think_adaptive {
        Some(_) => st.thinking.report(),
        None => Value::Null,
    };
    summary["random_policy"] = json!(args.random_policy);
    if let Some((_, contract)) = &exploration {
        summary["exploration"] = json!({"contract": contract,
            "explored_decisions": st.exploration_draws, "rule_answers_played": st.exploration_played});
    }
    summary["seer_peeks"] = json!(args.seer_peeks);
    summary["house_foresight"] = json!(args.house_foresight);
    summary["foresight_work"] = json!(args.foresight_work);
    summary["foresight_nodes"] = json!(args.foresight_nodes);
    foresight::close_logs();
    summary["foresight"] = foresight::summary(args.deals);
    summary["house_teacher"] = house_teacher::summary();
    if memory_reset != baylee_train::netplay4::MemoryReset4::Off {
        // Only runs that forget name it, as run.json does: pairing reads it.
        summary["memory_reset"] = json!(memory_reset);
    }
    if let Some(format) = &args.ranked_duel_format {
        summary["ranked_duel_format"] = json!(format);
    }
    if strict_raw {
        summary["strict_raw_policy"] = json!(true);
        summary["net_strict_aborts"] = json!(st.net_strict_aborts);
        if scored_net_rows == 0 {
            summary["net_win_rate"] = Value::Null;
            summary["net_utility_mean"] = Value::Null;
        }
    }
    summary["tactician"] = tactician_setup.as_ref().map_or(Value::Null, |setup| {
        json!({"setup": setup.metadata(), "decisions": st.tactician,
            "latency": tactician::latency(&st.tactician)})
    });
    summary["opponent"] = json!({"model": args.opponent_model, "policy": args.opponent_policy,
        "legacy_v3": args.opponent_legacy_v3});
    summary["model_family"] = json!(
        model_identity
            .as_ref()
            .map_or("v3-expert", |identity| identity.model_family)
    );
    summary["model_identity"] = json!(model_identity);
    summary["collection_contract"] = collection.metadata();
    summary["evaluator_build"] = json!(baylee_build::short());
    summary["evaluator_revision"] = json!(baylee_build::COMMIT);
    summary["evaluator_dirty"] = json!(baylee_build::DIRTY);
    summary["latency_scope"] = json!("decision inference only; observation updates are excluded");
    summary["inference_batch"] = shared_nets.report();
    if let Some(seat) = &deadline_seat {
        summary["latency_scope"] = json!(
            "every native seat question from offer to engine application, or to the engine's refusal \
             of the answer, including passive observation"
        );
        summary["offline_deadline_seat"] = seat.clone();
        summary["offline_deadline_seat"]["latency_scope"] =
            json!("from exposure of the native pending question, including passive observation");
    }
    if args.deck_schedule != DeckSchedule::Fixed {
        // Only another seating names it, so every summary before reads as it did.
        summary["deck_schedule"] = json!(args.deck_schedule.name());
    }
    if let Some(catalog) = &catalog {
        summary["catalog"] = catalog.clone();
        summary["catalog"]["rule_refs_left_out"] = json!(st.rule_refs_left_out);
    }
    if let Some(search) = &search {
        summary["search"] = json!({"config": search, "counts": st.search.report(),
            "latency_scope": "searched_ms is the wall time of each searched decision, \
                forks and rollouts included; latency_ms leaves searched decisions out"});
    }
    if args.offline_deadline_seat && search.is_some() {
        summary["search"]["latency_scope"] = json!(
            "searched_ms measures the selected search's wall time; latency_ms includes all seat \
             answers, applied or refused"
        );
    }
    if collection.purpose == collector::Purpose::FailureTerminalResearchV1 {
        // The evaluation aggregate has an MTG denominator and cannot summarize
        // censored research episodes. Preserve every attempt in the named ledger.
        summary = json!({"collection_contract":collection.metadata(),"attempts":st.deal_details,
            "planned_attempts":args.deals,"recorded_attempts":st.deals_completed,
            "evaluator_revision":baylee_build::COMMIT,"evaluator_dirty":baylee_build::DIRTY,
            "status":"unadmitted_native_collection_only"});
    }

    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&out, serde_json::to_vec_pretty(&summary)?)?;
    if collection.purpose != collector::Purpose::Evaluation {
        let directory = args.record_out.as_ref().context("collection output")?;
        baylee_train_ops::files::atomic_json(
            &directory.join("run.complete.json"),
            &json!({
            "version":if collection.purpose == collector::Purpose::FailureTerminalResearchV1 {2}else{1},
            "purpose":collection.purpose,"source_run_sha256":run_metadata_sha,
            "games_index_sha256":shadow::sha(&fs::read(directory.join("games.jsonl"))?),
            "recorded_deals":st.deals_completed,"planned_deals":args.deals}),
        )?;
    }
    if collection.purpose == collector::Purpose::FailureTerminalResearchV1 {
        eprintln!(
            "[eval4] unadmitted failure-terminal research: {} attempts, summary={}",
            st.deals_completed,
            out.display()
        );
        return Ok(());
    }
    eprintln!(
        "[eval4] seats={} teams={:?} K={} against={} deals={} games={} won={} | net_win={:.1}% of rows (u={:.3}, caps={}) base_u={:?} delta={:?} | p50={:.1}ms p95={:.1}ms fb={} refused={} ({:.1}s)",
        args.seats,
        args.teams,
        args.thinking_steps,
        args.against,
        st.deals_completed,
        game_counts["games"],
        game_counts["game_wins"],
        net_win_rate * 100.0,
        net_u_mean,
        st.net_answer_caps,
        base_u_mean,
        delta,
        pct(0.50),
        pct(0.95),
        st.house_fallbacks,
        st.refused,
        started.elapsed().as_secs_f64(),
    );
    if let Some(config) = search_config {
        let counts = &st.search;
        eprintln!(
            "[eval4] search K,P,H={},{},{} {:?} | deny={} decisions={} searched={} changed={} changes={:?} skipped={:?} refused={:?}",
            config.candidates(),
            config.particles(),
            config.horizon(),
            config.selection(),
            config.deny(),
            counts.decisions,
            counts.searched,
            counts.changed,
            counts.changes,
            counts.skipped,
            counts.refused,
        );
    }
    Ok(())
}

include!("provenance.rs");
