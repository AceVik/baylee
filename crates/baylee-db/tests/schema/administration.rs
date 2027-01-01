//! What the administration asks from the client, and the migration it needs.

use super::{Sandbox, before, named};
use baylee_db::entity::prelude::Account;
use baylee_db::manage::fill;
use baylee_db::manage::games::{Sought, TowerGame, finished, tower_ended};
use baylee_db::manage::notices::{self, NewAnnouncement};
use baylee_db::manage::players::{self, Sought as Named};
use baylee_db::manage::statistics::{self, CardSum, Counted, Sum};
use baylee_db::manage::{decks, modes, tallies};
use baylee_db::migration::Migrator;
use baylee_db::records;
use sea_orm::{ConnectionTrait, DatabaseConnection, EntityTrait, Statement};
use sea_orm_migration::MigratorTrait as _;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const THIS: &str = "m20261225_000044_administration";
pub(super) const ADA: &str = "019b0000-0000-7000-8000-00000000000a";
pub(super) const BEN: &str = "019b0000-0000-7000-8000-00000000000b";

pub(super) async fn run(db: &impl ConnectionTrait, sql: &str) {
    db.execute_unprepared(sql)
        .await
        .unwrap_or_else(|e| panic!("{sql}: {e}"));
}

/// 2027-01-15 08:00 UTC.
pub(super) fn now() -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(1_800_000_000).expect("a moment")
}

fn id(text: &str) -> Uuid {
    Uuid::parse_str(text).expect("an id")
}

/// An account that came on `since`.
pub(super) async fn account(db: &DatabaseConnection, who: &str, name: &str, since: &str) {
    let mut row = named(&format!("{name}@example.org"), name);
    row.id = sea_orm::ActiveValue::Set(id(who));
    Account::insert(row).exec(db).await.expect("an account");
    run(
        db,
        &format!("UPDATE account SET created_at = '{since}' WHERE id = '{who}'"),
    )
    .await;
}

/// A game on record: `rest` is `kind, format, started_at, ended_at, turn,
/// winners, end_reason` as SQL, and each chair `account, seated, colours,
/// commander`.
pub(super) async fn game(db: &DatabaseConnection, name: &str, rest: &str, chairs: &[&str]) {
    run(
        db,
        &format!(
            "INSERT INTO game_record \
                 (game_id, kind, format, started_at, ended_at, turn, winners, end_reason) \
             VALUES ('{name}', {rest})"
        ),
    )
    .await;
    for (seat, chair) in chairs.iter().enumerate() {
        run(
            db,
            &format!(
                "INSERT INTO game_record_seat \
                     (game_id, seat, account_id, seated, colours, commander) \
                 VALUES ('{name}', {seat}, {chair})"
            ),
        )
        .await;
    }
}

#[tokio::test]
async fn what_was_known_of_games_and_bans_is_written_down_and_steps_back() {
    let sandbox = Sandbox::open_at("administration_up", Some(before(THIS))).await;
    let db = &sandbox.db;
    account(db, ADA, "ada", "2026-10-01T00:00:00Z").await;
    account(db, BEN, "ben", "2026-10-02T23:30:00Z").await;
    run(
        db,
        &format!(
            "UPDATE account SET banned_at = '2026-11-01T00:00:00Z', ban_reason = 'Spam', \
                 banned_by = 'ops' WHERE id = '{BEN}'"
        ),
    )
    .await;
    let ranked = Uuid::now_v7();
    run(
        db,
        &format!(
            "INSERT INTO game_record (game_id, started_at) VALUES \
                 ('{ranked}', '2026-12-01T10:00:00Z'), ('plain', '2026-12-02T10:00:00Z')"
        ),
    )
    .await;
    run(
        db,
        &format!(
            "INSERT INTO game_record_seat (game_id, seat, account_id) VALUES ('plain', 0, '{ADA}')"
        ),
    )
    .await;
    run(
        db,
        &format!(
            "INSERT INTO world_encounter (encounter, game, party, foes) \
             VALUES ('{}', '{ranked}', 1, 1)",
            Uuid::now_v7()
        ),
    )
    .await;

    Migrator::up(db, None).await.expect("up");
    // Nothing of it is known yet, and nothing wrong is said.
    let kinds = async || -> Vec<(String, String)> {
        let games = finished(db, &Sought::default(), &[], 10)
            .await
            .expect("games");
        games.into_iter().map(|g| (g.id, g.kind)).collect()
    };
    let known = async |who: &str| {
        players::one(db, id(who), now())
            .await
            .expect("asked")
            .expect("one")
    };
    let kind = |id: &str, kind: &str| (id.to_owned(), kind.to_owned());
    let ranked = ranked.to_string();
    assert_eq!(
        kinds().await,
        [kind("plain", "unknown"), kind(&ranked, "unknown")]
    );
    let (ben, bans) = known(BEN).await;
    assert_eq!((ben.last_here, bans.len()), (None, 0));
    assert!(ben.ban.is_some(), "the ban itself holds");

    filled(db).await;
    assert_eq!(
        kinds().await,
        [kind("plain", "unknown"), kind(&ranked, "adventure")]
    );
    let (ada, bans) = known(ADA).await;
    assert_eq!(
        ada.last_here.as_deref(),
        Some("2026-12-02"),
        "their last game"
    );
    assert!(bans.is_empty() && ada.ban.is_none());
    let (ben, bans) = known(BEN).await;
    assert_eq!(
        ben.last_here.as_deref(),
        Some("2026-10-02"),
        "when they came"
    );
    assert_eq!(ben.ban.as_ref(), bans.first());
    assert_eq!(
        (bans.len(), &*bans[0].reason, &*bans[0].by),
        (1, "Spam", "ops")
    );

    let steps = u32::try_from(Migrator::migrations().len()).expect("few") - before(THIS);
    Migrator::down(db, Some(steps)).await.expect("down");
    Migrator::up(db, Some(steps)).await.expect("and up again");
    sandbox.close().await;
}

