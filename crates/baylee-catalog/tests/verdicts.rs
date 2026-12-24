//! How a feed's verdicts take the place of the last one's: as a whole or not
//! at all, with every changed ban noted. Each test runs in a schema of its
//! own, as `tests/search.rs` explains: without `DATABASE_URL` they fail
//! rather than skip.

use baylee_cardtext::ListStatus;
use baylee_catalog::{Catalog, PaperLists, VerdictChange, ingest, scryfall};
use ingest::Refreshed;
use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
use std::io::{BufReader, Read};

struct Sandbox {
    catalog: Catalog,
    admin: DatabaseConnection,
    schema: String,
}

impl Sandbox {
    async fn open(what: &str) -> Self {
        let url = std::env::var("DATABASE_URL")
            .ok()
            .filter(|u| !u.is_empty())
            .expect("DATABASE_URL is not set, and these tests are about PostgreSQL");
        let schema = format!("t_cat_verdicts_{what}_{}", std::process::id());
        let admin = Database::connect(&url).await.expect("connecting");
        admin
            .execute_unprepared(&format!("CREATE SCHEMA \"{schema}\""))
            .await
            .expect("creating a schema");
        let sep = if url.contains('?') { '&' } else { '?' };
        let scoped = format!("{url}{sep}options=-c%20search_path%3D{schema},public");
        let catalog = Catalog::connect(&scoped).await.expect("connecting scoped");
        catalog.migrate().await.expect("building the schema");
        Self {
            catalog,
            admin,
            schema,
        }
    }

    async fn close(self) {
        self.admin
            .execute_unprepared(&format!("DROP SCHEMA \"{}\" CASCADE", self.schema))
            .await
            .expect("dropping the schema");
    }

    async fn lists(&self) -> PaperLists {
        self.catalog.paper_lists().await.expect("reading the lists")
    }
}

fn oracle(n: usize) -> String {
    format!("aaaaaaaa-0000-4000-8000-{n:012}")
}

/// Card `n`'s one printing in this set, with these words.
fn printing(n: usize, set: &str, words: &[(&str, &str)]) -> scryfall::Card {
    scryfall::Card {
        id: format!("{:08}-0000-4000-8000-{n:012}", u32::from(set == "new")),
        oracle_id: Some(oracle(n)),
        lang: "en".into(),
        set: set.into(),
        set_name: Some(format!("The {set} set")),
        set_type: Some("expansion".into()),
        collector_number: n.to_string(),
        released_at: Some("2026-01-01".into()),
        rarity: Some("rare".into()),
        name: format!("Card {n}"),
        type_line: Some("Instant".into()),
        border_color: Some("black".into()),
        legalities: words
            .iter()
            .map(|(format, word)| ((*format).to_owned(), (*word).to_owned()))
            .collect(),
        ..scryfall::Card::default()
    }
}

fn text(cards: &[scryfall::Card]) -> String {
    cards
        .iter()
        .map(|card| serde_json::to_string(card).expect("serializing") + "\n")
        .collect()
}

async fn refresh(catalog: &Catalog, cards: &[scryfall::Card]) -> Refreshed {
    let feed = text(cards);
    ingest::refresh_from(catalog, move || Ok(std::io::Cursor::new(feed)), false)
        .await
        .expect("a refresh")
}

/// Twelve hundred cards of a grown catalog: legal in Modern, in Standard the
/// first half, card 0 banned in Modern.
fn grown() -> Vec<scryfall::Card> {
    (0..1200)
        .map(|n| {
            let modern = if n == 0 { "banned" } else { "legal" };
            let standard = if n < 600 { "legal" } else { "not_legal" };
            printing(n, "old", &[("modern", modern), ("standard", standard)])
        })
        .collect()
}

fn say(card: &mut scryfall::Card, format: &str, word: &str) {
    card.legalities.insert(format.into(), word.into());
}

