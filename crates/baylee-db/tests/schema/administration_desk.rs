//! What the larger administration keeps, and the migration it needs.

use super::administration::run;
use super::{Sandbox, an_account, before};
use baylee_db::accounts;
use baylee_db::manage::audit::{self, A_PAGE, Begun, KEPT_DAYS};
use baylee_db::migration::Migrator;
use sea_orm::{ActiveModelTrait as _, ConnectionTrait as _, DbBackend, Statement};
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
             (current_date, 'POST /lobby/games 503', '0.5.5', 3, \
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
             IF to_regclass('audit') IS NOT NULL OR to_regclass('log_line') IS NOT NULL \
                 OR to_regclass('announcement') IS NULL THEN RAISE 'not alone'; END IF; \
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
    assert_eq!(audit::page(db, None).await.expect("a page").len(), 1);

    let set = order("limit.set", Some("tables"), Some("40"));
    let line = audit::begin(db, &set).await.expect("written");
    let page = audit::page(db, None).await.expect("a page");
    let [one] = &page[..] else {
        panic!("the old line went with the new one: {page:?}");
    };
    assert_eq!((one.id, one.done), (line, None), "nobody said how it ended");
    assert_eq!(
        (&*one.action, one.object.as_deref(), one.value.as_deref()),
        ("limit.set", Some("tables"), Some("40"))
    );
    audit::end(db, line, false).await.expect("written");
    let again = audit::begin(db, &order("maintenance.end", None, None))
        .await
        .expect("written");
    audit::end(db, again, true).await.expect("written");
    let page = audit::page(db, None).await.expect("a page");
    let ends: Vec<Option<bool>> = page.iter().map(|line| line.done).collect();
    assert_eq!(ends, [Some(true), Some(false)], "the newest first");
    let older = audit::page(db, Some(again)).await.expect("a page");
    assert_eq!(older.len(), 1);
    assert_eq!(older[0].id, line);

    for _ in 0..A_PAGE {
        audit::begin(db, &set).await.expect("written");
    }
    let page = audit::page(db, None).await.expect("a page");
    assert_eq!(page.len(), usize::try_from(A_PAGE).expect("a page"));
    let long = "x".repeat(141);
    assert!(
        audit::begin(db, &order("limit.set", Some(&long), None))
            .await
            .is_err()
    );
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
        audit::end(db, line, false).await.expect("written");
    }

    let page = audit::page(db, None).await.expect("a page");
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
