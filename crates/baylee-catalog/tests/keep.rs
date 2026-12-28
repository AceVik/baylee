//! A catalog that fills and refreshes itself (`baylee_catalog::keep`), from a
//! bulk server of this test's own: nothing here reaches the network. Each
//! test runs in a schema of its own, as `tests/verdicts.rs` does.

use baylee_catalog::ingest::{Refreshed, Source};
use baylee_catalog::keep::{Kept, keep, stand};
use baylee_catalog::{Catalog, lock, scryfall};
use flate2::{Compression, write::GzEncoder};
use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
use std::io::{BufRead as _, BufReader, Write as _};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

/// Lists one English feed and serves it, or answers 500 while it is broken.
#[derive(Default)]
struct Feed {
    /// When it was made: another day, another feed.
    made: String,
    cards: Vec<scryfall::Card>,
    broken: bool,
    /// Every path asked for.
    asked: Vec<String>,
}

fn serve(feed: Feed) -> (Source, Arc<Mutex<Feed>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    let origin = format!("http://{}", listener.local_addr().expect("an address"));
    let feed = Arc::new(Mutex::new(feed));
    let source = Source::at(&origin);
    let state = Arc::clone(&feed);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut lines = BufReader::new(stream.try_clone().expect("a reader")).lines();
            let first = lines.next().and_then(Result::ok).unwrap_or_default();
            while lines
                .next()
                .and_then(Result::ok)
                .is_some_and(|l| !l.is_empty())
            {}
            let path = first.split(' ').nth(1).unwrap_or_default().to_owned();
            let mut feed = state.lock().expect("the feed");
            feed.asked.push(path.clone());
            let (status, body) = if feed.broken {
                ("500 Broken", Vec::new())
            } else if path == "/bulk-data" {
                let list = serde_json::json!({"data": [{
                    "type": "default_cards",
                    "updated_at": feed.made,
                    "download_uri": format!("{origin}/feed.json"),
                    "jsonl_download_uri": format!("{origin}/feed.jsonl.gz"),
                    "size": 1,
                }]});
                ("200 OK", list.to_string().into_bytes())
            } else {
                let mut packed = GzEncoder::new(Vec::new(), Compression::fast());
                for card in &feed.cards {
                    serde_json::to_writer(&mut packed, card).expect("a card");
                    packed.write_all(b"\n").expect("a line");
                }
                ("200 OK", packed.finish().expect("a feed"))
            };
            drop(feed);
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(&body);
        }
    });
    (source, feed)
}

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
        let schema = format!("t_cat_keep_{what}_{}", std::process::id());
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

    /// Lets the catalog's own notes grow older by this many hours.
    async fn hours_pass(&self, hours: i64) {
        self.admin
            .execute_unprepared(&format!(
                "UPDATE \"{}\".catalog_meta SET value = (value::bigint - {hours} * 3600)::text \
                 WHERE key IN ('verdicts_read_at', 'keep_read_at', 'keep_next_try')",
                self.schema
            ))
            .await
            .expect("moving the clock");
    }

    async fn close(self) {
        self.admin
            .execute_unprepared(&format!("DROP SCHEMA \"{}\" CASCADE", self.schema))
            .await
            .expect("dropping the schema");
    }
}

fn card(n: usize) -> scryfall::Card {
    scryfall::Card {
        id: format!("bbbbbbbb-0000-4000-8000-{n:012}"),
        oracle_id: Some(format!("aaaaaaaa-0000-4000-8000-{n:012}")),
        lang: "en".into(),
        set: "tst".into(),
        collector_number: n.to_string(),
        name: format!("Card {n}"),
        type_line: Some("Instant".into()),
        border_color: Some("black".into()),
        legalities: [("standard".to_owned(), "legal".to_owned())].into(),
        ..scryfall::Card::default()
    }
}

fn first_day() -> Feed {
    Feed {
        made: "2026-01-01".into(),
        cards: vec![card(1), card(2)],
        ..Feed::default()
    }
}

