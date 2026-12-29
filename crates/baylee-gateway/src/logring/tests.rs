//! What the ring takes, what it leaves out and what it lets go of.

use super::*;
use tracing_subscriber::filter::filter_fn;
use tracing_subscriber::prelude::*;

/// The lines of the ring whose words hold `mark`.
fn told(mark: &str) -> Vec<Line> {
    let sought = Sought {
        level: INFO,
        find: Some(mark.to_lowercase()),
        before: None,
    };
    page(&sought, 50).0
}

fn heard(work: impl FnOnce()) {
    let keeps = Keeps.with_filter(filter_fn(taken));
    tracing::subscriber::with_default(tracing_subscriber::registry().with(keeps), work);
}

#[test]
fn a_line_is_taken_without_what_names_somebody_or_opens_a_door() {
    heard(|| {
        tracing::warn!(
            game_id = "g-1",
            seat = 2,
            username = "ada",
            token = "tk_secret",
            addr = "203.0.113.9:4711",
            "ring-a: a socket from {} was refused",
            "203.0.113.9:4711"
        );
        tracing::info!("ring-a: said by info");
        tracing::debug!("ring-a: said by debug");
        tracing::warn!(target: "baylee_gateway::audit", "ring-a: an account was banned");
        tracing::warn!(target: "rmcp::transport", "ring-a: a frame");
        tracing::error!(target: "hyper", "ring-a: a peer");
        tracing::warn!(target: "baylee_gateway::auditor", "ring-a: no audit");
    });
    let lines = told("ring-a");
    let said: Vec<(&str, u8)> = lines.iter().map(|l| (&*l.said, l.level)).collect();
    assert_eq!(
        said,
        [
            ("ring-a: no audit", WARN),
            ("ring-a: said by info", INFO),
            (
                "ring-a: a socket from […] was refused game_id=g-1 seat=2",
                WARN
            ),
        ]
    );
    assert_eq!(&*lines[1].part, "baylee_gateway::logring::tests");
    assert!(lines.is_sorted_by(|newer, older| newer.at > older.at));
}

#[test]
fn addresses_mails_and_keys_are_blotted_out_and_ids_are_not() {
    let id = "019b0000-0000-7000-8000-00000000000a";
    let jwt = "eyJhbGciOiJFZERTQSJ9.eyJzdWIiOiIwMTliMDAwMDAwMDAwMDAwIn0.c2lnbmF0dXJl";
    for (said, clean_of_it) in [
        ("from 10.0.0.7:", "from […]"),
        ("from [2001:db8::1]:443", "from [[…]]:443"),
        ("no route to 2001:db8::1", "no route to […]"),
        ("asked https://ada:pw@host/x?t=1.", "asked […]=1."),
        ("mail=ada@example.org, late", "mail=[…], late"),
        (jwt, BLOT),
        ("0123456789abcdef0123456789abcdef", BLOT),
        ("one\nline\u{1b}[31m", "one line [31m"),
    ] {
        assert_eq!(clean(said), clean_of_it, "{said}");
    }
    for kept in [
        id,
        "game 7f3c1a kept at 09:30, version 0.5.5-beta.1",
        "baylee_db::manage::log::page: m20261229_000048_administration_desk",
        "POST /lobby/games/{id}/chairs/{seat}/ticket 503",
        "relation \"machine_quarter\" does not exist",
    ] {
        assert_eq!(clean(kept), kept);
    }
}

#[test]
fn a_line_ends_where_it_may() {
    heard(|| {
        let long = "ß".repeat(LONGEST);
        tracing::info!(long, after = 1, "ring-b");
        tracing::info!("ring-c {}", "x".repeat(LONGEST * 3));
    });
    let line = told("ring-b");
    assert_eq!(&*line[0].said, "ring-b long= after=1");
    assert_eq!(&*told("ring-c")[0].said, "ring-c");
}