/// Fills in to the end, and answers in how many steps.
async fn filled(db: &DatabaseConnection) -> usize {
    let mut steps = 0;
    while fill::step(db).await.expect("a step") {
        steps += 1;
        assert!(steps < 100, "it ends");
    }
    steps
}

/// One number that `sql` answers as `n`.
async fn number(db: &DatabaseConnection, sql: &str) -> i64 {
    db.query_one_raw(Statement::from_string(db.get_database_backend(), sql))
        .await
        .expect(sql)
        .expect("a row")
        .try_get("", "n")
        .expect("a number")
}

#[tokio::test]
async fn what_was_there_is_filled_in_by_steps_that_may_stop() {
    let sandbox = Sandbox::open_at("administration_fill", Some(before(THIS))).await;
    let db = &sandbox.db;
    account(db, ADA, "ada", "2026-10-01T00:00:00Z").await;
    run(
        db,
        &format!(
            "UPDATE account SET banned_at = '2026-11-01T00:00:00Z', ban_reason = 'Spam', \
                 banned_by = 'ops' WHERE id = '{ADA}'"
        ),
    )
    .await;
    run(
        db,
        "INSERT INTO game_record (game_id, started_at) \
         SELECT uuidv7(), '2026-12-01T10:00:00Z' FROM generate_series(1, 1200)",
    )
    .await;
    run(
        db,
        "INSERT INTO ranked_run (match_id, game) SELECT uuidv7(), game_id::uuid FROM game_record",
    )
    .await;
    Migrator::up(db, None).await.expect("up");
    // An index whose building broke off keeps its name and is of no use.
    db.execute_unprepared(
        "CREATE UNIQUE INDEX CONCURRENTLY game_record_newest ON game_record ((1))",
    )
    .await
    .expect_err("they are not one");

    let ranked = "SELECT count(*) AS n FROM game_record WHERE kind = 'ranked'";
    let open = "SELECT count(*) AS n FROM administration_fill";
    let back = "SELECT count(*) AS n FROM counted_since WHERE what = 'back'";
    assert_eq!((number(db, open).await, number(db, back).await), (4, 0));
    // Somebody lifts the ban before its turn: it is not lost.
    players::lifted(db, id(ADA), now(), "it")
        .await
        .expect("lifted");
    run(
        db,
        "UPDATE account SET banned_at = NULL, ban_reason = NULL, banned_by = NULL",
    )
    .await;
    // Four indexes, that there are no more, the bans, and the first of the games.
    for _ in 0..7 {
        assert!(fill::step(db).await.expect("a step"));
    }
    assert_eq!(number(db, ranked).await, 500, "a part of them");
    assert_eq!(number(db, open).await, 2);
    // A game that says its kind meanwhile keeps it.
    run(
        db,
        "UPDATE game_record SET kind = 'lab' \
         WHERE game_id = (SELECT max(game_id) FROM game_record)",
    )
    .await;
    assert_eq!(filled(db).await, 3, "two parts of the games, the account");
    assert_eq!(number(db, ranked).await, 1199);
    assert_eq!((number(db, open).await, number(db, back).await), (0, 1));
    assert!(!fill::step(db).await.expect("nothing"), "and it stays so");
    let (ada, bans) = players::one(db, id(ADA), now())
        .await
        .expect("asked")
        .expect("ada");
    assert_eq!(ada.last_here.as_deref(), Some("2026-10-01"));
    assert_eq!(bans.len(), 1);
    assert_eq!(
        (&*bans[0].reason, bans[0].lifted_by.as_deref()),
        ("Spam", Some("it"))
    );

    // A new database has the same indexes and nothing to fill in.
    let fresh = Sandbox::open("administration_fresh").await;
    assert_eq!(filled(&fresh.db).await, 0);
    assert_eq!(number(&fresh.db, back).await, 1);
    let whole = "SELECT string_agg(replace(pg_get_indexdef(indexrelid), \
                 current_schema() || '.', ''), ';' ORDER BY indexrelid::regclass::text) AS defs \
             FROM pg_index WHERE indrelid = 'game_record'::regclass AND indisvalid";
    let indexes = async |db: &DatabaseConnection| -> String {
        db.query_one_raw(Statement::from_string(db.get_database_backend(), whole))
            .await
            .expect("asked")
            .expect("a row")
            .try_get("", "defs")
            .expect("indexes")
    };
    let told = indexes(db).await;
    assert!(told.contains("game_record_newest") && told.contains("game_record_untallied"));
    assert_eq!(told, indexes(&fresh.db).await);
    fresh.close().await;
    sandbox.close().await;
}

