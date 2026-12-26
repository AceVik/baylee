//! How connections held and how fast the games answered.

use sea_orm::{DatabaseConnection, DbErr, FromQueryResult};
use time::OffsetDateTime;

use super::period::{Period, Reading};
use super::{END, tallies};

/// Both periods.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Connections {
    /// The period.
    pub now: Losses,
    /// How long the games' answers took in it, by the hour of the day.
    pub answers: Vec<Step>,
    /// The period before.
    pub before: Losses,
    /// Its answers.
    pub answers_before: Vec<Step>,
    /// Since when the answers are timed.
    pub answers_since: Option<String>,
}

/// A period's sums over the chairs of people.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, FromQueryResult)]
pub struct Losses {
    /// Games with a person that are added up.
    pub games: i64,
    /// Those in which a connection was lost.
    pub games_with_a_loss: i64,
    /// How often one was lost.
    pub lost: i64,
    /// How often its player was back in time.
    pub back: i64,
    /// How often the house sat down.
    pub sat_down: i64,
    /// Chairs that lost while the house still sat there.
    pub games_lost: i64,
    /// How often a clock ran out.
    pub clocks: i64,
    /// Games in which one did.
    pub games_with_a_clock: i64,
}

/// The answers of one hour of the day on one step of the scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Step {
    /// 0 to 23, in UTC.
    pub hour: i32,
    /// Which step.
    pub step: i16,
    /// How many.
    pub answers: i64,
}

/// The connections of the last `days` UTC days and of as many before.
///
/// # Errors
///
/// When a query fails.
pub async fn of(
    db: &DatabaseConnection,
    now: OffsetDateTime,
    days: u16,
) -> Result<Connections, DbErr> {
    let reading = Reading::begin(db, now, days, &[]).await?;
    let connections = Connections {
        now: losses(reading.now()).await?,
        answers: answers(reading.now()).await?,
        before: losses(reading.before()).await?,
        answers_before: answers(reading.before()).await?,
        answers_since: tallies::since(reading.read(), "answers").await?,
    };
    reading.finish().await?;
    Ok(connections)
}

async fn losses(period: Period<'_>) -> Result<Losses, DbErr> {
    period
        .one(&format!(
            "SELECT count(DISTINCT p.game_id) AS games, \
                count(DISTINCT p.game_id) FILTER (WHERE s.lost > 0) AS games_with_a_loss, \
                coalesce(sum(s.lost), 0)::bigint AS lost, \
                coalesce(sum(s.back), 0)::bigint AS back, \
                coalesce(sum(s.sat_down), 0)::bigint AS sat_down, \
                count(*) FILTER (WHERE s.away AND {END} IN ('won', 'given_up') \
                    AND s.seat <> ALL(p.winners)) AS games_lost, \
                coalesce(sum(s.clocks), 0)::bigint AS clocks, \
                count(DISTINCT p.game_id) FILTER (WHERE s.clocks > 0) AS games_with_a_clock \
             FROM game_record p JOIN game_tally_seat s ON s.game_id = p.game_id \
             WHERE p.started_at >= $1 AND p.started_at < $2 AND s.who = 'person'"
        ))
        .await
}

async fn answers(period: Period<'_>) -> Result<Vec<Step>, DbErr> {
    period
        .all(
            "SELECT extract(hour FROM hour AT TIME ZONE 'UTC')::integer AS hour, step, \
                sum(answers)::bigint AS answers \
             FROM answer_hour WHERE hour >= $1 AND hour < $2 GROUP BY 1, 2 ORDER BY 1, 2",
        )
        .await
}