#[tokio::test]
async fn an_empty_catalog_fills_itself_once_and_then_once_a_day() {
    let here = Sandbox::open("daily").await;
    let (source, feed) = serve(first_day());
    let catalog = &here.catalog;
    let version = catalog.data_version().await.unwrap();
    assert!(stand(catalog).await.unwrap().empty());
    assert_eq!(keep(catalog, &source).await.unwrap(), Kept::Imported(2));
    let filled = stand(catalog).await.unwrap();
    assert_eq!((filled.cards, filled.failures, filled.waits), (2, 0, None));
    assert!(filled.age.unwrap() < 60);
    // What every cache of a running gateway is read again by.
    assert_ne!(catalog.data_version().await.unwrap(), version);

    let asked = feed.lock().unwrap().asked.len();
    here.hours_pass(23).await;
    assert_eq!(keep(catalog, &source).await.unwrap(), Kept::Fresh);
    assert_eq!(
        feed.lock().unwrap().asked.len(),
        asked,
        "a fresh table asked"
    );

    {
        let mut feed = feed.lock().unwrap();
        feed.made = "2026-01-02".into();
        feed.cards.push(card(3));
    }
    here.hours_pass(2).await;
    let tomorrow = keep(catalog, &source).await.unwrap();
    assert_eq!(
        tomorrow,
        Kept::Refreshed(Refreshed::Read { seen: 3, new: 1 })
    );
    assert_eq!(stand(catalog).await.unwrap().cards, 3);

    here.hours_pass(25).await;
    let same = keep(catalog, &source).await.unwrap();
    assert_eq!(same, Kept::Refreshed(Refreshed::Unchanged));
    here.close().await;
}

/// An operator's timer that reads the feed every day is never doubled, and
/// taken over from when it stops.
#[tokio::test]
async fn a_table_a_timer_keeps_is_left_alone() {
    let here = Sandbox::open("timer").await;
    let (source, feed) = serve(first_day());
    baylee_catalog::ingest::bulk_at(
        &here.catalog,
        &source,
        baylee_catalog::ingest::Feed::English,
        false,
    )
    .await
    .unwrap();
    let asked = feed.lock().unwrap().asked.len();
    here.hours_pass(26).await;
    assert_eq!(keep(&here.catalog, &source).await.unwrap(), Kept::Fresh);
    assert_eq!(feed.lock().unwrap().asked.len(), asked);
    here.hours_pass(11).await;
    assert!(matches!(
        keep(&here.catalog, &source).await.unwrap(),
        Kept::Refreshed(_)
    ));
    here.close().await;
}

#[tokio::test]
async fn a_source_that_fails_is_asked_again_after_a_growing_pause() {
    let here = Sandbox::open("fails").await;
    let (source, feed) = serve(Feed {
        broken: true,
        ..first_day()
    });
    let catalog = &here.catalog;
    keep(catalog, &source).await.unwrap_err();
    let first = stand(catalog).await.unwrap();
    assert!(first.empty() && first.trouble.is_some());
    assert_eq!(first.failures, 1);
    let asked = feed.lock().unwrap().asked.len();
    // A gateway that restarts in a loop calls this over and over.
    assert_eq!(keep(catalog, &source).await.unwrap(), Kept::Fresh);
    assert_eq!(feed.lock().unwrap().asked.len(), asked);
    here.hours_pass(1).await;
    keep(catalog, &source).await.unwrap_err();
    let second = stand(catalog).await.unwrap();
    assert!(second.waits > first.waits, "{second:?}");

    feed.lock().unwrap().broken = false;
    here.hours_pass(1).await;
    assert_eq!(keep(catalog, &source).await.unwrap(), Kept::Imported(2));
    let well = stand(catalog).await.unwrap();
    assert_eq!((well.failures, well.trouble), (0, None));
    here.close().await;
}

/// What a process that was killed in the middle leaves: printings, and no
/// verdict. It counts as empty and is read again.
#[tokio::test]
async fn an_import_that_was_cut_off_is_done_again() {
    let here = Sandbox::open("cut").await;
    let (source, _feed) = serve(first_day());
    here.catalog.upsert(&[card(1)]).await.unwrap();
    here.catalog.forget_verdicts().await.unwrap();
    assert!(here.catalog.count().await.unwrap() > 0);
    assert!(stand(&here.catalog).await.unwrap().empty());
    assert_eq!(
        keep(&here.catalog, &source).await.unwrap(),
        Kept::Imported(2)
    );
    here.close().await;
}

#[tokio::test]
async fn one_process_imports_at_a_time() {
    let here = Sandbox::open("one").await;
    let (source, feed) = serve(first_day());
    let held = lock::take(&here.catalog, false).await.unwrap().unwrap();
    assert_eq!(keep(&here.catalog, &source).await.unwrap(), Kept::Elsewhere);
    assert!(feed.lock().unwrap().asked.is_empty());
    held.release().await.unwrap();
    let (a, b) = tokio::join!(keep(&here.catalog, &source), keep(&here.catalog, &source));
    let done = [a.unwrap(), b.unwrap()];
    assert_eq!(
        done.iter()
            .filter(|kept| matches!(kept, Kept::Imported(_)))
            .count(),
        1,
        "{done:?}"
    );
    here.close().await;
}
