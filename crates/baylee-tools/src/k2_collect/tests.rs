//! Resume, failure and blocklist behaviour of a collection, with a fake eval4.

use std::cell::{Cell, RefCell};

use super::*;
use crate::k2_collect::plan::Mode;
use crate::k2_collect::pool::Pool;

/// What the fake eval4 does for a block.
#[derive(Default)]
struct Fake {
    calls: RefCell<Vec<String>>,
    crash_on: RefCell<Option<String>>,
    capped: Cell<u64>,
    seat_deck: RefCell<Option<Vec<u32>>>,
}

fn arg<'a>(args: &'a [String], flag: &str) -> &'a str {
    &args[args.iter().position(|a| a == flag).unwrap() + 1]
}

impl Runner for Fake {
    fn play(&self, block: &Block, args: &[String], dir: &Path) -> Result<()> {
        self.calls.borrow_mut().push(block.id.clone());
        let records = PathBuf::from(arg(args, "--record-out"));
        fs::create_dir_all(records.join("shards"))?;
        let deals: u64 = arg(args, "--deals").parse()?;
        let mut games = String::new();
        for i in 0..deals {
            let kind = if i < self.capped.get() {
                json!({"kind": "answer_cap"})
            } else {
                json!({"kind": "won", "seat": i % 2})
            };
            games.push_str(&json!({"i": i, "focal_seat": i % 2, "outcome": kind}).to_string());
            games.push('\n');
        }
        fs::write(records.join("games.jsonl"), games)?;
        fs::write(records.join("shards/s0.gz"), b"shard bytes")?;
        if self.crash_on.borrow().as_deref() == Some(block.id.as_str()) {
            // a cut run: games written, the run never completed
            bail!("eval4 killed");
        }
        let deck = self
            .seat_deck
            .borrow()
            .clone()
            .unwrap_or_else(|| vec![1, 2, 3]);
        fs::write(
            records.join("run.json"),
            json!({"decks": [{"key": "d", "cards": deck}]}).to_string(),
        )?;
        fs::write(arg(args, "--out"), json!({"deals": deals, "elapsed_secs": 1.5, "net_answers": 99, "collection_contract": {"purpose": "evaluation"}}).to_string())?;
        fs::write(dir.join("log.txt"), "")?;
        Ok(())
    }
}

fn blocks(n: usize) -> Plan {
    Plan {
        schema: "k2-plan/1".into(),
        round: "r0".into(),
        pools: [(
            "standard".to_owned(),
            vec![PoolSpec {
                manifest: "m".into(),
                root: ".".into(),
                role: "live".into(),
            }],
        )]
        .into(),
        live_weight: 3,
        gen_ratio_pct: 100,
        block_gate_decks: false,
        blocklist: BlocklistSpec::default(),
        notes: vec![],
        blocks: (0..n)
            .map(|i| Block {
                id: format!("std-expert-t07-s2-{i:03}"),
                format: "standard".into(),
                opponent: "expert".into(),
                seats: 2,
                mode: Mode::T07,
                deals: 10,
                first_seed: R0_SEED_BASE + i as u64 * plan::SEED_STRIDE,
                deal_offset: 0,
                generated: 0,
            })
            .collect(),
    }
}

struct Rig {
    dir: tempfile::TempDir,
    pool: Pool,
    settings: Settings,
    blocklist: Blocklist,
}

fn rig() -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let pool = Pool {
        manifest: dir.path().join("pool/m.json"),
        weights: dir.path().join("pool/w.json"),
        sha256: "0".repeat(64),
        decks: 2,
        report: json!({}),
    };
    let settings = Settings {
        net: dir.path().join("net"),
        precision: "float16".into(),
        threads: 4,
        batch: 8,
        servers: 1,
        max_decisions: 5000,
        extra: vec![],
        opponent_net: None,
    };
    Rig {
        dir,
        pool,
        settings,
        blocklist: Blocklist::for_tests(vec![vec![900, 901, 902, 903, 904]]),
    }
}

