//! Payment samples (`payment_sample`, migration 37): kept as they were
//! sent, and refused when the body is not JSON.
use super::Sandbox;
use baylee_db::payments;
use sea_orm::{ConnectionTrait, Statement};

#[tokio::test]
async fn a_payment_sample_is_kept_as_it_was_sent_and_names_nobody() {
    let sandbox = Sandbox::open("payment_samples").await;
    let db = &sandbox.db;
    assert_eq!(payments::count(db).await.unwrap(), 0);
    payments::keep(db, 1, r#"{"cost":"{1}{G}","paid":[{"source":0}]}"#)
        .await
        .unwrap();
    assert_eq!(payments::count(db).await.unwrap(), 1);
    assert!(
        payments::keep(db, 1, "not json").await.is_err(),
        "the body is JSON or nothing"
    );
    let columns: Vec<String> = db
        .query_all_raw(Statement::from_string(
            db.get_database_backend(),
            format!(
                "SELECT column_name FROM information_schema.columns \
                 WHERE table_schema = '{}' AND table_name = 'payment_sample' \
                 ORDER BY ordinal_position",
                sandbox.schema
            ),
        ))
        .await
        .unwrap()
        .iter()
        .map(|row| row.try_get::<String>("", "column_name").unwrap())
        .collect();
    assert_eq!(
        columns,
        ["id", "format", "body"],
        "no account, game or time beside the sample"
    );
    sandbox.close().await;
}
