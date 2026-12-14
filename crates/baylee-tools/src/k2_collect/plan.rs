//! The block plan: which games one `eval4` invocation plays, and the default
//! plan of round 0 (Kritiker 2 plan §3.2: 30,000 games, 10,000 per format,
//! opponents Expert 50 / Steady 20 / Sharp 15 / Novice 5 / Casual 5 / self 5 %,
//! half argmax and half T 0.7, Commander seat counts after the live census).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail, ensure};
use serde::{Deserialize, Serialize};

use super::drive::check_id;
use super::pool::{Blocklist, BlocklistSpec, PoolSpec};

/// The formats of the collection and the `--shape` of each.
pub const FORMATS: [(&str, &str); 3] = [
    ("standard", "constructed"),
    ("highlander", "highlander"),
    ("commander", "commander"),
];

/// Opponents: the house levels the live instances play (no Seher), the base net itself and, in a generation's
/// plan, the earlier net it is measured against (`terra11`: terra11-main, `--opponent-net`).
pub const OPPONENTS: [&str; 7] = ["expert", "steady", "sharp", "novice", "casual", "self", "terra11"];

/// Share of the games per opponent, percent (plan §3.2).
const MIX: [(&str, u64); 6] = [
    ("expert", 50),
    ("steady", 20),
    ("sharp", 15),
    ("novice", 5),
    ("casual", 5),
    ("self", 5),
];

/// Share of the games per opponent of RL generation 1 (Selbstlernen-Plan 3.3), percent: Expert 45, Steady 15,
/// Sharp 15, Novice and Casual 5 together, self-play 10, terra11-main 10. No Seher.
const MIX_G1: [(&str, f64); 7] = [
    ("expert", 45.0),
    ("steady", 15.0),
    ("sharp", 15.0),
    ("novice", 2.5),
    ("casual", 2.5),
    ("self", 10.0),
    ("terra11", 10.0),
];

/// What a plan is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Profile {
    /// Round 0 of Kritiker 2: the base net's games for the critic, half argmax, FP16 records.
    #[default]
    R0,
    /// RL generation 1: on-policy games at T 0.7 for PPO, two seats only (eval4's on-policy collection takes no more).
    G1,
}

/// First seed of the games of RL generation 1; round 0 ends below 106,400,000.
pub const G1_SEED_BASE: u64 = 110_000_001;

/// Seeds of the G1 play gate (`rl/g1` kernel): 2,048 deals per format and opponent level, a cell each. Never collected on.
#[cfg_attr(not(test), allow(dead_code, reason = "documents the span `pool::BLOCKED_SEEDS` holds"))]
pub const G1_GATE_SEEDS: (u64, u64) = (98_200_001, 98_300_000);

/// Seeds of a block lie in `first_seed..first_seed + SEED_STRIDE`; blocks are that far apart.
pub const SEED_STRIDE: u64 = 100_000;

/// First seed of round 0 (the C0 measurements used `99_100_001`; the gates are below `98_100_000`).
pub const R0_SEED_BASE: u64 = 99_200_001;

/// First seed of smoke blocks, below every gate and every round (they were at 99.9 M, inside round 0: bug B33).
pub const SMOKE_SEED_BASE: u64 = 96_000_001;

/// Last seed round 0 can use (its blocks lie below this); no later generation may collect in `R0_SEED_BASE..=R0_SEED_END`.
pub const R0_SEED_END: u64 = 106_400_000;

/// How the net picks its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Temperature 0 (how the gates are played).
    Argmax,
    /// Temperature 0.7 (how PPO collects).
    T07,
}

impl Mode {
    fn temperature(self) -> &'static str {
        match self {
            Self::Argmax => "0",
            Self::T07 => "0.7",
        }
    }

    fn tag(self) -> &'static str {
        match self {
            Self::Argmax => "argmax",
            Self::T07 => "t07",
        }
    }
}