fn go(
    r: &Rig,
    fake: &Fake,
    plan: &Plan,
    remote: Option<&dyn Remote>,
    retry: bool,
    keep_going: bool,
) -> Result<Summary> {
    let pools: BTreeMap<String, (PoolFiles, &Pool)> = [(
        "standard".to_owned(),
        (
            PoolFiles {
                manifest: r.pool.manifest.clone(),
                weights: r.pool.weights.clone(),
            },
            &r.pool,
        ),
    )]
    .into();
    let out = r.dir.path().join("out");
    let ctx = Ctx {
        out: &out,
        remote,
        runner: fake,
        settings: &r.settings,
        blocklist: &r.blocklist,
        pools: &pools,
        eval4: Path::new("eval4"),
        eval4_sha: "e".repeat(64),
        max_cap: MAX_ANSWER_CAP,
        keep_local: false,
        retry_failed: retry,
        keep_going,
        round: &plan.round,
        only: &[],
    };
    collect(&ctx, plan)
}

/// A cut run continues without doubles: a finished block is not played again, the cut one
/// is played from scratch, and every block is on the remote exactly once.
#[test]
fn an_interrupted_collection_resumes_without_doubles() {
    let r = rig();
    let remote_dir = r.dir.path().join("drive");
    let remote = DirRemote::new(&remote_dir);
    let plan = blocks(3);
    plan.validate(&r.blocklist).unwrap();
    let fake = Fake::default();
    *fake.crash_on.borrow_mut() = Some(plan.blocks[1].id.clone());
    assert!(go(&r, &fake, &plan, Some(&remote), false, false).is_err());
    assert_eq!(
        *fake.calls.borrow(),
        [plan.blocks[0].id.clone(), plan.blocks[1].id.clone()]
    );
    assert!(remote_done(&remote, &plan.blocks[0].id).unwrap().is_some());
    assert!(remote_done(&remote, &plan.blocks[1].id).unwrap().is_none());
    assert!(
        remote.list(&plan.blocks[1].id).unwrap().is_empty(),
        "a cut block files nothing"
    );

    // Second run, the net fine again: block 0 skipped, 1 and 2 played.
    fake.calls.borrow_mut().clear();
    *fake.crash_on.borrow_mut() = None;
    let s = go(&r, &fake, &plan, Some(&remote), false, false).unwrap();
    assert_eq!(
        *fake.calls.borrow(),
        [plan.blocks[1].id.clone(), plan.blocks[2].id.clone()]
    );
    assert_eq!(
        (s.skipped.len(), s.played.len(), s.uploaded.len()),
        (1, 2, 2)
    );
    for b in &plan.blocks {
        let files: Vec<String> = remote
            .list(&b.id)
            .unwrap()
            .into_iter()
            .map(|f| f.path)
            .collect();
        assert_eq!(
            files,
            [
                "eval.json",
                "manifest.json",
                "records/games.jsonl",
                "records/run.json",
                "records/shards/s0.gz"
            ]
        );
        let m = remote_done(&remote, &b.id).unwrap().unwrap();
        assert_eq!(m["counts"]["games"], 10);
        assert_eq!(m["counts"]["wins_by_seat"], json!([5, 5]));
        assert_eq!(m["seeds"]["first"], b.first_seed);
    }

    // Third run: nothing to do.
    fake.calls.borrow_mut().clear();
    let s = go(&r, &fake, &plan, Some(&remote), false, false).unwrap();
    assert!(fake.calls.borrow().is_empty());
    assert_eq!(s.skipped.len(), 3);

    // A file lost on the remote: that block is played again and filed again; the others stay.
    fs::remove_file(remote_dir.join("r0-unused")).ok();
    fs::remove_file(
        remote_dir
            .join(&plan.blocks[2].id)
            .join("records/shards/s0.gz"),
    )
    .unwrap();
    go(&r, &fake, &plan, Some(&remote), false, false).unwrap();
    assert_eq!(*fake.calls.borrow(), [plan.blocks[2].id.clone()]);
    assert!(remote_done(&remote, &plan.blocks[2].id).unwrap().is_some());
}

