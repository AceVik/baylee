//! The deployer asks for Baylee's own page as it is served, and says when it comes
//! without its policy (`deploy/page.rs`).
mod hooks_harness;

use baylee_ops::page_site;
use hooks_harness::{A, Ran, Server};

const LINE: &str = "https://gateway.baylee.app wss://gateway.baylee.app";

fn asked(ran: &Ran) -> usize {
    ran.calls.matches("https://play.baylee.app/").count()
}

/// The page as Caddy sends it with `line` in its policy, and without the policy for
/// none, as HTTP/2 leaves out one with a line break in it.
fn sent(caddy: &str, line: Option<&str>) -> String {
    let mut said = String::from("HTTP/2 200 \r\n");
    for (name, value) in page_site::named(caddy).unwrap() {
        match line {
            None if name == "Content-Security-Policy" => {}
            _ => {
                let value = value.replace(page_site::GATEWAYS, line.unwrap_or_default());
                said.extend([&name.to_lowercase(), ": ", &value, "\r\n"]);
            }
        }
    }
    said + "\r\n<script src=\"/play/boot.js\" data-account=\"/play/account-1.js\" data-clock=\"/play/clock-1.js\"></script>"
}

/// An hour later, as far as the last answer goes.
fn an_hour_passes(server: &Server) {
    let asked = std::fs::File::options()
        .write(true)
        .open(server.root.join("state/page-asked"))
        .unwrap();
    let then = std::time::SystemTime::now() - std::time::Duration::from_mins(61);
    asked.set_modified(then).unwrap();
}

#[test]
fn a_page_without_its_policy_fails_one_run_an_hour_until_it_is_mended() {
    let snippet = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/server/play-app.caddy"
    );
    let caddy = std::fs::read_to_string(snippet).unwrap();
    let server = Server::with_hooks();
    server.set("tags", &format!("{A}\trefs/tags/v1.0.0"));
    server.set("shown", &caddy);
    server.set("page", &sent(&caddy, None));

    // Where the page is not installed nobody asks for it.
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert_eq!(server.deployed().as_deref(), Some(A));
    assert_eq!(asked(&ran), 0, "{}", ran.calls);

    let settings = server.root.join("caddy");
    std::fs::create_dir_all(settings.join("sites")).unwrap();
    std::fs::write(settings.join("sites/play-app.caddy"), &caddy).unwrap();
    std::fs::write(settings.join("baylee-page-gateways"), LINE).unwrap();
    for _ in 0..2 {
        let ran = server.run(&["watch"]);
        assert!(!ran.ok, "{}", ran.said);
        assert!(ran.said.contains("IS NOT SENT"), "{}", ran.said);
        assert!(ran.said.contains("Content-Security-Policy"), "{}", ran.said);
        assert!(!ran.said.contains("another release's"), "{}", ran.said);
        // The minutes after it are quiet.
        let ran = server.run(&["watch"]);
        assert!(ran.ok, "{}", ran.said);
        assert_eq!(asked(&ran), 0, "{}", ran.calls);
        an_hour_passes(&server);
    }
    // Another list than the one in the file is no better.
    server.set(
        "page",
        &sent(&caddy, Some("https://b.example wss://b.example")),
    );
    // And a block of another release is named.
    std::fs::write(settings.join("sites/play-app.caddy"), "older").unwrap();
    let ran = server.run(&["watch"]);
    assert!(
        !ran.ok && ran.said.contains("another release's"),
        "{}",
        ran.said
    );

    an_hour_passes(&server);
    server.set("page", &sent(&caddy, Some(LINE)));
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert_eq!(asked(&ran), 4, "{}", ran.calls);
    // In order, so not asked again within the hour.
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert_eq!(asked(&ran), 0, "{}", ran.calls);
}