/// One eval4 invocation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    /// Folder name on the remote and below `--out`.
    pub id: String,
    /// `standard`, `highlander` or `commander`.
    pub format: String,
    /// One of [`OPPONENTS`].
    pub opponent: String,
    /// Seats at the table, 2 to 8.
    pub seats: usize,
    /// Argmax or T 0.7.
    pub mode: Mode,
    /// Games (deals) played.
    pub deals: u64,
    /// `--first-seed`; the block owns `first_seed..first_seed + SEED_STRIDE`.
    pub first_seed: u64,
    /// `--deal-offset`.
    #[serde(default)]
    pub deal_offset: u64,
    /// `--generated`: generated decks beside the pool (cannot take deck weights).
    #[serde(default)]
    pub generated: usize,
}

/// The plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    /// `k2-plan/1`.
    pub schema: String,
    /// The remote folder of the round (`r0`).
    pub round: String,
    /// Deck manifests per format.
    pub pools: std::collections::BTreeMap<String, Vec<PoolSpec>>,
    /// Weight of a live deck against an implemented one in the draw.
    pub live_weight: u64,
    /// Refuse decks that overlap a gate deck. Off by default: the gates seat the live and
    /// implemented decks by design, and what is held out is their deals and seeds.
    #[serde(default)]
    pub block_gate_decks: bool,
    /// Draw share of all generated decks, percent of that of all implemented decks.
    #[serde(default = "hundred")]
    pub gen_ratio_pct: u64,
    /// Additions to the built-in blocklist.
    #[serde(default)]
    pub blocklist: BlocklistSpec,
    /// What it says: per cell, how the games were allocated.
    #[serde(default)]
    pub notes: Vec<String>,
    /// The blocks in order.
    pub blocks: Vec<Block>,
}

fn hundred() -> u64 {
    100
}

/// The `--shape` of a format name.
///
/// # Errors
/// An unknown format.
pub fn shape_of(format: &str) -> Result<&'static str> {
    FORMATS
        .iter()
        .find(|(f, _)| *f == format)
        .map(|(_, s)| *s)
        .with_context(|| format!("format {format:?}: standard, highlander or commander"))
}

impl Plan {
    /// Checks every block: ids, formats, opponents, seats, and seeds disjoint from
    /// each other and from the blocklist.
    ///
    /// # Errors
    /// The first block that is wrong.
    pub fn validate(&self, blocklist: &Blocklist) -> Result<()> {
        ensure!(self.schema == "k2-plan/1", "plan schema {:?}", self.schema);
        check_id(&self.round)?;
        ensure!(!self.blocks.is_empty(), "the plan has no block");
        let mut ids = BTreeSet::new();
        let mut spans: Vec<(u64, u64, &str)> = Vec::new();
        for b in &self.blocks {
            check_id(&b.id)?;
            ensure!(ids.insert(b.id.as_str()), "block id {} twice", b.id);
            shape_of(&b.format)?;
            ensure!(
                OPPONENTS.contains(&b.opponent.as_str()),
                "block {}: opponent {:?}",
                b.id,
                b.opponent
            );
            ensure!(
                (2..=8).contains(&b.seats),
                "block {}: {} seats",
                b.id,
                b.seats
            );
            ensure!(
                b.deals > 0 && b.deals <= SEED_STRIDE,
                "block {}: {} deals",
                b.id,
                b.deals
            );
            ensure!(
                self.pools.get(&b.format).is_some_and(|p| !p.is_empty()),
                "block {}: no deck pool for {}",
                b.id,
                b.format
            );
            ensure!(
                b.generated == 0 || b.seats == 2,
                "block {}: generated decks only at two seats",
                b.id
            );
            let (first, last) = (b.first_seed, b.first_seed + b.deal_offset + b.deals);
            blocklist.check_seeds(&format!("block {}", b.id), first, last)?;
            blocklist.check_seeds(
                &format!("block {} (policy seed)", b.id),
                policy_seed(b),
                policy_seed(b),
            )?;
            if let Some((_, _, other)) = spans.iter().find(|(a, z, _)| first <= *z && *a <= last) {
                bail!("blocks {other} and {} share seeds", b.id);
            }
            spans.push((first, last, b.id.as_str()));
        }
        Ok(())
    }

