//! What the larger administration keeps, and the migration it needs.

use super::administration::run;
use super::{Sandbox, before};
use baylee_db::manage::audit::{self, A_PAGE, Begun, KEPT_DAYS};
use baylee_db::migration::Migrator;
use sea_orm_migration::MigratorTrait as _;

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
