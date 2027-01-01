//! What the larger administration keeps, and the migration it needs.

use super::administration::run;
use super::{Sandbox, an_account, before};
use baylee_db::accounts;
use baylee_db::manage::audit::{self, A_PAGE, Begun, KEPT_DAYS};
use baylee_db::manage::faults::{self, Counted};
use baylee_db::manage::{log, machine};
use baylee_db::migration::Migrator;
use sea_orm::{
    ActiveModelTrait as _, ConnectionTrait as _, DbBackend, Statement, TransactionTrait as _,
};
use sea_orm_migration::MigratorTrait as _;
use uuid::Uuid;

const THIS: &str = "m20261229_000048_administration_desk";

fn order<'a>(action: &'a str, object: Option<&'a str>, value: Option<&'a str>) -> Begun<'a> {
    Begun {
        admin: "019b0000-0000-7000-8000-00000000000a",
        door: "client",
        action,
        object,
        value,
    }
}

/// New tables only: the release before reads its database as it did, and the
/// step back takes them and nothing else.
#[tokio::test]
async fn the_desk_s_tables_come_and_go_alone() {
    let sandbox = Sandbox::open_at("administration_desk", Some(before(THIS) + 1)).await;
    let db = &sandbox.db;
    run(
        db,
        "INSERT INTO setting (key, value, changed_by) VALUES ('limit.tables', '40', 'ops')",
    )
    .await;
    run(
        db,
        "INSERT INTO machine_quarter (what, at, value) VALUES ('cpu', now(), 0.25)",
    )
    .await;
    run(
        db,
        "INSERT INTO fault_day (day, what, build, times, hours, first_at, last_at) VALUES \
             (current_date, 'POST /lobby/games 503', '0.6.0', 3, \
              array_fill(0, ARRAY[24]), now(), now())",
    )
    .await;
    run(
        db,
        "INSERT INTO log_line (at, level, part, said) VALUES (now(), 2, 'gateway', 'late')",
    )
    .await;
    Migrator::down(db, Some(1)).await.expect("a step back");
    run(
        db,
        "DO $gone$ BEGIN \
             IF to_regclass(format('%I.audit',current_schema())) IS NOT NULL \
                 OR to_regclass(format('%I.log_line',current_schema())) IS NOT NULL \
                 OR to_regclass(format('%I.announcement',current_schema())) IS NULL \
                 THEN RAISE 'not alone'; END IF; \
         END $gone$",
    )
    .await;
    Migrator::up(db, Some(1)).await.expect("and forward again");
    sandbox.close().await;
}

#[tokio::test]
async fn an_order_is_written_before_it_is_carried_out_and_kept_for_a_year() {
    let sandbox = Sandbox::open("audit").await;
    let db = &sandbox.db;
    run(
        db,
        &format!(
            "INSERT INTO audit (id, at, admin, door, action) VALUES \
                 ('019b0000-0000-7000-8000-000000000001', now() - interval '{} days', \
                  'ops', 'console', 'card.block')",
            KEPT_DAYS + 1
        ),
    )
    .await;
    assert_eq!(audit::page(db, None).await.expect("a page").0.len(), 1);

    let set = order("limit.set", Some("tables"), Some("40"));
    let line = audit::begin(db, &set).await.expect("written");
    let (page, _) = audit::page(db, None).await.expect("a page");
    let [one] = &page[..] else {
        panic!("the old line went with the new one: {page:?}");
    };
    assert_eq!((one.id, one.done), (line, None), "nobody said how it ended");
    assert_eq!(
        (&*one.action, one.object.as_deref(), one.value.as_deref()),
        ("limit.set", Some("tables"), Some("40"))
    );
    audit::end(db, line, Some(false)).await.expect("written");
    let again = audit::begin(db, &order("maintenance.end", None, None))
        .await
        .expect("written");
    audit::end(db, again, Some(true)).await.expect("written");
    let (page, _) = audit::page(db, None).await.expect("a page");
    let ends: Vec<Option<bool>> = page.iter().map(|line| line.done).collect();
    assert_eq!(ends, [Some(true), Some(false)], "the newest first");
    let (older, more) = audit::page(db, Some(again)).await.expect("a page");
    assert_eq!((older.len(), more), (1, false));
    assert_eq!(older[0].id, line);

    for _ in 0..A_PAGE {
        audit::begin(db, &set).await.expect("written");
    }
    let (page, more) = audit::page(db, None).await.expect("a page");
    assert_eq!(page.len(), usize::try_from(A_PAGE).expect("a page"));
    assert!(more, "two are older");
    let (rest, more) = audit::page(db, Some(page[page.len() - 1].id))
        .await
        .expect("a page");
    assert_eq!((rest.len(), more), (2, false));
    // An id is said by its name where it is an account or a card's block.
    run(
        db,
        "INSERT INTO account (id, display_name, guest, created_at, tag) VALUES \
             ('019b0000-0000-7000-8000-000000000002', 'Mica', true, now(), 41); \
         INSERT INTO card_block (id, card_index, card_name, reason, created_by) VALUES \
             ('019b0000-0000-7000-8000-000000000003', 7, 'Shock', 'why', 'ops')",
    )
    .await;
    let ids = (1..=3).map(|n| Uuid::from_u128(0x019b_0000_0000_7000_8000_0000_0000_0000 + n));
    let named = audit::named(db, ids.clone().collect())
        .await
        .expect("names");
    let of = |n: usize| ids.clone().nth(n).map(|id| id.to_string());
    let accounts: Vec<_> = named.accounts.into_iter().collect();
    assert_eq!(accounts, [(of(1).expect("an id"), ("Mica".into(), 41))]);
    let blocks: Vec<_> = named.blocks.into_iter().collect();
    assert_eq!(blocks, [(of(2).expect("an id"), (7, "Shock".into()))]);
    let long = "x".repeat(141);
    assert!(
        audit::begin(db, &order("limit.set", Some(&long), None))
            .await
            .is_err()
    );
    sandbox.close().await;
}

