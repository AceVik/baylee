//! Trunk puts the wasm integrity hash only on a speculative preload.
//! Safari can fetch it again when wasm-bindgen starts. Carry the digest
//! on the bootstrap script instead, keeping the JS module preload intact, and
//! say beside it how much a first visit downloads.
//!
//! And lay the scenes' films beside the page, each under its own digest: the
//! browser then keeps one for good, and a page asks for no other. And the
//! recordings of the soundtrack that a page plays, each under its own name. And
//! the account's worker, which only Baylee's own page starts.
use crate::account_build;
use anyhow::{Context, Result, ensure};
use flate2::{Compression, write::GzEncoder};
use sha2::{Digest as _, Sha256};
use std::{
    env, fs,
    io::Write as _,
    path::{Path, PathBuf},
};

pub(super) fn run() -> Result<i32> {
    let staging = env::var_os("TRUNK_STAGING_DIR").context("missing Trunk staging directory")?;
    let staging = PathBuf::from(staging);
    let page = staging.join("index.html");
    let original = fs::read_to_string(&page).with_context(|| format!("read {}", page.display()))?;
    let updated = defer_wasm(&original, |name| {
        let path = staging.join(name);
        let bytes = fs::read(&path).with_context(|| format!("read {}", path.display()))?;
        let mut packed = GzEncoder::new(Vec::new(), Compression::new(5));
        packed.write_all(&bytes)?;
        Ok(packed.finish()?.len().div_ceil(1_000_000))
    })?;
    let source = env::var_os("TRUNK_SOURCE_DIR").context("missing Trunk source directory")?;
    let ships = env::var("TRUNK_PROFILE").is_ok_and(|profile| profile == "release");
    let root = Path::new(&source).join("../..");
    let account = account_build::lay_out(&staging, &root, ships)?;
    let read = |name: &str| fs::read(staging.join(name)).with_context(|| format!("read {name}"));
    let clock = name_by_content(&staging, "clock", &read("clock.js")?)?;
    let updated = pin_the_start(
        &name_the_worker(
            &name_the_worker(&updated, "account", &account)?,
            "clock",
            &clock,
        )?,
        &read("boot.js")?,
        &read("wgsl.js")?,
    )?;
    fs::write(&page, updated).with_context(|| format!("write {}", page.display()))?;
    let films = Path::new(&source).join("../baylee-client-table/src/vista/loops");
    lay_out_films(&films, &staging.join("assets/loops"))?;
    let score = Path::new(&source).join("../../art/baylee/score/out");
    lay_out_music(&score, &staging.join("assets/music"))?;
    Ok(0)
}

/// Gives `<of>.js` the name of its content, as every file has that a browser may keep
/// for good. A worker takes no digest: what `web/boot.js` checked under this name is
/// what the worker then gets.
fn name_by_content(staging: &Path, of: &str, script: &[u8]) -> Result<account_build::Start> {
    let name = format!("{of}-{}.js", account_build::digest(script));
    fs::rename(staging.join(format!("{of}.js")), staging.join(&name))
        .with_context(|| format!("name {name}"))?;
    Ok(account_build::Start {
        name,
        integrity: account_build::integrity(script),
    })
}

/// Puts the script a worker starts with beside the game's program, where
/// `web/boot.js` reads it: the account's and the clock's.
fn name_the_worker(page: &str, of: &str, start: &account_build::Start) -> Result<String> {
    const ATTR: &str = " data-wasm=\"";
    let (before, after) = page.split_once(ATTR).context("missing wasm script")?;
    let base = after
        .split_once('"')
        .and_then(|(url, _)| url.rsplit_once('/'))
        .map_or("", |(base, _)| base);
    Ok(format!(
        "{before} data-{of}=\"{base}/{}\" data-{of}-integrity=\"{}\"{ATTR}{after}",
        start.name, start.integrity
    ))
}

