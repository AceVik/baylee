//! Content-bound admission of complete on-policy learner histories.
//!
//! This checks technical provenance, not playing strength. The separate `PyTorch`
//! audit must reconstruct every selected behavior log probability before updating.
mod rows;
#[cfg(test)]
mod tests;

use crate::files;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path, PathBuf},
};

/// The converter certifies all options of each admitted categorical menu.
pub const ACTION_PROBABILITY_CONTRACT: &str = "injective_categorical_menu_v1";

/// [`ACTION_PROBABILITY_CONTRACT`], and beside it every attacker subset and
/// every blocker assignment whose probability is its own draw's
/// ([`ProbabilityContract::Combat`]).
pub const COMBAT_PROBABILITY_CONTRACT: &str = "injective_categorical_menu_exact_combat_v2";

/// [`COMBAT_PROBABILITY_CONTRACT`], and beside it the single choices whose
/// one alias is a land's intrinsic mana beside its own indexed activation
/// ([`ProbabilityContract::CombatMana`]).
pub const MANA_PROBABILITY_CONTRACT: &str = "injective_categorical_menu_exact_combat_mana_v3";

/// `PendingKind4::DeclareAttackers` (`baylee-train`): the one subset question
/// [`ProbabilityContract::Combat`] certifies.
pub const ATTACKERS_PENDING_KIND: u8 = 5;
/// `PendingKind4::DeclareBlockers` (`baylee-train`): the one pair question.
pub const BLOCKERS_PENDING_KIND: u8 = 6;

/// Which decisions of a collection carry a behaviour probability. A dataset,
/// its collection and its receipt name one, so collections recorded under
/// two never meet in one dataset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ProbabilityContract {
    /// [`ACTION_PROBABILITY_CONTRACT`]: single choices whose whole menu maps
    /// one to one onto actions, and nothing else. What a conversion that
    /// names no contract reads, and what every research conversion keeps.
    #[default]
    Categorical,
    /// [`COMBAT_PROBABILITY_CONTRACT`]: those, and the attackers' subsets and
    /// the blockers' assignments whose every draw decodes to exactly itself,
    /// legal, and whose probability is the product of the sampler's
    /// Bernoulli terms over the draw's free entries
    /// (`baylee_train::features4::supports_combat_probability4`). Such a
    /// frame has at least one free entry.
    Combat,
    /// [`MANA_PROBABILITY_CONTRACT`]: those, and the single choices whose one
    /// alias is a land's CR 305.6 intrinsic mana (`ActivateManaAbility`)
    /// beside an indexed activation of the same land, outside payments and
    /// casts (`baylee_train::features4::supports_single_probability4`). What
    /// it certifies is the probability of the recorded answer, the menu index
    /// the sampler drew: two indices may share one effect, each keeps its
    /// own probability, and the collector writes the drawn index beside the
    /// step for the converter to check against the recorded answer's.
    CombatMana,
}

impl ProbabilityContract {
    /// What a collector of this build records an on-policy collection under.
    pub const COLLECTED: Self = Self::CombatMana;

