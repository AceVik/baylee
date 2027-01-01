//! The same two periods while the background reader catches up.
use super::administration::{ADA, BEN, account, game, run};
use super::{Sandbox, before};
use baylee_db::manage::{activity, fill, range};
use baylee_db::migration::Migrator;
use sea_orm::{DatabaseConnection, TransactionTrait};
use sea_orm_migration::MigratorTrait as _;
use time::{Date, Month};

fn day(d: u8) -> Date {
    Date::from_calendar_date(2025, Month::January, d).unwrap()
}

async fn read(db: &DatabaseConnection, last: u8, listed: i64) -> Vec<range::Row> {
    let answer = range::compare(db, day(1), day(last), listed, vec!["open".into()])
        .await
        .unwrap();
    assert!(!answer.missing_returns);
    answer.rows
}

#[tokio::test]
async fn first_play_and_returns_follow_late_games_across_batches() {
    let sandbox = Sandbox::open_at("range", Some(before("m20270101_000053_range"))).await;
    let db = &sandbox.db;
    account(db, ADA, "ada", "2024-01-01").await;
    account(db, BEN, "ben", "2024-01-01").await;
    run(
        db,
        &format!(
            "INSERT INTO game_record(game_id,started_at,kind,tallied)
         SELECT n::text,'2025-01-02T00:01Z','room',true FROM generate_series(1,501) n;
         INSERT INTO game_record_seat(game_id,seat,account_id)
         SELECT game_id,0,'{ADA}' FROM game_record;
         INSERT INTO game_record(game_id,started_at,kind,tallied) VALUES
           ('ranked','2024-12-10T00:00Z','ranked',true),('open','2024-12-20T00:00Z','room',false),
           ('week','2025-01-08T23:59Z','lab',true),('late','2025-01-01T22:00Z','room',true);
         INSERT INTO game_record_seat(game_id,seat,account_id)
         SELECT game_id,0,'{ADA}' FROM game_record WHERE game_id IN ('ranked','open','week','late');
         INSERT INTO tower_game(game_id,account_id,started_at,ended_at,winners,end_reason)
         VALUES ('tower','{ADA}','2025-01-31T00:00Z','2025-01-31T00:03Z','{{}}','Draw'),
                ('first','{BEN}','2025-01-01T00:00Z','2025-01-01T00:03Z','{{}}','Draw')"
        ),
    )
    .await;
    Migrator::up(db, None).await.unwrap();
    while fill::step(db).await.unwrap() {}
    let all = read(db, 31, 5).await;
    for series in ["return_1", "return_7", "return_30"] {
        let row = all.iter().find(|r| r.series == series).unwrap();
        assert_eq!((row.current, row.n, row.eligible), (true, 1, Some(2)));
        assert_eq!(row.day.as_deref(), Some("2024-12-30"));
    }
    let total = all.iter().find(|r| r.series == "all").unwrap();
    assert_eq!((total.n, total.seconds), (505, Some(180.0)));
    for _ in 0..2 {
        assert!(range::step(db).await.unwrap());
        assert_eq!(read(db, 31, 5).await, all);
    }
    assert!(!range::step(db).await.unwrap());
    run(db, &format!("DELETE FROM account WHERE id='{ADA}'")).await;
    let remaining = read(db, 31, 5).await;
    let row = remaining.iter().find(|r| r.series == "return_1").unwrap();
    assert_eq!((row.n, row.eligible), (0, Some(1)));
    sandbox.close().await;
}

