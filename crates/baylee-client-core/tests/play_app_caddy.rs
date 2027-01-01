//! `scripts/server/play-app.caddy`, the site of Baylee's own page: it holds an
//! account, so its policy is read here word for word where a wider one would let
//! the account out (`docs/central-login.md` §"Baylee's own page").

#![allow(clippy::missing_docs_in_private_items)]

mod caddy;

// Looks cards up, so this program holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

use baylee_client_core::images::{SCRYFALL_API, SCRYFALL_BACKS_CDN, SCRYFALL_CDN};
use std::collections::BTreeSet;

const SITE: &str = "play-app.caddy";
/// The line of approved gateways, which Central's registry gives.
const GATEWAYS: &str = "{file./etc/caddy/baylee-page-gateways}";

fn directives() -> String {
    caddy::directives(SITE)
}

/// Every address the page may ask, and no other: Central's listener for the page
/// (`baylee-account` holds it to the SDK's own), the gateways, Scryfall, artwork.
#[test]
fn the_page_reaches_named_addresses_only() {
    let connect: BTreeSet<String> = caddy::sources(SITE, "connect-src").into_iter().collect();
    let central = "://central.baylee.app/v1/page";
    let expected: BTreeSet<String> = [
        "'self'".to_owned(),
        format!("https{central}"),
        format!("https{central}/"),
        format!("wss{central}/"),
        // Its page's socket and nothing else of the Tower's.
        format!(
            "wss://tower.baylee.app{}",
            baylee_tower_api::socket::PAGE_PATH
        ),
        GATEWAYS.to_owned(),
        SCRYFALL_CDN.to_owned(),
        SCRYFALL_BACKS_CDN.to_owned(),
        SCRYFALL_API.to_owned(),
        "https://raw.githubusercontent.com/AceVik/baylee/media-v1/".to_owned(),
    ]
    .into();
    assert_eq!(connect, expected);
}

/// No directive opens a scheme or a wildcard, and what is not named is closed.
#[test]
fn the_policy_is_closed_where_it_says_nothing() {
    assert_eq!(caddy::sources(SITE, "default-src"), ["'none'"]);
    for (name, sources) in caddy::policy(SITE) {
        for source in sources {
            let picture = name == "img-src" && matches!(source.as_str(), "data:" | "blob:")
                || name == "media-src" && source == "blob:";
            assert!(
                picture || !(source.contains('*') || source.ends_with(':')),
                "{name} opens {source}"
            );
        }
    }
}

/// No string becomes a script, but for the worker's one address, and no other
/// code runs than the release's files.
#[test]
fn only_the_releases_files_run() {
    assert_eq!(
        caddy::sources(SITE, "script-src"),
        ["'self'", "'wasm-unsafe-eval'"]
    );
    assert_eq!(caddy::sources(SITE, "worker-src"), ["'self'"]);
    assert_eq!(caddy::sources(SITE, "style-src"), ["'self'"]);
    assert_eq!(
        caddy::sources(SITE, "require-trusted-types-for"),
        ["'script'"]
    );
    assert_eq!(caddy::sources(SITE, "trusted-types"), ["default"]);
    let boot = std::fs::read_to_string(caddy::repo().join("crates/baylee-client/web/boot.js"));
    let boot = boot.unwrap();
    assert_eq!(boot.matches("createPolicy(").count(), 1);
    assert!(
        boot.contains(
            "createScriptURL: address =>\n    [tag.dataset.account, tag.dataset.clock].includes(address) ? address : null,"
        )
    );
    for never in [
        "createHTML",
        "createScript:",
        "innerHTML",
        "insertAdjacentHTML",
        "eval(",
    ] {
        assert!(!boot.contains(never), "{never}");
    }
}

/// The start script knows Baylee's own page by its address: live's and staging's, as
/// the game and the worker read it, and no other.
#[test]
fn the_start_script_knows_both_pages_and_no_other() {
    use baylee_client_core::deployment::Deployment;
    let boot = caddy::repo().join("crates/baylee-client/web/boot.js");
    let boot = std::fs::read_to_string(boot).unwrap();
    let (_, pages) = boot.split_once("const OWN_PAGES = [").unwrap();
    let pages: Vec<&str> = pages.split(']').next().unwrap().split(", ").collect();
    let own = Deployment::ALL.map(|here| format!("\"{}\"", here.play()));
    assert_eq!(pages, own);
    assert!(boot.contains("const ownPage = OWN_PAGES.includes(location.origin);"));
}

/// What another page gets of this one: no frame, no window, no file. And nobody
/// learns from it where a player comes from; the one link that says so asks for it.
#[test]
fn another_page_gets_nothing_of_it() {
    for name in ["frame-ancestors", "object-src", "base-uri", "form-action"] {
        assert_eq!(caddy::sources(SITE, name), ["'none'"], "{name}");
    }
    let site = directives();
    for header in [
        "X-Frame-Options DENY",
        "X-Content-Type-Options nosniff",
        "Referrer-Policy no-referrer",
        "Cross-Origin-Opener-Policy same-origin",
        "Cross-Origin-Embedder-Policy require-corp",
        "Cross-Origin-Resource-Policy same-origin",
        "Strict-Transport-Security \"max-age=63072000\"",
    ] {
        assert!(site.contains(header), "{header}");
    }
    let leave = caddy::repo().join("crates/baylee-account-page/src/leave.rs");
    let leave = std::fs::read_to_string(leave).unwrap();
    assert_eq!(leave.matches("set_referrer_policy(\"origin\")").count(), 1);
}

/// The site is whole, serves the release's files and nothing else, keeps the page
/// at the bare address, where the website sends the browser back to, and no log.
#[test]
fn it_serves_the_release_at_the_bare_address_and_nothing_behind_it() {
    let site = directives();
    let first = |line: &str| line.split_whitespace().next().unwrap_or("").to_owned();
    assert_eq!(
        site.lines().find(|l| !l.trim().is_empty()),
        Some("play.baylee.app {")
    );
    assert!(site.contains("root * /opt/baylee/web/play") && site.contains("file_server {"));
    assert!(site.contains("uri strip_prefix /play"));
    for line in site.lines() {
        assert!(
            ![
                "redir",
                "rewrite",
                "reverse_proxy",
                "php_fastcgi",
                "templates",
                "log",
                "log_append",
                "import",
                "handle_errors",
                "browse",
            ]
            .contains(&first(line).as_str()),
            "{line}"
        );
    }
}

/// The names kept for good are play.caddy's, with and without the build's prefix:
/// a page here and a page there are the same files.
#[test]
fn it_keeps_for_good_what_the_gateways_page_keeps() {
    let pattern = |text: &str| -> Vec<String> {
        text.lines()
            .filter_map(|line| Some(line.split_once("path_regexp ")?.1.trim().to_owned()))
            .collect()
    };
    let there = pattern(&caddy::directives("play.caddy"));
    let here = pattern(&directives());
    assert_eq!(here.len(), 2);
    for (here, there) in here.iter().zip(there) {
        assert_eq!(*here, there.replacen("^/", "^(/play)?/", 1));
    }
    let site = directives();
    for line in [
        "header @hashed Cache-Control \"public, max-age=31536000, immutable\"",
        "header @unhashed Cache-Control \"no-cache\"",
        "header @wasm Content-Type application/wasm",
        "precompressed zstd br",
    ] {
        assert!(site.contains(line), "{line}");
    }
}