    /// The contract's name in run, dataset, collection and receipt.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Categorical => ACTION_PROBABILITY_CONTRACT,
            Self::Combat => COMBAT_PROBABILITY_CONTRACT,
            Self::CombatMana => MANA_PROBABILITY_CONTRACT,
        }
    }

    /// The contract a name says, `None` for any other name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        [Self::Categorical, Self::Combat, Self::CombatMana]
            .into_iter()
            .find(|contract| contract.name() == name)
    }

    /// The contract a JSON field says, `None` for a missing or unknown one.
    #[must_use]
    pub fn of(value: &Value) -> Option<Self> {
        value.as_str().and_then(Self::from_name)
    }

    /// Whether attackers' subsets and blockers' pairs may carry a probability.
    #[must_use]
    pub const fn certifies_combat(self) -> bool {
        matches!(self, Self::Combat | Self::CombatMana)
    }

    /// Whether a single choice whose one alias is a land's intrinsic mana
    /// beside its own indexed activation may carry the drawn index's
    /// probability.
    #[must_use]
    pub const fn certifies_mana_aliases(self) -> bool {
        matches!(self, Self::CombatMana)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
#[allow(
    clippy::struct_field_names,
    reason = "wire ABI uses seat and game_id throughout the dataset"
)]
struct Seat {
    seat: u8,
    role: String,
    #[serde(default)]
    checkpoint_sha256: Option<String>,
    #[serde(default)]
    thinking_steps: Option<u8>,
    #[serde(default)]
    temperature: Option<f64>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
#[allow(
    clippy::struct_field_names,
    reason = "wire ABI game_id must match converted trajectory records"
)]
struct Game {
    game_id: u32,
    source_run_sha256: String,
    record_sha256: String,
    source_game: String,
    complete: bool,
    capped: bool,
    fallback_answers: u64,
    refused_answers: u64,
    unencoded_decisions: u64,
    seats: Vec<Seat>,
    /// The learner's rule-proposal exploration, when it explored
    /// (`crate::exploration`); absent in every other manifest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    behavior_mixture: Option<GameMixture>,
}

/// What a game's manifest says of its learner's exploration.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct GameMixture {
    contract: String,
    pub(super) epsilon: f64,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Collection {
    version: u32,
    purpose: String,
    source_checkpoint_sha256: String,
    precision: String,
    mode: String,
    policy_provenance_version: u32,
    sampling_version: u32,
    action_probability_contract: String,
    /// Relative dataset file names with content seals, published by conversion.
    dataset_files: BTreeMap<String, String>,
    games: Vec<Game>,
    /// Source games conversion left out on request (`--exclude-unclean-games`),
    /// each recorded with its run, key and reason; never part of `games`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    excluded_games: Vec<Value>,
}

pub(super) fn dataset_file(root: &Path, name: &str) -> Result<PathBuf> {
    let path = Path::new(name);
    ensure!(
        !name.is_empty() && path.components().all(|c| matches!(c, Component::Normal(_))),
        "invalid dataset-relative path"
    );
    let result = root.join(path).canonicalize()?;
    ensure!(
        result.starts_with(root.canonicalize()?),
        "dataset file escapes its root"
    );
    Ok(result)
}

fn shard_paths(root: &Path, meta: &Value) -> Result<Vec<PathBuf>> {
    let mut names = BTreeSet::new();
    meta["train_shards"]
        .as_array()
        .context("train_shards missing")?
        .iter()
        .map(|name| {
            let name = name.as_str().context("non-string shard name")?;
            ensure!(
                Path::new(name).components().count() == 1 && names.insert(name),
                "duplicate or nested shard name"
            );
            dataset_file(root, &format!("train/{name}"))
        })
        .collect()
}

/// Match the existing `PyTorch` dataset cache identity while separately sealing content.
/// # Errors
/// Rejects missing or invalid metadata/shards and filesystem timestamps.
pub fn dataset_fingerprint(root: &Path) -> Result<String> {
    let metadata = fs::read(root.join("meta.json"))?;
    let meta: Value = serde_json::from_slice(&metadata)?;
    let mut hash = Sha256::new();
    hash.update(&metadata);
    for path in shard_paths(root, &meta)? {
        let stat = path.metadata()?;
        let nanos = stat
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos();
        let name = path
            .file_name()
            .context("shard name")?
            .to_str()
            .context("non-UTF8 shard name")?;
        hash.update(format!("{name}:{}:{nanos}", stat.len()));
    }
    Ok(files::hex(&hash.finalize()))
}

/// Seal every model input and training shard required by policy admission.
/// # Errors
/// Rejects missing, escaping or concurrently modified dataset files.
pub fn seal_dataset_files(root: &Path, meta: &Value) -> Result<BTreeMap<String, String>> {
    let mut paths = vec![
        "meta.json".to_owned(),
        "card_structure.json".to_owned(),
        "card_dsl.bin".to_owned(),
        "card_dsl_back.bin".to_owned(),
        "token_dsl.bin".to_owned(),
    ];
    for name in meta["train_shards"]
        .as_array()
        .context("train_shards missing")?
    {
        paths.push(format!(
            "train/{}",
            name.as_str().context("invalid shard name")?
        ));
    }
    let digests = files::ordered_map(&paths, |name| files::sha256(&dataset_file(root, name)?))?;
    Ok(paths.into_iter().zip(digests).collect())
}

