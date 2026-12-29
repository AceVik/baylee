//! Who holds the account's key in a page (`docs/central-login.md` §"The
//! account's worker in a page"). A page runs two programs with memories of
//! their own: the game, and the account's worker. The master key and Central's
//! session are in the worker's alone, so the code that could hold them is
//! linked there and never into the game: what is not in a program cannot be
//! put into its memory by a later change that nobody noticed.
use std::{collections::BTreeSet, path::Path, process::Command};

/// The master key and the session (`central-client`, `central-crypto`), and the
/// transport that carries the session's bearer.
const HOLDS_THE_KEY: [&str; 3] = ["central-client", "central-crypto", "ureq"];

/// What only a desktop has: the system's keyring, and TLS of its own.
const NATIVE_ONLY: [&str; 3] = ["baylee-keyring", "ring", "rustls"];

const PAGE: &str = "wasm32-unknown-unknown";
const DESKTOP: &str = "x86_64-unknown-linux-gnu";

/// The crates that `package` links for `target`, by cargo's own resolution: one
/// that is not in the graph cannot be in the program. Asked for one package at
/// a time, as each of the page's modules is built.
fn linked(package: &str, target: &str) -> BTreeSet<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new(env!("CARGO"))
        .current_dir(root)
        .args(["tree", "--locked", "-p", package, "--target", target])
        .args(["-e", "normal", "--prefix", "none", "--format", "{p}"])
        .output()
        .expect("cargo tree starts");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .expect("crate names")
        .lines()
        .filter_map(|line| line.split_whitespace().next().map(str::to_owned))
        .collect()
}

#[test]
fn the_pages_game_links_nothing_that_holds_the_key() {
    let game = linked("baylee-client", PAGE);
    assert!(
        game.contains("baylee-client-core"),
        "the walk found {game:?}"
    );
    // The worker is a program of its own; linked into the game it would put
    // the key into the game's memory.
    let kept_out = HOLDS_THE_KEY
        .iter()
        .chain(&NATIVE_ONLY)
        .chain(&["baylee-account-worker"]);
    let leaked: Vec<_> = kept_out.filter(|name| game.contains(**name)).collect();
    assert!(leaked.is_empty(), "linked into the page's game: {leaked:?}");
}

#[test]
fn the_pages_worker_holds_the_key_and_nothing_of_the_game() {
    let worker = linked("baylee-account-worker", PAGE);
    let missing: Vec<_> = HOLDS_THE_KEY
        .iter()
        .filter(|name| !worker.contains(**name))
        .collect();
    assert!(missing.is_empty(), "no longer in the worker: {missing:?}");
    let leaked: Vec<_> = NATIVE_ONLY
        .iter()
        .chain(&["baylee-client", "bevy"])
        .filter(|name| worker.contains(**name))
        .collect();
    assert!(leaked.is_empty(), "linked into the worker: {leaked:?}");
}

#[test]
fn every_name_kept_out_is_a_crate_the_desktop_links() {
    // A renamed one would otherwise pass above unseen.
    let desktop = linked("baylee-client", DESKTOP);
    let gone: Vec<_> = HOLDS_THE_KEY
        .iter()
        .chain(&NATIVE_ONLY)
        .filter(|name| !desktop.contains(**name))
        .collect();
    assert!(gone.is_empty(), "no longer in the desktop client: {gone:?}");
}
