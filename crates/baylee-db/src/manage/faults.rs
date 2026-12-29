//! What went wrong at this gateway, added up by day, build and kind: a request
//! it answered with an error of its own, or a line of its log. A kind is a word
//! and a fixed text (`faults.rs` in the gateway makes them): no request, no
//! value of one and nobody's name.

use sea_orm::{ConnectionTrait, DbErr, FromQueryResult, Statement};
use time::{Date, OffsetDateTime};

/// How long a day is kept, in days.
pub const KEPT_DAYS: i32 = 90;
/// The longest kind, in characters.
pub const LONGEST: usize = 300;

/// How often a kind came in an hour, and when first and last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counted {
    /// Which.
    pub what: String,
    /// The day, in UTC.
    pub day: Date,
    /// The hour of that day.
    pub hour: u8,
    /// How often.
    pub times: i32,
    /// First.
    pub first_at: OffsetDateTime,
    /// And last.
    pub last_at: OffsetDateTime,
}

/// Adds what came to its day, of `build`, and lets go of what is older than
/// [`KEPT_DAYS`].
///
/// # Errors
///
/// When a write fails. What came before it in the list is added then unless the
/// caller gives a transaction.
pub async fn add(db: &impl ConnectionTrait, build: &str, came: &[Counted]) -> Result<(), DbErr> {
    let backend = db.get_database_backend();
    for of in came {
        let mut hours = vec![0_i32; 24];
        if let Some(hour) = hours.get_mut(usize::from(of.hour)) {
            *hour = of.times;
        }
        db.execute_raw(Statement::from_sql_and_values(
            backend,
            "INSERT INTO fault_day AS d (day, what, build, times, hours, first_at, last_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7) \
             ON CONFLICT (day, what, build) DO UPDATE SET \
                 times = least(d.times::bigint + excluded.times, 2147483647)::int, \
                 hours = (SELECT array_agg(least(a::bigint + b, 2147483647)::int ORDER BY hour) \
                     FROM unnest(d.hours, excluded.hours) WITH ORDINALITY AS of (a, b, hour)), \
                 first_at = least(d.first_at, excluded.first_at), \
                 last_at = greatest(d.last_at, excluded.last_at)",
            [
                of.day.into(),
                of.what.as_str().into(),
                build.into(),
                of.times.into(),
                hours.into(),
                of.first_at.into(),
                of.last_at.into(),
            ],
        ))
        .await?;
    }
    db.execute_raw(Statement::from_sql_and_values(
        backend,
        "DELETE FROM fault_day WHERE day < (now() AT TIME ZONE 'UTC')::date - $1::int",
        [KEPT_DAYS.into()],
    ))
    .await
    .map(drop)
}

/// A kind, over a time.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Kind {
    /// Which.
    pub what: String,
    /// How often.
    pub times: i64,
    /// When first, of all that is kept.
    pub first_at: OffsetDateTime,
    /// When last.
    pub last_at: OffsetDateTime,
    /// The builds it came in, in their order as text.
    pub builds: Vec<String>,
}

/// The kinds that came since `since`, a whole hour, the most frequent first,
/// `most` of them.
///
/// # Errors
///
/// When the query fails.
pub async fn since(
    db: &impl ConnectionTrait,
    since: OffsetDateTime,
    most: u32,
) -> Result<Vec<Kind>, DbErr> {
    Kind::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT d.what, sum(h.times)::bigint AS times, max(d.last_at) AS last_at, \
                array_agg(DISTINCT d.build) AS builds, \
                (SELECT min(e.first_at) FROM fault_day e WHERE e.what = d.what) AS first_at \
         FROM fault_day d, unnest(d.hours) WITH ORDINALITY AS h (times, hour) \
         WHERE d.day >= ($1::timestamptz AT TIME ZONE 'UTC')::date AND h.times > 0 \
             AND d.day + make_interval(hours => h.hour::int - 1) \
                 >= $1::timestamptz AT TIME ZONE 'UTC' \
         GROUP BY d.what ORDER BY 2 DESC, 1 LIMIT $2",
        [since.into(), i64::from(most).into()],
    ))
    .all(db)
    .await
}

/// How often a kind came in one step of time.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Step {
    /// Which.
    pub what: String,
    /// When the step began, in Unix seconds.
    pub at: i64,
    /// How often.
    pub times: i64,
}

/// The kinds `what` since `since`, in steps of `step` seconds that begin at a
/// multiple of it.
///
/// # Errors
///
/// When the query fails.
pub async fn steps(
    db: &impl ConnectionTrait,
    what: Vec<String>,
    since: OffsetDateTime,
    step: i64,
) -> Result<Vec<Step>, DbErr> {
    Step::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT what, (extract(epoch FROM at)::bigint / $3) * $3 AS at, \
                sum(times)::bigint AS times \
         FROM (SELECT d.what, h.times, \
                (d.day + make_interval(hours => h.hour::int - 1)) AT TIME ZONE 'UTC' AS at \
             FROM fault_day d, unnest(d.hours) WITH ORDINALITY AS h (times, hour) \
             WHERE d.what = ANY($1) AND h.times > 0 \
                 AND d.day >= ($2::timestamptz AT TIME ZONE 'UTC')::date) AS of \
         WHERE at >= $2 GROUP BY 1, 2 ORDER BY 1, 2",
        [what.into(), since.into(), step.max(3_600).into()],
    ))
    .all(db)
    .await
}

/// The kinds that came for the first time after `since`, the newest first,
/// `most` of them: when, and how often until now.
///
/// # Errors
///
/// When the query fails.
pub async fn new_since(
    db: &impl ConnectionTrait,
    since: OffsetDateTime,
    most: u32,
) -> Result<Vec<Kind>, DbErr> {
    Kind::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT what, sum(times)::bigint AS times, min(first_at) AS first_at, \
                max(last_at) AS last_at, array_agg(DISTINCT build) AS builds \
         FROM fault_day GROUP BY what HAVING min(first_at) > $1 \
         ORDER BY 3 DESC, 1 LIMIT $2",
        [since.into(), i64::from(most).into()],
    ))
    .all(db)
    .await
}