/// Shards decoded at once by [`admit`]: their rows are held until observed.
const DECODED_SHARDS: usize = 64;

/// The collection's declared contract: a raw, float32, on-policy training
/// collection collected from `source_sha`.
fn check_contract(collection: &Collection, source_sha: &str) -> Result<()> {
    ensure!(
        collection.version == 1
            && collection.purpose == "on_policy_training"
            && collection.mode == "raw"
            && collection.precision == "float32"
            && collection.policy_provenance_version == 2
            && collection.sampling_version == 2
            && ProbabilityContract::from_name(&collection.action_probability_contract).is_some(),
        "incompatible or non-training collection contract"
    );
    ensure!(
        collection.source_checkpoint_sha256 == source_sha,
        "collection policy differs from source checkpoint"
    );
    Ok(())
}

/// Every excluded game is well formed and not also a kept game.
fn check_excluded(collection: &Collection) -> Result<()> {
    for excluded in &collection.excluded_games {
        let (Some(run), Some(key), Some(reason)) = (
            excluded["source_run_sha256"].as_str(),
            excluded["source_game"].as_str(),
            excluded["reason"].as_str(),
        ) else {
            bail!("malformed excluded game record");
        };
        ensure!(
            excluded["kind"] == "excluded_unclean_game" && !key.is_empty() && !reason.is_empty(),
            "malformed excluded game record"
        );
        ensure!(
            !collection
                .games
                .iter()
                .any(|game| game.source_run_sha256 == run && game.source_game == key),
            "excluded game {key} is also a kept game"
        );
    }
    Ok(())
}

/// A lowercase hexadecimal SHA-256 digest.
fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

/// One seat of a game: its role and, for a learner or a neural opponent, the
/// checkpoint identity it played. Returns whether the seat is the learner.
fn check_seat(seat: &Seat, source_sha: &str) -> Result<bool> {
    ensure!(
        matches!(
            seat.role.as_str(),
            "learner" | "historical" | "self_play" | "house"
        ),
        "unknown actor role"
    );
    if seat.role == "learner" {
        ensure!(
            seat.checkpoint_sha256.as_deref() == Some(source_sha)
                && seat.thinking_steps == Some(2)
                && seat.temperature.is_some_and(|t| (t - 0.7).abs() < 1e-6),
            "learner source/depth/temperature mismatch"
        );
    } else if seat.role != "house" {
        ensure!(
            seat.checkpoint_sha256.as_deref().is_some_and(is_sha256_hex),
            "missing neural opponent identity"
        );
    }
    Ok(seat.role == "learner")
}

/// Identities seen so far across a collection's kept games.
#[derive(Default)]
struct Seen<'a> {
    games: BTreeSet<u32>,
    source_games: BTreeSet<(&'a String, &'a String)>,
    roles: BTreeMap<(u32, u8), Seat>,
}

/// One kept game: identity, completeness, seats and behaviour mixture.
fn check_game<'a>(game: &'a Game, source_sha: &str, seen: &mut Seen<'a>) -> Result<()> {
    ensure!(
        !game.source_game.is_empty()
            && [&game.source_run_sha256, &game.record_sha256]
                .iter()
                .all(|s| is_sha256_hex(s)),
        "missing original collection/record identity"
    );
    ensure!(
        seen.source_games
            .insert((&game.source_run_sha256, &game.source_game)),
        "duplicate original source game"
    );
    ensure!(
        seen.games.insert(game.game_id)
            && game.complete
            && !game.capped
            && game.fallback_answers == 0
            && game.refused_answers == 0
            && game.unencoded_decisions == 0,
        "duplicate, incomplete, refused, capped or fallback game {}",
        game.game_id
    );
    ensure!((2..=8).contains(&game.seats.len()), "invalid seat count");
    let mut learner = false;
    for seat in &game.seats {
        ensure!(
            usize::from(seat.seat) < game.seats.len()
                && seen
                    .roles
                    .insert((game.game_id, seat.seat), seat.clone())
                    .is_none(),
            "invalid or duplicate seat"
        );
        learner |= check_seat(seat, source_sha)?;
    }
    ensure!(learner, "game has no learner");
    if let Some(mixture) = &game.behavior_mixture {
        ensure!(
            mixture.contract == crate::exploration::CONTRACT,
            "unknown behaviour mixture contract in game {}",
            game.game_id
        );
        crate::exploration::validate_epsilon(mixture.epsilon)?;
    }
    Ok(())
}

