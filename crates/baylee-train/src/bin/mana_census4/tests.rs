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
            format: None,
            outside: false,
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
            stats.outside = options.outside;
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
        format: None,
        outside: false,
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
            stats.outside = options.outside;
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

/// #609: the rows carry the format byte the planned shape gives, not the
/// record's preset. The sample is `a-cmd2` (records say Commander, 0); asked
/// to write a Highlander table's byte, every row carries 1, and without the
/// override every row carries the record's 0.
#[test]
fn rows_carry_the_planned_format_byte() {
    use baylee_mana_net::shape2::{OFFSETS, ROW_BYTES};
    let entries = records::entries(sample()).expect("the sample's index");
    let rows_of = |format: Option<u8>| {
        let options = replay::Options {
            resolve: None,
            format,
            outside: false,
            emit: true,
            rollouts: 0,
            alternatives: 2,
            worlds: 2,
        };
        let mut bytes = Vec::new();
        for entry in &entries[..8] {
            let mut stats = Stats::default();
            stats.emit = true;
            records::record(sample(), entry)
                .and_then(|lines| replay::game(&lines, options, &mut stats))
                .expect("the game replays");
            bytes.extend_from_slice(&stats.rows);
        }
        bytes
    };
    let (record, planned) = (rows_of(None), rows_of(Some(1)));
    assert!(
        !record.is_empty() && record.len() % ROW_BYTES == 0,
        "rows were written"
    );
    assert_eq!(record.len(), planned.len());
    let at = OFFSETS[2] + 17;
    for (own, (kept, changed)) in record
        .chunks(ROW_BYTES)
        .zip(planned.chunks(ROW_BYTES))
        .enumerate()
    {
        assert_eq!(kept[at], 0, "row {own}: the record's own byte");
        assert_eq!(changed[at], 1, "row {own}: the planned byte");
        // Nothing else of a row depends on the format byte.
        let (mut a, mut b) = (kept.to_vec(), changed.to_vec());
        a[at] = 0;
        b[at] = 0;
        assert_eq!(a, b, "row {own} differs beyond the format byte");
    }
}

/// v2 byte equality (#609, A2 step 1): with `--resolve` off the census writes
/// the v2 shards of origin/main's census, byte for byte. Runs both programs
/// over the same games and compares every file they write (the shards, their
/// sidecars with the SHA-256, the catalogue).
///
/// `MANA_BASE_CENSUS`: a `mana_census4` built from origin/main;
/// `MANA_NEW_CENSUS`: one built from this branch; `MANA_CENSUS_SETS`: the
/// game sets, separated by `:`; `MANA_CENSUS_GAMES`: games of each (default 70);
/// `MANA_EQUALITY_OUT`: a new directory for both outputs.
#[test]
#[ignore = "needs two census binaries and recorded sets: MANA_BASE_CENSUS, MANA_NEW_CENSUS, MANA_CENSUS_SETS, MANA_EQUALITY_OUT"]
fn v2_rows_equal_the_baseline_census() {
    use std::process::Command;
    let var = |name: &str| std::env::var_os(name).unwrap_or_else(|| panic!("{name} is not set"));
    let sets: Vec<std::path::PathBuf> = std::env::split_paths(&var("MANA_CENSUS_SETS")).collect();
    let games = std::env::var("MANA_CENSUS_GAMES").unwrap_or_else(|_| "70".into());
    let out = std::path::PathBuf::from(var("MANA_EQUALITY_OUT"));
    let mut sides = Vec::new();
    for (side, binary) in [("base", "MANA_BASE_CENSUS"), ("new", "MANA_NEW_CENSUS")] {
        let split = out.join(side).join("split");
        let status = Command::new(var(binary))
            .arg("--runs")
            .args(&sets)
            .args(["--max-games", &games, "--threads", "6"])
            .arg("--split-out")
            .arg(&split)
            .arg("--out")
            .arg(out.join(side).join("report.json"))
            .stdout(std::process::Stdio::null())
            .status()
            .expect("the census starts");
        assert!(status.success(), "{side} census failed");
        sides.push(split);
    }
    fn files(root: &Path, at: &Path, into: &mut Vec<std::path::PathBuf>) {
        for child in std::fs::read_dir(at).expect("directory") {
            let path = child.expect("entry").path();
            if path.is_dir() {
                files(root, &path, into);
            } else {
                into.push(path.strip_prefix(root).expect("inside").to_path_buf());
            }
        }
    }
    let (mut base, mut new) = (Vec::new(), Vec::new());
    files(&sides[0], &sides[0], &mut base);
    files(&sides[1], &sides[1], &mut new);
    base.sort();
    new.sort();
    assert_eq!(base, new, "the same files");
    assert!(!base.is_empty(), "the census wrote nothing");
    let mut bytes = 0;
    for name in &base {
        let (a, b) = (
            std::fs::read(sides[0].join(name)).expect("base file"),
            std::fs::read(sides[1].join(name)).expect("new file"),
        );
        assert!(
            a == b,
            "{} differs ({} against {} bytes)",
            name.display(),
            a.len(),
            b.len()
        );
        bytes += a.len();
    }
    eprintln!(
        "v2 byte equality: {} files, {bytes} bytes identical",
        base.len()
    );
}

