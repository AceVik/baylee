//! What an administrator set, and tidying up the gateway's tables.

use super::Sandbox;
use super::administration::run;
use baylee_db::manage::settings;
use baylee_db::manage::tallies::{self, CardTally, Tally};
use baylee_db::manage::upkeep::{self, Anew};
use sea_orm::{ConnectionTrait as _, DatabaseConnection};

async fn count(db: &DatabaseConnection, sql: &str) -> i64 {
    db.query_one_raw(sea_orm::Statement::from_string(
        db.get_database_backend(),
        sql.to_owned(),
    ))
    .await
    .expect("a query")
    .expect("a row")
    .try_get_by_index(0)
    .expect("a count")
}

#[tokio::test]
async fn what_was_set_last_holds_and_can_be_forgotten() {
    let sandbox = Sandbox::open("administration_settings").await;
    let db = &sandbox.db;
    assert_eq!(settings::all(db).await.expect("none yet"), []);
    settings::set(db, "limit.guests", "40", Some("ada"))
        .await
        .expect("set");
    settings::set(db, "limit.guests", "50", None)
        .await
        .expect("set anew");
    settings::set(db, "switch.chat", "off", Some("ada"))
        .await
        .expect("another");
    let all = settings::all(db).await.expect("two");
    let said: Vec<_> = all
        .iter()
        .map(|of| (of.key.as_str(), of.value.as_str()))
        .collect();
    assert_eq!(said, [("limit.guests", "50"), ("switch.chat", "off")]);
    let by: Vec<_> = all.iter().map(|of| of.changed_by.as_deref()).collect();
    assert_eq!(by, [None, Some("ada")], "whoever set it last");
    settings::unset(db, "limit.guests").await.expect("gone");
    assert_eq!(settings::all(db).await.expect("one").len(), 1);
    sandbox.close().await;
}

#[tokio::test]
async fn the_gateway_s_own_tables_are_tidied_up() {
    let sandbox = Sandbox::open("administration_upkeep").await;
    let db = &sandbox.db;
    // A name that has to be quoted is one like any other.
    run(db, "CREATE TABLE \"Odd; name\" (a integer)").await;
    run(
        db,
        "INSERT INTO \"Odd; name\" SELECT generate_series(1, 500)",
    )
    .await;
    upkeep::analyse(db).await.expect("looked at");
    let known = "SELECT reltuples::bigint FROM pg_class \
         WHERE relname = 'Odd; name' AND relnamespace = current_schema()::regnamespace";
    assert_eq!(count(db, known).await, 500);
    run(db, "DELETE FROM \"Odd; name\" WHERE a > 100").await;
    upkeep::vacuum(db).await.expect("tidied up");
    assert_eq!(count(db, known).await, 100);
    sandbox.close().await;
}

/// A sum is counted anew only while everything it was counted from is here.
#[tokio::test]
async fn sums_are_counted_anew_from_records_that_are_still_here() {
    let sandbox = Sandbox::open("administration_anew").await;
    let db = &sandbox.db;
    for game in ["one", "two"] {
        run(
            db,
            &format!(
                "INSERT INTO game_record (game_id, started_at, ended_at, winners, end_reason, \
                     bytes, complete) \
                 VALUES ('{game}', now() - interval '1 hour', now(), '{{0}}', 'LastStanding', \
                     1, true)"
            ),
        )
        .await;
        run(
            db,
            &format!(
                "INSERT INTO game_record_chunk (game_id, seq, data) VALUES ('{game}', 0, '\\x00')"
            ),
        )
        .await;
        let card = CardTally {
            card: 7,
            decks: 1,
            decided: 1,
            won: 1,
            cast: 2,
            used: 0,
        };
        let tally = Tally {
            began: Some(0),
            seats: Vec::new(),
            cards: vec![card],
            acts: true,
            ..Tally::default()
        };
        tallies::keep(db, game, Some(&tally)).await.expect("kept");
    }
    let decks = "SELECT coalesce(sum(decks), 0)::bigint FROM card_day";
    assert_eq!(count(db, decks).await, 2);
    run(db, "DELETE FROM game_record_chunk WHERE game_id = 'two'").await;
    let left = upkeep::count_anew(db).await.expect("asked");
    assert_eq!(left, Anew::Gone(1), "the second would be missing");
    assert_eq!(count(db, decks).await, 2, "so nothing was forgotten");
    run(
        db,
        "INSERT INTO game_record_chunk (game_id, seq, data) VALUES ('two', 0, '\\x00')",
    )
    .await;
    let waits = upkeep::count_anew(db).await.expect("done");
    assert_eq!(waits, Anew::Waits(2));
    assert_eq!(count(db, decks).await, 0);
    let now = time::OffsetDateTime::now_utc();
    assert_eq!(tallies::waiting(db, now, &[]).await.expect("two"), 2);
    sandbox.close().await;
}