#[test]
fn the_ring_holds_so_many_lines_and_bytes_and_what_the_store_lacks() {
    let mut ring = Ring::default();
    for n in 0..MOST + 5 {
        // The clock stands still, and goes back once.
        let now = if n == 3 { 1 } else { 10 };
        let level = if n % 100 == 0 { WARN } else { INFO };
        ring.take(now, level, "baylee_gateway::x", "kept");
    }
    assert_eq!(ring.lines.len(), MOST);
    assert_eq!(ring.bytes, MOST * 4);
    assert!(ring.lines.iter().is_sorted_by(|a, b| a.at < b.at));

    let first = ring.unwritten();
    assert_eq!(first.len(), AT_ONCE);
    ring.written = first[AT_ONCE - 1].at;
    let second = ring.unwritten();
    assert_eq!(second.len(), AT_ONCE);
    assert!(second[0].at > first[AT_ONCE - 1].at);
    ring.written = ring.last;
    assert!(ring.unwritten().is_empty());

    let long = "x".repeat(LONGEST);
    for _ in 0..MOST {
        ring.take(0, INFO, "baylee_gateway::x", &long);
    }
    assert!(ring.bytes <= MOST_BYTES);
    assert_eq!(ring.lines.len(), MOST_BYTES / LONGEST);
}

#[test]
fn a_page_goes_on_where_the_last_one_ended() {
    let mut ring = Ring::default();
    for (n, level) in [INFO, WARN, ERROR, INFO, WARN].into_iter().enumerate() {
        ring.take(0, level, "baylee_gateway::keep", &format!("line {n} 100%"));
    }
    let lines: Vec<Line> = ring.lines.into_iter().collect();
    let said = |sought: Sought, most: usize| -> Vec<Arc<str>> {
        let page = of(&lines, &sought, most);
        page.into_iter().map(|line| line.said).collect()
    };
    let all = |before| Sought {
        level: INFO,
        find: None,
        before,
    };
    assert_eq!(
        said(all(None), 2),
        ["line 4 100%".into(), "line 3 100%".into()]
    );
    assert_eq!(said(all(Some(lines[3].at)), 2).len(), 2);
    let grave = Sought {
        level: ERROR,
        ..all(None)
    };
    assert_eq!(said(grave, 9), ["line 2 100%".into()]);
    let found = Sought {
        find: Some("keep line 1 100%".into()),
        ..all(None)
    };
    assert_eq!(said(found, 9), ["line 1 100%".into()]);
}

/// As `tracing_subscriber::fmt` writes it, in colours or without.
#[test]
fn a_line_of_the_agent_is_taken_by_the_same_rules() {
    let at = "2026-12-29T15:00:00.123456Z";
    for line in [
        "\u{1b}[2m2026-12-29T15:00:00.123456Z\u{1b}[0m \u{1b}[32m INFO\u{1b}[0m \
         \u{1b}[2mbaylee_agent\u{1b}[0m\u{1b}[2m:\u{1b}[0m ring-h: engine started \
         \u{1b}[3mgame_id\u{1b}[0m\u{1b}[2m=\u{1b}[0m\"g-1\" \
         \u{1b}[3mpid\u{1b}[0m\u{1b}[2m=\u{1b}[0m7",
        &format!(
            "{at}  WARN baylee_engine_server::attached: ring-h: from 203.0.113.9:4711 \
             url=ws://203.0.113.9/x"
        ),
        &format!("{at} ERROR baylee_agent: ring-h: gone seat=2 username=\"ada b\" detail=\"x\""),
        &format!("{at} DEBUG baylee_agent: ring-h: said by debug"),
        &format!("{at}  INFO hyper::proto: ring-h: a peer"),
        &format!("{at}  WARN baylee_gateway::audit: ring-h: an account was banned"),
        &format!("{at}  INFO a word baylee_agent: ring-h: made up"),
        "ring-h: what anybody printed",
        "",
        "thread 'main' (4711) panicked at crates/ring-h/src/rules.rs:5:9:",
        "ring-h: called `Option::unwrap()` on a `None` value",
    ] {
        super::heard("agent", line);
    }
    let lines = told("ring-h");
    let said: Vec<(&str, u8, &str)> = lines
        .iter()
        .map(|line| (&*line.part, line.level, &*line.said))
        .collect();
    assert_eq!(
        said,
        [
            (
                "baylee_agent",
                ERROR,
                "a program broke off in crates/ring-h/src/rules.rs"
            ),
            ("baylee_agent", ERROR, "ring-h: gone seat=2"),
            (
                "baylee_engine_server::attached",
                WARN,
                "ring-h: from […] url=[…]"
            ),
            (
                "baylee_agent",
                INFO,
                "ring-h: engine started game_id=\"g-1\" pid=7"
            ),
        ]
    );
}
