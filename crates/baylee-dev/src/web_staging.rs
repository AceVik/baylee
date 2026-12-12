//! Trunk 0.21 puts the wasm integrity hash only on a speculative preload.
//! Safari can fetch it again when wasm-bindgen starts. Carry the digest
//! on the bootstrap script instead, keeping the JS module preload intact.
use anyhow::{Context, Result, ensure};
use std::{env, fs, path::PathBuf};

pub(super) fn run() -> Result<i32> {
    let staging = env::var_os("TRUNK_STAGING_DIR").context("missing Trunk staging directory")?;
    let page = PathBuf::from(staging).join("index.html");
    let original = fs::read_to_string(&page).with_context(|| format!("read {}", page.display()))?;
    let updated = defer_wasm(&original)?;
    fs::write(&page, updated).with_context(|| format!("write {}", page.display()))?;
    Ok(0)
}

/// This handles our fixed `pattern_script` and Trunk's generated link.
/// A toolchain change must fail the build before publishing an unchecked fetch.
fn defer_wasm(page: &str) -> Result<String> {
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
    let replacement = format!(r#" data-integrity="sha384-{digest}"{ATTR}"#);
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
        let out = defer_wasm(&format!("{SCRIPT}{MODULE}{}", link())).unwrap();
        assert_eq!(
            out,
            format!(
                r#"<script src="/play/boot.js" data-integrity="sha384-{HASH}" data-wasm="/play/game_bg.wasm"></script>{MODULE}"#
            )
        );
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
            assert!(defer_wasm(&format!("{SCRIPT}{bad}")).is_err());
        }
    }
}
