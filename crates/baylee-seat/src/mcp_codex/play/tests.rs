//! The pane and the controller against each other, with a fake Codex.

use super::*;
use crate::mcp_codex::{Client, config::sample, pane, session};
use std::{
    os::unix::fs::PermissionsExt as _,
    path::PathBuf,
    sync::atomic::{AtomicU32, Ordering},
};

const BEARER: &str = "seat-bearer-for-the-test";

fn scratch() -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "bmc{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    session::private_dir(&dir).unwrap();
    dir
}

/// A fake `codex`: notes its argument line and whether the bearer reached its
/// environment, reads its prompt, and exits as told.
fn fake_codex(dir: &std::path::Path, tail: &str) -> PathBuf {
    let path = dir.join("fake-codex");
    let note = dir.join("seen");
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\necho \"argv: $*\" >> '{note}'\necho \"env: ${{BAYLEE_SEAT_BEARER}}\" >> '{note}'\n\
             cat > /dev/null\n{tail}\n",
            note = note.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
    path
}

/// A fake `codex` of `body` alone.
fn fake_codex_that(dir: &std::path::Path, body: &str) -> PathBuf {
    let path = dir.join("fake-codex");
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
    path
}

fn game(
    codex: PathBuf,
    state: &std::path::Path,
    max_runs: u32,
) -> (Config, session::Session, UnixListener) {
    let mut config = sample(state);
    config.client = Client::Codex {
        program: codex,
        home: state.into(),
    };
    config.max_runs = max_runs;
    let session = session::create(
        &config,
        "http://127.0.0.1:4123/mcp/seat",
        4123,
        SystemTime::now(),
        None,
    )
    .unwrap();
    let listener = UnixListener::bind(session.socket()).unwrap();
    (config, session, listener)
}

const QUICK: Timing = Timing {
    accept: Duration::from_secs(5),
    grace: Duration::ZERO,
    quota: Duration::from_mins(3),
};

#[test]
fn the_decision_follows_the_run_and_time_limits() {
    let config = sample(Path::new("/s"));
    assert_eq!(decide(1, Duration::ZERO, &config), Decision::Again);
    assert!(matches!(
        decide(3, Duration::ZERO, &config),
        Decision::Stop(_)
    ));
    assert!(matches!(
        decide(1, Duration::from_mins(90), &config),
        Decision::Stop(_)
    ));
}

#[test]
fn the_pane_runs_codex_again_until_the_controller_stops_it() {
    let state = scratch();
    let (config, session, listener) = game(fake_codex(&state, "exit 3"), &state, 2);
    let dir = session.dir.clone();
    let pane = std::thread::spawn(move || pane::run(&dir));
    let stream = accept_within(&listener, QUICK.accept).unwrap();
    let log = Log::new(&state);
    let error = serve(&stream, BEARER, &config, QUICK, Instant::now(), &log);
    assert!(error.to_string().contains("run limit"), "{error}");
    pane.join().unwrap().unwrap();

    let seen = std::fs::read_to_string(state.join("seen")).unwrap();
    assert_eq!(
        seen.matches("argv: exec -m gpt-6.1-terra").count(),
        2,
        "{seen}"
    );
    assert_eq!(seen.matches(&format!("env: {BEARER}")).count(), 2);
    assert!(
        !seen
            .lines()
            .filter(|l| l.starts_with("argv:"))
            .any(|l| l.contains(BEARER)),
        "the bearer is not in the argument line"
    );
    let launch = std::fs::read_to_string(session.dir.join("launch.json")).unwrap();
    assert!(!launch.contains(BEARER));
    let log = std::fs::read_to_string(state.join("controller.log")).unwrap();
    assert!(log.contains("run 1 exited with status 3") && log.contains("decision: again"));
    assert!(log.contains("decision: stop") && !log.contains(BEARER));
    std::fs::remove_dir_all(state).unwrap();
}

#[test]
fn a_controller_that_goes_away_stops_a_running_codex() {
    let state = scratch();
    let (_config, session, listener) = game(fake_codex(&state, "exec sleep 60"), &state, 2);
    let dir = session.dir.clone();
    let pane = std::thread::spawn(move || pane::run(&dir));
    let mut stream = accept_within(&listener, QUICK.accept).unwrap();
    stream.write_all(format!("{BEARER}\n").as_bytes()).unwrap();
    std::thread::sleep(Duration::from_millis(500));
    let began = Instant::now();
    drop(stream);
    pane.join().unwrap().unwrap();
    assert!(began.elapsed() < Duration::from_secs(10));
    std::fs::remove_dir_all(state).unwrap();
}