/// An order may be given for an account that is gone by then, or that goes while
/// it is carried out, and nobody may ever say how it ended: its line has no id.
#[tokio::test]
async fn an_order_that_comes_too_late_names_nobody() {
    let sandbox = Sandbox::open("audit_late").await;
    let db = &sandbox.db;
    let (gone, table) = (Uuid::now_v7().to_string(), Uuid::now_v7().to_string());
    for of in [
        order("account.ban", Some(&gone), None),
        order("table.remove", Some(&table), Some(&gone)),
    ] {
        let line = audit::begin(db, &of).await.expect("written");
        let named = async || {
            let (page, _) = audit::page(db, None).await.expect("a page");
            assert_eq!((page[0].id, page[0].done), (line, None));
            page[0].object.as_deref() == Some(&gone) || page[0].value.as_deref() == Some(&gone)
        };
        assert!(!named().await, "{of:?}");
        // As the line is where they were still here when it began.
        let was = if of.value.is_some() {
            "value"
        } else {
            "object"
        };
        run(
            db,
            &format!("UPDATE audit SET {was} = '{gone}' WHERE id = '{line}'"),
        )
        .await;
        assert!(named().await);
        audit::end(db, line, None).await.expect("written");
        assert!(!named().await, "{of:?}");
    }
    sandbox.close().await;
}