/// A block played here but not filed (no remote at the time) is filed on a later run without playing it again.
#[test]
fn a_staged_block_is_filed_later_without_playing_again() {
    let r = rig();
    let plan = blocks(2);
    let fake = Fake::default();
    let s = go(&r, &fake, &plan, None, false, false).unwrap();
    assert_eq!((s.played.len(), s.uploaded.len()), (2, 0));
    assert_eq!(
        go(&r, &fake, &plan, None, false, false)
            .unwrap()
            .skipped
            .len(),
        2,
        "staging is done once played and counted"
    );
    let remote = DirRemote::new(&r.dir.path().join("drive"));
    let s = go(&r, &fake, &plan, Some(&remote), false, false).unwrap();
    assert_eq!((s.played.len(), s.uploaded.len()), (0, 2));
    assert_eq!(fake.calls.borrow().len(), 2);
    assert!(remote_done(&remote, &plan.blocks[0].id).unwrap().is_some());
}

/// Over 4 % `answer_cap` fails the block: nothing is filed, it stays out until retried.
#[test]
fn a_block_over_the_answer_cap_limit_is_failed_and_not_filed() {
    let r = rig();
    let remote = DirRemote::new(&r.dir.path().join("drive"));
    let mut plan = blocks(2);
    plan.blocks.iter_mut().for_each(|b| b.deals = 50);
    let fake = Fake::default();
    fake.capped.set(3); // 3 of 50 = 6 %
    let err = go(&r, &fake, &plan, Some(&remote), false, false).unwrap_err();
    assert!(format!("{err:#}").contains("answer_cap 3 of 50"), "{err:#}");
    assert!(remote.list(&plan.blocks[0].id).unwrap().is_empty());
    let failed = fs::read_to_string(
        block_dir(&r.dir.path().join("out"), &plan.blocks[0].id).join("failed.json"),
    )
    .unwrap();
    assert!(failed.contains("answer_cap"));
    // Rerun: not played again; with --retry-failed it is (and passes with 2 of 50 = 4 %).
    fake.calls.borrow_mut().clear();
    assert!(go(&r, &fake, &plan, Some(&remote), false, false).is_err());
    assert!(fake.calls.borrow().is_empty());
    fake.capped.set(2);
    go(&r, &fake, &plan, Some(&remote), true, false).unwrap();
    assert!(remote_done(&remote, &plan.blocks[0].id).unwrap().is_some());
    // --keep-going passes over a failed block to the next
    let r2 = rig();
    let fake2 = Fake::default();
    fake2.capped.set(5);
    let mut p2 = blocks(2);
    p2.blocks.iter_mut().for_each(|b| b.deals = 10);
    let err = go(&r2, &fake2, &p2, None, false, true).unwrap_err_or_summary();
    assert!(err.contains("failed"), "{err}");
}

trait Verdict {
    fn unwrap_err_or_summary(self) -> String;
}

impl Verdict for Result<Summary> {
    fn unwrap_err_or_summary(self) -> String {
        match self {
            Ok(s) => format!("failed {:?}", s.failed),
            Err(e) => format!("{e:#}"),
        }
    }
}

/// A run whose deck list holds a blocklist deck is failed, whatever it won.
#[test]
fn a_run_that_seated_a_blocked_deck_is_not_filed() {
    let r = rig();
    let remote = DirRemote::new(&r.dir.path().join("drive"));
    let plan = blocks(1);
    let fake = Fake::default();
    *fake.seat_deck.borrow_mut() = Some(vec![900, 901, 902, 903, 904]);
    let err = go(&r, &fake, &plan, Some(&remote), false, false).unwrap_err();
    assert!(format!("{err:#}").contains("blocked deck d"), "{err:#}");
    assert!(remote.list(&plan.blocks[0].id).unwrap().is_empty());
}

struct Short(Fake);

impl Runner for Short {
    fn play(&self, block: &Block, args: &[String], dir: &Path) -> Result<()> {
        let mut shorter = block.clone();
        shorter.deals = 11;
        let mut a = args.to_vec();
        let at = a.iter().position(|x| x == "--deals").unwrap() + 1;
        a[at] = "11".into();
        self.0.play(&shorter, &a, dir)
    }
}

