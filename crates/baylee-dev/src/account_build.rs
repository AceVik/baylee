//! The account's program as the page serves it: the worker of
//! `baylee-account-worker` with its own script, each file named by its content
//! so that a browser keeps it for good, and the program's digest in the script
//! that starts it (`docs/central-login.md` §"The account's worker in a page").
use crate::{
    account_page,
    run::{self, cargo_with},
};
use anyhow::{Context as _, Result, bail, ensure};
use base64::Engine as _;
use sha2::{Digest as _, Sha256, Sha384};
use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const MODULE: &str = "baylee_account_worker";

/// The script that starts it, and the digest a page asks for it with.
pub(super) struct Start {
    pub(super) name: String,
    pub(super) integrity: String,
}

/// Builds it into `page` and answers the script that starts it. A build for
/// players is made small as Trunk makes the game's.
pub(super) fn lay_out(page: &Path, root: &Path, ships: bool) -> Result<Start> {
    let out = page.join("account-worker");
    let mut build = cargo_with(["build", "--locked", "-p", "baylee-account-worker"]);
    build
        .args(["--target", account_page::WASM])
        .current_dir(root);
    if ships {
        // The game's, whose build has compiled most of it already.
        build.args(["--profile", "web"]);
    }
    // For a developer's own Central; its release refuses such a page.
    if std::env::var_os("BAYLEE_ACCOUNT_LOCAL").is_some() {
        build.args(["--features", "local"]);
    }
    if !run::succeeds(&mut build) {
        bail!("the account's worker does not build");
    }
    let kind = if ships { "web" } else { "debug" };
    let built = account_page::built_in()?
        .join(account_page::WASM)
        .join(kind);
    let mut bind = Command::new(account_page::bindgen(root)?);
    bind.args(["--target", "web", "--no-typescript", "--out-dir"])
        .arg(&out)
        .arg(built.join(MODULE).with_extension("wasm"));
    if !run::succeeds(&mut bind) {
        bail!("wasm-bindgen could not bind the account's worker");
    }
    let program = out.join(format!("{MODULE}_bg.wasm"));
    if ships {
        let mut small = Command::new(optimiser()?);
        // As `index.html` says it for the game.
        small.args([
            "-Oz",
            "--enable-bulk-memory",
            "--enable-nontrapping-float-to-int",
            "--enable-simd",
            "-o",
        ]);
        if !run::succeeds(small.arg(&program).arg(&program)) {
            bail!("wasm-opt could not make the account's worker small");
        }
    }
    let read =
        |path: &Path| fs::read_to_string(path).with_context(|| format!("read {}", path.display()));
    let glue = read(&out.join(format!("{MODULE}.js")))?;
    let start = read(&root.join("crates/baylee-account-worker/web/start.js"))?;
    let files = named(&fs::read(&program)?, &glue, &start)?;
    fs::remove_dir_all(&out)?;
    let start = Start {
        name: files[2].0.clone(),
        integrity: integrity(&files[2].1),
    };
    for (name, content) in files {
        fs::write(page.join(&name), content).with_context(|| format!("write {name}"))?;
    }
    Ok(start)
}

/// The three files under their names: the program, the module and the script,
/// each of which names the one before it.
fn named(program: &[u8], glue: &str, start: &str) -> Result<[(String, Vec<u8>); 3]> {
    let wasm = format!("account-{}_bg.wasm", digest(program));
    let glue = glue.replace(&format!("{MODULE}_bg.wasm"), &wasm);
    let module = format!("account-{}.js", digest(glue.as_bytes()));
    let mut script = start.to_owned();
    for (from, to) in [
        (format!("./{MODULE}.js"), format!("./{module}")),
        (format!("./{MODULE}_bg.wasm"), format!("./{wasm}")),
    ] {
        ensure!(
            script.matches(&from).count() == 1,
            "start.js names no {from}"
        );
        script = script.replace(&from, &to);
    }
    // The module is asked for first, then the program.
    let unpinned = "integrity: \"\"";
    ensure!(
        script.matches(unpinned).count() == 2,
        "start.js does not pin its two files"
    );
    for content in [glue.as_bytes(), program] {
        let pinned = format!("integrity: \"{}\"", integrity(content));
        script = script.replacen(unpinned, &pinned, 1);
    }
    let name = format!("account-{}.js", digest(script.as_bytes()));
    Ok([
        (wasm, program.to_vec()),
        (module, glue.into_bytes()),
        (name, script.into_bytes()),
    ])
}

/// What a browser checks a file's content against.
pub(super) fn integrity(content: &[u8]) -> String {
    let digest = base64::engine::general_purpose::STANDARD.encode(Sha384::digest(content));
    format!("sha384-{digest}")
}

/// The name a file has by its content.
pub(super) fn digest(content: &[u8]) -> String {
    let mut short = String::new();
    for byte in &Sha256::digest(content)[..8] {
        let _ = write!(short, "{byte:02x}");
    }
    short
}

/// Trunk's own `wasm-opt`, which it fetched for the game a moment ago, or the
/// one on the path.
fn optimiser() -> Result<PathBuf> {
    let home = std::env::home_dir().unwrap_or_default();
    let mut kept: Vec<PathBuf> = [".cache/trunk", "Library/Caches/dev.trunkrs.trunk"]
        .iter()
        .filter_map(|cache| fs::read_dir(home.join(cache)).ok())
        .flatten()
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("wasm-opt-"))
        .map(|entry| entry.path().join("bin/wasm-opt"))
        .collect();
    kept.sort();
    kept.push(PathBuf::from("wasm-opt"));
    kept.into_iter()
        .find(|tool| run::captured(Command::new(tool).arg("--version")).is_some())
        .context("no wasm-opt: trunk fetches one with its first release build")
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: &str = include_str!("../../baylee-account-worker/web/start.js");

    #[test]
    fn each_file_names_the_one_before_it_by_its_content() {
        let glue = "new URL('baylee_account_worker_bg.wasm', import.meta.url)";
        let one = named(b"one", glue, START).unwrap();
        let two = named(b"two", glue, START).unwrap();
        for at in 0..3 {
            assert_ne!(one[at].0, two[at].0);
        }
        let text = |at: usize| String::from_utf8(one[at].1.clone()).unwrap();
        assert!(text(1).contains(&one[0].0));
        assert!(text(2).contains(&one[0].0) && text(2).contains(&one[1].0));
        assert!(!text(2).contains(MODULE), "{}", text(2));
        // Each with the digest the browser checks it against.
        let (module, program) = (integrity(&one[1].1), integrity(b"one"));
        let script = text(2);
        let (before, after) = script.split_once(&module).unwrap();
        assert!(before.contains(&one[1].0) && !before.contains(&program));
        assert!(after.contains(&one[0].0) && after.contains(&program));
        assert!(named(b"one", glue, "import nothing").is_err());
    }
}
