//! Payment samples (`docs/protocol.md` §"Payment samples"): the payments
//! players confirmed at the table, as their clients described them, kept to
//! make the client's auto-tap better.
//!
//! The gateway checks a sample's shape and bounds before it gets here
//! (`baylee_protocol::payments::PaymentSample::check`) and writes it as it
//! was sent; nothing here reads inside the body. No column names an
//! account, a game or a time.

use sea_orm::{ConnectionTrait, DbErr, Statement};

/// Keeps one sample: `body` is its JSON at shape `format`.
///
/// # Errors
///
/// When the statement fails, `body` included when it is not JSON.
pub async fn keep(db: &impl ConnectionTrait, format: i16, body: &str) -> Result<(), DbErr> {
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "INSERT INTO payment_sample (format, body) VALUES ($1, $2::jsonb)",
        [format.into(), body.into()],
    ))
    .await?;
    Ok(())
}

/// How many samples are kept.
///
/// # Errors
///
/// When the statement fails.
pub async fn count(db: &impl ConnectionTrait) -> Result<u64, DbErr> {
    let row = db
        .query_one_raw(Statement::from_string(
            db.get_database_backend(),
            "SELECT count(*) AS n FROM payment_sample",
        ))
        .await?
        .ok_or_else(|| DbErr::RecordNotFound("count".into()))?;
    let n: i64 = row.try_get("", "n")?;
    Ok(u64::try_from(n).unwrap_or(0))
}
