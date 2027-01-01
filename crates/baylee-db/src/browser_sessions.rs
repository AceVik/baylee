//! The browser client's sign-ins (migration 000042,
//! `docs/history/2026-12-30-proposals/browser-sign-in.md` §"The
//! session").
//!
//! The page holds a cookie of two halves, an id and a secret; this table holds
//! their digests. The secret changes each time it is used ([`turn`]), so a
//! copy of a cookie cannot be used beside the original for long: one of the
//! two soon holds a secret that was already replaced, and has to sign in
//! again. If that is the player, the new sign-in takes this row's place and
//! ends the copy's session with it, and so does signing out ([`end`]), which
//! asks for the id alone.

use sea_orm::{
    ConnectionTrait, DatabaseConnection, DbBackend, DbErr, QueryResult, Statement, TransactionTrait,
};

/// A SHA-256 digest of one half of the cookie.
pub type Digest = [u8; 32];

/// Retire the browser cookie with the player's other gateway sessions.
///
/// # Errors
/// When the database refuses the deletion.
pub async fn end_account(db: &impl ConnectionTrait, account: uuid::Uuid) -> Result<(), DbErr> {
    db.execute_raw(Statement::from_sql_and_values(
        DbBackend::Postgres,
        "DELETE FROM browser_session WHERE account_id = $1",
        [account.into()],
    ))
    .await
    .map(drop)
}

/// What a cookie turned out to be.
#[derive(Debug, PartialEq, Eq)]
pub enum Turned {
    /// Not one this gateway holds: never made here, run out or signed out.
    Unknown,
    /// The secret was replaced, and its replacement was used: a copy, or a
    /// browser that lost its last minutes. This holder signs in again; the
    /// session goes on for the one that holds the current secret.
    Stale,
    /// Good; the next secret is stored and belongs in the answer.
    Good {
        /// How often the secret has changed, which names the next one.
        turns: i64,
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
             previous = NULL, turns = 0, turned_at = clock_timestamp(),
             sid = EXCLUDED.sid, ends_at = EXCLUDED.ends_at",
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

/// How long two who bring one secret count as one browser asking twice.
const TOGETHER_SECS: i32 = 10;

/// Takes the cookie `id` with `secret` and puts the next secret in its place,
/// which is the one whose digest `next` gives for the number of turns.
///
/// The secret before the current one is taken as well, as often as it comes:
/// the answer that brought the current one may have been lost on the way, and
/// the next one too. Brought again within [`TOGETHER_SECS`] it is a page that
/// asked twice, or one that was left while it asked, and the answers may
/// arrive in either order: both then carry the same secret. That holds while
/// `unheard` says of the session that nobody used what the first answer
/// brought. After that, or later, a new one is made, and whoever took the one
/// between holds nothing.
///
/// # Errors
/// Storage failure; the stored secret is then unchanged.
pub async fn turn(
    db: &DatabaseConnection,
    id: &Digest,
    secret: &Digest,
    next: impl Fn(i64) -> Digest + Send + Sync,
    unheard: impl Fn(&str) -> bool + Send + Sync,
) -> Result<Turned, DbErr> {
    let tx = db.begin().await?;
    let row = tx
        .query_one_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT secret = $2 AS current, coalesce(previous = $2, false) AS previous,
                    secret, turns,
                    turned_at > clock_timestamp() - make_interval(secs => $3) AS just_now,
                    sid, account_id::text AS account,
                    floor(extract(epoch FROM ends_at))::bigint AS ends_at
             FROM browser_session WHERE id = $1 AND ends_at > clock_timestamp()
             FOR UPDATE",
            [
                id.to_vec().into(),
                secret.to_vec().into(),
                f64::from(TOGETHER_SECS).into(),
            ],
        ))
        .await?;
    let Some(row) = row else {
        return Ok(Turned::Unknown);
    };
    if !known(&row)? {
        return Ok(Turned::Stale);
    }
    let sid: String = row.try_get("", "sid")?;
    let mut turns: i64 = row.try_get("", "turns")?;
    let again = row.try_get("", "previous")?
        && row.try_get("", "just_now")?
        && row.try_get::<Vec<u8>>("", "secret")? == next(turns)
        && unheard(&sid);
    if !again {
        turns += 1;
        tx.execute_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "UPDATE browser_session
             SET previous = $2, secret = $3, turns = $4, turned_at = clock_timestamp()
             WHERE id = $1",
            [
                id.to_vec().into(),
                secret.to_vec().into(),
                next(turns).to_vec().into(),
                turns.into(),
            ],
        ))
        .await?;
    }
    let account = row.try_get("", "account")?;
    let ends_at = row.try_get("", "ends_at")?;
    tx.commit().await?;
    Ok(Turned::Good {
        turns,
        sid,
        account,
        ends_at,
    })
}

/// Whether the cookie `id` still stands for a session: a sign-out may have come
/// while its holder waited for an answer.
///
/// # Errors
/// Storage failure.
pub async fn stands(db: &impl ConnectionTrait, id: &Digest) -> Result<bool, DbErr> {
    Ok(db
        .query_one_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT 1 AS one FROM browser_session WHERE id = $1",
            [id.to_vec().into()],
        ))
        .await?
        .is_some())
}

fn known(row: &QueryResult) -> Result<bool, DbErr> {
    Ok(row.try_get::<bool>("", "current")? || row.try_get::<bool>("", "previous")?)
}

/// Takes the cookie `id` away for good, whatever secret came with it, and
/// answers the session it stood for; none when it was not one of ours.
///
/// The id is as secret as the rest of the cookie and never changes. A player
/// whose cookie was copied and turned by the copy's holder has an old secret,
/// and signing out is how they put an end to that.
///
/// # Errors
/// Storage failure.
pub async fn end(db: &impl ConnectionTrait, id: &Digest) -> Result<Option<String>, DbErr> {
    db.query_one_raw(Statement::from_sql_and_values(
        DbBackend::Postgres,
        "DELETE FROM browser_session WHERE id = $1 RETURNING sid",
        [id.to_vec().into()],
    ))
    .await?
    .map(|row| row.try_get("", "sid"))
    .transpose()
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
