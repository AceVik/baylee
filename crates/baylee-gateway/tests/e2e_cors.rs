//! End-to-end test for the headers a browser needs to read an answer.
//!
//! The browser client is served from a different origin by construction — the
//! page is a `trunk serve` on :8080 and the gateway is not, which is the whole
//! reason `?gateway=…` exists. So every request it makes is cross-origin, and
//! a gateway that says nothing about CORS is a gateway no browser client can
//! use. That is not a theory: before this layer existed, `OPTIONS
//! /auth/login` from `http://localhost:8080` was answered `405 Method Not
//! Allowed` — axum resolves a path to the methods a handler registered, and
//! no handler registers `OPTIONS` — so the lobby's very first request never
//! left the browser.
//!
//! The two halves fail differently and are therefore tested separately. A
//! request carrying `Authorization` is **preflighted** and is not sent at all
//! when the preflight is refused; a plain `GET` is a *simple* request that is
//! sent, answered, and then discarded by the browser when the answer has no
//! `Access-Control-Allow-Origin` on it. A test that only checked the
//! preflight would pass with every GET in the client still broken.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;

use common::{http_headers, spawn_gateway};

/// The origin a browser client actually reports: `trunk serve`'s default.
const PAGE: &str = "http://localhost:8080";

#[test]
fn a_browser_on_another_origin_may_read_what_the_gateway_answers() {
    let gw = spawn_gateway("cors");

    // The preflight for a client's first request, its sign-in through Baylee
    // Central (`/auth/login` went with the gateway's own passwords).
    // `authorization` and `content-type` are what make it preflighted in the
    // first place.
    let (status, head) = http_headers(
        gw.port,
        "OPTIONS",
        "/auth/central/login",
        &[
            ("Origin", PAGE),
            ("Access-Control-Request-Method", "POST"),
            (
                "Access-Control-Request-Headers",
                "authorization, content-type",
            ),
        ],
    );
    assert_eq!(status, 204, "the preflight was refused: {head}");
    assert!(
        head.contains("access-control-allow-origin: *"),
        "no allowed origin on the preflight: {head}"
    );
    // Exactly these, so that nothing is opened beside them unseen: the bearer token,
    // what makes a body JSON, and the words that a client knows a playmat's border
    // and the game types.
    let line = |name: &str| {
        let lines = head.lines().filter_map(|line| line.split_once(": "));
        let said = lines.filter(|(key, _)| *key == name);
        said.map(|(_, value)| value.trim()).collect::<Vec<_>>()
    };
    let border = central_api::advent::framing::CAPABILITY_HEADER;
    let types = baylee_protocol::GAME_TYPES_HEADER;
    assert_eq!(
        line("access-control-allow-headers"),
        [format!(
            "authorization, content-type, {border}, {types}"
        )]
    );
    assert_eq!(
        line("access-control-allow-methods"),
        ["get, post, put, patch, delete, options"]
    );
    assert!(
        !head.contains("access-control-allow-credentials"),
        "credentials must never be allowed beside a wildcard origin: {head}"
    );

    // The other half: a simple request, which no preflight protects.
    let (status, head) = http_headers(gw.port, "GET", "/source", &[("Origin", PAGE)]);
    assert_eq!(status, 200, "the source route answered {status}");
    assert!(
        head.contains("access-control-allow-origin: *"),
        "a simple GET the browser would throw away: {head}"
    );

    // The pair that must not drift apart. `*` is only defensible because this
    // gateway carries a bearer token in a header and sets no cookie, so a
    // cross-origin request brings nothing ambient with it. Saying
    // `Allow-Credentials` beside `*` is the combination the fetch spec
    // refuses outright — and the day it were honoured it would be the day a
    // stranger's page could act as whoever is signed in.
    assert!(
        !head.contains("access-control-allow-credentials"),
        "credentials must never be allowed beside a wildcard origin: {head}"
    );
}

/// The browser client's page shares this origin. Nothing the gateway answers is
/// a page or a script there, whatever a player uploaded or typed.
#[test]
fn no_answer_is_a_page_on_this_origin() {
    let gw = spawn_gateway("cors_sandbox");
    for path in ["/info", "/source", "/auth/config", "/me", "/nothing/here"] {
        let (_, head) = http_headers(gw.port, "GET", path, &[]);
        assert!(
            head.contains("x-content-type-options: nosniff"),
            "{path}: {head}"
        );
        assert!(
            head.contains(
                "content-security-policy: default-src 'none'; frame-ancestors 'none'; sandbox"
            ),
            "{path}: {head}"
        );
    }
}

/// Every route of the published contract, with its methods.
fn routes() -> Vec<(String, String)> {
    let contract = include_str!("../../../docs/api/gateway.openapi.yaml");
    let mut routes = Vec::new();
    let mut path = None;
    for line in contract.lines() {
        let Some(name) = line.strip_suffix(':') else {
            continue;
        };
        if let Some(name) = name.strip_prefix("  ").filter(|name| name.starts_with('/')) {
            // A parameter's value: no row anywhere has this name.
            let filled = name.split('/').map(|part| {
                if part.starts_with('{') {
                    "019b0000-0000-7000-8000-000000000000"
                } else {
                    part
                }
            });
            path = Some(filled.collect::<Vec<_>>().join("/"));
        } else if let (Some(path), Some(method)) = (&path, name.strip_prefix("    "))
            && ["get", "post", "put", "patch", "delete"].contains(&method)
        {
            routes.push((method.to_uppercase(), path.clone()));
        }
    }
    routes
}

/// `*` means that any page may talk to a gateway, as any program can. It must
/// never mean that a page talks as its visitor: no answer lets a browser add a
/// cookie, none sets one, and one that comes all the same changes nothing.
#[test]
fn no_route_takes_a_cookie_from_another_page() {
    let gw = spawn_gateway("cors_cookies");
    let routes = routes();
    assert!(routes.len() > 60, "{} routes read", routes.len());
    let secret = "ab".repeat(32);
    let cookie = format!("__Host-baylee-play={secret}; baylee-play={secret}");
    for (method, path) in &routes {
        let origin = ("Origin", "https://example.org");
        let asked = ("Access-Control-Request-Method", method.as_str());
        let answers = [
            http_headers(gw.port, "OPTIONS", path, &[origin, asked]),
            http_headers(gw.port, method, path, &[origin]),
            http_headers(gw.port, method, path, &[origin, ("Cookie", &cookie)]),
        ];
        for (_, head) in &answers {
            for never in ["access-control-allow-credentials", "set-cookie"] {
                assert!(!head.contains(never), "{method} {path}: {head}");
            }
        }
        let [_, (without, _), (with, _)] = answers;
        assert!(
            with == without || [with, without].contains(&429),
            "{method} {path}: {without} without a cookie, {with} with one"
        );
    }
}
