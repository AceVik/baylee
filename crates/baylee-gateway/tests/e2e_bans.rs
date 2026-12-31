//! End-to-end test for `GET /bans` (`docs/protocol/bans.md` §"The formats'
//! lists and their changes (GET /bans)"): the one answer about the card feed
//! that anybody may have. What it says of a list is `bans/route.rs`'s own
//! test; what only this can see is that no session is asked for, that a kept
//! answer is named by its tag, that a changed catalog shows, and that an
//! address is limited.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;

use baylee_cardtext::{BansBody, FormatBans};
use baylee_catalog::{Catalog, scryfall};
use common::{http, http_headers, http_raw, spawn_gateway};

fn printing(n: u32, name: &str, verdicts: &[(&str, &str)]) -> scryfall::Card {
    let index = baylee_cards::decks::by_name(name).expect("a pool card");
    let oracle_id = baylee_cards::by_index(index)
        .expect("in the registry")
        .oracle_id;
    scryfall::Card {
        id: format!("00000000-0000-4000-8000-{n:012}"),
        oracle_id: Some(oracle_id.to_owned()),
        lang: "en".to_owned(),
        set: "abc".to_owned(),
        set_name: Some("Set abc".to_owned()),
        collector_number: n.to_string(),
        released_at: Some("2020-01-01".to_owned()),
        rarity: Some("rare".to_owned()),
        name: name.to_owned(),
        type_line: Some("Artifact".to_owned()),
        legalities: verdicts
            .iter()
            .map(|(format, word)| ((*format).to_owned(), (*word).to_owned()))
            .collect(),
        ..scryfall::Card::default()
    }
}

fn bans(port: u16) -> (String, BansBody) {
    let (status, head, body) = http_raw(port, "GET", "/bans", None, "");
    assert_eq!(status, 200, "{head}");
    (head, serde_json::from_slice(&body).expect("the lists"))
}

fn format<'a>(body: &'a BansBody, key: &str) -> &'a FormatBans {
    body.formats
        .iter()
        .find(|format| format.key == key)
        .expect("the format is said")
}

fn names(entries: &[baylee_cardtext::BanEntry]) -> Vec<&str> {
    entries.iter().map(|entry| entry.name.as_str()).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn anybody_reads_the_lists_and_an_address_is_limited() {
    let gw = spawn_gateway("bans");
    // A catalog nobody filled knows no format: the council's list alone.
    let (head, first) = bans(gw.port);
    assert_eq!(first.formats.len(), 1);
    let highlander = format(&first, "highlander");
    assert!(names(&highlander.banned).contains(&"Sol Ring"));
    assert_eq!(names(&highlander.trial)[1], "Skullclamp");
    assert_eq!(first.changes.len(), 2, "what the council says of the past");
    let head = head.to_ascii_lowercase();
    for said in [
        "access-control-allow-origin: *",
        "cache-control: public, max-age=300",
        &format!("etag: \"{}\"", first.version),
    ] {
        assert!(head.contains(said), "{said} is not in {head}");
    }
    assert!(!head.contains("set-cookie"), "{head}");

    // Named by its tag it is not sent again.
    let tag = format!("\"{}\"", first.version);
    let (status, _) = http_headers(gw.port, "GET", "/bans", &[("If-None-Match", &tag)]);
    assert_eq!(status, 304);

    // A filled catalog shows within the seconds an answer stands.
    let catalog = Catalog::connect(&gw.database_url())
        .await
        .expect("connecting to the gateway's schema");
    catalog
        .upsert(&[
            printing(
                1,
                "Mind Stone",
                &[("modern", "legal"), ("vintage", "legal")],
            ),
            printing(
                2,
                "Sol Ring",
                &[("modern", "not_legal"), ("vintage", "restricted")],
            ),
            printing(
                3,
                "Skullclamp",
                &[("modern", "banned"), ("vintage", "legal")],
            ),
        ])
        .await
        .expect("seeding");
    catalog.bump_data_version().await.expect("the stamp");
    tokio::time::sleep(std::time::Duration::from_millis(5_200)).await;
    let (_, filled) = bans(gw.port);
    assert_ne!(filled.version, first.version);
    assert_eq!(names(&format(&filled, "modern").banned), ["Skullclamp"]);
    assert_eq!(names(&format(&filled, "vintage").restricted), ["Sol Ring"]);
    assert_eq!(
        format(&filled, "highlander").version,
        highlander.version,
        "its list did not move"
    );

    // Sixty a minute; three were asked, and the tag's was one of them.
    for asked in 4..=60 {
        let (status, _) = http(gw.port, "GET", "/bans", None, "");
        assert_eq!(status, 200, "question {asked}");
    }
    let (status, head, _) = http_raw(gw.port, "GET", "/bans", None, "");
    assert_eq!(status, 429);
    assert!(
        head.to_ascii_lowercase().contains("retry-after: 60"),
        "{head}"
    );
}
