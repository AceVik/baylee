//! The browser client's sign-ins (migration 000042,
//! `docs/proposals/browser-sign-in.md` §"The session").
//!
//! The page holds a cookie of two halves, an id and a secret; this table holds
//! their digests. The secret changes each time it is used ([`turn`]), so a
//! copy of a cookie cannot be used beside the original for long: one of the
//! two soon holds a secret that was already replaced, and has to sign in
//! again. If that is the player, the new sign-in takes this row's place and
//! ends the copy's session with it.

use sea_orm::{
    ConnectionTrait, DatabaseConnection, DbBackend, DbErr, QueryResult, Statement, TransactionTrait,
};

/// A SHA-256 digest of one half of the cookie.
pub type Digest = [u8; 32];

/// What a cookie turned out to be.
#[derive(Debug, PartialEq, Eq)]
pub enum Turned {
    /// Not one this gateway holds: never made here, run out or signed out.
    Unknown,
    /// The secret was replaced, and its replacement was used: a copy, or a
    /// browser that lost its last minutes. This holder signs in again; the
    /// session goes on for the one that holds the current secret.
    Stale,
    /// Good; the new secret is stored and belongs in the answer.
    Good {
        /// Central's name for the session.
        sid: String,
        /// The account here.
        account: String,
        /// The end no refresh moves, Unix seconds.
        ends_at: i64,
    },
}

/// Stores the sign-in of `account`, in place of any earlier one it had in a
/// browser. `ends_at` is Unix seconds.
///
/// # Errors
/// Storage failure, an account that is gone, or a value the schema refuses.
pub async fn keep(
    db: &impl ConnectionTrait,
    id: &Digest,
    secret: &Digest,
    account: &str,
    sid: &str,
    ends_at: i64,
) -> Result<(), DbErr> {
    db.execute_raw(Statement::from_sql_and_values(
        DbBackend::Postgres,
        "INSERT INTO browser_session (id, secret, account_id, sid, ends_at)
         VALUES ($1, $2, $3::uuid, $4, to_timestamp($5::bigint))
         ON CONFLICT (account_id) DO UPDATE SET id = EXCLUDED.id, secret = EXCLUDED.secret,
             previous = NULL, sid = EXCLUDED.sid, ends_at = EXCLUDED.ends_at",
        [
            id.to_vec().into(),
            secret.to_vec().into(),
            account.into(),
            sid.into(),
            ends_at.into(),
        ],
    ))
    .await?;
    Ok(())
}

/// Takes the cookie `id` with `secret` and puts `next` in the secret's place.
///
/// The secret before the current one is taken as well, as often as it comes:
/// the answer that brought the current one may have been lost on the way, and
/// the next one too.
///
/// # Errors
/// Storage failure; the stored secret is then unchanged.
pub async fn turn(
    db: &DatabaseConnection,
    id: &Digest,
    secret: &Digest,
    next: &Digest,
) -> Result<Turned, DbErr> {
    let tx = db.begin().await?;
    let row = tx
        .query_one_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT secret = $2 AS current, coalesce(previous = $2, false) AS previous,
                    sid, account_id::text AS account,
                    floor(extract(epoch FROM ends_at))::bigint AS ends_at
             FROM browser_session WHERE id = $1 AND ends_at > clock_timestamp()
             FOR UPDATE",
            [id.to_vec().into(), secret.to_vec().into()],
        ))
        .await?;
    let Some(row) = row else {
        return Ok(Turned::Unknown);
    };
    if !known(&row)? {
        return Ok(Turned::Stale);
    }
    tx.execute_raw(Statement::from_sql_and_values(
        DbBackend::Postgres,
        "UPDATE browser_session SET previous = $2, secret = $3 WHERE id = $1",
        [
            id.to_vec().into(),
            secret.to_vec().into(),
            next.to_vec().into(),
        ],
    ))
    .await?;
    let sid = row.try_get("", "sid")?;
    let account = row.try_get("", "account")?;
    let ends_at = row.try_get("", "ends_at")?;
    tx.commit().await?;
    Ok(Turned::Good {
        sid,
        account,
        ends_at,
    })
}

fn known(row: &QueryResult) -> Result<bool, DbErr> {
    Ok(row.try_get::<bool>("", "current")? || row.try_get::<bool>("", "previous")?)
}

/// Takes the cookie `id` with `secret` away for good and answers the session it
/// stood for; none when it was not one of ours.
///
/// # Errors
/// Storage failure.
pub async fn end(
    db: &impl ConnectionTrait,
    id: &Digest,
    secret: &Digest,
) -> Result<Option<String>, DbErr> {
    db.query_one_raw(Statement::from_sql_and_values(
        DbBackend::Postgres,
        "DELETE FROM browser_session WHERE id = $1 AND (secret = $2 OR previous = $2)
         RETURNING sid",
        [id.to_vec().into(), secret.to_vec().into()],
    ))
    .await?
    .map(|row| row.try_get("", "sid"))
    .transpose()
}

/// Forgets the row of the cookie `id`.
///
/// # Errors
/// Storage failure.
pub async fn forget(db: &impl ConnectionTrait, id: &Digest) -> Result<(), DbErr> {
    db.execute_raw(Statement::from_sql_and_values(
        DbBackend::Postgres,
        "DELETE FROM browser_session WHERE id = $1",
        [id.to_vec().into()],
    ))
    .await?;
    Ok(())
}

/// Drops what ran out.
///
/// # Errors
/// Storage failure.
pub async fn sweep(db: &impl ConnectionTrait) -> Result<u64, DbErr> {
    Ok(db
        .execute_raw(Statement::from_string(
            DbBackend::Postgres,
            "DELETE FROM browser_session WHERE ends_at <= clock_timestamp()",
        ))
        .await?
        .rows_affected())
}