/// A client that says its quota is gone is not started again, and the runner
/// hears why.
#[test]
fn a_used_up_quota_ends_the_game_at_once() {
    let state = scratch();
    let body = "echo 'ERROR: You have hit your usage limit.' >&2\nexec sleep 60";
    let (config, session, listener) = game(fake_codex(&state, body), &state, 3);
    let dir = session.dir.clone();
    let pane = std::thread::spawn(move || pane::run(&dir));
    let stream = accept_within(&listener, QUICK.accept).unwrap();
    let began = Instant::now();
    let stopped = serve(&stream, BEARER, &config, QUICK, began, &Log::new(&state));
    assert_eq!(
        stopped.line().as_deref(),
        Some(r#"{"stopped":"quota","until":null}"#)
    );
    pane.join().unwrap().unwrap();
    assert!(began.elapsed() < Duration::from_secs(20));
    let seen = std::fs::read_to_string(state.join("seen")).unwrap();
    assert_eq!(seen.matches("argv:").count(), 1, "{seen}");
    std::fs::remove_dir_all(state).unwrap();
}

/// Codex is asked for its quota while it plays: before bought credits would
/// begin, the seat goes on by another way.
#[test]
fn a_game_ends_before_the_plan_does() {
    let state = scratch();
    // The first time it is asked it says nothing.
    let first = state.join("asked-before").display().to_string();
    let body = r#"[ "$1" = app-server ] && [ ! -e FIRST ] && : > FIRST && exit 0
[ "$1" = app-server ] && echo '{"id":1,"result":{"rateLimits":{"primary":{"usedPercent":96,"resetsAt":9}}}}' && exit 0
exec sleep 60"#;
    let body = body.replace("FIRST", &first);
    let (config, session, listener) = game(fake_codex_that(&state, &body), &state, 3);
    let dir = session.dir.clone();
    let pane = std::thread::spawn(move || pane::run(&dir));
    let stream = accept_within(&listener, QUICK.accept).unwrap();
    let timing = Timing {
        quota: Duration::from_millis(200),
        ..QUICK
    };
    let stopped = serve(
        &stream,
        BEARER,
        &config,
        timing,
        Instant::now(),
        &Log::new(&state),
    );
    assert!(stopped.line().unwrap().contains("quota"), "{stopped}");
    drop(stream);
    pane.join().unwrap().unwrap();
    std::fs::remove_dir_all(state).unwrap();
}

/// Before the first run the client says how its plan stands: a used one plays
/// nothing, and neither does one that says nothing where another way follows.
#[test]
fn a_plan_is_known_before_anything_is_played() {
    let state = scratch();
    let said = |percent: u8| {
        format!(
            r#"echo '{{"id":1,"result":{{"rateLimits":{{"primary":{{"usedPercent":{percent},"resetsAt":9}}}}}}}}'"#
        )
    };
    let first = |body: &str, file: bool| {
        let mut config = sample(&state);
        config.client = Client::Codex {
            program: fake_codex_that(&state, body),
            home: state.clone(),
        };
        config.quota_file = file.then(|| state.join("quota.json"));
        before_the_first_run(&config)
    };
    for file in [false, true] {
        assert!(first(&said(40), file).is_ok());
        let used = first(&said(96), file).unwrap_err();
        assert_eq!(
            used.line().as_deref(),
            Some(r#"{"stopped":"quota","until":9}"#)
        );
    }
    assert!(first("exit 0", false).is_ok(), "nobody could take over");
    let unknown = first("exit 0", true).unwrap_err();
    assert!(unknown.line().is_none() && unknown.to_string() == UNKNOWN);
    std::fs::remove_dir_all(state).unwrap();
}

/// A client that stops saying how its plan stands is not played on where
/// another way follows.
#[test]
fn a_game_does_not_go_on_beside_an_unknown_plan() {
    let state = scratch();
    let body = "[ \"$1\" = app-server ] && exit 0\nexec sleep 60";
    let (mut config, session, listener) = game(fake_codex_that(&state, body), &state, 3);
    config.quota_file = Some(state.join("quota.json"));
    let dir = session.dir.clone();
    let pane = std::thread::spawn(move || pane::run(&dir));
    let stream = accept_within(&listener, QUICK.accept).unwrap();
    let timing = Timing {
        quota: Duration::from_millis(100),
        ..QUICK
    };
    let log = Log::new(&state);
    let stopped = serve(&stream, BEARER, &config, timing, Instant::now(), &log);
    assert_eq!(stopped.to_string(), UNKNOWN);
    drop(stream);
    pane.join().unwrap().unwrap();
    std::fs::remove_dir_all(state).unwrap();
}

#[test]
fn garbage_from_the_pane_ends_the_controller() {
    let state = scratch();
    let (config, session, listener) = game(fake_codex(&state, "exit 0"), &state, 2);
    let socket = session.socket();
    let client = std::thread::spawn(move || {
        let mut stream = UnixStream::connect(socket).unwrap();
        stream.write_all(b"hello\n").unwrap();
        stream
    });
    let stream = accept_within(&listener, QUICK.accept).unwrap();
    let error = serve(
        &stream,
        BEARER,
        &config,
        QUICK,
        Instant::now(),
        &Log::new(&state),
    );
    assert!(error.to_string().contains("unknown message"), "{error}");
    drop(client.join().unwrap());
    std::fs::remove_dir_all(state).unwrap();
}

#[test]
fn a_pane_that_never_comes_is_not_waited_for_forever() {
    let state = scratch();
    let (_config, _session, listener) = game(fake_codex(&state, "exit 0"), &state, 1);
    assert!(accept_within(&listener, Duration::from_millis(200)).is_err());
    std::fs::remove_dir_all(state).unwrap();
}

#[test]
fn sessions_are_private_and_the_oldest_directories_are_pruned() {
    let state = scratch();
    let config = sample(&state);
    let log = Log::new(&state);
    let sessions = state.join("sessions");
    for stamp in [
        "20261201T000000Z-1",
        "20261202T000000Z-2",
        "20261203T000000Z-3",
    ] {
        session::private_dir(&sessions.join(stamp)).unwrap();
    }
    session::private_dir(&sessions.join("notes")).unwrap();
    let mut config = config;
    config.keep_sessions = 2;
    prune_old(&config, &log);
    let mut left = prune::directories(&sessions);
    left.sort();
    assert_eq!(left, ["20261203T000000Z-3"]);
    assert!(sessions.join("notes").is_dir(), "only our names go");
    let session = session::create(
        &config,
        "http://127.0.0.1:9/mcp/seat",
        9,
        SystemTime::now(),
        None,
    )
    .unwrap();
    let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&session.dir), 0o700);
    assert_eq!(mode(&session.dir.join("work")), 0o700);
    assert_eq!(mode(&session.dir.join("launch.json")), 0o600);
    std::fs::remove_dir_all(state).unwrap();
}