fn collection_roles(
    collection: &Collection,
    source_sha: &str,
) -> Result<BTreeMap<(u32, u8), Seat>> {
    check_contract(collection, source_sha)?;
    check_excluded(collection)?;
    let mut seen = Seen::default();
    for game in &collection.games {
        check_game(game, source_sha, &mut seen)?;
    }
    ensure!(!seen.games.is_empty(), "empty collection");
    Ok(seen.roles)
}

/// The dataset's exploration: each exploring game's mixture and the
/// proposer table its frames index. A dataset declares it exactly when some
/// game of its manifest explored.
fn mixtures(collection: &Collection, meta: &Value) -> Result<rows::Mixtures> {
    let games: BTreeMap<u32, GameMixture> = collection
        .games
        .iter()
        .filter_map(|game| Some((game.game_id, game.behavior_mixture.clone()?)))
        .collect();
    let declared = &meta["behavior_mixture"];
    if games.is_empty() {
        ensure!(
            declared.is_null(),
            "a behaviour mixture in a dataset whose games declare none"
        );
        return Ok(rows::Mixtures::default());
    }
    ensure!(
        declared["version"] == 1
            && declared["contract"] == crate::exploration::CONTRACT
            && declared["supervised_policy_weight"] == 0.0,
        "an exploring collection's dataset must declare its behaviour mixture"
    );
    let proposers: Vec<String> = serde_json::from_value(declared["proposers"].clone())
        .context("behaviour mixture proposers")?;
    crate::exploration::validate_proposers(&proposers)?;
    Ok(rows::Mixtures {
        games,
        proposers: proposers.len(),
    })
}

