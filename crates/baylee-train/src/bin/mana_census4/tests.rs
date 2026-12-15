//! The census over a checked-in sample of 20 recorded games
//! (`tests/data/mana_census_sample`: the first 20 of the run `a-cmd2`, its
//! gzip members byte for byte), `MANA-CLIENT-TESTPLAN.md` C1 and F5.
//!
//! C1: at every situation the census reads the static input of, the fast
//! static function (`options_fast::Fast`) answers every vector the walk
//! visited as the reference (`options::Prepared`) does. F5: the client's
//! path, asked about the same situations, reads the classes the census's
//! rows were made of.

use std::path::Path;
use std::sync::Mutex;

use baylee_mana_net::options::Prepared;
use baylee_mana_net::options_fast::Fast;
use baylee_train::mana4::{DemandSpec, Facts, Features, Node};

use super::{records, replay, situation, stats::Stats};

/// What C1 found, situation by situation, over the whole replay.
#[derive(Default)]
struct FastChecks {
    situations: u64,
    vectors: u64,
    overflows: u64,
    mismatches: Vec<String>,
}

static FAST: Mutex<FastChecks> = Mutex::new(FastChecks {
    situations: 0,
    vectors: 0,
    overflows: 0,
    mismatches: Vec::new(),
});

/// The census's hook (`situation::compare_static`): the reference and the
/// fast function on the static classes of `facts`, over every vector of
/// the walk.
pub(super) fn fast_equals_reference(
    facts: &Facts<'_>,
    specs: &[DemandSpec],
    features: Features,
    nodes: &[Node],
) {
    let parts = baylee_ai::mana::Parts::new(facts, specs, features);
    let mut prepared = Prepared::with_life(&parts.classes, &parts.demands, parts.life);
    if let Some(payer) = parts.payer {
        prepared = prepared.paying(payer);
    }
    if parts.splittable {
        prepared = prepared.splittable();
    }
    let mut fast = Fast::new();
    let prepared_fast = fast.prepare(
        &parts.classes,
        &parts.demands,
        parts.life,
        parts.splittable,
        parts.payer,
    );
    let mut checks = FAST
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    checks.situations += 1;
    if let Err(overflow) = prepared_fast {
        checks.overflows += 1;
        eprintln!("C1: the fast function refuses a board: {overflow:?}");
        return;
    }
    for node in nodes {
        let used: Vec<u16> = parts
            .origin
            .iter()
            .map(|&at| node.used.get(at).copied().unwrap_or(0))
            .collect();
        let priced = Some(node.priced);
        checks.vectors += 1;
        let (want, got) = (
            prepared.outcome_priced(&used, priced),
            fast.outcome(&used, priced),
        );
        let (covers, fast_covers) = (prepared.covers(&used, priced), fast.covers(&used, priced));
        if (want != got || covers != fast_covers) && checks.mismatches.len() < 20 {
            checks.mismatches.push(format!(
                "used {used:?} priced {priced:?}: reference {want:?} covers {covers}, \
                 fast {got:?} covers {fast_covers}"
            ));
        }
    }
}

/// The sample, as the census reads a run.
fn sample() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/mana_census_sample"
    ))
}

/// The census over the sample with `--runtime --split-out` and `--net` set
/// to the built-in model, as `main` runs it: the total of its counts.
fn census() -> &'static Stats {
    static TOTAL: std::sync::OnceLock<Stats> = std::sync::OnceLock::new();
    TOTAL.get_or_init(|| {
        let net = baylee_mana_net::net2::Net::from_bytes(baylee_mana_net::model::EMBEDDED)
            .expect("the built-in model reads");
        situation::set_net(net);
        situation::set_runtime(None);
        let options = replay::Options {
            resolve: None,
            emit: true,
            rollouts: 0,
            alternatives: 2,
            worlds: 2,
        };
        let entries = records::entries(sample()).expect("the sample's index");
        assert_eq!(entries.len(), 20, "the sample holds 20 games");
        let mut total = Stats::default();
        for entry in &entries {
            let mut stats = Stats::default();
            stats.emit = options.emit;
            records::record(sample(), entry)
                .and_then(|lines| replay::game(&lines, options, &mut stats))
                .unwrap_or_else(|error| panic!("{} at {}: {error:#}", entry.shard, entry.offset));
            stats.games += 1;
            stats.close_game();
            total.add(&stats);
        }
        total
    })
}

/// C1: the fast static function equals the reference on every vector the
/// walk visited, at every situation of the sample.
#[test]
fn fast_equals_reference_on_census_situations() {
    let total = census();
    let checks = FAST
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    eprintln!(
        "C1: {} games, {} static readings, {} vectors, {} refused as overflow",
        total.games, checks.situations, checks.vectors, checks.overflows
    );
    assert!(checks.situations > 0, "no situation was read");
    assert!(checks.vectors > checks.situations, "no vector was compared");
    assert!(
        checks.mismatches.is_empty(),
        "the fast function parts from the reference:\n{}",
        checks.mismatches.join("\n")
    );
}