/// Games the plan did not get are a failure, not a smaller block.
#[test]
fn a_short_block_fails() {
    let r = rig();
    let mut plan = blocks(1);
    plan.blocks[0].deals = 12;
    let pools: BTreeMap<String, (PoolFiles, &Pool)> = [(
        "standard".to_owned(),
        (
            PoolFiles {
                manifest: r.pool.manifest.clone(),
                weights: r.pool.weights.clone(),
            },
            &r.pool,
        ),
    )]
    .into();
    let out = r.dir.path().join("out");
    let runner = Short(Fake::default());
    let ctx = Ctx {
        out: &out,
        remote: None,
        runner: &runner,
        settings: &r.settings,
        blocklist: &r.blocklist,
        pools: &pools,
        eval4: Path::new("eval4"),
        eval4_sha: String::new(),
        max_cap: MAX_ANSWER_CAP,
        keep_local: false,
        retry_failed: false,
        keep_going: false,
        round: "r0",
        only: &[],
    };
    let err = collect(&ctx, &plan).unwrap_err();
    assert!(
        format!("{err:#}").contains("eval4 completed 11 of 12 deals"),
        "{err:#}"
    );
}

/// The dry run builds the pools and prints; it plays nothing and writes no block.
#[test]
fn the_dry_run_prints_the_plan_and_plays_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let deck = |file: &str| {
        let text = fs::read_to_string(
            baylee_train::working::repo_root()
                .join("data/decks")
                .join(file),
        )
        .unwrap();
        let p = d.join(file);
        fs::write(&p, text).unwrap();
        p
    };
    let entry = |id: &str, p: &Path, split: &str| json!({"id": id, "path": p, "split": split, "format": "commander"});
    let manifest = d.join("m.json");
    fs::write(
        &manifest,
        json!({"decks": [entry("t/victory", &deck("victory.txt"), "test"), entry("a/breya", &deck("breya.txt"), "train"), entry("a/maik", &deck("maik.txt"), "train")]}).to_string(),
    )
    .unwrap();
    let mut plan = blocks(2);
    plan.pools = [(
        "commander".to_owned(),
        vec![PoolSpec {
            manifest,
            root: d.to_owned(),
            role: "repo".into(),
        }],
    )]
    .into();
    plan.blocks
        .iter_mut()
        .for_each(|b| b.format = "commander".into());
    let plan_file = d.join("plan.json");
    fs::write(&plan_file, serde_json::to_string(&plan).unwrap()).unwrap();
    let args: Vec<String> = [
        "--plan",
        plan_file.to_str().unwrap(),
        "--out",
        d.join("out").to_str().unwrap(),
        "--remote",
        "none",
        "--dry-run",
    ]
    .map(String::from)
    .into();
    run(d, &args).unwrap();
    assert!(d.join("out/pool/commander.manifest.json").is_file());
    assert!(!d.join("out/blocks").exists());
    // A real run without eval4 or net is refused up front.
    assert!(run(d, &["--plan".into(), plan_file.display().to_string()]).is_err());
    // A plan on gate seeds is refused even in a dry run.
    let mut gated = plan;
    gated.blocks[0].first_seed = 97_960_001;
    fs::write(&plan_file, serde_json::to_string(&gated).unwrap()).unwrap();
    assert!(run(d, &args).is_err());
}

/// The count report sums what the filed blocks say and lists a block that is not there as missing.
#[test]
fn the_count_report_sums_filed_blocks_and_lists_missing_ones() {
    let r = rig();
    let remote = DirRemote::new(&r.dir.path().join("drive"));
    let plan = blocks(3);
    let fake = Fake::default();
    *fake.crash_on.borrow_mut() = Some(plan.blocks[1].id.clone());
    assert!(go(&r, &fake, &plan, Some(&remote), false, false).is_err());
    let text = crate::k2_collect::report::count_report(&remote, &plan, MAX_ANSWER_CAP).unwrap();
    let all = text.lines().find(|l| l.starts_with("| **all**")).unwrap();
    let cells: Vec<&str> = all.split('|').map(str::trim).collect();
    assert_eq!(cells[2], "3", "blocks: {all}");
    assert_eq!(cells[3], "2", "two blocks are not on the remote: {all}");
    assert!(text.contains("Blocks with games != planned: none"), "{text}");
}
