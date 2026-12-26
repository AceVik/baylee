//! What people play, by kind of game, and how it goes.

use sea_orm::{DatabaseConnection, DbErr, FromQueryResult};
use time::OffsetDateTime;

use super::period::{Period, Reading, begun};
use super::{END, SAT};

/// The games of one kind a person sat in.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Mode {
    /// Which.
    pub kind: String,
    /// Begun.
    pub begun: i64,
    /// A person won.
    pub won: i64,
    /// Somebody won who is none.
    pub lost: i64,
    /// Drawn.
    pub drawn: i64,
    /// Of those won and lost, how many because a side gave up.
    pub given_up: i64,
    /// Everybody left.
    pub abandoned: i64,
    /// Ended without a result.
    pub void: i64,
    /// The median length of those that ended, in seconds.
    pub median_secs: Option<i64>,
}

/// The kinds of the last `days` UTC days, and those of as many before; `running`
/// are the games being played.
///
/// # Errors
///
/// When a query fails.
pub async fn of(
    db: &DatabaseConnection,
    now: OffsetDateTime,
    days: u16,
    running: &[String],
) -> Result<[Vec<Mode>; 2], DbErr> {
    let reading = Reading::begin(db, now, days, running).await?;
    let both = [modes(reading.now()).await?, modes(reading.before()).await?];
    reading.finish().await?;
    Ok(both)
}

async fn modes(period: Period<'_>) -> Result<Vec<Mode>, DbErr> {
    period
        .all(&format!(
            "SELECT kind, count(*) AS begun, \
                count(*) FILTER (WHERE ended IN ('won', 'given_up') AND person_won) AS won, \
                count(*) FILTER (WHERE ended IN ('won', 'given_up') AND NOT person_won) AS lost, \
                count(*) FILTER (WHERE ended = 'drawn') AS drawn, \
                count(*) FILTER (WHERE ended = 'given_up') AS given_up, \
                count(*) FILTER (WHERE ended = 'abandoned') AS abandoned, \
                count(*) FILTER (WHERE ended IN ('closed', 'other') \
                    OR (ended = 'cut_off' AND NOT running)) AS void, \
                percentile_disc(0.5) WITHIN GROUP (ORDER BY secs) AS median_secs \
             FROM (SELECT p.kind, {END} AS ended, p.game_id = ANY($3::text[]) AS running, \
                    greatest(0, extract(epoch FROM p.ended_at - p.started_at))::bigint AS secs, \
                    coalesce(bool_or(s.seat = ANY(p.winners)), false) AS person_won \
                FROM {} \
                GROUP BY p.game_id, p.kind, p.started_at, p.ended_at, p.end_reason, p.winners) g \
             GROUP BY kind ORDER BY kind",
            begun(&format!(
                "JOIN {SAT} s ON s.game_id = p.game_id AND s.seated = 'person'"
            ))
        ))
        .await
}