/// Lets the table pass, and answers what it asks with the plainest answer,
/// until `ME` has priority in a precombat main phase of a turn after `after`
/// with an empty stack.
fn main_after(
    session: &mut baylee_gamehost::Session,
    after: u32,
) -> (baylee_view::PlayerView, baylee_engine::choice::LegalActions) {
    use baylee_engine::choice::{Pending, PlayerAction};
    use baylee_train::mana4::scenario::ME;
    for _ in 0..600 {
        if let Pending::Priority { player, legal, .. } = session.pending()
            && *player == ME
        {
            let (_, view) = session.view_for_with_context(ME).expect("view");
            if view.stack.is_empty()
                && view.turn > after
                && view.active == ME
                && matches!(view.phase, baylee_view::Phase::FirstMain)
            {
                return (view, (**legal).clone());
            }
        }
        let player = session.pending().asked().expect("someone is asked");
        let action = match session.pending() {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers {
                attackers: Vec::new(),
            },
            Pending::YesNo { .. } => PlayerAction::YesNo(true),
            other => panic!("unexpected decision {other:?}"),
        };
        session.act(player, action).expect("answer");
    }
    panic!("no main phase after turn {after}");
}

/// A commander cast from the command zone, with the tax of its earlier casts
/// (#610 scope: the command zone is read like the hand): the price carries
/// `{2}` for each earlier cast, the census labels the situation, and the v3
/// row says where the spell came from.
#[test]
fn a_commander_is_labelled_with_its_tax() {
    use baylee_engine::choice::{Pending, PlayerAction};
    use baylee_mana_net::shape3::{self, from};
    use baylee_train::mana4::scenario::{ME, table_with};
    let lands = [
        "Plains", "Plains", "Plains", "Mountain", "Mountain", "Mountain",
    ];
    let mut session = table_with(
        (
            &["Lightning Bolt", "Lightning Bolt", "Lightning Bolt"],
            &lands,
        ),
        (&[], &[]),
        None,
        Some("Isamaru, Hound of Konda"),
    );
    let mut turn = 0;
    for casts in 0..3_u32 {
        let (view, legal) = main_after(&mut session, turn);
        turn = view.turn;
        let commander = view.seat(ME).expect("seat").commanders[0].clone();
        assert_eq!(commander.casts, casts, "casts so far");
        let mut stats = Stats::default();
        stats.outside = true;
        stats.emit = true;
        stats.format = 0;
        stats.resolve = Some(baylee_train::mana4::Answers::Default);
        let mut probe = Stats::default();
        probe.outside = true;
        let spell = situation::spell_of(&view, &legal, commander.object, ME, &mut probe)
            .unwrap_or_else(|| panic!("no spell at tax {}: {:?}", 2 * casts, probe.counts));
        assert_eq!(spell.source, from::COMMAND);
        assert_eq!(spell.price.cmc(), 1 + 2 * casts, "tax {}", 2 * casts);
        // The situation, with a Bolt in the hand that the payment may or may not keep castable.
        let analysed =
            situation::analyse(&session, &view, &legal, commander.object, None, &mut stats);
        let _ = analysed;
        let count = |name: &str| stats.counts.get(name).copied().unwrap_or(0);
        assert_eq!(count("outside_command_seen"), 1, "{:?}", stats.counts);
        assert!(
            count("analysed") == 1,
            "tax {}: {:?}",
            2 * casts,
            stats.counts
        );
        if stats.rows.len() >= shape3::ROW_BYTES {
            assert_eq!(
                shape3::source(&stats.rows[..shape3::ROW_BYTES]),
                from::COMMAND
            );
            assert_eq!(count("rows_from_command"), 1);
            eprintln!("tax {}: row written, source command", 2 * casts);
        } else {
            eprintln!(
                "tax {}: trivial situation, no row ({:?})",
                2 * casts,
                stats.counts
            );
        }
        if casts == 2 {
            break;
        }
        // Cast it for real, let a Bolt kill it, send it home: the tax grows.
        let tapped = |session: &mut baylee_gamehost::Session, name: &str, times: usize| {
            for _ in 0..times {
                let (_, seen) = session.view_for_with_context(ME).expect("view");
                let source = seen
                    .battlefield
                    .iter()
                    .find(|o| {
                        &*o.name == name
                            && o.controller == ME
                            && !o.status.contains(baylee_view::ObjectStatus::TAPPED)
                    })
                    .unwrap_or_else(|| panic!("no untapped {name}"))
                    .id;
                session
                    .act(ME, PlayerAction::ActivateManaAbility { source })
                    .expect("tap");
            }
        };
        tapped(&mut session, "Plains", 1);
        tapped(&mut session, "Plains", 2 * casts as usize);
        session
            .act(
                ME,
                PlayerAction::CastSpell {
                    card: commander.object,
                },
            )
            .expect("cast the commander");
        settle(&mut session);
        let (seen, _) = (session.view_for_with_context(ME).expect("view").1, ());
        let bolt = seen
            .hand
            .iter()
            .find(|h| h.name == "Lightning Bolt")
            .expect("a Bolt")
            .id;
        tapped(&mut session, "Mountain", 1);
        session
            .act(ME, PlayerAction::CastSpell { card: bolt })
            .expect("cast the Bolt");
        let Pending::ChooseTargets { .. } = session.pending() else {
            panic!("the Bolt asks for a target: {:?}", session.pending());
        };
        session
            .act(
                ME,
                PlayerAction::ChooseTargets {
                    objects: vec![commander.object],
                    players: Vec::new(),
                },
            )
            .expect("target the commander");
        settle(&mut session);
    }
}

/// Passes (and says yes to a replacement) until `ME` has priority with an
/// empty stack.
fn settle(session: &mut baylee_gamehost::Session) {
    use baylee_engine::choice::{Pending, PlayerAction};
    use baylee_train::mana4::scenario::ME;
    for _ in 0..80 {
        let who = session.pending().asked().expect("someone is asked");
        match session.pending() {
            Pending::Priority { .. } => {
                let (_, view) = session.view_for_with_context(who).expect("view");
                if who == ME && view.stack.is_empty() {
                    return;
                }
                session.act(who, PlayerAction::PassPriority).expect("pass");
            }
            Pending::YesNo { .. } => {
                session.act(who, PlayerAction::YesNo(true)).expect("yes");
            }
            other => panic!("while the stack resolves: {other:?}"),
        }
    }
    panic!("the stack did not empty");
}
