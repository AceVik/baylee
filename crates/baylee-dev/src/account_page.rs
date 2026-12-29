//! The account's worker in a real browser (`baylee-account`'s
//! `clerk::tests::browser`): builds the worker and the test's page for wasm,
//! binds them for a page and runs the ignored test with a headless browser and
//! a stand-in Central on this machine.
use crate::run::{self, cargo_with};
use anyhow::{Context, Result, bail};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

/// `cargo dev account-page`.
#[derive(clap::Args)]
pub struct AccountPage {
    /// Where the page is put together.
    #[arg(long, default_value = "target/account-page")]
    page: PathBuf,
    /// Only build it.
    #[arg(long)]
    build_only: bool,
    /// The browser: a Chrome or Chromium.
    #[arg(long, env = "BAYLEE_BROWSER")]
    browser: Option<PathBuf>,
}

/// The test's own programs: a script's name, its module and what it calls there.
const STARTS: [(&str, &str, &str); 2] = [
    ("start-page.js", "trial", "run"),
    ("start-store.js", "baylee_account_worker", "store_trial"),
];

/// A browser starts a module only from a script. This one does nothing else, as
/// the worker's own `web/start.js`.
fn start(module: &str, call: &str) -> String {
    format!("import init, {{ {call} }} from \"./{module}.js\";\nawait init();\nawait {call}();\n")
}

pub(super) const WASM: &str = "wasm32-unknown-unknown";

pub fn run(task: &AccountPage) -> Result<i32> {
    let target = built_in()?;
    let bindgen = bindgen(Path::new("."))?;
    if task.page.exists() {
        std::fs::remove_dir_all(&task.page)?;
    }
    std::fs::create_dir_all(&task.page)?;
    let page = task.page.canonicalize()?;
    for (what, wasm) in [
        (
            ["baylee-account-worker", "--features", "trial"],
            "baylee_account_worker.wasm",
        ),
        (
            ["baylee-account-page", "--example", "trial"],
            "examples/trial.wasm",
        ),
    ] {
        let mut build = cargo_with(["build", "--locked", "--target", WASM, "-p"]);
        if !run::succeeds(build.args(what)) {
            bail!("{} does not build for a page", what[0]);
        }
        let mut bind = Command::new(&bindgen);
        bind.args(["--target", "web", "--no-typescript", "--out-dir"])
            .arg(&page)
            .arg(target.join(WASM).join("debug").join(wasm));
        if !run::succeeds(&mut bind) {
            bail!("wasm-bindgen could not bind {wasm}");
        }
    }
    copy_all(Path::new("crates/baylee-account-worker/web"), &page)?;
    let script = "<!doctype html><script type=\"module\" src=\"start-page.js\"></script>\n";
    std::fs::write(page.join("index.html"), script)?;
    for (name, module, call) in STARTS {
        std::fs::write(page.join(name), start(module, call))?;
    }
    // The script that ships, with the stand-in Central in the live one's place.
    let shipped = std::fs::read_to_string(page.join("start.js"))?;
    std::fs::write(
        page.join("start-trial.js"),
        shipped.replace("serve", "serve_trial"),
    )?;
    if task.build_only {
        println!("the page is in {}", page.display());
        return Ok(0);
    }
    let Some(browser) = task.browser.clone().or_else(browser) else {
        bail!("no Chrome or Chromium found; name one with --browser");
    };
    let mut test = cargo_with(["test", "--locked", "-p", "baylee-account", "--lib"]);
    test.args(["--features", "client", "--"])
        .args(["clerk::tests::browser::", "--ignored"])
        .env("BAYLEE_ACCOUNT_PAGE", &page)
        .env("BAYLEE_BROWSER", browser);
    Ok(run::code(run::status(&mut test)))
}

/// Cargo's target directory, wherever this machine keeps it.
pub(super) fn built_in() -> Result<PathBuf> {
    let metadata = metadata()?;
    let target = metadata["target_directory"].as_str();
    Ok(target.context("cargo names no target directory")?.into())
}

fn metadata() -> Result<serde_json::Value> {
    let out = cargo_with(["metadata", "--locked", "--no-deps", "--format-version", "1"])
        .output()
        .context("running cargo metadata")?;
    if !out.status.success() {
        bail!("cargo metadata failed: {}", run::why(&out, 5));
    }
    Ok(serde_json::from_slice(&out.stdout)?)
}

/// `wasm-bindgen` in the version the lock file has, which is the only one that
/// reads what was built: on the path, or where Trunk keeps its own.
pub(super) fn bindgen(root: &Path) -> Result<PathBuf> {
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).context("reading Cargo.lock")?;
    let version = locked(&lock, "wasm-bindgen").context("no wasm-bindgen in Cargo.lock")?;
    let home = std::env::home_dir().unwrap_or_default();
    let trunk = format!("trunk/wasm-bindgen-{version}/wasm-bindgen");
    [
        PathBuf::from("wasm-bindgen"),
        home.join(".cache").join(&trunk),
        home.join("Library/Caches/dev.trunkrs.trunk")
            .join(trunk.trim_start_matches("trunk/")),
    ]
    .into_iter()
    .find(|tool| {
        run::captured(Command::new(tool).arg("--version"))
            .is_some_and(|out| run::text(&out).split_whitespace().nth(1) == Some(version))
    })
    .with_context(|| format!("wasm-bindgen {version} is not installed"))
}

fn locked<'a>(lock: &'a str, package: &str) -> Option<&'a str> {
    let after = lock
        .split_once(&format!("name = \"{package}\"\nversion = \""))?
        .1;
    after.split('"').next()
}

fn browser() -> Option<PathBuf> {
    [
        "google-chrome",
        "chromium",
        "chromium-browser",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    ]
    .into_iter()
    .map(PathBuf::from)
    .find(|browser| run::captured(Command::new(browser).arg("--version")).is_some())
}

fn copy_all(from: &Path, to: &Path) -> Result<()> {
    for file in std::fs::read_dir(from).with_context(|| format!("reading {}", from.display()))? {
        let file = file?;
        std::fs::copy(file.path(), to.join(file.file_name()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::locked;

    #[test]
    fn the_lock_files_version_is_read_for_the_package_of_that_name() {
        let lock = "[[package]]\nname = \"wasm-bindgen-futures\"\nversion = \"0.4.1\"\n\n\
                    [[package]]\nname = \"wasm-bindgen\"\nversion = \"0.2.130\"\n";
        assert_eq!(locked(lock, "wasm-bindgen"), Some("0.2.130"));
        assert_eq!(locked(lock, "wasm-bindgen-macro"), None);
    }
}