    /// Games per format, opponent and seat count, for the dry run.
    #[must_use]
    pub fn totals(&self) -> std::collections::BTreeMap<String, u64> {
        let mut t = std::collections::BTreeMap::new();
        for b in &self.blocks {
            *t.entry(format!("{} / {} / {} seats", b.format, b.opponent, b.seats))
                .or_default() += b.deals;
        }
        t
    }
}

/// The policy seed of a block (C0's rule: the deal seed plus 116).
#[must_use]
pub fn policy_seed(b: &Block) -> u64 {
    b.first_seed + 116
}

/// What the eval4 command line needs besides the block.
#[derive(Clone, Debug)]
pub struct Settings {
    /// The base policy's ONNX export directory.
    pub net: PathBuf,
    /// `float16` or `float32`.
    pub precision: String,
    /// Games in flight (`--threads`), capped by the block's games.
    pub threads: usize,
    /// `--inference-batch`.
    pub batch: usize,
    /// `--inference-servers`.
    pub servers: usize,
    /// `--max-decisions`.
    pub max_decisions: u64,
    /// More eval4 arguments, verbatim.
    pub extra: Vec<String>,
    /// The FP32 export of the net the `terra11` blocks play against.
    pub opponent_net: Option<PathBuf>,
}

/// The pool files eval4 reads for a block's format.
#[derive(Clone, Debug)]
pub struct PoolFiles {
    /// The derived manifest.
    pub manifest: PathBuf,
    /// The weights file.
    pub weights: PathBuf,
}

/// The eval4 command line of a block: a collection of the base net (raw policy,
/// 2 thinking steps) on `train` decks, with records. The records are
/// `evaluation`-purpose records, which the critic's conversion reads (round 0
/// trains only the critic). eval4's `on-policy-training` purpose, the one PPO
/// admission reads, needs FP32, T 0.7 and two seats, so only such blocks ask for
/// it (`--precision float32`); eval4 refuses it otherwise.
///
/// # Errors
/// An unknown format.
pub fn eval4_args(s: &Settings, b: &Block, pool: &PoolFiles, dir: &Path) -> Result<Vec<String>> {
    let mut a: Vec<String> = Vec::new();
    let mut put = |flag: &str, value: &str| {
        a.push(flag.to_owned());
        a.push(value.to_owned());
    };
    put("--model", &s.net.display().to_string());
    put("--precision", &s.precision);
    put("--thinking-steps", "2");
    put("--temperature", b.mode.temperature());
    put("--seats", &b.seats.to_string());
    put("--deals", &b.deals.to_string());
    put("--deal-offset", &b.deal_offset.to_string());
    put("--generated", &b.generated.to_string());
    put("--shape", shape_of(&b.format)?);
    put("--decks-manifest", &pool.manifest.display().to_string());
    put("--deck-split", "train");
    put(
        "--deck-schedule",
        if b.seats == 2 { "round-robin" } else { "fixed" },
    );
    put("--first-seed", &b.first_seed.to_string());
    put("--policy-seed", &policy_seed(b).to_string());
    put("--max-decisions", &s.max_decisions.to_string());
    put(
        "--threads",
        &s.threads
            .min(usize::try_from(b.deals).unwrap_or(usize::MAX))
            .max(1)
            .to_string(),
    );
    put("--inference-batch", &s.batch.to_string());
    put("--inference-servers", &s.servers.to_string());
    put("--record-out", &dir.join("records").display().to_string());
    put("--out", &dir.join("eval.json").display().to_string());
    if b.generated == 0 {
        put("--deck-weights", &pool.weights.display().to_string());
    }
    if b.opponent == "self" {
        put("--opponent-role", "self-play");
    } else if b.opponent == "terra11" {
        let net = s
            .opponent_net
            .as_ref()
            .context("a terra11 block needs --opponent-net (terra11-main's FP32 export)")?;
        put("--opponent-role", "historical");
        put("--opponent-model", &net.display().to_string());
    } else {
        put("--against", &b.opponent);
    }
    if b.mode == Mode::T07 && b.seats == 2 && s.precision == "float32" {
        put("--collection-purpose", "on-policy-training");
    }
    a.push("--raw-policy".into());
    a.push("--no-baseline".into());
    a.extend(s.extra.iter().cloned());
    Ok(a)
}

