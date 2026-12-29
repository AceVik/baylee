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
    said + "\r\n<script src=\"/play/boot.js\" data-account=\"/play/account-1.js\"></script>"
}

#[test]
fn a_page_without_its_policy_fails_every_run_until_it_is_mended() {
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
    }
    // Another list than the one in the file is no better.
    server.set(
        "page",
        &sent(&caddy, Some("https://b.example wss://b.example")),
    );
    assert!(!server.run(&["watch"]).ok);

    server.set("page", &sent(&caddy, Some(LINE)));
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert_eq!(asked(&ran), 4, "{}", ran.calls);
    // In order, so not asked again within the hour.
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert_eq!(asked(&ran), 0, "{}", ran.calls);
}