#[tokio::test]
async fn a_locked_cohort_table_does_not_cost_the_page() {
    let sandbox = Sandbox::open("range_wait").await;
    let db = &sandbox.db;
    game(
        db,
        "done",
        "'room',NULL,'2025-01-02T00:00Z',NULL,NULL,NULL,NULL",
        &[],
    )
    .await;
    let lock = db.begin().await.unwrap();
    run(&lock, "LOCK TABLE first_play IN ACCESS EXCLUSIVE MODE").await;
    let answer = tokio::time::timeout(
        std::time::Duration::from_secs(2),
        range::compare(db, day(1), day(2), 5, vec![]),
    )
    .await
    .unwrap()
    .unwrap();
    assert!(answer.missing_returns);
    assert!(answer.rows.iter().any(|r| r.series == "all" && r.n == 1));
    lock.rollback().await.unwrap();
    sandbox.close().await;
}

#[tokio::test]
async fn a_short_day_cannot_be_read_by_subtracting_ranges() {
    let sandbox = Sandbox::open("day_minimum").await;
    let db = &sandbox.db;
    run(
        db,
        "INSERT INTO card_day VALUES
               ('2025-01-01',7,5,0,0,0,0,0,0),('2025-01-02',7,4,0,0,0,0,0,0),
               ('2025-01-01',8,3,0,0,0,0,0,0),('2025-01-02',8,3,0,0,0,0,0,0);
             INSERT INTO deck_day VALUES ('2025-01-01','60-a',5),('2025-01-02','60-a',4);
             INSERT INTO game_record(game_id,started_at,tallied)
             SELECT n::text,CASE WHEN n<=5 THEN date '2025-01-01' ELSE date '2025-01-02' END
                 AT TIME ZONE 'UTC',true FROM generate_series(1,9) n;
             INSERT INTO game_record_seat(game_id,seat,seated,commander,colours)
             SELECT game_id,0,'person',7,'W' FROM game_record",
    )
    .await;
    let values = |rows: Vec<range::Row>| {
        rows.into_iter()
            .filter(|r| matches!(r.series.as_str(), "deck" | "card" | "commander"))
            .map(|r| (r.series, r.label, r.n))
            .collect::<Vec<_>>()
    };
    let one = values(read(db, 1, 5).await);
    assert_eq!(one.len(), 3);
    assert!(one.iter().all(|(_, _, n)| *n == 5));
    assert_eq!(values(read(db, 2, 5).await), one);
    assert!(range::step(db).await.unwrap());
    assert_eq!(values(read(db, 2, 5).await), one);
    let shown = values(read(db, 2, 1).await);
    assert_eq!(shown.iter().map(|r| r.2).collect::<Vec<_>>(), [9, 6, 9, 9]);
    let cards = baylee_db::manage::card_use::listed(db, day(2).midnight().assume_utc(), 7, 5)
        .await
        .unwrap();
    assert_eq!(cards.ever, [7]);
    assert_eq!(cards.now.len(), 1);
    assert_eq!(cards.now[0].decks, 5);
    let period = baylee_db::manage::statistics::of(db, day(2).midnight().assume_utc(), 7, &[], 5)
        .await
        .unwrap();
    assert_eq!(period.commanders[0].n, 5);
    assert_eq!(period.colours[0].n, 5);
    sandbox.close().await;
}

#[tokio::test]
async fn a_partial_answer_time_is_kept_but_never_counted_as_a_whole() {
    let sandbox = Sandbox::open("timing").await;
    let db = &sandbox.db;
    account(db, ADA, "ada", "2024-01-01").await;
    game(
        db,
        "played",
        "'room',NULL,'2025-01-02T00:00Z',NULL,NULL,NULL,NULL",
        &[&format!("'{ADA}','person',NULL,NULL")],
    )
    .await;
    for partial in [false, true] {
        activity::timed(db, "played", &[(2, 33)], partial)
            .await
            .unwrap();
        let groups = activity::groups(db, ADA.parse().unwrap(), vec![])
            .await
            .unwrap();
        let all = groups.iter().find(|g| g.by == "all").unwrap();
        assert_eq!(all.games, 1);
        assert_eq!(all.timed, (!partial).then_some(2));
        assert_eq!(all.answer_ns, (!partial).then_some(33));
    }
    sandbox.close().await;
}
