//! A gateway whose card table is empty: what it says to a player's client
//! that asks about a ranked deck, and how it fills the table by itself. The
//! feed is a server of this test's own: nothing here reaches the network.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;

use baylee_cardtext::{Problem, RankedCheck};
use baylee_catalog::scryfall;
use common::{Gateway, http, login, spawn_gateway_with};
use flate2::{Compression, write::GzEncoder};
use std::io::{BufRead as _, BufReader, Write as _};
use std::net::TcpListener;
use std::time::{Duration, Instant};

fn index(name: &str) -> u32 {
    baylee_cards::decks::by_name(name)
        .expect("a pool card")
        .get()
}

fn card(n: u32, name: &str, word: &str) -> scryfall::Card {
    let def = baylee_cards::by_index(baylee_cards::decks::by_name(name).unwrap()).unwrap();
    scryfall::Card {
        id: format!("00000000-0000-4000-8000-{n:012}"),
        oracle_id: Some(def.oracle_id.into()),
        lang: "en".into(),
        set: "tst".into(),
        collector_number: n.to_string(),
        name: name.into(),
        border_color: Some("black".into()),
        type_line: Some("Card".into()),
        legalities: ["standard", "vintage", "commander"]
            .map(|format| (format.to_owned(), word.to_owned()))
            .into(),
        ..scryfall::Card::default()
    }
}

/// Lists one English feed of these cards, as the source lists its own.
fn feed(cards: &[scryfall::Card]) -> String {
    let mut packed = GzEncoder::new(Vec::new(), Compression::fast());
    for card in cards {
        serde_json::to_writer(&mut packed, card).unwrap();
        packed.write_all(b"\n").unwrap();
    }
    let packed = packed.finish().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let list = serde_json::json!({"data": [{
        "type": "default_cards",
        "updated_at": "2026-01-01",
        "jsonl_download_uri": format!("{origin}/feed.jsonl.gz"),
    }]})
    .to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let first = lines.next().and_then(Result::ok).unwrap_or_default();
            while lines
                .next()
                .and_then(Result::ok)
                .is_some_and(|line| !line.is_empty())
            {}
            let body = if first.contains("/bulk-data") {
                list.as_bytes()
            } else {
                &packed
            };
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(body);
        }
    });
    origin
}

fn ask(gw: &Gateway, format: &str, cards: &[&str]) -> (u16, String) {
    let deck = serde_json::json!({
        "format": format, "cards": cards, "sideboard": [], "commanders": []
    });
    // Without a session: the asking player has none here.
    http(gw.port, "POST", "/ranked/check", None, &deck.to_string())
}

fn said(gw: &Gateway, format: &str, cards: &[&str]) -> RankedCheck {
    let (status, body) = ask(gw, format, cards);
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_gateway_that_is_only_started_fills_its_own_card_table() {
    let source = feed(&[
        card(1, "Forest", "legal"),
        card(2, "Sol Ring", "banned"),
        card(3, "Mind Stone", "legal"),
    ]);
    let gw = spawn_gateway_with(
        "cardtable_fills",
        &[
            ("BAYLEE_CATALOG_UPDATES", String::new()),
            ("BAYLEE_CATALOG_SOURCE", source),
        ],
    );
    // It serves before the table is there, and says so instead of guessing.
    assert_eq!(ask(&gw, "standard", &["60 Forest"]).0, 503);
    let until = Instant::now() + Duration::from_secs(60);
    while ask(&gw, "standard", &["60 Forest"]).0 != 200 {
        assert!(Instant::now() < until, "never filled:\n{}", gw.logs());
        tokio::time::sleep(Duration::from_secs(3)).await;
    }

    // The same process, never restarted.
    let taken = said(&gw, "standard", &["60 Forest"]);
    assert!(taken.legal && taken.reason.is_none(), "{taken:?}");
    let banned = said(&gw, "standard", &["59 Forest", "1 Sol Ring"]);
    assert!(!banned.legal);
    assert_eq!(
        banned.problems,
        [Problem::Banned {
            card: index("Sol Ring")
        }]
    );
    assert!(banned.reason.unwrap().contains("Sol Ring"));
    let short = said(&gw, "standard", &["59 Forest"]);
    assert_eq!(short.problems, [Problem::TooFew { have: 59, need: 60 }]);
    let unknown = said(&gw, "standard", &["59 Forest", "1 Island"]);
    assert_eq!(
        (unknown.legal, unknown.unknown),
        (false, vec![index("Island")])
    );
    // Cards no game takes: all of them, for their player to replace.
    let waiting = said(
        &gw,
        "standard",
        &["56 Forest", "3 Chaos Orb", "1 Shahrazad"],
    );
    assert!(!waiting.legal);
    assert_eq!(
        waiting.unplayable,
        ["Chaos Orb", "Shahrazad"].map(|name| {
            baylee_cards::decks::known_by_name(name)
                .expect("a real card")
                .get()
        })
    );
    assert_eq!(waiting.incomplete, waiting.unplayable.first().copied());
    assert!(waiting.reason.unwrap().contains("Chaos Orb and Shahrazad"));
    // Not a card at all: no fault of the route.
    let made_up = said(&gw, "standard", &["60 No Such Card"]);
    assert!(!made_up.legal && made_up.reason.is_some());
    assert_eq!(ask(&gw, "modern", &["60 Forest"]).0, 400);

    // And the players' own table is the new one.
    let token = login(gw.port, "archivist", "Archivist");
    let (_, body) = http(gw.port, "GET", "/pool/facts", Some(&token), "");
    let facts: baylee_cardtext::PoolFactsBody = serde_json::from_str(&body).unwrap();
    assert_eq!(facts.cards.len(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_table_filled_by_hand_is_used_without_a_restart() {
    let gw = spawn_gateway_with("cardtable_hand", &[]);
    assert_eq!(ask(&gw, "standard", &["60 Forest"]).0, 503);
    common::ranked::seed(&gw).await;
    assert!(said(&gw, "standard", &["60 Forest"]).legal);
}

/// The door is open to anybody, so it is narrow.
#[test]
fn an_address_may_have_thirty_decks_checked_in_a_minute() {
    let gw = spawn_gateway_with("cardtable_limit", &[]);
    for _ in 0..30 {
        assert_eq!(ask(&gw, "standard", &["60 Forest"]).0, 503);
    }
    assert_eq!(ask(&gw, "standard", &["60 Forest"]).0, 429);
}