/// Whoever deletes their data here is no longer named as the one an order was
/// about, nor as who made a setting; what they ordered themselves as an
/// administrator, and every line about somebody else, stays as it is.
#[tokio::test]
async fn a_deleted_account_leaves_the_audit_and_its_lines_stay() {
    let sandbox = Sandbox::open("audit_departure").await;
    let db = &sandbox.db;
    let leaver = an_account("leaver@example.org")
        .insert(db)
        .await
        .expect("an account")
        .id;
    let other = an_account("other@example.org")
        .insert(db)
        .await
        .expect("an account")
        .id;
    let there = Uuid::now_v7();
    db.execute_raw(Statement::from_sql_and_values(
        DbBackend::Postgres,
        "INSERT INTO central_account_link (account_id, central_id, snapshot_digest, linked_at) \
         VALUES ($1, $2, decode(repeat('00', 32), 'hex'), clock_timestamp())",
        [leaver.into(), there.into()],
    ))
    .await
    .expect("linked");
    let (gone, stays, by) = (leaver.to_string(), other.to_string(), there.to_string());
    let table = Uuid::now_v7().to_string();
    for (admin, action, object, value) in [
        ("ops", "account.ban", &gone, None),
        ("ops", "table.remove", &table, Some(&gone)),
        ("ops", "account.ban", &stays, None),
        ("ops", "table.remove", &table, Some(&stays)),
        (&by, "account.unban", &stays, None),
    ] {
        let line = Begun {
            admin,
            ..order(action, Some(object), value.map(String::as_str))
        };
        audit::begin(db, &line).await.expect("written");
    }
    run(
        db,
        &format!(
            "INSERT INTO setting (key, value, changed_by) VALUES \
                 ('limit.tables', '40', '{by}'), ('limit.guests', '9', 'ops')"
        ),
    )
    .await;

    let went = accounts::delete(db, leaver).await.expect("deleted");
    assert_eq!(went.accounts, [leaver]);
    // An order that comes for them afterwards does not bring the id back, and one
    // for somebody who is here keeps theirs.
    for (action, object, value) in [
        ("account.ban", &gone, None),
        ("table.remove", &table, Some(&gone)),
        ("table.remove", &table, Some(&stays)),
    ] {
        let line = Begun {
            admin: "ops",
            ..order(action, Some(object), value.map(String::as_str))
        };
        let line = audit::begin(db, &line).await.expect("written");
        audit::end(db, line, Some(false)).await.expect("written");
    }

    let (page, _) = audit::page(db, None).await.expect("a page");
    let lines: Vec<_> = page
        .iter()
        .rev()
        .map(|line| {
            (
                &*line.admin,
                &*line.action,
                line.object.as_deref(),
                line.value.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        lines,
        [
            ("ops", "account.ban", None, None),
            ("ops", "table.remove", Some(&*table), None),
            ("ops", "account.ban", Some(&*stays), None),
            ("ops", "table.remove", Some(&*table), Some(&*stays)),
            (&*by, "account.unban", Some(&*stays), None),
            ("ops", "account.ban", None, None),
            ("ops", "table.remove", Some(&*table), None),
            ("ops", "table.remove", Some(&*table), Some(&*stays)),
        ]
    );
    run(
        db,
        "DO $who$ BEGIN \
             IF (SELECT array_agg(coalesce(changed_by, '-') ORDER BY key) FROM setting) \
                 <> ARRAY['ops', '-'] THEN RAISE 'who set it'; END IF; \
         END $who$",
    )
    .await;
    sandbox.close().await;
}

/// A quarter that is kept twice is there once, a longer step is a mean, and what
/// is older than 90 days goes with the next one.
#[tokio::test]
async fn the_machine_s_quarters_are_kept_for_ninety_days() {
    let sandbox = Sandbox::open("machine_quarters").await;
    let db = &sandbox.db;
    let hour = 1_798_761_600_i64;
    let at = |secs: i64| time::OffsetDateTime::from_unix_timestamp(secs).expect("a moment");
    let keep = |secs: i64, cpu: f64| {
        let measured = [("cpu", cpu), ("games", 2.0), ("load", f64::NAN)];
        async move {
            machine::keep(db, at(secs), &measured)
                .await
                .expect("it is kept");
        }
    };
    assert_eq!(machine::kept_since(db).await.expect("asked"), None);
    keep(hour, 0.9).await;
    keep(hour, 0.25).await;
    keep(hour + machine::QUARTER, 0.75).await;
    keep(hour + 4 * machine::QUARTER, 0.5).await;
    let of = |what: &str, at, value| machine::Kept {
        what: what.into(),
        at,
        value,
    };
    let kept = |until, step| async move {
        machine::kept(db, (hour, until), step)
            .await
            .expect("it is read")
    };
    assert_eq!(
        kept(hour + 3600, machine::QUARTER).await,
        [
            of("cpu", hour, 0.25),
            of("games", hour, 2.0),
            of("cpu", hour + 900, 0.75),
            of("games", hour + 900, 2.0),
        ],
        "what is no number is not kept, and the end is not among them"
    );
    let hours: Vec<_> = kept(hour + 7200, 3600)
        .await
        .into_iter()
        .filter(|one| one.what == "cpu")
        .collect();
    assert_eq!(hours, [of("cpu", hour, 0.5), of("cpu", hour + 3600, 0.5)]);
    assert_eq!(
        machine::kept_since(db).await.expect("asked"),
        Some(at(hour))
    );
    let later = hour + i64::from(machine::KEPT_DAYS) * 86_400 + 1;
    keep(later, 0.1).await;
    assert_eq!(
        machine::kept_since(db).await.expect("asked"),
        Some(at(hour + 900))
    );
}

/// The database says of itself sizes, counts and names of tables.
#[tokio::test]
async fn the_database_tells_its_figures_and_its_largest_tables() {
    let sandbox = Sandbox::open("database_figures").await;
    let db = &sandbox.db;
    let figures = machine::figures(db).await.expect("the figures");
    assert!(figures.size > 0 && figures.connections >= 1, "{figures:?}");
    assert!(figures.most > 0 && figures.tables > 40, "{figures:?}");
    assert!(
        figures
            .version
            .starts_with(|sign: char| sign.is_ascii_digit()),
        "{figures:?}"
    );
    let tables = machine::tables(db, 10).await.expect("the tables");
    assert_eq!(tables.len(), 10);
    assert!(tables.is_sorted_by(|a, b| a.size >= b.size), "{tables:?}");
    let names = machine::table_names(db).await.expect("the names");
    assert_eq!(i64::try_from(names.len()).ok(), Some(figures.tables));
    assert!(tables.iter().all(|table| names.contains(&table.name)));
    assert!(names.iter().any(|name| name == "account"));
}

/// What is told of a table is what the server says of it, and one that somebody
/// holds for themselves keeps nobody waiting.
#[tokio::test]
async fn the_figures_are_the_servers_own_and_given_up_after_a_moment() {
    let sandbox = Sandbox::open("database_figures_real").await;
    let db = &sandbox.db;
    run(
        db,
        "ALTER TABLE log_line SET (autovacuum_enabled = off); \
         INSERT INTO log_line (at, level, part, said) \
         SELECT now(), 2, 'a', repeat(md5(n::text), 60) FROM generate_series(1, 3000) n; \
         DELETE FROM log_line WHERE id % 3 = 0; \
         SELECT pg_stat_force_next_flush()",
    )
    .await;
    run(db, "ANALYZE log_line").await;
    let (figures, tables) = machine::database(db, 5).await.expect("the figures");
    assert_eq!(tables[0].name, "log_line", "{tables:?}");
    let of = |sql: &'static str| async move {
        let row = db
            .query_one_raw(Statement::from_string(DbBackend::Postgres, sql))
            .await;
        let row = row.expect("asked").expect("a row");
        row.try_get::<i64>("", "it").expect("a number")
    };
    let size = of("SELECT pg_total_relation_size('log_line') AS it").await;
    assert!(size > 1 << 20, "{size}");
    assert_eq!(tables[0].size, size);
    assert_eq!((tables[0].rows, tables[0].dead), (2000, 1000));
    assert!(tables[0].analysed_at.is_some());
    // Other tests write into other schemas of it meanwhile.
    let whole = of("SELECT pg_database_size(current_database()) AS it").await;
    assert!(
        figures.size.abs_diff(whole) < 256 << 20,
        "{figures:?} {whole}"
    );
    let most = of("SELECT setting::bigint AS it FROM pg_settings WHERE name = 'max_connections'");
    assert_eq!(i64::from(figures.most), most.await);

    let holds = db.begin().await.expect("a transaction");
    run(&holds, "LOCK TABLE log_line IN ACCESS EXCLUSIVE MODE").await;
    let began = std::time::Instant::now();
    assert!(machine::database(db, 5).await.is_err());
    assert!(began.elapsed() < std::time::Duration::from_secs(4));
    holds.rollback().await.expect("let go of");
    machine::database(db, 5).await.expect("the figures");
}

/// A day adds up over builds and hours, whatever came in which order, and a kind
/// is new only once.
#[tokio::test]
async fn what_went_wrong_is_added_up_by_day_and_build() {
    let sandbox = Sandbox::open("faults").await;
    let db = &sandbox.db;
    let now = time::OffsetDateTime::now_utc();
    let hour = now.replace_time(time::Time::from_hms(now.hour(), 0, 0).expect("an hour"));
    let came = |what: &str, ago: i64, times: i32| {
        let at = hour - time::Duration::hours(ago);
        Counted {
            what: what.into(),
            day: at.date(),
            hour: at.hour(),
            times,
            first_at: at + time::Duration::minutes(1),
            last_at: at + time::Duration::minutes(2),
        }
    };
    let resume = "error baylee_gateway::keep a game was not resumed";
    let refused = "POST /lobby/games 503";
    for (build, list) in [
        ("0.5.4", vec![came(resume, 30, 1), came(refused, 3, 2)]),
        ("0.6.0", vec![came(refused, 3, 4), came(refused, 0, 5)]),
    ] {
        faults::add(db, build, &list).await.expect("added");
    }
    let told = |kinds: &[faults::Kind]| -> Vec<(String, i64, usize)> {
        let of = |kind: &faults::Kind| (kind.what.clone(), kind.times, kind.builds.len());
        kinds.iter().map(of).collect()
    };
    let day = faults::since(db, hour - time::Duration::hours(23), 10).await;
    assert_eq!(told(&day.expect("a day")), [(refused.into(), 11, 2)]);
    let long = faults::since(db, hour - time::Duration::hours(40), 10).await;
    let long = long.expect("two days");
    assert_eq!(
        told(&long),
        [(refused.into(), 11, 2), (resume.into(), 1, 1)]
    );
    assert_eq!(long[1].first_at, came(resume, 30, 1).first_at);

    let since = hour - time::Duration::hours(23);
    let steps = faults::steps(db, vec![refused.into()], since, 3_600).await;
    let steps: Vec<(i64, i64)> = steps
        .expect("steps")
        .iter()
        .map(|step| ((step.at - hour.unix_timestamp()) / 3_600, step.times))
        .collect();
    assert_eq!(steps, [(-3, 6), (0, 5)]);

    let new = faults::new_since(db, hour - time::Duration::hours(10), 10).await;
    assert_eq!(told(&new.expect("new ones")), [(refused.into(), 11, 2)]);
}

/// The log's words are looked for as they stand, and a week is all there is.
#[tokio::test]
async fn a_line_of_the_log_is_found_by_its_words_for_a_week() {
    let sandbox = Sandbox::open("log").await;
    let db = &sandbox.db;
    let now = time::OffsetDateTime::now_utc();
    let line = |ago: time::Duration, level: i16, said: &str| log::Line {
        at: now - ago,
        level,
        part: "baylee_gateway::keep".into(),
        said: said.into(),
    };
    let minute = time::Duration::minutes(1);
    let kept = [
        line(time::Duration::days(8), 1, "long ago"),
        line(minute * 3, 1, "100 % of the Disk"),
        line(minute * 2, 2, "100 games, 5_0"),
    ];
    log::keep(db, &kept).await.expect("kept");
    let found = async |level: i16, find: Option<&str>| -> Vec<String> {
        let page = log::page(db, now, (level, find), 10).await.expect("a page");
        page.into_iter().map(|line| line.said).collect()
    };
    assert_eq!(
        found(2, None).await,
        ["100 games, 5_0", "100 % of the Disk"]
    );
    assert_eq!(found(1, None).await, ["100 % of the Disk"]);
    assert_eq!(found(2, Some("0 % O")).await, ["100 % of the Disk"]);
    assert_eq!(found(2, Some("KEEP 100 g")).await, ["100 games, 5_0"]);
    assert_eq!(found(2, Some("5%0")).await, [""; 0]);
    log::keep(db, &[]).await.expect("nothing");
    let old = log::page(db, now - time::Duration::days(7), (2, None), 10).await;
    assert!(old.expect("a page").is_empty());
}

/// A start is a figure of its own and no beginning of what is measured.
#[tokio::test]
async fn a_start_is_kept_with_its_version() {
    let sandbox = Sandbox::open("starts").await;
    let db = &sandbox.db;
    run(
        db,
        "INSERT INTO machine_quarter (what, at, value) VALUES \
             ('start 0.5.4', now() - interval '3 days', 1), \
             ('start 0.6.0', now() - interval '1 day', 1)",
    )
    .await;
    machine::started(db, "0.6.0").await.expect("started");
    assert_eq!(machine::kept_since(db).await.expect("asked"), None);
    let since = time::OffsetDateTime::now_utc() - time::Duration::hours(1);
    let starts = machine::starts(db, since, 5).await.expect("the starts");
    let versions: Vec<&str> = starts.iter().map(|of| of.version.as_str()).collect();
    assert_eq!(
        versions,
        ["0.6.0", "0.6.0"],
        "one since, and the one before"
    );

    run(
        db,
        "INSERT INTO machine_quarter (what, at, value) VALUES \
             ('people', to_timestamp(1800000000), 4), \
             ('people', to_timestamp(1800000900), 9)",
    )
    .await;
    let early = time::OffsetDateTime::from_unix_timestamp(1_800_000_000).expect("a moment");
    let most = machine::highest(db, "people", early).await.expect("asked");
    assert_eq!(most, Some((1_800_000_900, 9.0)));
}
