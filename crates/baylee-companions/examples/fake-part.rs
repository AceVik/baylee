//! Stands in for every program the supervisor starts, in its tests only.
//!
//! It is the interpreter (`#!`) of small files that say in JSON which program
//! they are, so that each version is a file with a digest of its own. What
//! happened goes to `$HOME/log`, and a file named after a wish in `$HOME`
//! makes it do something.

use baylee_companions::wire::{EXIT_AGAIN, LATER_SCHEMA_VAR, SUPERVISED_VAR, Says};
use baylee_protocol::execution::{Identity, Variant};
use serde_json::{Value, json};
use std::io::{BufRead as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(file) = args.next() else {
        // Cargo may run the example directly as an empty test target.
        if std::env::var_os("FAKE_SUPERVISOR").is_some() {
            supervise();
        }
        return;
    };
    let file = std::fs::read_to_string(file).unwrap();
    let own: Value = serde_json::from_str(file.split_once('\n').unwrap().1).unwrap();
    let text = |name: &str| own[name].as_str().unwrap_or_default().to_owned();
    let version = text("version");
    let build = format!("{version} ({})", &text("commit")[..10]);
    match (text("program").as_str(), args.next().as_deref()) {
        ("baylee-gateway", Some("schema")) => println!("{}", own["schema"]),
        ("baylee-gateway", None) => gateway(&version, &build, &text("fault")),
        ("baylee-agent", Some("--metadata")) => println!(
            "{}",
            json!({"build": build, "protocol": baylee_protocol::PROTOCOL_VERSION})
        ),
        ("baylee-agent", None) => agent(&version),
        (engine, Some("--metadata")) => {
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

/// The supervisor in a process of its own, for a test that kills it: over the
/// programs in `FAKE_SUPERVISOR`, until it is killed.
fn supervise() {
    use baylee_companions::supervisor::{Setup, run};
    let beside = PathBuf::from(std::env::var_os("FAKE_SUPERVISOR").unwrap());
    let mut setup = Setup::here().unwrap();
    setup.gateway = beside.join("baylee-gateway");
    setup.beside = beside;
    setup.version = std::env::var("FAKE_VERSION").unwrap().parse().unwrap();
    setup.build = std::env::var("FAKE_BUILD").unwrap();
    setup.pace.tick = Duration::from_millis(20);
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime
        .block_on(run(setup, std::future::pending()))
        .unwrap();
}

fn home() -> PathBuf {
    std::env::var_os("HOME").unwrap().into()
}

fn log(line: &str) {
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(home().join("log"))
        .unwrap();
    file.write_all(format!("{line}\n").as_bytes()).unwrap();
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

fn connected(run: &Path) -> PathBuf {
    run.join("agent-is-here")
}

fn gateway(version: &str, build: &str, fault: &str) {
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
            log(&format!("gateway {own} stops"));
            std::process::exit(0);
        },
    );
    let _ = std::fs::remove_file(connected(&run));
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
        let _ = Says {
            build: build.into(),
            port: 1,
            ok: true,
            agents: connected(&run).exists().into(),
            holds: std::fs::read_to_string(home().join("holds")).ok(),
            engine_revisions: std::fs::read_to_string(home().join("revisions"))
                .map_or_else(|_| Vec::new(), |t| t.lines().map(str::to_owned).collect()),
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
    println!("hello from the agent");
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
    loop {
        let _ = std::fs::write(&here, "");
        if wished("agent-ends") {
            let _ = std::fs::remove_file(&here);
            std::process::exit(9);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