/// Five games on record, `a` to `e`, and a fight of the Tower, `t`.
async fn six_games(db: &DatabaseConnection) {
    account(db, ADA, "ada", "2026-10-01T00:00:00Z").await;
    account(db, BEN, "ben", "2026-10-01T00:00:00Z").await;
    let ada = format!("'{ADA}', 'person', 'WG', 7");
    let ben = format!("'{BEN}', 'person', 'U', NULL");
    let house = "NULL, 'house', NULL, NULL";
    let day = |time: &str, end: &str| {
        format!(
            "'2027-01-14T{time}Z', {}",
            if end.is_empty() {
                "NULL".into()
            } else {
                format!("'2027-01-14T{end}Z'")
            }
        )
    };
    for (name, kind, times, how, chairs) in [
        (
            "a",
            "'room', 'commander'",
            day("10:00:00", "10:30:00"),
            "9, '{0}', 'LastPlayerStanding'",
            [&*ada, &ben],
        ),
        (
            "b",
            "'room', 'modern'",
            day("11:00:00", "11:05:00"),
            "3, '{1}', 'Conceded'",
            [&ada, house],
        ),
        (
            "c",
            "'ranked', 'standard'",
            day("12:00:00", "12:01:00"),
            "1, '{}', 'closed by an admin'",
            [house, house],
        ),
        (
            "d",
            "'draft', NULL",
            day("13:00:00", ""),
            "NULL, NULL, NULL",
            [&ben, house],
        ),
        (
            "e",
            "NULL, NULL",
            day("23:59:59", ""),
            "NULL, NULL, NULL",
            [&ben, house],
        ),
    ] {
        game(db, name, &format!("{kind}, {times}, {how}"), &chairs).await;
    }
    let fight = TowerGame {
        id: "t".into(),
        account: Some(id(ADA)),
        started_at: now() - Duration::hours(1),
        build: Some("b1".into()),
        winners: vec![1],
        turn: Some(4),
        reason: "LastPlayerStanding".into(),
    };
    tower_ended(db, fight.clone()).await.expect("noted");
    tower_ended(db, fight).await.expect("and once");
}