/// Staging's server asks for staging's page and holds it to staging's addresses; the
/// page of live, sent there by mistake, does not pass. A slip in the word asks nobody.
#[test]
fn a_staging_server_asks_for_its_own_page() {
    let snippet = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/server/play-app.caddy"
    );
    let live = std::fs::read_to_string(snippet).unwrap();
    let staging = page_site::block(&live, page_site::Deployment::Staging);
    let server = Server::with_hooks();
    server.set("tags", &format!("{A}\trefs/tags/v1.0.0"));
    server.set("shown", &live);
    std::fs::write(server.etc.join("deploy.env"), "DEPLOYMENT=staging\n").unwrap();
    let settings = server.root.join("caddy");
    std::fs::create_dir_all(settings.join("sites")).unwrap();
    std::fs::write(settings.join("sites/play-app.caddy"), &staging).unwrap();
    std::fs::write(settings.join("baylee-page-gateways"), LINE).unwrap();

    server.set("page", &sent(&live, Some(LINE)));
    let ran = server.run(&["watch"]);
    assert!(!ran.ok && ran.said.contains("IS NOT SENT"), "{}", ran.said);
    assert!(!ran.said.contains("another release's"), "{}", ran.said);
    an_hour_passes(&server);
    server.set("page", &sent(&staging, Some(LINE)));
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert!(
        ran.calls.contains("https://play-staging.home.baylee.app/"),
        "{}",
        ran.calls
    );
    assert_eq!(asked(&ran), 0, "live's page: {}", ran.calls);

    an_hour_passes(&server);
    std::fs::write(server.etc.join("deploy.env"), "DEPLOYMENT=stage\n").unwrap();
    let ran = server.run(&["watch"]);
    assert!(!ran.ok && ran.said.contains("DEPLOYMENT"), "{}", ran.said);
    assert!(!ran.calls.contains("https://play"), "{}", ran.calls);
}

/// A server that takes its time holds up no deploy: the lock is free while the page is
/// asked for, and all of its answers share the ten seconds.
#[cfg(unix)]
#[test]
fn the_page_is_asked_for_with_the_lock_free_and_not_for_long() {
    use std::io::Write as _;
    let snippet = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/server/play-app.caddy"
    );
    let caddy = std::fs::read_to_string(snippet).unwrap();
    let server = Server::with_hooks();
    server.set("tags", &format!("{A}\trefs/tags/v1.0.0"));
    server.set("shown", &caddy);
    assert!(server.run(&["watch"]).ok);
    let settings = server.root.join("caddy");
    std::fs::create_dir_all(settings.join("sites")).unwrap();
    std::fs::write(settings.join("sites/play-app.caddy"), &caddy).unwrap();
    std::fs::write(settings.join("baylee-page-gateways"), LINE).unwrap();

    // Each answer waits in a pipe of its own until it is written.
    let answers = server.ctl.join("page");
    let new_pipe = || {
        let pipe = server.ctl.join("next");
        let made = std::process::Command::new("mkfifo").arg(&pipe).status();
        assert!(made.unwrap().success());
        std::fs::rename(&pipe, &answers).unwrap();
    };
    new_pipe();
    let ran = std::thread::scope(|scope| {
        let run = scope.spawn(|| server.run(&["watch"]));
        for _ in 0..4 {
            // Opens once somebody reads it, so while the page is asked for.
            let mut answer = std::fs::File::options().write(true).open(&answers).unwrap();
            let lock = std::fs::File::open(server.root.join("state/lock")).unwrap();
            assert!(lock.try_lock().is_ok(), "a deploy would have to wait");
            std::thread::sleep(std::time::Duration::from_millis(50));
            new_pipe();
            answer
                .write_all(sent(&caddy, Some(LINE)).as_bytes())
                .unwrap();
        }
        run.join().unwrap()
    });
    assert!(ran.ok, "{}", ran.said);
    let left: Vec<f64> = ran
        .calls
        .lines()
        .filter(|call| call.contains("https://play.baylee.app/"))
        .filter_map(|call| call.split_once("--max-time ")?.1.split(' ').next())
        .map(|seconds| seconds.parse().unwrap())
        .collect();
    assert_eq!(left.len(), 4, "{}", ran.calls);
    assert!(
        left[0] <= 10.0 && left.is_sorted_by(|a, b| a > b),
        "{left:?}"
    );
}
