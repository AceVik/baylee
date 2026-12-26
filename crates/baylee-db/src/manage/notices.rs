//! What the administration told everybody on this gateway.

use sea_orm::{ConnectionTrait, DbErr, FromQueryResult, Statement};
use time::OffsetDateTime;
use uuid::Uuid;

/// The most announcements that hold at once.
pub const MOST: i64 = 10;
/// The most a list shows.
const LISTED: i64 = 50;

/// An announcement about to be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewAnnouncement {
    /// `note`, `warning` or `maintenance`.
    pub weight: &'static str,
    /// The text.
    pub said: String,
    /// When what it speaks of begins; a maintenance has it and nothing else.
    pub starts_at: Option<OffsetDateTime>,
    /// Until when it is shown.
    pub until: OffsetDateTime,
    /// Who makes it, as the audit names them.
    pub by: String,
}

/// An announcement.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Announcement {
    /// Its id.
    pub id: Uuid,
    /// How grave it is.
    pub weight: String,
    /// The text.
    pub said: String,
    /// When what it speaks of begins.
    pub starts_at: Option<OffsetDateTime>,
    /// Until when it is shown.
    pub until: OffsetDateTime,
    /// When it was made.
    pub created_at: OffsetDateTime,
    /// By whom.
    pub created_by: String,
    /// When it was taken back.
    pub ended_at: Option<OffsetDateTime>,
    /// By whom.
    pub ended_by: Option<String>,
}

impl Announcement {
    /// Whether it is shown at `now`.
    #[must_use]
    pub fn holds(&self, now: OffsetDateTime) -> bool {
        self.ended_at.is_none() && self.until > now
    }
}

const COLUMNS: &str =
    "id, weight, said, starts_at, until, created_at, created_by, ended_at, ended_by";

/// Makes an announcement; `None` while [`MOST`] hold already.
///
/// # Errors
///
/// When the insert fails: a text over the table's bound, a maintenance without
/// its beginning.
pub async fn make(
    db: &impl ConnectionTrait,
    new: &NewAnnouncement,
    now: OffsetDateTime,
) -> Result<Option<Uuid>, DbErr> {
    db.query_one_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        format!(
            "INSERT INTO announcement (weight, said, starts_at, until, created_at, created_by) \
             SELECT $1, $2, $3, $4, $5, $6 WHERE (SELECT count(*) FROM announcement \
                 WHERE ended_at IS NULL AND until > $5) < {MOST} RETURNING id"
        ),
        [
            new.weight.into(),
            new.said.clone().into(),
            new.starts_at.into(),
            new.until.into(),
            now.into(),
            new.by.clone().into(),
        ],
    ))
    .await?
    .map(|row| row.try_get("", "id"))
    .transpose()
}

/// Takes the announcement `id` back. `false` for none that holds.
///
/// # Errors
///
/// When the update fails.
pub async fn end(
    db: &impl ConnectionTrait,
    id: Uuid,
    by: &str,
    now: OffsetDateTime,
) -> Result<bool, DbErr> {
    let done = db
        .execute_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            "UPDATE announcement SET ended_at = $2, ended_by = $3 \
             WHERE id = $1 AND ended_at IS NULL AND until > $2",
            [id.into(), now.into(), by.into()],
        ))
        .await?;
    Ok(done.rows_affected() == 1)
}

/// The newest announcements, whether they hold or are over.
///
/// # Errors
///
/// When the query fails.
pub async fn newest(db: &impl ConnectionTrait) -> Result<Vec<Announcement>, DbErr> {
    Announcement::find_by_statement(Statement::from_string(
        db.get_database_backend(),
        format!(
            "SELECT {COLUMNS} FROM announcement ORDER BY created_at DESC, id DESC LIMIT {LISTED}"
        ),
    ))
    .all(db)
    .await
}

/// Those that hold at `now`, the newest first.
///
/// # Errors
///
/// When the query fails.
pub async fn holding(
    db: &impl ConnectionTrait,
    now: OffsetDateTime,
) -> Result<Vec<Announcement>, DbErr> {
    Announcement::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        format!(
            "SELECT {COLUMNS} FROM announcement WHERE ended_at IS NULL AND until > $1 \
             ORDER BY created_at DESC, id DESC LIMIT {MOST}"
        ),
        [now.into()],
    ))
    .all(db)
    .await
}