/// Audit raw rows and publish a receipt bound to the model, roles and dataset bytes.
/// # Errors
/// Rejects roleless/off-policy data, malformed action masks, broken histories,
/// source mismatches, incomplete games or files changed while auditing.
pub fn admit(root: &Path, checkpoint: &Path, collection_path: &Path) -> Result<Value> {
    let source_sha = files::sha256(checkpoint)?;
    let collection_sha = files::sha256(collection_path)?;
    let collection: Collection = serde_json::from_slice(&fs::read(collection_path)?)?;
    let roles = collection_roles(&collection, &source_sha)?;
    let contract = ProbabilityContract::from_name(&collection.action_probability_contract)
        .context("collection action probability contract")?;
    let meta = files::read_json(&root.join("meta.json"))?;
    ensure!(
        meta["trajectory_version"] == 2
            && meta["sampling_version"] == 2
            && meta["policy_provenance_version"] == 2
            && meta["action_probability_contract"] == contract.name()
            && matches!(meta["encoder_version"].as_u64(), Some(7..=11)),
        "dataset trajectory/encoder/provenance contract mismatch"
    );
    ensure!(
        meta["ppo_eligible"] != false
            && !meta
                .as_object()
                .context("metadata object")?
                .keys()
                .any(|k| k.starts_with("llm_bc_") || k.starts_with("shadow_bc_")),
        "BC-only data cannot enter PPO"
    );
    ensure!(
        meta["val_shards"].as_array().is_some_and(Vec::is_empty),
        "on-policy admission requires an unsplit collection"
    );
    let inputs = seal_dataset_files(root, &meta)?;
    crate::trajectory::contracts::validate_encoder_rows(root, &meta)?;
    ensure!(
        inputs == collection.dataset_files,
        "collection dataset seals do not match actual inputs"
    );
    let mixtures = mixtures(&collection, &meta)?;
    let fingerprint = dataset_fingerprint(root)?;
    let mut histories = BTreeMap::<(u32, u8), rows::History>::new();
    // Decoding is the cost and needs no history, so it runs on every core;
    // the rows are then observed in shard and frame order, as one reader would.
    for shards in shard_paths(root, &meta)?.chunks(DECODED_SHARDS) {
        let decoded = files::ordered_map(shards, |path| {
            let mut rows = Vec::new();
            crate::trajectory::read_shard(path, |value| {
                rows.push(serde_json::from_value::<rows::Row>(value)?);
                Ok(())
            })?;
            Ok(rows)
        })?;
        for row in decoded.iter().flatten() {
            let key = (row.game_id, row.seat);
            let role = roles.get(&key).context("unbound game/seat in dataset")?;
            histories
                .entry(key)
                .or_default()
                .observe(row, role, &mixtures, contract)?;
        }
    }
    ensure!(
        histories.keys().eq(roles.keys()),
        "missing or extra seat observation history"
    );
    let mut admitted = Vec::new();
    let mut decisions = 0_u64;
    let (mut explored, mut played) = (0_u64, 0_u64);
    for (key, history) in &histories {
        ensure!(
            history.terminal && history.frames > 0,
            "unterminated observation history"
        );
        if roles[key].role == "learner" && history.decisions > 0 {
            admitted.push(json!({"game_id":key.0,"seat":key.1}));
            decisions += history.decisions;
        }
        explored += history.explored;
        played += history.rule_played;
    }
    ensure!(
        decisions > 0 && !admitted.is_empty(),
        "no stochastic learner choices"
    );
    let learner_games: BTreeSet<_> = admitted.iter().map(|key| key["game_id"].as_u64()).collect();
    ensure!(
        learner_games.len() == collection.games.len(),
        "collection contains a game without stochastic learner choices"
    );
    ensure!(
        seal_dataset_files(root, &meta)? == inputs
            && files::sha256(checkpoint)? == source_sha
            && files::sha256(collection_path)? == collection_sha
            && dataset_fingerprint(root)? == fingerprint,
        "inputs changed during admission"
    );
    let mut receipt = json!({"version":1,"admitted":true,"source_checkpoint_sha256":source_sha,"dataset_fingerprint":fingerprint,"collection_contract":{"mode":"raw","actor_role":"learner","precision":"float32","thinking_steps":2,"temperature":0.7,"action_probability_contract":contract.name()},"admitted_learner_histories":admitted,"completed_games":collection.games.len(),"learner_histories":admitted.len(),"decisions":decisions,"excluded_invalid_games":0,"dataset_files":inputs,"collection_manifest":collection_path.canonicalize()?,"collection_manifest_sha256":collection_sha,"probability_replay_required":true});
    if !mixtures.games.is_empty() {
        // Only exploring collections name it, so other receipts stay as they were.
        receipt["behavior_mixture"] = json!({"contract":crate::exploration::CONTRACT,
            "exploring_games":mixtures.games.len(),"explored_decisions":explored,
            "rule_answers_played":played,"checked":"ln mu = ln((1 - eps) pi + eps 1[a = R]) per frame",
            "supervised_policy_weight":0.0});
    }
    Ok(receipt)
}

/// Recheck a previously issued receipt before a `PyTorch` process consumes it.
/// # Errors
/// Rejects any changed source, input, role manifest or receipt field.
pub fn verify(root: &Path, checkpoint: &Path, receipt: &Path) -> Result<Value> {
    let saved = files::read_json(receipt)?;
    let path = saved["collection_manifest"]
        .as_str()
        .context("missing bound collection manifest")?;
    let actual = admit(root, checkpoint, Path::new(path))?;
    ensure!(
        actual == saved,
        "admission receipt no longer matches actual inputs"
    );
    Ok(actual)
}