/// Puts the digests of the page's own scripts beside their names. The second is
/// imported by the first, and an import takes its digest from a preload that
/// stands before it. All of the page's code then follows from this one file. That
/// keeps a mixed or broken upload from running; whoever can change this file too
/// is not stopped by it.
fn pin_the_start(page: &str, boot: &[u8], wgsl: &[u8]) -> Result<String> {
    const NAME: &str = "boot.js\"";
    let at = page.find(NAME).context("the page starts no boot.js")?;
    let tag = page[..at].rfind("<script ").context("boot.js has no tag")?;
    let base = page[tag..at].rsplit_once('"').map_or("", |(_, base)| base);
    let (before, script) = page.split_at(tag);
    let script = script.replacen(
        NAME,
        &format!("{NAME} integrity=\"{}\"", account_build::integrity(boot)),
        1,
    );
    Ok(format!(
        "{before}<link rel=\"modulepreload\" href=\"{base}wgsl.js\" integrity=\"{}\">{script}",
        account_build::integrity(wgsl)
    ))
}

/// Copies every recording in `from` to `to`, where `baylee-client`'s
/// `music::page` asks for it. Adventure's (`world/audio`) stay out with it.
fn lay_out_music(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to).with_context(|| format!("make {}", to.display()))?;
    let mut recordings = 0;
    for entry in fs::read_dir(from).with_context(|| format!("read {}", from.display()))? {
        let path = entry?.path();
        if path.extension().is_none_or(|ending| ending != "opus") {
            continue;
        }
        let name = path.file_name().context("a recording without a name")?;
        fs::copy(&path, to.join(name)).with_context(|| format!("copy {}", path.display()))?;
        recordings += 1;
    }
    ensure!(recordings > 0, "no recordings in {}", from.display());
    Ok(())
}

/// Copies every film in `from` to `to` as `<SHA-256>.<ending>`, the name
/// `baylee-client-table`'s `media::file_name` asks for.
fn lay_out_films(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to).with_context(|| format!("make {}", to.display()))?;
    let mut films = 0;
    for entry in fs::read_dir(from).with_context(|| format!("read {}", from.display()))? {
        let path = entry?.path();
        let Some(ending @ ("avif" | "mp4")) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        let bytes = fs::read(&path).with_context(|| format!("read {}", path.display()))?;
        let mut name = String::new();
        for byte in Sha256::digest(&bytes) {
            use std::fmt::Write as _;
            write!(name, "{byte:02x}")?;
        }
        fs::write(to.join(format!("{name}.{ending}")), bytes)?;
        films += 1;
    }
    ensure!(films > 0, "no films in {}", from.display());
    Ok(())
}