/// F5: the client's path reads the classes of the census's row at every
/// situation it is asked about, and none is outside the net.
#[test]
fn the_row_is_the_census_row() {
    let total = census();
    let count = |name: &str| total.counts.get(name).copied().unwrap_or(0);
    let runtime: Vec<String> = total
        .counts
        .iter()
        .filter(|(name, _)| name.starts_with("runtime_"))
        .map(|(name, n)| format!("{name} {n}"))
        .collect();
    eprintln!("F5 over {} games:\n{}", total.games, runtime.join("\n"));
    let assessed = count("runtime_assessed");
    assert!(assessed > 0, "the client's path was asked nothing");
    assert_eq!(
        count("runtime_same_classes"),
        assessed,
        "{}",
        runtime.join(", ")
    );
    let outside: Vec<&String> = runtime
        .iter()
        .filter(|line| line.starts_with("runtime_outside_"))
        .collect();
    assert!(outside.is_empty(), "outside the net: {outside:?}");
}

/// F5, the rest of the row, on this sample (the first 20 games of `a-cmd2`,
/// 48 situations): all 48 agree on every part since 13.12.2026 (the tap
/// prices of conditional mana abilities, the reach of the walk's abilities).
/// The plan's floors of the 200-game slice are `the_200_game_slice_holds_its_floors`.
#[test]
fn the_rest_of_the_row_holds_its_floors() {
    let total = census();
    let count = |name: &str| total.counts.get(name).copied().unwrap_or(0);
    assert_eq!(count("runtime_assessed"), 48, "the sample's situations");
    for (name, floor) in [
        ("runtime_same_classes", 48),
        ("runtime_same_payments", 48),
        ("runtime_same_demands", 48),
        ("runtime_same_context", 48),
        ("runtime_same_candidates", 48),
        ("runtime_same_row", 48),
        ("runtime_same_pick", 48),
        ("runtime_net_disagrees_with_planner", 7),
        ("runtime_pick_realised", 6),
    ] {
        assert!(count(name) >= floor, "{name} {} under {floor}", count(name));
    }
}

/// The census over the first 200 games of a recorded run (`a-cmd2`), as the
/// CLI reads it, for the plan's F5 floors. The run is not checked in: its
/// directory is `MANA_CENSUS_RUN` (a directory with `games.jsonl`).
fn census_of_run(directory: &Path, games: usize) -> Stats {
    use rayon::prelude::*;
    let net = baylee_mana_net::net2::Net::from_bytes(baylee_mana_net::model::EMBEDDED)
        .expect("the built-in model reads");
    situation::set_net(net);
    situation::set_runtime(None);
    let options = replay::Options {
            resolve: None,
        emit: true,
        rollouts: 0,
        alternatives: 2,
        worlds: 2,
    };
    let entries = records::entries(directory).expect("the run's index");
    let entries = &entries[..entries.len().min(games)];
    let parts: Vec<Stats> = entries
        .par_iter()
        .map(|entry| {
            let mut stats = Stats::default();
            stats.emit = options.emit;
            records::record(directory, entry)
                .and_then(|lines| replay::game(&lines, options, &mut stats))
                .unwrap_or_else(|error| panic!("{} at {}: {error:#}", entry.shard, entry.offset));
            stats.games += 1;
            stats.close_game();
            stats
        })
        .collect();
    let mut total = Stats::default();
    for part in &parts {
        total.add(part);
    }
    total
}

/// F5 on the 200-game slice of `a-cmd2` (756 situations): the floors are what
/// the client's path agrees with the census's row on, 13.12.2026
/// (the net disagrees with the planner and realises its pick less often with the P6 model than with P5's: 192/188 against 208/204). What parts
/// is the walk's own doing (the nodes it explores and the abilities the engine
/// offers at them), which the client's static search cannot see; see
/// `MANA-CLIENT-DESIGN.md` §4.
#[test]
#[ignore = "needs the recorded run: MANA_CENSUS_RUN=<dir with games.jsonl> (a-cmd2), several minutes"]
fn the_200_game_slice_holds_its_floors() {
    let Some(directory) = std::env::var_os("MANA_CENSUS_RUN") else {
        panic!("MANA_CENSUS_RUN names the run directory");
    };
    let total = census_of_run(Path::new(&directory), 200);
    let count = |name: &str| total.counts.get(name).copied().unwrap_or(0);
    assert_eq!(count("runtime_assessed"), 756, "the slice's situations");
    for (name, floor) in [
        ("runtime_same_classes", 756),
        ("runtime_same_payments", 735),
        ("runtime_same_demands", 727),
        ("runtime_same_context", 707),
        ("runtime_same_candidates", 707),
        ("runtime_same_row", 707),
        ("runtime_same_pick", 752),
        ("runtime_net_disagrees_with_planner", 187),
        ("runtime_pick_realised", 183),
    ] {
        assert!(count(name) >= floor, "{name} {} under {floor}", count(name));
    }
}