#[tokio::test]
async fn the_finished_games_are_found_by_what_is_said_of_them() {
    let sandbox = Sandbox::open("administration_games").await;
    let db = &sandbox.db;
    six_games(db).await;

    let find = async |sought: Sought| -> Vec<String> {
        let running = ["e".to_owned()];
        let games = finished(db, &sought, &running, 10).await.expect("games");
        games.into_iter().map(|game| game.id).collect()
    };
    let any = Sought::default;
    assert_eq!(
        find(any()).await,
        ["t", "d", "c", "b", "a"],
        "e is being played"
    );
    assert_eq!(
        find(Sought {
            before: Some("c".into()),
            ..any()
        })
        .await,
        ["b", "a"]
    );
    assert_eq!(
        find(Sought {
            before: Some("t".into()),
            ..any()
        })
        .await,
        ["d", "c", "b", "a"]
    );
    assert_eq!(
        find(Sought {
            before: Some("none".into()),
            ..any()
        })
        .await,
        [""; 0]
    );
    assert_eq!(
        find(Sought {
            kind: Some("tower".into()),
            ..any()
        })
        .await,
        ["t"]
    );
    assert_eq!(
        find(Sought {
            format: Some("modern".into()),
            ..any()
        })
        .await,
        ["b"]
    );
    assert_eq!(
        find(Sought {
            player: Some(id(ADA)),
            ..any()
        })
        .await,
        ["t", "b", "a"]
    );
    assert_eq!(
        find(Sought {
            day: Some("2027-01-14".into()),
            ..any()
        })
        .await,
        ["d", "c", "b", "a"]
    );
    let called = |text: &str| Sought {
        named: Some(players::Sought::parse(text)),
        ..any()
    };
    assert_eq!(
        find(called("AD")).await,
        ["t", "b", "a"],
        "a part of a name"
    );
    assert_eq!(find(called("ben")).await, ["d", "a"]);
    assert_eq!(find(called("%")).await, [""; 0], "a letter like any other");
    assert_eq!(
        find(Sought {
            kind: Some("room".into()),
            player: Some(id(BEN)),
            ..any()
        })
        .await,
        ["a"]
    );
    sandbox.close().await;
}

#[tokio::test]
async fn a_finished_game_says_how_it_ended_and_who_sat_there() {
    let sandbox = Sandbox::open("administration_ends").await;
    let db = &sandbox.db;
    six_games(db).await;
    let any = Sought::default;
    let games = finished(db, &any(), &[], 2).await.expect("games");
    let ids: Vec<_> = games.iter().map(|game| &*game.id).collect();
    assert_eq!(ids, ["t", "e"], "two of them, and e is over now");
    let all = finished(db, &any(), &[], 10).await.expect("games");
    let ends: Vec<_> = all.iter().map(|game| (&*game.id, &*game.end)).collect();
    assert_eq!(
        ends,
        [
            ("t", "won"),
            ("e", "cut_off"),
            ("d", "cut_off"),
            ("c", "closed"),
            ("b", "given_up"),
            ("a", "won")
        ]
    );
    let first = all.last().expect("a");
    assert_eq!((first.length_secs, first.turns), (Some(1800), Some(9)));
    assert_eq!(first.started_at, "2027-01-14T10:00:00Z");
    assert_eq!(first.chairs[0].name.as_deref(), Some("ada"));
    assert!(first.chairs[0].won && !first.chairs[1].won);
    let decks = first
        .chairs
        .iter()
        .map(|chair| (chair.colours.as_deref(), chair.commander));
    assert_eq!(
        decks.collect::<Vec<_>>(),
        [(Some("WG"), Some(7)), (Some("U"), None)]
    );
    // Which model or level it was is said once its record is added up.
    assert_eq!(all[4].chairs[1].mind, None);
    run(
        db,
        "INSERT INTO game_tally (game_id) VALUES ('b'); \
         INSERT INTO game_tally_seat (game_id, seat, who, name, cards, answers, stood_in, \
             clocks, lost, back, sat_down, away) \
         VALUES ('b', 0, 'person', NULL, 60, 0, 0, 0, 0, 0, 0, false), \
             ('b', 1, 'house', 'expert', 60, 0, 0, 0, 0, 0, 0, false)",
    )
    .await;
    let again = finished(db, &any(), &[], 10).await.expect("games");
    let minds = again[4].chairs.iter().map(|chair| chair.mind.as_deref());
    assert_eq!(minds.collect::<Vec<_>>(), [None, Some("expert")]);
    let tower = &all[0];
    assert_eq!(tower.chairs.len(), 2);
    assert!(tower.chairs[1].won && tower.chairs[1].account.is_none());

    // Who is gone leaves a chair without a name, and no game with them.
    Account::delete_by_id(id(ADA)).exec(db).await.expect("gone");
    let all = finished(db, &any(), &[], 10).await.expect("games");
    assert_eq!((all.len(), &all[0].chairs[0].name), (6, &None));
    sandbox.close().await;
}

