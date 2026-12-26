//! How the house's levels and the language models did, by the chairs the
//! background read out of the records.

use sea_orm::{DatabaseConnection, DbErr, FromQueryResult};
use time::OffsetDateTime;

use super::END;
use super::period::{Period, Reading};

/// The AIs told, those that played most first.
const AT_MOST: i64 = 100;

/// One AI in one period. The games are those that ended with a result, one for
/// each chair it had.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Results {
    /// `house` or `model`.
    pub who: String,
    /// Which level or model.
    pub name: Option<String>,
    /// Games with a person.
    pub people: i64,
    /// Those it won.
    pub people_won: i64,
    /// Those that were drawn.
    pub people_drawn: i64,
    /// Games without one.
    pub ais: i64,
    /// Those it won.
    pub ais_won: i64,
    /// Those that were drawn.
    pub ais_drawn: i64,
    /// The median of their length, in seconds.
    pub median_secs: Option<i64>,
    /// The median of their turns.
    pub median_turns: Option<i32>,
    /// The inputs made for it.
    pub answers: i64,
    /// Those the house made because it was gone.
    pub stood_in: i64,
    /// Games with one.
    pub games_stood_in: i64,
}

/// The AIs of the last `days` UTC days, and those of as many before.
///
/// # Errors
///
/// When a query fails.
pub async fn of(
    db: &DatabaseConnection,
    now: OffsetDateTime,
    days: u16,
) -> Result<[Vec<Results>; 2], DbErr> {
    let reading = Reading::begin(db, now, days, &[]).await?;
    let both = [
        results(reading.now()).await?,
        results(reading.before()).await?,
    ];
    reading.finish().await?;
    Ok(both)
}

async fn results(period: Period<'_>) -> Result<Vec<Results>, DbErr> {
    period
        .all(&format!(
            "SELECT who, name, count(*) FILTER (WHERE person) AS people, \
                count(*) FILTER (WHERE person AND won) AS people_won, \
                count(*) FILTER (WHERE person AND drawn) AS people_drawn, \
                count(*) FILTER (WHERE NOT person) AS ais, \
                count(*) FILTER (WHERE NOT person AND won) AS ais_won, \
                count(*) FILTER (WHERE NOT person AND drawn) AS ais_drawn, \
                percentile_disc(0.5) WITHIN GROUP (ORDER BY secs) AS median_secs, \
                percentile_disc(0.5) WITHIN GROUP (ORDER BY turn) AS median_turns, \
                sum(answers)::bigint AS answers, sum(stood_in)::bigint AS stood_in, \
                count(*) FILTER (WHERE stood_in > 0) AS games_stood_in \
             FROM (SELECT s.who, s.name, s.answers, s.stood_in, p.turn, \
                    greatest(0, extract(epoch FROM p.ended_at - p.started_at))::bigint AS secs, \
                    {END} = 'drawn' AS drawn, s.seat = ANY(p.winners) AS won, \
                    EXISTS (SELECT 1 FROM game_tally_seat o \
                        WHERE o.game_id = s.game_id AND o.who = 'person') AS person \
                FROM game_record p JOIN game_tally_seat s ON s.game_id = p.game_id \
                WHERE p.started_at >= $1 AND p.started_at < $2 AND s.who <> 'person' \
                    AND {END} IN ('won', 'given_up', 'drawn')) c \
             GROUP BY who, name ORDER BY count(*) DESC, who, name NULLS LAST LIMIT {AT_MOST}"
        ))
        .await
}
