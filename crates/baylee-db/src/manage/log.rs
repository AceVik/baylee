//! The gateway's own warnings and errors, kept for [`KEPT_DAYS`] so that a
//! restart does not take them along. What a line may say is the gateway's to
//! see to (`logring.rs`): no name, no address and nothing that opens a door.

use sea_orm::{ConnectionTrait, DbErr, FromQueryResult, Statement};
use time::OffsetDateTime;

/// How long a line is kept, in days (owner, 29.12.2026).
pub const KEPT_DAYS: i32 = 7;
/// The longest line, in characters.
pub const LONGEST: usize = 2_000;

/// A line.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Line {
    /// When it was written.
    pub at: OffsetDateTime,
    /// How grave: 1 an error, 2 a warning.
    pub level: i16,
    /// Which part of the program said it.
    pub part: String,
    /// What.
    pub said: String,
}

/// Adds `lines`, and lets go of those older than [`KEPT_DAYS`].
///
/// # Errors
///
/// When the write fails: none of them is kept then.
pub async fn keep(db: &impl ConnectionTrait, lines: &[Line]) -> Result<(), DbErr> {
    let column = |of: fn(&Line) -> &str| -> Vec<String> {
        lines.iter().map(|line| of(line).to_owned()).collect()
    };
    let at: Vec<OffsetDateTime> = lines.iter().map(|line| line.at).collect();
    let level: Vec<i16> = lines.iter().map(|line| line.level).collect();
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "WITH old AS (DELETE FROM log_line WHERE at < now() - make_interval(days => $5)) \
         INSERT INTO log_line (at, level, part, said) \
         SELECT * FROM unnest($1::timestamptz[], $2::smallint[], $3::text[], $4::text[])",
        [
            at.into(),
            level.into(),
            column(|line| &line.part).into(),
            column(|line| &line.said).into(),
            KEPT_DAYS.into(),
        ],
    ))
    .await
    .map(drop)
}

/// The newest lines older than `before`, `most` of them, at least as grave as
/// `level`, and with `find` in their part or their words, whatever its case. It
/// is looked for as it stands: nothing in it has a meaning of its own.
///
/// # Errors
///
/// When the query fails.
pub async fn page(
    db: &impl ConnectionTrait,
    before: OffsetDateTime,
    (level, find): (i16, Option<&str>),
    most: u32,
) -> Result<Vec<Line>, DbErr> {
    filtered(db, before, (level, find), most, None, None, false).await
}

/// A bounded window. Forward readers get the oldest unseen lines first.
///
/// # Errors
/// When the query fails.
pub async fn filtered(
    db: &impl ConnectionTrait,
    before: OffsetDateTime,
    (level, find): (i16, Option<&str>),
    most: u32,
    after: Option<OffsetDateTime>,
    part: Option<&str>,
    forward: bool,
) -> Result<Vec<Line>, DbErr> {
    let order = if forward { "ASC" } else { "DESC" };
    Line::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        format!(
            "SELECT at, level, part, said FROM log_line \
         WHERE at < $1 AND at >= now() - make_interval(days => $5) AND level <= $2 \
             AND ($3::text IS NULL OR strpos(lower(part || ' ' || said), lower($3)) > 0) \
             AND ($6::timestamptz IS NULL OR at > $6) \
             AND ($7::text IS NULL OR part = $7) \
         ORDER BY at {order}, id {order} LIMIT $4"
        ),
        [
            before.into(),
            level.into(),
            find.into(),
            i64::from(most).into(),
            KEPT_DAYS.into(),
            after.into(),
            part.into(),
        ],
    ))
    .all(db)
    .await
}