/// The id of block `n` of a cell.
fn block_id(
    prefix: &str,
    format: &str,
    opponent: &str,
    mode: Mode,
    seats: usize,
    n: usize,
) -> String {
    let f = &format[..3];
    format!("{prefix}{f}-{opponent}-{}-s{seats}-{n:03}", mode.tag())
}

/// Splits `total` into `parts` near-equal parts, the larger first.
fn split_even(total: u64, parts: u64) -> Vec<u64> {
    (0..parts)
        .map(|i| total / parts + u64::from(i < total % parts))
        .collect()
}

/// Largest-remainder allocation of `total` over `weights`.
#[allow(clippy::cast_precision_loss, reason = "game counts are far below 2^52")]
fn apportion(total: u64, weights: &[f64]) -> Vec<u64> {
    let sum: f64 = weights.iter().sum();
    let exact: Vec<f64> = weights.iter().map(|w| total as f64 * w / sum).collect();
    let mut out: Vec<u64> = exact.iter().map(|x| x.floor() as u64).collect();
    let mut order: Vec<usize> = (0..weights.len()).collect();
    order.sort_by(|&a, &b| {
        (exact[b] - exact[b].floor())
            .total_cmp(&(exact[a] - exact[a].floor()))
            .then(a.cmp(&b))
    });
    let short = total - out.iter().sum::<u64>();
    for &i in order.iter().take(short as usize) {
        out[i] += 1;
    }
    out
}

/// The seat-count shares of a format: `(seats, share)`. Commander follows the
/// live census (`games_by_seat_count`), but 3 and 4 seats never fall below
/// `floor` each, or the calibration cells of Platt per seat count stay empty.
#[must_use]
pub fn seat_shares(
    format: &str,
    census: Option<&serde_json::Value>,
    floor: f64,
) -> Vec<(usize, f64)> {
    if format != "commander" {
        return vec![(2, 1.0)];
    }
    let count = |seats: u64| -> f64 {
        census
            .and_then(|c| c["games_by_seat_count"].as_array())
            .map_or(0.0, |rows| {
                rows.iter()
                    .filter(|r| r["format"] == "Commander" && r["seats"].as_u64() == Some(seats))
                    .filter_map(|r| r["games"].as_f64())
                    .sum()
            })
    };
    let all: f64 = (2..=8).map(count).sum();
    let live = |seats: u64| if all > 0.0 { count(seats) / all } else { 0.0 };
    let (three, four) = (live(3).max(floor), live(4).max(floor));
    vec![(2, 1.0 - three - four), (3, three), (4, four)]
}

/// Options of the default plan.
#[derive(Clone, Debug)]
pub struct DefaultPlan {
    /// Games over all formats.
    pub games: u64,
    /// The most games of one block (cells above it are split evenly).
    pub block_games: u64,
    /// Block id prefix (`smoke-` for smoke plans).
    pub prefix: String,
    /// The round folder.
    pub round: String,
    /// First seed of block 0.
    pub seed_base: u64,
    /// The live census (`h1/census.json`), if read.
    pub census: Option<serde_json::Value>,
    /// Least share of 3 and 4 seat tables in Commander.
    pub seat_floor: f64,
    /// Deck manifests per format.
    pub pools: std::collections::BTreeMap<String, Vec<PoolSpec>>,
    /// Live deck weight.
    pub live_weight: u64,
    /// Generated:implemented draw share, percent.
    pub gen_ratio_pct: u64,
    /// Refuse decks that overlap a gate deck.
    pub block_gate_decks: bool,
    /// Blocklist additions.
    pub blocklist: BlocklistSpec,
    /// Generated decks per block.
    pub generated: usize,
    /// Round 0 or generation 1.
    pub profile: Profile,
}

