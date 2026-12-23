//! What only a real server can answer about `baylee_db::format_lists`: a list
//! and its changes go together, one gateway takes a reading, and a message is
//! new once.
//!
//! Without `DATABASE_URL` it fails rather than skips, as `banlists.rs` does.

use baylee_db::format_lists::{self as lists, Change, Stored};
use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
use serde_json::json;
use time::macros::{date, datetime};
use time::{Date, OffsetDateTime};
use uuid::Uuid;

const F: &str = "highlander";
const FIRST: Date = date!(2026 - 11 - 15);
const DAY: Date = date!(2026 - 12 - 25);
const NEXT: OffsetDateTime = datetime!(2026-12-25 11:02 UTC);

struct Sandbox {
    db: DatabaseConnection,
    admin: DatabaseConnection,
    schema: String,
}

impl Sandbox {
    /// A fresh store with a first list and the one change that made it.
    async fn open() -> (Self, Change) {
        let url = std::env::var("DATABASE_URL")
            .ok()
            .filter(|url| !url.is_empty())
            .expect("DATABASE_URL is not set, and this test is about PostgreSQL");
        let schema = format!("t_format_lists_{}", Uuid::now_v7().simple());
        let admin = Database::connect(&url).await.expect("connecting");
        admin
            .execute_unprepared(&format!("CREATE SCHEMA \"{schema}\""))
            .await
            .expect("creating a schema");
        let sep = if url.contains('?') { '&' } else { '?' };
        let scoped = format!("{url}{sep}options=-c%20search_path%3D{schema},public");
        let db = baylee_db::connect(&scoped, 2)
            .await
            .expect("migrating a fresh schema");
        let sandbox = Self { db, admin, schema };
        assert_eq!(lists::stored(&sandbox.db, F).await.unwrap(), None);
        let first = change("banned", "trial", FIRST);
        let due = datetime!(2026-12-24 03:17:00.123456 UTC);
        let changes = std::slice::from_ref(&first);
        lists::put(&sandbox.db, F, &json!({"a": 1}), FIRST, None, due, changes)
            .await
            .unwrap();
        (sandbox, first)
    }

    async fn stored(&self) -> Stored {
        lists::stored(&self.db, F).await.unwrap().unwrap()
    }

    async fn news(&self, message: &str) -> bool {
        lists::news(&self.db, F, message).await.unwrap()
    }

    async fn close(self) {
        drop(self.db);
        self.admin
            .execute_unprepared(&baylee_db::drop_schema_statement(&self.schema))
            .await
            .expect("dropping the schema");
    }
}

fn change(was: &str, now: &str, seen: Date) -> Change {
    Change {
        oracle_id: Uuid::now_v7(),
        was: was.into(),
        now: now.into(),
        since: None,
        until: None,
        seen,
        read_by: None,
    }
}

#[tokio::test]
async fn one_gateway_reads_and_what_went_wrong_is_told_once() {
    let (sandbox, _) = Sandbox::open().await;
    let db = &sandbox.db;
    let stored = sandbox.stored().await;
    assert_eq!(stored.list, json!({"a": 1}));
    assert_eq!((stored.since, stored.read_on), (FIRST, None));

    // Two gateways, one reading.
    for taken in [true, false] {
        let took = lists::take_reading(db, F, stored.next_read, NEXT).await;
        assert_eq!(took.unwrap(), taken);
    }

    // A refusal is told once, and again only when it is another one.
    lists::refused(db, F, "no heading").await.unwrap();
    assert_eq!(
        sandbox.stored().await.refusal.as_deref(),
        Some("no heading")
    );
    assert!(sandbox.news("no heading").await);
    assert!(!sandbox.news("no heading").await);
    assert!(sandbox.news("eleven at once").await);
    lists::asked(db, F, Some("abc"), DAY).await.unwrap();
    let later = date!(2027 - 02 - 15);
    lists::wait(db, F, &json!({"a": 2}), later).await.unwrap();
    let stored = sandbox.stored().await;
    assert_eq!(stored.waiting, Some((json!({"a": 2}), later)));
    assert_eq!(
        (stored.asked.as_deref(), stored.asked_on, stored.refusal),
        (Some("abc"), Some(DAY), None)
    );

    // The same words again leave what waits; the list in force drops it.
    lists::refused(db, F, "again").await.unwrap();
    for (now, waits) in [(false, true), (true, false)] {
        lists::confirmed(db, F, DAY, now).await.unwrap();
        let stored = sandbox.stored().await;
        assert_eq!((stored.read_on, stored.refusal), (Some(DAY), None));
        assert_eq!(stored.waiting.is_some(), waits);
    }
    // An assistant that could not answer has not read these words.
    lists::asked(db, F, None, DAY).await.unwrap();
    let stored = sandbox.stored().await;
    assert_eq!((stored.asked, stored.asked_on), (None, Some(DAY)));
    sandbox.close().await;
}

#[tokio::test]
async fn a_list_and_its_changes_go_together() {
    let (sandbox, first) = Sandbox::open().await;
    let db = &sandbox.db;
    let list = json!({"a": 3});
    lists::wait(db, F, &json!({"a": 2}), date!(2027 - 02 - 15))
        .await
        .unwrap();
    assert!(sandbox.news("eleven at once").await);

    // A change that is none leaves both out.
    let second = change("legal", "banned", DAY);
    let both = [second.clone(), change("legal", "legal", DAY)];
    let put = lists::put(db, F, &list, DAY, Some(DAY), NEXT, &both).await;
    assert!(put.is_err());
    assert_eq!(sandbox.stored().await.list, json!({"a": 1}));
    assert_eq!(
        lists::changes(db, F).await.unwrap(),
        std::slice::from_ref(&first)
    );

    // A new list takes its changes with it and forgets what was wrong.
    let due = sandbox.stored().await.next_read;
    lists::put(db, F, &list, DAY, Some(DAY), NEXT, &both[..1])
        .await
        .unwrap();
    let stored = sandbox.stored().await;
    assert_eq!((stored.list, stored.read_on), (list.clone(), Some(DAY)));
    assert_eq!((stored.waiting, stored.refusal), (None, None));
    assert_eq!(stored.next_read, due, "a list does not move the readings");
    assert!(sandbox.news("eleven at once").await);
    assert!(!sandbox.news("").await);

    // A trial may be prolonged, which is a change with the same word.
    let mut longer = change("trial", "trial", DAY);
    longer.until = Some(date!(2027 - 05 - 15));
    let longer = [longer];
    lists::put(db, F, &list, DAY, Some(DAY), NEXT, &longer)
        .await
        .unwrap();
    let [longer] = longer;
    assert_eq!(
        lists::changes(db, F).await.unwrap(),
        [longer, second, first]
    );
    sandbox.close().await;
}
