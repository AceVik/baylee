//! When people play, and how many come, come back and stay away.

use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, FromQueryResult, Statement};
use time::OffsetDateTime;

use super::period::{Reading, chairs};
use super::tallies;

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
    let chairs = chairs("", "");
    // Hours and players come from one pass over the chairs.
    let [now, before] = reading
        .halves::<Told>(&format!(
            "WITH {chairs} \
             SELECT now, extract(isodow FROM started_at AT TIME ZONE 'UTC')::integer AS weekday, \
                extract(hour FROM started_at AT TIME ZONE 'UTC')::integer AS hour, \
                count(DISTINCT game_id) AS n \
             FROM c WHERE people > 0 GROUP BY 1, 2, 3 \
             UNION ALL SELECT now, NULL, NULL, count(DISTINCT account_id) FROM c GROUP BY now \
             ORDER BY 2, 3"
        ))
        .await?;
    let [made_now, made_before] = reading
        .halves::<Made>(
            "SELECT now, count(*) FILTER (WHERE NOT guest) AS accounts, \
                count(*) FILTER (WHERE guest) AS guests, \
                (SELECT coalesce(sum(back), 0)::bigint FROM people_day \
                    WHERE day >= (CASE WHEN now THEN $2 ELSE $1 END AT TIME ZONE 'UTC')::date \
                    AND day < (CASE WHEN now THEN $3 ELSE $2 END AT TIME ZONE 'UTC')::date) AS back \
             FROM (VALUES (true), (false)) half(now) LEFT JOIN account \
                ON created_at >= CASE WHEN now THEN $2 ELSE $1 END \
                AND created_at < CASE WHEN now THEN $3 ELSE $2 END \
             GROUP BY now",
        )
        .await?;
    let back_since = tallies::since(read, "back").await?;
    reading.finish().await?;
    Ok(People {
        now: coming(&now, &made_now),
        before: coming(&before, &made_before),
        back_since,
        away,
    })
}

/// How many games began in one hour of the week, or, without one, how many
/// accounts played.
#[derive(FromQueryResult)]
struct Told {
    weekday: Option<i32>,
    hour: Option<i32>,
    n: i64,
}

/// Who was new, and who was back.
#[derive(FromQueryResult)]
struct Made {
    accounts: i64,
    guests: i64,
    back: i64,
}

fn coming(told: &[Told], made: &[Made]) -> Coming {
    let of = |what: fn(&Made) -> i64| made.first().map_or(0, what);
    let hours = told.iter().filter_map(|of| {
        Some(Hour {
            weekday: of.weekday?,
            hour: of.hour?,
            games: of.n,
        })
    });
    Coming {
        hours: hours.collect(),
        players: told
            .iter()
            .find(|of| of.weekday.is_none())
            .map_or(0, |of| of.n),
        accounts: of(|made| made.accounts),
        guests: of(|made| made.guests),
        back: of(|made| made.back),
    }
}