/// The default plan: formats equal, then opponent, mode (half and half) and
/// seat count by largest remainder, each cell cut into blocks of at most `block_games`.
///
/// # Errors
/// A block cap of zero.
#[allow(clippy::cast_precision_loss, reason = "game counts are far below 2^52")]
pub fn default_plan(o: &DefaultPlan) -> Result<Plan> {
    ensure!(o.block_games > 0, "a block holds at least one game");
    let mut blocks = Vec::new();
    let mut notes = Vec::new();
    let per_format = apportion(o.games, &[1.0, 1.0, 1.0]);
    for ((format, _), games) in FORMATS.iter().zip(per_format) {
        let seats = if o.profile == Profile::G1 {
            vec![(2, 1.0)]
        } else {
            seat_shares(format, o.census.as_ref(), o.seat_floor)
        };
        let mut cells: Vec<(&str, Mode, usize)> = Vec::new();
        let mut weights: Vec<f64> = Vec::new();
        let mix: Vec<(&str, f64)> = match o.profile {
            Profile::R0 => MIX.iter().map(|&(opp, pct)| (opp, pct as f64)).collect(),
            Profile::G1 => MIX_G1.to_vec(),
        };
        let modes: &[(Mode, f64)] = match o.profile {
            Profile::R0 => &[(Mode::Argmax, 0.5), (Mode::T07, 0.5)],
            Profile::G1 => &[(Mode::T07, 1.0)],
        };
        for (opp, pct) in mix {
            for &(mode, mode_share) in modes {
                for &(n, share) in &seats {
                    cells.push((opp, mode, n));
                    weights.push(pct * mode_share * share);
                }
            }
        }
        let alloc = apportion(games, &weights);
        notes.push(format!("{format}: {games} games, seat shares {seats:?}"));
        for ((opp, mode, n), count) in cells.into_iter().zip(alloc) {
            if count == 0 {
                continue;
            }
            for (i, deals) in split_even(count, count.div_ceil(o.block_games))
                .into_iter()
                .enumerate()
            {
                blocks.push(Block {
                    id: block_id(&o.prefix, format, opp, mode, n, i),
                    format: (*format).to_owned(),
                    opponent: opp.to_owned(),
                    seats: n,
                    mode,
                    deals,
                    first_seed: 0,
                    deal_offset: 0,
                    generated: o.generated,
                });
            }
        }
    }
    for (i, b) in blocks.iter_mut().enumerate() {
        b.first_seed = o.seed_base + i as u64 * SEED_STRIDE;
    }
    Ok(Plan {
        schema: "k2-plan/1".into(),
        round: o.round.clone(),
        pools: o.pools.clone(),
        live_weight: o.live_weight,
        gen_ratio_pct: o.gen_ratio_pct,
        block_gate_decks: o.block_gate_decks,
        blocklist: o.blocklist.clone(),
        notes,
        blocks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn pools() -> BTreeMap<String, Vec<PoolSpec>> {
        FORMATS
            .iter()
            .map(|(f, _)| {
                (
                    (*f).to_owned(),
                    vec![PoolSpec {
                        manifest: "m.json".into(),
                        root: ".".into(),
                        role: "live".into(),
                    }],
                )
            })
            .collect()
    }

    pub(crate) fn options() -> DefaultPlan {
        DefaultPlan {
            games: 30_000,
            block_games: 1_000,
            prefix: String::new(),
            round: "r0".into(),
            seed_base: R0_SEED_BASE,
            census: Some(serde_json::json!({"games_by_seat_count": [
                {"format": "Commander", "games": 4369, "seats": 2},
                {"format": "Commander", "games": 3, "seats": 3},
                {"format": "Commander", "games": 9, "seats": 4},
                {"format": "Highlander", "games": 4317, "seats": 2}]})),
            seat_floor: 0.02,
            pools: pools(),
            live_weight: 3,
            gen_ratio_pct: 100,
            block_gate_decks: false,
            blocklist: BlocklistSpec::default(),
            generated: 0,
            profile: Profile::R0,
        }
    }

    #[test]
    fn the_default_plan_is_thirty_thousand_games_in_the_planned_mix() {
        let plan = default_plan(&options()).unwrap();
        let sum = |f: &dyn Fn(&Block) -> bool| {
            plan.blocks
                .iter()
                .filter(|b| f(b))
                .map(|b| b.deals)
                .sum::<u64>()
        };
        assert_eq!(sum(&|_| true), 30_000);
        for (f, _) in FORMATS {
            assert_eq!(sum(&|b| b.format == f), 10_000, "{f}");
            for (opp, pct) in MIX {
                assert_eq!(
                    sum(&|b| b.format == f && b.opponent == opp),
                    pct * 100,
                    "{f} {opp}"
                );
                let argmax = sum(&|b| b.format == f && b.opponent == opp && b.mode == Mode::Argmax);
                assert!(argmax.abs_diff(pct * 50) <= 2, "{f} {opp} argmax {argmax}");
            }
        }
        assert!(
            plan.blocks
                .iter()
                .all(|b| b.seats == 2 || b.format == "commander")
        );
        let multi = sum(&|b| b.seats > 2);
        assert!(
            (350..=450).contains(&multi),
            "{multi} multi-seat commander games (2 % each of 3 and 4 seats)"
        );
        assert!(plan.blocks.iter().all(|b| b.deals <= 1_000));
        let bl = crate::k2_collect::tests_support::empty_blocklist();
        plan.validate(&bl).unwrap();
    }

    #[test]
    fn seat_shares_follow_the_census_with_a_floor() {
        let o = options();
        let s = seat_shares("commander", o.census.as_ref(), 0.02);
        assert_eq!(s.iter().map(|(n, _)| *n).collect::<Vec<_>>(), [2, 3, 4]);
        assert!((s[0].1 - 0.96).abs() < 1e-9 && (s[1].1 - 0.02).abs() < 1e-9);
        assert_eq!(seat_shares("standard", o.census.as_ref(), 0.02), [(2, 1.0)]);
        let live = seat_shares(
            "commander",
            Some(&serde_json::json!({"games_by_seat_count": [
            {"format": "Commander", "games": 50, "seats": 2}, {"format": "Commander", "games": 50, "seats": 4}]})),
            0.02,
        );
        assert!((live[2].1 - 0.5).abs() < 1e-9);
    }

    #[test]
    fn the_plan_refuses_gate_seeds_shared_seeds_and_bad_blocks() {
        let bl = crate::k2_collect::tests_support::empty_blocklist();
        let good = default_plan(&DefaultPlan {
            games: 90,
            block_games: 10,
            ..options()
        })
        .unwrap();
        good.validate(&bl).unwrap();
        let mut gate = good.clone();
        gate.blocks[1].first_seed = 97_960_001;
        assert!(
            gate.validate(&bl)
                .unwrap_err()
                .to_string()
                .contains("gate range")
        );
        let mut shared = good.clone();
        shared.blocks[1].first_seed = shared.blocks[0].first_seed + 5;
        assert!(
            shared
                .validate(&bl)
                .unwrap_err()
                .to_string()
                .contains("share seeds")
        );
        let mut twice = good.clone();
        twice.blocks[1].id = twice.blocks[0].id.clone();
        assert!(twice.validate(&bl).is_err());
        let mut opp = good.clone();
        opp.blocks[0].opponent = "seher".into();
        assert!(opp.validate(&bl).is_err());
        let mut seats = good;
        seats.blocks[0].seats = 9;
        assert!(seats.validate(&bl).is_err());
        let smoke = default_plan(&DefaultPlan {
            seed_base: SMOKE_SEED_BASE,
            games: 30,
            block_games: 10,
            ..options()
        })
        .unwrap();
        smoke.validate(&bl).unwrap();
    }

    fn g1_options() -> DefaultPlan {
        DefaultPlan {
            games: 8_000,
            round: "g1".into(),
            seed_base: G1_SEED_BASE,
            profile: Profile::G1,
            ..options()
        }
    }

    /// Selbstlernen-Plan 3.3: Expert 45, Steady 15, Sharp 15, Novice and Casual 5 together, self 10, terra11-main 10; T 0.7, two seats.
    #[test]
    fn generation_one_is_eight_thousand_on_policy_games_in_the_planned_mix() {
        let plan = default_plan(&g1_options()).unwrap();
        let total: u64 = plan.blocks.iter().map(|b| b.deals).sum();
        assert_eq!(total, 8_000);
        assert!(plan.blocks.iter().all(|b| b.mode == Mode::T07 && b.seats == 2), "on-policy collection is two seats at T 0.7");
        let sum = |opp: &[&str]| plan.blocks.iter().filter(|b| opp.contains(&b.opponent.as_str())).map(|b| b.deals).sum::<u64>();
        let near = |got: u64, pct: u64| (got as i64 - (80 * pct) as i64).abs() <= 3;
        assert!(near(sum(&["expert"]), 45), "{}", sum(&["expert"]));
        assert!(near(sum(&["steady"]), 15));
        assert!(near(sum(&["sharp"]), 15));
        assert!(near(sum(&["novice", "casual"]), 5));
        assert!(near(sum(&["self"]), 10));
        assert!(near(sum(&["terra11"]), 10));
        assert_eq!(sum(&["seher"]), 0);
        for (format, _) in FORMATS {
            let games: u64 = plan.blocks.iter().filter(|b| b.format == format).map(|b| b.deals).sum();
            assert!((games as i64 - 2_667).abs() <= 1, "{format}: {games}");
        }
        let seeds = crate::k2_collect::tests_support::empty_blocklist();
        plan.validate(&seeds).unwrap();
        assert!(plan.blocks.iter().all(|b| b.first_seed >= G1_SEED_BASE && b.first_seed > R0_SEED_END), "above round 0, which ends below 106.4 M");
        assert!(SMOKE_SEED_BASE + 3 * SEED_STRIDE < G1_GATE_SEEDS.0 && SMOKE_SEED_BASE + 3 * SEED_STRIDE < 97_960_001, "smoke seeds below every gate and round");
        assert!(SMOKE_SEED_BASE + 3 * SEED_STRIDE < R0_SEED_BASE);
        assert!(plan.blocks.iter().all(|b| b.first_seed + b.deals < G1_GATE_SEEDS.0 || b.first_seed > G1_GATE_SEEDS.1));
        assert!(seeds.check_seeds("gate", G1_GATE_SEEDS.0, G1_GATE_SEEDS.0 + 2_048).is_err(), "the G1 gate span is blocked");
    }

    #[test]
    fn a_terra11_block_plays_the_earlier_net_as_a_historical_opponent_and_needs_it() {
        let fp32 = Settings { precision: "float32".into(), ..settings() };
        let a = eval4_args(&fp32, &block("terra11", Mode::T07, 2), &files(), Path::new("o")).unwrap();
        assert_eq!(at(&a, "--opponent-role"), Some("historical"));
        assert_eq!(at(&a, "--opponent-model"), Some("terra11-export"));
        assert_eq!(at(&a, "--against"), None);
        assert_eq!(at(&a, "--collection-purpose"), Some("on-policy-training"));
        let none = Settings { opponent_net: None, ..fp32 };
        assert!(eval4_args(&none, &block("terra11", Mode::T07, 2), &files(), Path::new("o")).is_err());
    }

    fn files() -> PoolFiles {
        PoolFiles {
            manifest: "pool/standard.manifest.json".into(),
            weights: "pool/standard.weights.json".into(),
        }
    }

    fn settings() -> Settings {
        Settings {
            net: "net".into(),
            precision: "float16".into(),
            threads: 512,
            batch: 128,
            servers: 1,
            max_decisions: 5000,
            extra: vec![],
            opponent_net: Some("terra11-export".into()),
        }
    }

    fn block(opponent: &str, mode: Mode, seats: usize) -> Block {
        Block {
            id: "x".into(),
            format: "standard".into(),
            opponent: opponent.into(),
            seats,
            mode,
            deals: 300,
            first_seed: 99_200_001,
            deal_offset: 0,
            generated: 0,
        }
    }

    fn at<'a>(a: &'a [String], flag: &str) -> Option<&'a str> {
        a.iter().position(|x| x == flag).map(|i| a[i + 1].as_str())
    }

    /// Never the gate's flags (numbers-only, test decks, gate seeds); the on-policy purpose only at FP32, T 0.7, two seats.
    #[test]
    fn the_eval4_line_is_a_collection_not_a_gate() {
        let a = eval4_args(
            &settings(),
            &block("expert", Mode::T07, 2),
            &files(),
            Path::new("o"),
        )
        .unwrap();
        assert!(!a.contains(&"--numbers-only".to_owned()));
        assert_eq!(at(&a, "--deck-split"), Some("train"));
        assert_eq!(
            at(&a, "--collection-purpose"),
            None,
            "FP16 records are evaluation records"
        );
        let fp32 = Settings {
            precision: "float32".into(),
            ..settings()
        };
        let on_policy = eval4_args(
            &fp32,
            &block("expert", Mode::T07, 2),
            &files(),
            Path::new("o"),
        )
        .unwrap();
        assert_eq!(
            at(&on_policy, "--collection-purpose"),
            Some("on-policy-training")
        );
        assert_eq!(at(&a, "--against"), Some("expert"));
        assert_eq!(at(&a, "--temperature"), Some("0.7"));
        assert_eq!(
            at(&a, "--threads"),
            Some("300"),
            "games in flight are capped by the games"
        );
        assert_eq!(at(&a, "--deck-schedule"), Some("round-robin"));
        assert_eq!(at(&a, "--first-seed"), Some("99200001"));
        assert_eq!(at(&a, "--policy-seed"), Some("99200117"));
        assert_eq!(at(&a, "--record-out"), Some("o/records"));
        assert_eq!(at(&a, "--inference-servers"), Some("1"));
        assert!(a.contains(&"--no-baseline".to_owned()) && a.contains(&"--raw-policy".to_owned()));
        for gate in ["97960001", "97960117"] {
            assert!(!a.contains(&gate.to_owned()));
        }
        let argmax = eval4_args(
            &settings(),
            &block("self", Mode::Argmax, 2),
            &files(),
            Path::new("o"),
        )
        .unwrap();
        assert_eq!(at(&argmax, "--collection-purpose"), None);
        assert_eq!(at(&argmax, "--opponent-role"), Some("self-play"));
        assert_eq!(at(&argmax, "--against"), None);
        let multi = eval4_args(
            &fp32,
            &block("sharp", Mode::T07, 4),
            &files(),
            Path::new("o"),
        )
        .unwrap();
        assert_eq!(
            at(&multi, "--collection-purpose"),
            None,
            "on-policy collection is two seats only"
        );
        assert_eq!(at(&multi, "--deck-schedule"), Some("fixed"));
        let mut with_generated = block("steady", Mode::T07, 2);
        with_generated.generated = 16;
        let g = eval4_args(&settings(), &with_generated, &files(), Path::new("o")).unwrap();
        assert_eq!(
            at(&g, "--deck-weights"),
            None,
            "weights cannot go with generated decks"
        );
        assert_eq!(at(&g, "--generated"), Some("16"));
    }
}
