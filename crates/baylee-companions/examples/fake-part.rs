//! Stands in for every program the supervisor starts, in its tests only.
//!
//! It is the interpreter (`#!`) of small files that say in JSON which program
//! they are, so that each version is a file with a digest of its own. What
//! happened goes to `$HOME/log`, and a file named after a wish in `$HOME`
//! makes it do something. A gateway that no supervisor started is one itself,
//! as the real one is, and what it has to say goes to `$HOME/supervisors`.

use baylee_companions::wire::{
    EXIT_AGAIN, EXIT_NO_DATABASE, LATER_SCHEMA_VAR, SUPERVISED_STATE_VAR, SUPERVISED_VAR, Says,
    Stage, Told,
};
use baylee_protocol::execution::{Identity, Variant};
use serde_json::{Value, json};
use std::io::{BufRead as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

fn main() {
    let mut args = std::env::args().skip(1);
    // Cargo and nextest may run the example as an empty test target, without
    // arguments or with `--list`. A supervisor's program is named by its file.
    let Some(path) = args.next().filter(|first| !first.starts_with("--")) else {
        return;
    };
    let path = PathBuf::from(path);
    let file = std::fs::read_to_string(&path).unwrap();
    let own: Value = serde_json::from_str(file.split_once('\n').unwrap().1).unwrap();
    let text = |name: &str| own[name].as_str().unwrap_or_default().to_owned();
    let version = text("version");
    let build = format!("{version} ({})", &text("commit")[..10]);
    match (text("program").as_str(), args.next().as_deref()) {
        ("baylee-gateway", Some("schema")) => println!("{}", own["schema"]),
        ("baylee-gateway", None) if std::env::var_os(SUPERVISED_VAR).is_none() => {
            supervise(&path, &version, &text("commit"), build, &text("fault"));
        }
        ("baylee-gateway", None) => gateway(&version, &build, &text("fault")),
        ("baylee-agent", Some("--metadata")) => {
            asked(&path, &text("fault"));
            println!(
                "{}",
                json!({"build": build, "protocol": baylee_protocol::PROTOCOL_VERSION})
            );
        }
        ("baylee-agent", None) => agent(&version),
        (engine, Some("--metadata")) => {
            asked(&path, &text("fault"));
            let variant = if engine == "baylee-engine-server" {
                Variant::Standard
            } else {
                Variant::StandardLoops
            };
            let identity = Identity::native(variant, &build, &text("commit"), 19);
            println!("{}", String::from_utf8(identity.to_metadata()).unwrap());
        }
        other => panic!("{other:?}"),
    }
}

/// Where a test wants to know that a program ran at all, which has no `$HOME`
/// when it is only asked: beside it, one line a run.
fn asked(program: &Path, fault: &str) {
    if fault == "speaks" {
        let log = program.with_file_name("asked");
        let mut log = std::fs::File::options()
            .append(true)
            .create(true)
            .open(log)
            .unwrap();
        log.write_all(b"asked\n").unwrap();
    }
}

/// What `baylee-gateway` is when nobody supervises it, over the programs that
/// lie beside `file`.
fn supervise(file: &Path, version: &str, commit: &str, build: String, fault: &str) {
    use baylee_companions::{launch, supervisor::Setup, testkit};
    let said = std::fs::File::options()
        .append(true)
        .create(true)
        .open(home().join("supervisors"))
        .unwrap();
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::INFO)
        .with_writer(said)
        .init();
    tracing::info!("supervisor {version} starts");
    std::fs::write(
        home().join(format!("supervisor-{version}.pid")),
        std::process::id().to_string(),
    )
    .unwrap();
    match fault {
        "no supervisor" => std::process::exit(4),
        "deaf supervisor" => loop {
            std::thread::park();
        },
        _ => {}
    }
    let mut setup = Setup::here().unwrap();
    file.clone_into(&mut setup.gateway);
    file.parent().unwrap().clone_into(&mut setup.beside);
    setup.version = version.parse().unwrap();
    setup.commit = commit.into();
    setup.dirty = false;
    setup.build = build;
    setup.pace = testkit::pace();
    if let Ok(ms) = std::env::var("BAYLEE_TEST_WAITS_MS") {
        setup.pace.waits_most = Duration::from_millis(ms.parse().unwrap());
    }
    let code = tokio::runtime::Runtime::new().unwrap().block_on(async {
        use tokio::signal::unix::{SignalKind, signal};
        let mut term = signal(SignalKind::terminate()).unwrap();
        let stop = async move {
            term.recv().await;
        };
        launch::run(setup, stop).await.unwrap_or_else(|why| {
            tracing::error!("{why}");
            2
        })
    });
    std::process::exit(code);
}

fn home() -> PathBuf {
    std::env::var_os("HOME").unwrap().into()
}

fn log(line: &str) {
    // Where a test failed its directory is gone, and who writes there still
    // has to end.
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(home().join("log"))
    {
        let _ = file.write_all(format!("{line}\n").as_bytes());
    }
}

