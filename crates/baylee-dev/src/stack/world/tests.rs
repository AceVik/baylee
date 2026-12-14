use super::{
    Credentials, REALM_TOKEN, WORKER_TOKEN, WORKERS, configure_gateway, realm, report, request,
    requested_worker, worker,
};
use crate::stack::{Action, Options};
use clap::Parser as _;
use std::{ffi::OsStr, fs, path::Path, process::Command};

#[test]
fn world_is_opt_in_and_the_failure_command_has_two_slots() {
    let parse = |args: &[&str]| crate::Cli::try_parse_from(["dev", "stack"].iter().chain(args));
    let up = |args: &[&str]| {
        let crate::Task::Stack(Options {
            command:
                Action::Up {
                    world,
                    no_client,
                    gate_profile,
                    ..
                },
        }) = parse(args).unwrap().task
        else {
            panic!("expected stack up");
        };
        (world, no_client, gate_profile)
    };
    assert_eq!(up(&["up"]), (false, false, false));
    assert_eq!(
        up(&["up", "--central", "..", "--world"]),
        (true, false, false)
    );
    assert_eq!(
        up(&["up", "--world", "--no-client", "--gate-profile"]),
        (true, true, true)
    );
    assert!(parse(&["up", "--central", "..", "--gate-profile"]).is_err());
    for (slot, valid) in [("0", false), ("1", true), ("2", true), ("3", false)] {
        assert_eq!(parse(&["fail-worker", "--slot", slot]).is_ok(), valid);
    }
}

fn value<'a>(cmd: &'a Command, key: &str) -> Option<&'a OsStr> {
    cmd.get_envs()
        .find(|(name, _)| *name == key)
        .and_then(|(_, value)| value)
}

#[test]
fn the_interactive_client_offers_only_its_own_world() {
    let mut client = Command::new("client");
    let url = "http://127.0.0.1:28779";
    for world in [true, false] {
        crate::stack::configure_interactive_client(&mut client, url, 2, world);
        assert_eq!(value(&client, "BAYLEE_GATEWAY"), Some(OsStr::new(url)));
        assert_eq!(
            value(&client, "BAYLEE_DEV_WORLD_GATEWAY"),
            world.then_some(OsStr::new(url))
        );
        assert_eq!(value(&client, "BAYLEE_DEV_CONTROL"), None);
        assert_eq!(value(&client, "BAYLEE_DEV_PASSIVE"), None);
    }
}

#[test]
fn the_gateway_holds_both_keys_and_only_the_realm_has_a_database() {
    let keys = Credentials {
        realm: "r".repeat(64),
        worker: "w".repeat(64),
    };
    let mut gateway = Command::new("gateway");
    configure_gateway(&mut gateway, Some(&keys));
    assert_eq!(value(&gateway, REALM_TOKEN), Some(OsStr::new(&keys.realm)));
    assert_eq!(
        value(&gateway, WORKER_TOKEN),
        Some(OsStr::new(&keys.worker))
    );
    configure_gateway(&mut gateway, None);
    assert!(gateway.get_envs().all(|(_, v)| v.is_none()));
    let zone = worker(Path::new("bin"), 28788, &keys);
    let coord = realm(Path::new("bin"), 28788, &keys, "synthetic");
    for cmd in [&zone, &coord] {
        assert_eq!(cmd.get_args().len(), 0);
        assert_eq!(
            value(cmd, "BAYLEE_WORLD_GATEWAY"),
            Some(OsStr::new("ws://127.0.0.1:28788"))
        );
    }
    assert_eq!(value(&zone, "BAYLEE_WORLD_CAPACITY"), Some(OsStr::new("3")));
    assert_eq!(value(&zone, "DATABASE_URL"), None);
    for key in [
        "BAYLEE_REALM_STORY_MODEL",
        "BAYLEE_REALM_STORY_REMOTE_LIMIT",
        "BAYLEE_ADVENTURE_KEYCHAIN",
        "BAYLEE_ADVENTURE_ENV_FILE",
    ] {
        assert_eq!(value(&zone, key), None);
        assert_eq!(value(&coord, key), std::env::var_os(key).as_deref());
    }
    for child in [&zone, &coord] {
        assert!(value(child, "BAYLEE_ADVENTURE_DEEPSEEK_KEY").is_none());
    }
    assert_eq!(value(&zone, REALM_TOKEN), None);
    assert_eq!(value(&zone, WORKER_TOKEN), Some(OsStr::new(&keys.worker)));
    assert_eq!(value(&coord, REALM_TOKEN), Some(OsStr::new(&keys.realm)));
    assert_eq!(value(&coord, WORKER_TOKEN), None);
    assert_eq!(value(&coord, "DATABASE_URL"), Some(OsStr::new("synthetic")));
}

#[test]
fn a_ready_realm_can_lose_one_worker() {
    assert!(report(Some(
        r#"{"ok":true,"world":{"workers":2,"online":true}}"#
    )));
    assert!(report(Some(
        r#"{"ok":true,"world":{"online":true,"workers":1}}"#
    )));
    assert!(!report(Some(
        r#"{"ok":true,"world":{"online":false,"workers":2}}"#
    )));
    assert!(!report(Some(
        r#"{"ok":true,"world":{"online":true,"workers":0}}"#
    )));
    assert!(!report(Some(
        r#"{"ok":false,"world":{"online":true,"workers":2}}"#
    )));
    assert!(!report(Some(
        r#"{"ok":true,"other":{"online":true,"workers":2}}"#
    )));
    assert!(!report(None));
}

#[test]
fn only_the_supervisors_selected_worker_is_retired_and_never_its_last() {
    let root =
        std::env::temp_dir().join(format!("baylee-world-{}", crate::secret::hex(8).unwrap()));
    fs::create_dir(&root).unwrap();
    let result = (|| -> anyhow::Result<()> {
        let children = ["gateway", WORKERS[0], WORKERS[1]];
        let pid = std::process::id();
        fs::File::create_new(request(&root, 0, 1))?;
        fs::File::create_new(request(&root, pid, 1))?;
        super::clear_requests(&root)?;
        assert!(request(&root, 0, 1).exists());
        assert_eq!(requested_worker(&root, children.into_iter())?, None);
        fs::File::create_new(request(&root, pid, 2))?;
        assert_eq!(requested_worker(&root, children.into_iter())?, Some(2));
        fs::File::create_new(request(&root, pid, 1))?;
        assert_eq!(
            requested_worker(&root, children[..2].iter().copied())?,
            None
        );
        Ok(())
    })();
    fs::remove_dir_all(&root).unwrap();
    result.unwrap();
}
