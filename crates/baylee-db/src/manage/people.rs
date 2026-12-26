//! When people play, and how many come, come back and stay away.

use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, FromQueryResult, Statement};
use time::OffsetDateTime;

use super::period::{Period, Reading, begun};
use super::{SAT, tallies};

/// Both periods, and how it stands now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct People {
    /// The period.
    pub now: Coming,
    /// The one before.
    pub before: Coming,
    /// Since when who comes back is counted.
    pub back_since: Option<String>,
    /// How long the accounts are away.
    pub away: Away,
}

/// Who came in a period.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Coming {
    /// Games with a person at the table by the hour they began at.
    pub hours: Vec<Hour>,
    /// Accounts that played.
    pub players: i64,
    /// Accounts made.
    pub accounts: i64,
    /// Guests made that are still there.
    pub guests: i64,
    /// How often an account was here again after more than 14 days.
    pub back: i64,
}

/// The games begun in one hour of a week, in UTC.
#[derive(Clone, Copy, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Hour {
    /// 1 for Monday to 7 for Sunday.
    pub weekday: i32,
    /// 0 to 23.
    pub hour: i32,
    /// How many.
    pub games: i64,
}

/// The accounts there are, without guests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, FromQueryResult)]
pub struct Away {
    /// All.
    pub accounts: i64,
    /// Not here for more than 14 days.
    pub away_14: i64,
    /// Not here for more than 30.
    pub away_30: i64,
    /// Nothing says when.
    pub away_unknown: i64,
}

/// The people of the last `days` UTC days and of as many before.
///
/// # Errors
///
/// When a query fails.
pub async fn of(db: &DatabaseConnection, now: OffsetDateTime, days: u16) -> Result<People, DbErr> {
    let reading = Reading::begin(db, now, days, &[]).await?;
    let read = reading.read();
    let away = read
        .query_one_raw(Statement::from_sql_and_values(
            read.get_database_backend(),
            "SELECT count(*) AS accounts, \
                count(*) FILTER (WHERE last_here < today.day - 14) AS away_14, \
                count(*) FILTER (WHERE last_here < today.day - 30) AS away_30, \
                count(*) FILTER (WHERE last_here IS NULL) AS away_unknown \
             FROM account, (SELECT ($1::timestamptz AT TIME ZONE 'UTC')::date AS day) today \
             WHERE NOT guest",
            [now.into()],
        ))
        .await?
        .map_or_else(
            || Ok(Away::default()),
            |row| Away::from_query_result(&row, ""),
        )?;
    let people = People {
        now: coming(reading.now()).await?,
        before: coming(reading.before()).await?,
        back_since: tallies::since(read, "back").await?,
        away,
    };
    reading.finish().await?;
    Ok(people)
}

async fn coming(period: Period<'_>) -> Result<Coming, DbErr> {
    #[derive(Default, FromQueryResult)]
    struct Made {
        accounts: i64,
        guests: i64,
        back: i64,
    }
    let made: Made = period
        .one(
            "SELECT count(*) FILTER (WHERE NOT guest) AS accounts, \
                count(*) FILTER (WHERE guest) AS guests, \
                (SELECT coalesce(sum(back), 0)::bigint FROM people_day \
                    WHERE day >= ($1::timestamptz AT TIME ZONE 'UTC')::date \
                        AND day < ($2::timestamptz AT TIME ZONE 'UTC')::date) AS back \
             FROM account WHERE created_at >= $1 AND created_at < $2",
        )
        .await?;
    Ok(Coming {
        hours: period
            .all(&format!(
                "SELECT extract(isodow FROM p.started_at AT TIME ZONE 'UTC')::integer AS weekday, \
                    extract(hour FROM p.started_at AT TIME ZONE 'UTC')::integer AS hour, \
                    count(*) AS games \
                 FROM {} AND EXISTS (SELECT 1 FROM {SAT} s \
                    WHERE s.game_id = p.game_id AND s.seated = 'person') \
                 GROUP BY 1, 2 ORDER BY 1, 2",
                begun("")
            ))
            .await?,
        players: super::statistics::accounts(period).await?,
        accounts: made.accounts,
        guests: made.guests,
        back: made.back,
    })
}