/// Writes down what this process was given.
fn environment(name: &str) {
    let mut all = String::new();
    for (name, value) in std::env::vars() {
        all.extend([name.as_str(), "=", value.as_str(), "\n"]);
    }
    std::fs::write(home().join(name), all).unwrap();
}

/// Whether the test wishes for this, once.
fn wished(name: &str) -> bool {
    std::fs::remove_file(home().join(name)).is_ok()
}

/// Calls `line` for each line of standard input and `end` at its end.
fn listen(line: impl Fn(&str) + Send + 'static, end: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        for said in std::io::stdin().lock().lines() {
            let Ok(said) = said else { break };
            line(&said);
        }
        end();
    });
}

/// Whether the test wants this of `version`, for as long as it says so.
fn is(name: &str, version: &str) -> bool {
    std::fs::read_to_string(home().join(name)).is_ok_and(|it| it == version)
}

fn connected(run: &Path) -> PathBuf {
    run.join("agent-is-here")
}

fn gateway(version: &str, build: &str, fault: &str) {
    let _at_work = std::env::var_os(SUPERVISED_STATE_VAR)
        .and_then(|state| baylee_companions::locks::at_work(Path::new(&state)));
    let later = std::env::var_os(LATER_SCHEMA_VAR).is_some();
    log(&format!("gateway {version} starts, later schema {later}"));
    std::fs::write(home().join("gateway.pid"), std::process::id().to_string()).unwrap();
    if fault == "exits" {
        std::process::exit(3);
    }
    let run = PathBuf::from(std::env::var_os(SUPERVISED_VAR).unwrap());
    environment("gateway.env");
    let own = version.to_owned();
    listen(
        |said| std::fs::write(home().join("told"), said).unwrap(),
        move || {
            // Its games take a while to store.
            if home().join("stores").exists() {
                std::thread::sleep(Duration::from_millis(1500));
            }
            log(&format!("gateway {own} stops"));
            std::process::exit(0);
        },
    );
    let _ = std::fs::remove_file(connected(&run));
    let heard = baylee_companions::lines::Heard::at(&run).unwrap();
    std::thread::spawn(move || {
        let mut all = String::new();
        while let Ok((part, line)) = heard.next() {
            all.extend([part.as_str(), ": ", line.as_str(), "\n"]);
            let _ = std::fs::write(home().join("heard"), &all);
        }
    });
    let mut with_an_agent = 0;
    for beat in 1.. {
        std::thread::sleep(Duration::from_millis(20));
        if fault == "silent" {
            continue;
        }
        if wished("gateway-again") {
            std::process::exit(EXIT_AGAIN);
        }
        if wished("gateway-ends") {
            std::process::exit(7);
        }
        if wished("no-database") {
            std::process::exit(EXIT_NO_DATABASE);
        }
        with_an_agent += u32::from(connected(&run).exists());
        if with_an_agent > 20 && is("dies", version) {
            std::process::exit(7);
        }
        let _ = Says {
            build: build.into(),
            port: 1,
            ok: !is("not-yet", version),
            agents: connected(&run).exists().into(),
            holds: std::fs::read_to_string(home().join("holds")).ok(),
            ready: !home().join("does-not-know").exists()
                && std::fs::read_to_string(home().join("told"))
                    .ok()
                    .and_then(|said| Told::read(&said))
                    .is_some_and(|told| told.update.stage == Stage::Ready),
            engine_revisions: std::fs::read_to_string(home().join("revisions"))
                .map_or_else(|_| Vec::new(), |t| t.lines().map(str::to_owned).collect()),
            broken: if with_an_agent > 20 && is("engines-die", version) {
                3
            } else {
                0
            },
            beat,
        }
        .write(&run);
    }
}

fn agent(version: &str) {
    let var = |name: &str| std::env::var(name).unwrap();
    let engines = 1 + std::env::split_paths(&var("BAYLEE_ENGINE_BINS"))
        .filter(|path| path.is_file())
        .count();
    log(&format!("agent {version} starts with {engines} engines"));
    std::fs::write(home().join("agent.pid"), std::process::id().to_string()).unwrap();
    let mark = std::env::var(baylee_worker::log::MARK_ENV).unwrap();
    let mut out = baylee_worker::log::Marked::new(std::io::stdout(), Some(mark.into()));
    out.write_all(b"hello from the agent\nand words that break its line\n")
        .unwrap();
    println!("printed beside the log");
    out.write_all(b"the agent goes on\n").unwrap();
    environment("agent.env");
    let socket = PathBuf::from(var("BAYLEE_GATEWAY").strip_prefix("unix:").unwrap());
    let here = connected(socket.parent().unwrap());
    let own = version.to_owned();
    let gone = here.clone();
    listen(
        |_| {},
        move || {
            let _ = std::fs::remove_file(gone);
            log(&format!("agent {own} stops"));
            std::process::exit(0);
        },
    );
    for beat in 1.. {
        let _ = std::fs::write(&here, "");
        if wished("agent-ends") || (beat > 20 && is("agent-dies", version)) {
            let _ = std::fs::remove_file(&here);
            std::process::exit(9);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
