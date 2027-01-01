//! What the ring takes, what it leaves out and what it lets go of.

use super::clean::BLOT;
use super::ring::{Ring, SHARES};
use super::*;
use tracing_subscriber::filter::filter_fn;
use tracing_subscriber::prelude::*;

/// The lines of the ring whose words hold `mark`.
fn told(mark: &str) -> Vec<Line> {
    let sought = Sought {
        level: INFO,
        find: Some(mark.to_lowercase()),
        before: None,
        ..Sought::default()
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
        "game 7f3c1a kept at 09:30, version 0.6.0-beta.1",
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

/// A place on a disk may hold somebody's name, and an address is one whatever it
/// is glued to.
#[test]
fn places_on_a_disk_and_what_hides_an_address_do_not_pass() {
    for (said, clean_of_it) in [
        (
            "cannot open /home/ada/x.png: denied",
            "cannot open […] denied",
        ),
        ("in /Users/ada l/baylee/x, late", "in […] […], late"),
        ("C:\\Users\\ada and D:/x", "[…] and […]"),
        ("\\\\host\\ada of ~/baylee", "[…] of […]"),
        ("dir:/srv/ada/x was gone", "[…] was gone"),
        ("//srv/ada", "[…]"),
        (
            "of /srv/{id}/ada and {id}/ada/x",
            "of […]{[…]}[…] and {id}[…]",
        ),
        ("asked 203.0.113.9/x", "asked […]"),
        ("asked /lobby/203.0.113.9", "asked […]"),
        ("peer203.0.113.9:4711!", "[…]"),
        ("from:2001:db8::1", "[…]"),
        ("fe80::1%eth0 and 10.0.0.0/24", "[…] and […]"),
        ("20\u{200b}3.0.1\u{2060}13.9", "[…]"),
        ("a \u{202e}gnp.x\u{2066} b\u{feff}", "a gnp.x b"),
        ("one\u{2028}two\u{2029}three", "one two three"),
    ] {
        assert_eq!(clean(said), clean_of_it, "{said}");
    }
    for kept in [
        "broke off in tokio-1.48.0/src/runtime/task.rs",
        "GET /manage/players/{id} and/or /ws-ticket",
        "relation \\\"x\\\" does not exist",
        "version 0.6.0, at 09:30:12, baylee_db::fade",
        "Grüße, 中文 and 🎴",
    ] {
        assert_eq!(clean(kept), kept);
    }
    assert_eq!(
        clean_fields(" dir=/home/ada lovelace/my files n=2 to=\"/srv/x y\" why=\"no room\""),
        " dir=[…] n=2 to=[…] why=\"no room\""
    );
}

#[test]
fn the_ring_holds_so_many_lines_and_bytes_of_each_level() {
    let mut ring = Ring::default();
    ring.take(5, ERROR, "a", "an error");
    let [_, (warnings, _), (infos, bytes)] = SHARES;
    for n in 0..20_000 {
        // The clock stands still, and goes back once.
        let now = if n == 3 { 1 } else { 10 };
        ring.take(now, INFO, "b", "kept");
        ring.take(now, WARN, "b", "kept");
    }
    let held = [(1, 8), (warnings, warnings * 4), (infos, infos * 4)];
    assert_eq!(ring.held(), held);
    let (all, whole) = ring.all(INFO);
    assert_eq!(all.len(), 1 + warnings + infos);
    assert!(all.is_sorted_by(|a, b| a.at < b.at));
    assert!(whole > ring.all(ERROR).1, "the errors reach back further");

    let long = "x".repeat(LONGEST);
    for _ in 0..infos {
        ring.take(0, INFO, "b", &long);
    }
    assert_eq!(ring.held()[2], (bytes / LONGEST, bytes / LONGEST * LONGEST));
}

#[test]
fn a_part_that_says_much_loses_its_own_lines() {
    let mut ring = Ring::default();
    for part in ["a", "c"] {
        for _ in 0..50 {
            ring.take(0, WARN, part, "quiet");
        }
    }
    for _ in 0..30_000 {
        ring.take(0, WARN, "b", "loud");
    }
    let of = |part: &str| {
        let lines = ring.all(WARN).0;
        lines.iter().filter(|line| &*line.part == part).count()
    };
    assert_eq!((of("a"), of("c"), of("b")), (50, 50, SHARES[1].0 - 100));
}

#[test]
fn the_store_is_given_each_line_once_and_the_oldest_first() {
    let mut log = Log::default();
    for n in 0..250 {
        let part = ["a", "b", "c"][n % 3];
        log.ring.take(0, WARN, part, &n.to_string());
    }
    log.ring.take(0, ERROR, "a", "graver");
    log.ring.take(0, INFO, "a", "not grave");
    let mut given = Vec::new();
    loop {
        let lines = log.unwritten(WARN);
        let Some(last) = lines.last() else { break };
        assert!(lines.len() <= store::AT_ONCE);
        log.wrote(WARN, last.at);
        given.extend(lines.into_iter().map(|line| line.said.to_string()));
    }
    let all: Vec<String> = (0..250).map(|n| n.to_string()).collect();
    assert_eq!(given, all);
    assert_eq!(log.unwritten(ERROR).len(), 1);
}

const MINUTE: i64 = 60_000_000;

/// What the review found: whoever is refused without end used the day up, and the
/// error behind it was lost.
#[test]
fn a_flood_of_one_kind_hides_no_error() {
    let mut log = Log::default();
    let refused = |n: i64| format!("seat socket refused seat={n}");
    let mut now = 0;
    // Six hours of 50 a second.
    for n in 0..6 * 60 * 60 * 50 {
        now += 20_000;
        log.keep(now, (WARN, "door"), "seat socket refused", &refused(n));
    }
    log.keep(now, (ERROR, "door"), "a game is lost", "a game is lost");
    log.keep(now, (WARN, "other"), "late", "late");
    let (lines, whole) = log.ring.all(INFO);
    let said = |what: &str| lines.iter().filter(|line| line.said.contains(what)).count();
    assert_eq!((said("a game is lost"), said("late")), (1, 1));
    assert_eq!(said("seat="), 10, "the first of them, as they were");
    // After 1 minute, 2 more, 4, 8, 16, 32 and each hour from then on.
    let counts: Vec<&Line> = lines.iter().filter(|l| l.said.contains("again")).collect();
    assert_eq!(counts.len(), 6 + 4);
    assert_eq!(
        &*counts[0].said,
        "seat socket refused (the same again 3000 times in 1 min)"
    );
    assert_eq!((counts[0].level, &*counts[0].part), (WARN, "door"));
    assert_eq!(whole, Some(lines[0].at), "none was let go of");
    let left = log.unwritten(WARN);
    assert_eq!(left.len(), 10 + 10 + 1);
    assert_eq!(log.unwritten(ERROR).len(), 1);

    // It ends: what was not told yet is, and a day later it is a line again.
    log.tell(now + 60 * MINUTE);
    let last = log.ring.all(WARN).0.pop().unwrap();
    assert!(last.said.contains("the same again"), "{}", last.said);
    log.tell(now + 200 * MINUTE);
    now += 24 * 60 * MINUTE;
    log.keep(now, (WARN, "door"), "seat socket refused", &refused(-1));
    let last = log.ring.all(WARN).0.pop().unwrap();
    assert_eq!(&*last.said, "seat socket refused seat=-1");
}

#[test]
fn so_many_kinds_of_a_part_are_told_apart() {
    let mut log = Log::default();
    for n in 0..5_000 {
        let words = format!("word{n}");
        log.keep(n, (WARN, "door"), &words, &words);
    }
    log.keep(5_000, (WARN, "other"), "late", "late");
    log.tell_all(6_000);
    let lines = log.ring.all(WARN).0;
    // Twenty kinds and ten of all others, the count and the other part.
    assert_eq!(lines.len(), 20 + 10 + 1 + 1);
    let last = &lines.last().unwrap().said;
    assert_eq!(&**last, "… (the same again 4970 times in 1 min)");
}

#[test]
fn a_page_goes_on_where_the_last_one_ended() {
    let mut ring = Ring::default();
    for (n, level) in [INFO, WARN, ERROR, INFO, WARN].into_iter().enumerate() {
        ring.take(0, level, "baylee_gateway::keep", &format!("line {n} 100%"));
    }
    let lines = ring.all(INFO).0;
    let said = |sought: Sought, most: usize| -> Vec<Arc<str>> {
        let page = of(&lines, &sought, most);
        page.into_iter().map(|line| line.said).collect()
    };
    let all = |before| Sought {
        level: INFO,
        find: None,
        before,
        ..Sought::default()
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
    ] {
        super::heard(line);
    }
    let lines = told("ring-h");
    let said: Vec<(&str, u8, &str)> = lines
        .iter()
        .map(|line| (&*line.part, line.level, &*line.said))
        .collect();
    assert_eq!(
        said,
        [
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
