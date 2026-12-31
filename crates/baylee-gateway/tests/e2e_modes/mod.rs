//! Casual rooms and Limited pods, from the create request to the stored result.
//! See docs/dev/commands.md for the two engine binaries used by the long run.
mod audit;
mod balance;
mod cases;
#[cfg(unix)]
mod lifecycle;
mod play;
mod room;
mod traitor;

use crate::{
    common,
    e2e_moderation::{Console, admin, console},
    e2e_processes::{Agent, sibling},
};
use baylee_core::preset::GameType;
use cases::{Case, Kind};
use sea_orm::{Database, DatabaseConnection};
use std::sync::Arc;
use std::{
    process::{Command, Stdio},
    time::{Duration, Instant},
};

async fn agent(gw: &common::Gateway) -> Agent {
    let program = |name: &str| {
        sibling(name).unwrap_or_else(|| panic!("build {name} first (docs/dev/commands.md)"))
    };
    let agent = Agent(
        Command::new(program("baylee-agent"))
            .env("BAYLEE_GATEWAY", format!("http://127.0.0.1:{}", gw.port))
            .env("BAYLEE_AGENT_TOKEN", &gw.agent_token)
            .env("BAYLEE_AGENT_NAME", "matrix")
            .env("BAYLEE_AGENT_CAPACITY", "8")
            // Repeat the house decisions from the record. Search shares a
            // wall budget across processes and is not reproducible under load.
            .env("BAYLEE_FORESIGHT", "off")
            .env("BAYLEE_ENGINE_BIN", program("baylee-engine-server"))
            .env("BAYLEE_ENGINE_BINS", program("baylee-engine-server-loops"))
            .env("RUST_LOG", "error")
            .stdout(Stdio::null())
            .spawn()
            .expect("agent"),
    );
    for _ in 0..common::WAIT_TRIES {
        if common::http(gw.port, "GET", "/health", None, "")
            .1
            .contains("\"connected\":1")
        {
            return agent;
        }
        tokio::time::sleep(common::WAIT_STEP).await;
    }
    panic!("agent did not register");
}

async fn game(port: u16, db: &DatabaseConnection, case: Case, game: &room::Game, began: Instant) {
    let ws = play::dial(port, game).await;
    let played = play::finish(ws, case).await;
    let stored = audit::load(db, &game.id).await;
    let preset = audit::preset(&stored.bytes);
    let elapsed = began.elapsed().as_secs_f64();
    audit::check(case, &game.id, &stored, &played, &preset);
    println!(
        "{} {} {} {} {} {} {elapsed:.3} {} {:?}",
        case.kind.name(),
        case.seats,
        case.switches(),
        case.format,
        preset.seed,
        stored.turn,
        stored.reason,
        stored.winners
    );
}

async fn run(c: &Arc<Console>, rows: Vec<Case>, parallel: usize) {
    use futures_util::FutureExt;
    use futures_util::{StreamExt, stream};
    use std::{
        panic::AssertUnwindSafe,
        sync::atomic::{AtomicUsize, Ordering},
    };
    let db = Database::connect(c.gw.database_url()).await.unwrap();
    let failures = AtomicUsize::new(0);
    let count = rows.len();
    stream::iter(rows.into_iter().enumerate())
        .for_each_concurrent(parallel, |(n, case)| {
            let db = db.clone();
            let c = Arc::clone(c);
            let failures = &failures;
            async move {
                let job = tokio::spawn(async move {
                    let began = Instant::now();
                    let room = room::open(c.gw.port, case, n);
                    let play = tokio::time::timeout(
                        Duration::from_secs(180),
                        game(c.gw.port, &db, case, &room, began),
                    );
                    if matches!(AssertUnwindSafe(play).catch_unwind().await, Ok(Ok(()))) {
                        return true;
                    }
                    let _ = admin(
                        &c,
                        "POST",
                        &format!("/admin/games/{}/close", room.id),
                        r#"{"reason":"matrix interrupted"}"#,
                    );
                    let bytes = crate::e2e_restart::stored_record(&c.gw, &room.id);
                    if !bytes.is_empty() {
                        let ending = c.gw.text(&format!(
                            "SELECT coalesce(end_reason, 'incomplete') FROM game_record WHERE game_id='{}'",
                            room.id
                        ));
                        eprintln!(
                            "interrupted {case:?} seed={} game={} ending={ending}",
                            audit::preset(&bytes).seed,
                            room.id
                        );
                    }
                    false
                });
                if !matches!(job.await, Ok(true)) {
                    eprintln!("FAILED {case:?} row={n}");
                    failures.fetch_add(1, Ordering::Relaxed);
                }
            }
        })
        .await;
    db.close().await.unwrap();
    assert_eq!(failures.into_inner(), 0, "failed out of {count}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn casual_tables_finish_and_replay() {
    let c = Arc::new(console("modes"));
    let _runner = common::attach_agent_seeded(&c.gw, 123).await;
    let rows = vec![
        Case {
            kind: Kind::Room(GameType::Duel),
            seats: 2,
            mask: 0,
            format: "modern",
        },
        Case {
            kind: Kind::Room(GameType::Archenemy),
            seats: 3,
            mask: 7,
            format: "pioneer",
        },
    ];
    tokio::time::timeout(Duration::from_secs(110), run(&c, rows, 1))
        .await
        .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
#[ignore = "real agent and both engine binaries, see docs/dev/commands.md"]
async fn every_table() {
    let c = Arc::new(console("matrix"));
    let _agent = agent(&c.gw).await;
    let cases = cases::allowed();
    let rows = if let Ok(retry) = std::env::var("BAYLEE_MATRIX_ROWS") {
        retry
            .split(',')
            .map(|s| case_at(&cases, s.parse().expect("zero-based row number")))
            .collect()
    } else {
        cases
            .iter()
            .copied()
            .cycle()
            .take(cases.len() * 5)
            .collect()
    };
    run(&c, rows, 8).await;
}

fn case_at(cases: &[Case], n: usize) -> Case {
    assert!(n < cases.len() * 5);
    cases[n % cases.len()]
}

#[tokio::test(flavor = "multi_thread", worker_threads = 6)]
#[ignore = "one of each kind with the real processes"]
async fn every_kind() {
    let c = Arc::new(console("kinds"));
    let _agent = agent(&c.gw).await;
    let mut rows = Vec::new();
    for kind in Kind::all() {
        let seats = if kind.limited() {
            3 + usize::from(kind == Kind::Draft)
        } else {
            *kind.game().seat_bounds().end()
        };
        let case = Case {
            kind,
            seats,
            mask: if kind.limited() {
                0
            } else if kind == Kind::Official {
                6
            } else {
                7
            },
            format: if kind.limited() {
                "limited"
            } else {
                "commander"
            },
        };
        rows.push(case);
        if !kind.limited() {
            rows.push(Case {
                mask: 0,
                format: "standard",
                ..case
            });
        }
    }
    run(&c, rows, 6).await;
}