/// This handles our fixed `pattern_script` and Trunk's generated link.
/// A toolchain change must fail the build before publishing an unchecked fetch.
/// `megabytes` is what the named file comes to over the wire.
fn defer_wasm(page: &str, megabytes: impl Fn(&str) -> Result<usize>) -> Result<String> {
    const ATTR: &str = " data-wasm=\"";
    ensure!(
        page.matches(ATTR).count() == 1,
        "expected one wasm bootstrap"
    );
    let (_, after) = page.split_once(ATTR).context("missing wasm script")?;
    let (url, _) = after.split_once('"').context("unterminated wasm URL")?;
    ensure!(
        url.rsplit_once('.')
            .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("wasm")),
        "invalid bootstrap URL"
    );
    let prefix = format!(r#"<link rel="preload" href="{url}" "#);
    ensure!(
        page.matches(&prefix).count() == 1,
        "expected one matching wasm preload"
    );
    let (before, tail) = page.split_once(&prefix).context("missing wasm preload")?;
    let (attrs, rest) = tail.split_once('>').context("unterminated wasm preload")?;
    let digest = attrs
        .split_ascii_whitespace()
        .find_map(|attr| attr.strip_prefix("integrity=\"sha384-")?.strip_suffix('"'))
        .context("missing wasm SHA-384 integrity")?;
    ensure!(
        digest.len() == 64
            && digest
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/')),
        "invalid wasm SHA-384 integrity"
    );
    let name = url.rsplit('/').next().unwrap_or(url);
    let replacement = format!(
        r#" data-integrity="sha384-{digest}" data-megabytes="{}"{ATTR}"#,
        megabytes(name)?
    );
    Ok(format!("{before}{rest}").replacen(ATTR, &replacement, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "UW9FKd5h/bDHrMmzZiB8q5fa0Q/Rx+4PH6ioyXaF7O43T6WIB0d9wC/FTVq3b9JA";
    const MODULE: &str = r#"<link rel="modulepreload" href="/play/game.js" integrity="sha384-js">"#;
    const SCRIPT: &str = r#"<script src="/play/boot.js" data-wasm="/play/game_bg.wasm"></script>"#;

    fn link() -> String {
        format!(
            r#"<link rel="preload" href="/play/game_bg.wasm" crossorigin="anonymous" integrity="sha384-{HASH}" as="fetch" type="application/wasm">"#
        )
    }

    #[test]
    fn only_the_module_is_preloaded() {
        let out = defer_wasm(&format!("{SCRIPT}{MODULE}{}", link()), |name| {
            assert_eq!(name, "game_bg.wasm");
            Ok(45)
        })
        .unwrap();
        assert_eq!(
            out,
            format!(
                r#"<script src="/play/boot.js" data-integrity="sha384-{HASH}" data-megabytes="45" data-wasm="/play/game_bg.wasm"></script>{MODULE}"#
            )
        );
    }

    #[test]
    fn the_account_starts_from_the_pages_own_folder() {
        let start = account_build::Start {
            name: "account-1.js".into(),
            integrity: "sha384-a".into(),
        };
        assert_eq!(
            name_the_worker(SCRIPT, "account", &start).unwrap(),
            r#"<script src="/play/boot.js" data-account="/play/account-1.js" data-account-integrity="sha384-a" data-wasm="/play/game_bg.wasm"></script>"#
        );
        assert!(name_the_worker("<script>", "account", &start).is_err());
    }

    /// What the page names is there, under a name Caddy lets a browser keep.
    #[test]
    fn the_clock_has_the_name_of_its_content() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("clock.js"), "beat").unwrap();
        let clock = name_by_content(dir.path(), "clock", b"beat").unwrap();
        let hash = clock.name.strip_prefix("clock-").unwrap();
        let hash = hash.strip_suffix(".js").unwrap();
        assert!(hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_eq!(fs::read(dir.path().join(&clock.name)).unwrap(), b"beat");
        assert!(!dir.path().join("clock.js").exists());
        assert_eq!(clock.integrity, account_build::integrity(b"beat"));
    }

    #[test]
    fn the_page_pins_the_scripts_it_starts_with() {
        let page = pin_the_start(&format!("<head>{SCRIPT}"), b"boot", b"wgsl").unwrap();
        let [boot, wgsl] = [&b"boot"[..], b"wgsl"].map(account_build::integrity);
        assert_eq!(
            page,
            format!(
                r#"<head><link rel="modulepreload" href="/play/wgsl.js" integrity="{wgsl}"><script src="/play/boot.js" integrity="{boot}" data-wasm="/play/game_bg.wasm"></script>"#
            )
        );
        assert!(pin_the_start("<script>", b"boot", b"wgsl").is_err());
    }

    /// Every bed and ending a page can ask for is among them.
    #[test]
    fn the_soundtrack_lies_beside_the_page() {
        let dir = tempfile::tempdir().unwrap();
        assert!(lay_out_music(dir.path(), &dir.path().join("none")).is_err());
        let score = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../art/baylee/score/out");
        let to = dir.path().join("music");
        lay_out_music(&score, &to).unwrap();
        for name in [
            "title", "lobby", "combat", "tower", "victory", "defeat", "draw",
        ] {
            assert!(to.join(format!("{name}.opus")).is_file(), "{name}");
        }
        assert!(!to.join("sonnenhain.opus").exists());
    }

    #[test]
    fn a_film_lies_beside_the_page_under_its_digest() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("from"), dir.path().join("to"));
        fs::create_dir(&from).unwrap();
        assert!(lay_out_films(&from, &to).is_err(), "a page without films");
        fs::write(from.join("world.mp4"), "abc").unwrap();
        fs::write(from.join("native.rs"), "abc").unwrap();
        lay_out_films(&from, &to).unwrap();
        let laid: Vec<_> = fs::read_dir(&to).unwrap().map(|e| e.unwrap()).collect();
        assert_eq!(laid.len(), 1);
        assert_eq!(
            laid[0].file_name(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad.mp4"
        );
        assert_eq!(fs::read(laid[0].path()).unwrap(), b"abc");
    }

    #[test]
    fn requires_a_single_matching_link_and_digest() {
        for bad in [
            String::new(),
            link().repeat(2),
            link().replace("game_bg", "other"),
            link().replace(HASH, "abcd"),
            link().replace('+', "\""),
            link().replace("integrity", "title"),
            link().replace("integrity", "data-integrity"),
        ] {
            assert!(defer_wasm(&format!("{SCRIPT}{bad}"), |_| Ok(1)).is_err());
        }
    }
}