#[tokio::test]
async fn a_refresh_takes_the_verdicts_the_new_cards_and_notes_the_bans() {
    let sandbox = Sandbox::open("takes").await;
    let catalog = &sandbox.catalog;
    let mut cards = grown();
    assert_eq!(
        refresh(catalog, &cards).await,
        Refreshed::Read {
            seen: 1200,
            new: 1200
        }
    );
    let first = sandbox.lists().await;
    assert_eq!(first.changes, [], "a first feed changes nothing");
    assert_eq!(first.read, first.history_from);
    assert_eq!(first.lists["modern"], [(oracle(0), ListStatus::Banned)]);
    assert_eq!(first.names[&oracle(0)], "Card 0");
    assert_eq!(first.standard, None, "half a set is not Standard's");

    // A ban, a ban lifted, a restriction; a card out by rotation, a card
    // that comes in with its first set, and a banned one that is new here.
    say(&mut cards[0], "modern", "legal");
    say(&mut cards[1], "modern", "banned");
    say(&mut cards[2], "standard", "restricted");
    say(&mut cards[3], "standard", "not_legal");
    say(&mut cards[700], "standard", "legal");
    cards.push(printing(
        1200,
        "new",
        &[("standard", "legal"), ("modern", "banned")],
    ));
    // A known printing that says something else about itself stays as it is.
    cards[5].name = "Renamed".into();
    assert_eq!(
        refresh(catalog, &cards).await,
        Refreshed::Read { seen: 1201, new: 1 }
    );
    let second = sandbox.lists().await;
    let said = |format: &str, n: usize, was: &str, now: &str| VerdictChange {
        format: format.into(),
        oracle_id: oracle(n),
        was: was.into(),
        now: now.into(),
        seen: second.read.clone().expect("read today"),
    };
    let mut changes = second.changes.clone();
    changes.sort_by(|a, b| (&a.format, &a.oracle_id).cmp(&(&b.format, &b.oracle_id)));
    assert_eq!(
        changes,
        [
            said("modern", 0, "banned", "legal"),
            said("modern", 1, "legal", "banned"),
            said("standard", 2, "legal", "restricted"),
        ]
    );
    assert_eq!(second.names[&oracle(1200)], "Card 1200", "it is projected");
    assert_eq!(
        second.standard,
        Some(("The new set".into(), "The new set".into()))
    );
    let found = catalog.search("Card 5", "en", 50).await.expect("searching");
    assert!(found.iter().any(|hit| hit.english_name == "Card 5"));
    sandbox.close().await;
}

/// Each of these feeds is refused whole: the verdicts and the history stay,
/// and the reason is kept for the administrators until a feed is taken.
#[tokio::test]
async fn a_feed_that_is_not_plausible_changes_nothing() {
    let sandbox = Sandbox::open("refuses").await;
    let catalog = &sandbox.catalog;
    let cards = grown();
    refresh(catalog, &cards).await;
    let before = sandbox.lists().await;

    let few = cards[..1139].to_vec();
    let mut unknown = cards.clone();
    for card in &mut unknown {
        card.legalities.remove("standard");
    }
    let mut out = cards.clone();
    for card in &mut out[..361] {
        say(card, "standard", "not_legal");
    }
    let mut bans = cards.clone();
    for card in &mut bans[1..62] {
        say(card, "modern", "banned");
    }
    for (feed, why) in [
        (few, "the feed names 1139 cards and 1200 are known"),
        (unknown, "standard would keep 0 of 600 playable cards"),
        (out, "standard would keep 239 of 600 playable cards"),
        (
            bans.clone(),
            "61 bans of the paper formats would change at once",
        ),
    ] {
        refresh(catalog, &feed).await;
        let state = catalog.verdicts_state().await.expect("the state");
        assert_eq!(state.refused.as_deref(), Some(why));
        let after = sandbox.lists().await;
        assert_eq!(after.lists, before.lists, "{why}");
        assert_eq!(after.changes, [], "{why}");
    }

    // A person who looked takes it all the same.
    let feed = text(&bans);
    ingest::refresh_from(catalog, move || Ok(std::io::Cursor::new(feed)), true)
        .await
        .expect("accepting");
    let after = sandbox.lists().await;
    let state = catalog.verdicts_state().await.expect("the state");
    assert_eq!((state.refused, after.changes.len()), (None, 61));

    // A rotation takes half of Standard and is no change of a ban.
    let mut rotated = bans;
    for card in &mut rotated[..300] {
        say(card, "standard", "not_legal");
    }
    refresh(catalog, &rotated).await;
    let after = sandbox.lists().await;
    let state = catalog.verdicts_state().await.expect("the state");
    assert_eq!((state.refused, after.changes.len()), (None, 61));
    sandbox.close().await;
}

/// The verdicts are never gone: not while a feed comes in, and not when it
/// breaks off. The full ingest used to empty the table at its first batch.
#[tokio::test]
async fn a_feed_that_breaks_off_leaves_the_verdicts_as_they_were() {
    let sandbox = Sandbox::open("breaks").await;
    let catalog = &sandbox.catalog;
    let mut cards = grown();
    let feed = text(&cards);
    ingest::from_feed(catalog, move || Ok(std::io::Cursor::new(feed)))
        .await
        .expect("the first ingest");
    let before = sandbox.lists().await;
    assert_eq!(before.lists["modern"].len(), 1);

    say(&mut cards[0], "modern", "legal");
    let half = text(&cards[..900]);
    for light in [false, true] {
        let open = {
            let half = half.clone();
            move || Ok(BufReader::new(std::io::Cursor::new(half).chain(Broken)))
        };
        let failed = if light {
            ingest::refresh_from(catalog, open, false).await.is_err()
        } else {
            ingest::from_feed(catalog, open).await.is_err()
        };
        assert!(failed);
        let after = sandbox.lists().await;
        assert_eq!((after.lists, after.changes), (before.lists.clone(), vec![]));
    }
    // An empty one says nothing either.
    refresh(catalog, &[]).await;
    assert_eq!(sandbox.lists().await.lists, before.lists);
    sandbox.close().await;
}

/// A connection that dies.
struct Broken;

impl Read for Broken {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("the line went dead"))
    }
}