#[tokio::test]
async fn an_accounts_decks_are_told_with_their_cards() {
    let sandbox = Sandbox::open("administration_decks").await;
    let db = &sandbox.db;
    account(db, ADA, "ada", "2026-10-01T00:00:00Z").await;
    account(db, BEN, "ben", "2026-10-01T00:00:00Z").await;
    for (n, name) in ["Elves", "Burn"].into_iter().enumerate() {
        let deck = baylee_db::entity::deck::ActiveModel {
            id: sea_orm::ActiveValue::Set(Uuid::from_u128(n as u128 + 1)),
            account_id: sea_orm::ActiveValue::Set(Some(id(ADA))),
            name: sea_orm::ActiveValue::Set(name.into()),
            format: sea_orm::ActiveValue::Set("modern".into()),
            cards: sea_orm::ActiveValue::Set(vec!["60 Forest".into()]),
            sideboard: sea_orm::ActiveValue::Set(vec!["1 Shock".into()]),
            updated_at: sea_orm::ActiveValue::Set(time::OffsetDateTime::UNIX_EPOCH),
            ..Default::default()
        };
        baylee_db::entity::deck::Entity::insert(deck)
            .exec(db)
            .await
            .expect("a deck");
    }
    run(
        db,
        "UPDATE deck SET updated_at = '2027-01-14T00:00:00Z' WHERE name = 'Elves'; \
         UPDATE deck SET updated_at = '2027-01-13T00:00:00Z' WHERE name = 'Burn'",
    )
    .await;
    let kept = decks::of(db, id(ADA)).await.expect("decks");
    let names: Vec<_> = kept.iter().map(|deck| &*deck.name).collect();
    assert_eq!(names, ["Elves", "Burn"], "the one saved last first");
    assert_eq!(kept[0].updated_at, "2027-01-14T00:00:00Z");
    assert_eq!(
        (&kept[0].cards[0], &kept[0].sideboard[0]),
        (&"60 Forest".to_owned(), &"1 Shock".to_owned())
    );
    assert!(decks::of(db, id(BEN)).await.expect("decks").is_empty());
    sandbox.close().await;
}

/// The decks of a game are read from a record that is whole: one that still grows
/// is of a game somebody may be playing.
#[tokio::test]
async fn a_game_s_decks_are_on_record_once_its_record_is_whole() {
    let sandbox = Sandbox::open("administration_recorded").await;
    let db = &sandbox.db;
    account(db, ADA, "ada", "2026-10-01T00:00:00Z").await;
    let ada = format!("'{ADA}', 'person', 'WG', NULL");
    let begun = "'room', NULL, '2027-01-15T07:00:00Z', NULL, NULL, NULL, NULL";
    game(db, "g", begun, &[&ada, "NULL, 'house', NULL, NULL"]).await;
    let told = async || decks::recorded(db, "g").await.expect("asked");
    run(
        db,
        "UPDATE game_record SET complete = false WHERE game_id = 'g'",
    )
    .await;
    assert_eq!(told().await, None);
    run(
        db,
        "UPDATE game_record SET complete = true WHERE game_id = 'g'",
    )
    .await;
    let recorded = told().await.expect("whole");
    assert_eq!((recorded.bytes, recorded.sat), (0, vec![id(ADA)]));
    assert_eq!(decks::recorded(db, "none").await.expect("asked"), None);
    sandbox.close().await;
}

