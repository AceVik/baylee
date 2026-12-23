//! What a page must never hold is not linked into it (`docs/client.md` §"In
//! the browser", "What a browser leaves out").
use std::{collections::BTreeSet, path::Path, process::Command};

/// Signing in at Central and the transport that carries its bearer, the
/// system's keyring, and the TLS stack only native transports use. The reason
/// is safety and not size: a session or a key a page never has cannot be
/// taken from it by a script.
const NATIVE_ONLY: [&str; 7] = [
    "baylee-account",
    "baylee-keyring",
    "central-client",
    "central-crypto",
    "ring",
    "rustls",
    "ureq",
];

/// The crates that `target`'s client links, by cargo's own resolution: one
/// that is not in the graph cannot be in the program.
fn linked(target: &str) -> BTreeSet<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new(env!("CARGO"))
        .current_dir(root)
        .args([
            "tree",
            "--locked",
            "-p",
            "baylee-client",
            "--target",
            target,
        ])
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
fn the_page_links_no_sign_in_and_no_keyring() {
    let page = linked("wasm32-unknown-unknown");
    let desktop = linked("x86_64-unknown-linux-gnu");
    assert!(
        page.contains("baylee-client-core"),
        "the walk found {page:?}"
    );
    // Each name is a crate the desktop really links: a renamed one would
    // otherwise pass here unseen.
    let gone: Vec<_> = NATIVE_ONLY
        .iter()
        .filter(|name| !desktop.contains(**name))
        .collect();
    assert!(gone.is_empty(), "no longer in the desktop client: {gone:?}");
    let leaked: Vec<_> = NATIVE_ONLY
        .iter()
        .filter(|name| page.contains(**name))
        .collect();
    assert!(
        leaked.is_empty(),
        "linked into the browser client: {leaked:?}"
    );
}