/// A record says when its game ended and only then who won
/// (`baylee_db::manage`, `settled`): what is asked between the two statements
/// waits for the second, and adds nothing up from half an end.
#[tokio::test]
async fn a_game_is_over_once_it_is_on_record_who_won() {
    let sandbox = Sandbox::open("administration_settles").await;
    let db = &sandbox.db;
    account(db, ADA, "ada", "2026-10-01T00:00:00Z").await;
    let ada = format!("'{ADA}', 'person', 'WG', NULL");
    let begun = "'room', NULL, '2027-01-15T07:00:00Z', NULL, NULL, NULL, NULL";
    game(db, "g", begun, &[&ada, "NULL, 'house', NULL, NULL"]).await;
    let unsettled = ["g".to_owned()];
    let told = async |unsettled: &[String]| {
        let games = finished(db, &Sought::default(), unsettled, 10).await;
        let next = tallies::next(db, now(), unsettled).await.expect("asked");
        let waiting = tallies::waiting(db, now(), unsettled).await;
        let sums = statistics::of(db, now(), 7, unsettled, 1)
            .await
            .expect("sums");
        let [modes, _] = modes::of(db, now(), 7, unsettled).await.expect("modes");
        (
            games
                .expect("games")
                .pop()
                .map(|game| (game.end, game.chairs[1].won)),
            next.map(|game| (game.decided, game.winners)),
            waiting.expect("counted"),
            sums.ends.into_iter().map(|sum| sum.what).next(),
            (modes[0].lost, modes[0].void),
        )
    };
    let nothing = (None, None, 0, None, (0, 0));
    assert_eq!(told(&unsettled).await, nothing, "it is being played");
    records::append(db, "g", 0, vec![1], true)
        .await
        .expect("the last piece");
    assert_eq!(told(&unsettled).await, nothing, "nothing says who won yet");
    records::finish(db, "g", &[1], Some(3), "Conceded")
        .await
        .expect("its end");
    let given_up = "given_up".to_owned();
    assert_eq!(
        told(&unsettled).await,
        (
            Some((given_up.clone(), true)),
            Some((true, vec![1])),
            1,
            Some(given_up),
            (1, 0)
        )
    );

    // Where the gateway stopped between the two, no second one comes.
    run(
        db,
        "UPDATE game_record SET winners = NULL, end_reason = NULL",
    )
    .await;
    let other = "other".to_owned();
    assert_eq!(
        told(&[]).await,
        (
            Some((other.clone(), false)),
            Some((false, Vec::new())),
            1,
            Some(other),
            (0, 1)
        )
    );
    sandbox.close().await;
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // one store, and every sum over it
async fn a_period_is_counted_and_names_nothing_a_few_had() {
    let sandbox = Sandbox::open("administration_counts").await;
    let db = &sandbox.db;
    account(db, ADA, "ada", "2026-10-01T00:00:00Z").await;
    account(db, BEN, "ben", "2026-10-01T00:00:00Z").await;
    let ada = format!("'{ADA}', 'person', 'WG', 7");
    let ben = format!("'{BEN}', 'person', 'U', 9");
    let (house, model) = ("NULL, 'house', 'B', 7", "NULL, 'model', 'B', 7");
    // Today, five with one commander, and four with another.
    for n in 0..5 {
        let times = format!("'2027-01-15T0{n}:00:00Z', '2027-01-15T0{n}:1{n}:00Z'");
        let rest = format!(
            "'room', 'commander', {times}, {}, '{{0}}', 'LastPlayerStanding'",
            n + 1
        );
        let other = if n == 4 { house } else { &ben };
        game(db, &format!("today-{n}"), &rest, &[&ada, other]).await;
    }
    let rest = |day: &str, end: &str| format!("'ranked', 'standard', '{day}T23:59:59Z', {end}");
    // The first day of seven, and the day before it.
    let drawn = "'2027-01-10T00:59:59Z', 2, '{}', 'Draw'";
    game(db, "first", &rest("2027-01-09", drawn), &[&ben, model]).await;
    game(db, "older", &rest("2027-01-08", drawn), &[&ben, model]).await;
    let none = "NULL, NULL, NULL, NULL";
    game(db, "cut", &rest("2027-01-12", none), &[house, model]).await;
    game(db, "runs", &rest("2027-01-14", none), &[&ada, house]).await;

    let running = ["runs".to_owned()];
    let told = statistics::of(db, now(), 7, &running, 1)
        .await
        .expect("counted");
    assert_eq!(
        told.first.map(|day| day.to_string()).as_deref(),
        Some("2027-01-09")
    );
    assert!(told.kinds_since.is_some());
    let counted = |day, what: Option<&str>, n| Counted {
        day,
        what: what.map(str::to_owned),
        n,
    };
    assert_eq!(
        told.kinds,
        [
            counted(0, Some("ranked"), 1),
            counted(3, Some("ranked"), 1),
            counted(5, Some("ranked"), 1),
            counted(6, Some("room"), 5),
        ]
    );
    assert_eq!(told.formats.iter().map(|of| of.n).sum::<i64>(), 8);
    assert_eq!(
        told.players,
        [
            counted(0, None, 1),
            counted(5, None, 1),
            counted(6, None, 2)
        ]
    );
    let all = &told.lengths[0];
    assert_eq!((all.kind.as_deref(), all.games), (None, 6));
    let room = told
        .lengths
        .iter()
        .find(|of| of.kind.as_deref() == Some("room"));
    let room = room.expect("rooms were played");
    assert_eq!((room.median_secs, room.p90_secs), (Some(720), Some(840)));
    assert_eq!((room.median_turns, room.p90_turns), (Some(3), Some(5)));
    let sums = |of: &[Sum]| {
        of.iter()
            .map(|sum| (sum.what.clone(), sum.n))
            .collect::<Vec<_>>()
    };
    let sum = |what: &str, n| (what.to_owned(), n);
    assert_eq!(
        sums(&told.ends),
        [sum("cut_off", 1), sum("drawn", 1), sum("won", 5)]
    );
    assert_eq!(
        sums(&told.against),
        [
            sum("house", 1),
            sum("models", 1),
            sum("nobody", 1),
            sum("people", 4)
        ]
    );
    // Ada's six decks, the running game's among them, and Ben's five.
    assert_eq!(
        told.commanders,
        [CardSum { card: 7, n: 6 }, CardSum { card: 9, n: 5 }]
    );
    assert_eq!(sums(&told.colours), [sum("WG", 6), sum("U", 5)]);
    assert_eq!(told.accounts, 2, "whoever played on three days is one");
    let before = &told.before;
    assert_eq!(sums(&before.kinds), [sum("ranked", 1)]);
    assert_eq!(sums(&before.ends), [sum("drawn", 1)]);
    assert_eq!(sums(&before.against), [sum("models", 1)]);
    assert_eq!((before.accounts, before.lengths[0].games), (1, 1));
    Account::delete_by_id(id(BEN)).exec(db).await.expect("gone");
    run(db, "DELETE FROM game_record WHERE game_id = 'first'").await;
    let told = statistics::of(db, now(), 7, &running, 1)
        .await
        .expect("counted");
    assert_eq!(
        told.commanders,
        [CardSum { card: 7, n: 6 }, CardSum { card: 9, n: 4 }]
    );
    // Where an administrator reads no deck, what a few decks had is left out.
    let few = statistics::of(db, now(), 7, &running, 5)
        .await
        .expect("counted");
    assert_eq!(few.commanders, [CardSum { card: 7, n: 5 }]);
    assert_eq!(sums(&few.colours), [sum("WG", 5)]);
    assert!(few.colours.iter().all(|of| of.n >= 5), "{:?}", few.colours);
    assert!(told.colours.iter().any(|of| of.n < 5), "{:?}", told.colours);
    let year = statistics::of(db, now(), 365, &[], 1)
        .await
        .expect("counted");
    assert_eq!(year.kinds.iter().map(|of| of.n).sum::<i64>(), 8);
    sandbox.close().await;
}

#[tokio::test]
async fn accounts_are_found_by_name_and_tag_and_keep_their_bans() {
    let sandbox = Sandbox::open("administration_players").await;
    let db = &sandbox.db;
    account(db, ADA, "Ada Lovelace", "2026-10-01T00:00:00Z").await;
    account(db, BEN, "ben_100%", "2026-10-02T00:00:00Z").await;
    let find = async |text: &str| -> Vec<Uuid> {
        let (rows, total) = players::search(db, &Named::parse(text), now(), 0)
            .await
            .expect("searched");
        assert_eq!(i64::try_from(rows.len()), Ok(total));
        rows.into_iter().map(|row| row.id).collect()
    };
    players::are_here(db, vec![id(ADA)], now())
        .await
        .expect("here");
    assert_eq!(
        find("").await,
        [id(ADA), id(BEN)],
        "who was here last is first"
    );
    assert_eq!(find("LOVE").await, [id(ADA)]);
    assert_eq!(find("0%").await, [id(BEN)], "a sign is a sign");
    assert_eq!(find("_").await, [id(BEN)]);
    assert_eq!(
        find("example.org").await,
        Vec::<Uuid>::new(),
        "no address is searched"
    );
    let (ada, _) = players::one(db, id(ADA), now())
        .await
        .expect("asked")
        .expect("ada");
    assert_eq!(ada.last_here.as_deref(), Some("2027-01-15"));
    let tag = format!("ada#{:04x}", ada.tag);
    assert_eq!(find(&tag).await, [id(ADA)]);
    assert_eq!(find(&format!("#{:04x}", ada.tag)).await, [id(ADA)]);
    let (rows, total) = players::search(db, &Named::default(), now(), 1)
        .await
        .expect("page");
    assert_eq!((rows.len(), total), (1, 2));

    let hour = Duration::hours(1);
    let ends = Some(now() + hour);
    players::banned(db, id(BEN), "Spam", now(), ends, "ops")
        .await
        .expect("banned");
    players::banned(db, id(BEN), "Again", now() + hour / 2, None, "it")
        .await
        .expect("banned");
    players::lifted(db, id(BEN), now() + hour, "ops")
        .await
        .expect("lifted");
    let (_, bans) = players::one(db, id(BEN), now())
        .await
        .expect("asked")
        .expect("ben");
    let told: Vec<_> = bans
        .iter()
        .map(|ban| {
            (
                &*ban.reason,
                ban.lifted_at.as_deref(),
                ban.lifted_by.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        told,
        [
            ("Again", Some("2027-01-15T09:00:00Z"), Some("ops")),
            ("Spam", Some("2027-01-15T08:30:00Z"), Some("it")),
        ]
    );
    // One that ran out by itself was not lifted.
    let later = now() + Duration::minutes(5);
    players::banned(db, id(BEN), "Third", later, ends, "ops")
        .await
        .expect("banned");
    players::lifted(db, id(BEN), now() + hour * 2, "ops")
        .await
        .expect("nothing to lift");
    let (_, bans) = players::one(db, id(BEN), now())
        .await
        .expect("asked")
        .expect("ben");
    let third = bans
        .iter()
        .find(|ban| ban.reason == "Third")
        .expect("the third");
    assert_eq!(third.lifted_at, None);
    sandbox.close().await;
}

#[tokio::test]
async fn announcements_are_bounded_and_hold_until_they_end() {
    let sandbox = Sandbox::open("administration_notices").await;
    let db = &sandbox.db;
    let new = |said: &str, hours: i64| NewAnnouncement {
        weight: "note",
        said: said.to_owned(),
        starts_at: None,
        until: now() + Duration::hours(hours),
        by: "ops".into(),
    };
    let first = notices::make(db, &new("first", 1), now())
        .await
        .expect("made");
    let first = first.expect("there is room");
    for n in 1..notices::MOST {
        let made = notices::make(db, &new(&n.to_string(), 2), now())
            .await
            .expect("made");
        assert!(made.is_some(), "{n}");
    }
    let full = notices::make(db, &new("one more", 2), now())
        .await
        .expect("asked");
    assert_eq!(full, None);
    assert!(notices::end(db, first, "ops", now()).await.expect("ended"));
    assert!(!notices::end(db, first, "ops", now()).await.expect("once"));
    let made = notices::make(db, &new("one more", 2), now())
        .await
        .expect("made");
    assert!(made.is_some());
    let holding = async |at| notices::holding(db, at).await.expect("read").len();
    assert_eq!(
        holding(now()).await,
        usize::try_from(notices::MOST).unwrap()
    );
    assert_eq!(holding(now() + Duration::hours(2)).await, 0);
    let all = notices::newest(db).await.expect("read");
    assert_eq!(all.len(), usize::try_from(notices::MOST).unwrap() + 1);
    let long = notices::make(db, &new(&"x".repeat(301), 2), now() + Duration::hours(3)).await;
    assert!(long.is_err(), "the table bounds it too");
    sandbox.close().await;
}

#[tokio::test]
async fn a_record_is_opened_whatever_a_deck_calls_its_format() {
    let sandbox = Sandbox::open("administration_formats").await;
    let db = &sandbox.db;
    let opening = |format: &str| baylee_db::records::Opening {
        kind: Some("room"),
        format: Some(format.to_owned()),
        ..baylee_db::records::Opening::default()
    };
    for (name, format) in [("long", "x".repeat(41)), ("none", String::new())] {
        baylee_db::records::open_with(db, name, &opening(&format), &[])
            .await
            .expect("opened");
    }
    baylee_db::records::open_with(db, "duel", &opening("duel"), &[])
        .await
        .expect("opened");
    let of = |format: &str| Sought {
        format: Some(format.to_owned()),
        ..Sought::default()
    };
    let found = finished(db, &of("duel"), &[], 10).await.expect("games");
    assert_eq!((found.len(), &*found[0].kind), (1, "room"));
    let all = finished(db, &Sought::default(), &[], 10)
        .await
        .expect("games");
    assert_eq!(all.len(), 3);
    sandbox.close().await;
}
