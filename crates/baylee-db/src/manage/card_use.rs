//! What became of the cards of a period, from the sums the background keeps for
//! each day ([`super::tallies`]).

use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, FromQueryResult, Statement};
use time::OffsetDateTime;

use super::period::Reading;

/// What became of every card in both periods.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cards {
    /// The period: a row for each card something happened with.
    pub now: Vec<Uses>,
    /// The one before.
    pub before: Vec<Uses>,
    /// The cards a person's deck held in any counted game, by `CardIndex`.
    pub ever: Vec<i32>,
}

/// What became of one card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, FromQueryResult)]
pub struct Uses {
    /// Its `CardIndex`.
    pub card: i32,
    /// People's decks with it, one for each game.
    pub decks: i64,
    /// Those that won or lost.
    pub decided: i64,
    /// Those that won.
    pub won: i64,
    /// How often it was cast or played as a land.
    pub cast_times: i64,
    /// How often an ability of it went on the stack.
    pub used: i64,
    /// Games of its decks that stopped without an end.
    pub cut_off: i64,
    /// Games of its decks somebody reported.
    pub reported: i64,
}

/// The cards of the last `days` UTC days and of as many before.
///
/// # Errors
///
/// When a query fails.
pub async fn of(db: &DatabaseConnection, now: OffsetDateTime, days: u16) -> Result<Cards, DbErr> {
    listed(db, now, days, 1).await
}

/// Count a card only on days on which enough decks played it. This
/// applies to both halves and the list of cards ever seen.
///
/// # Errors
/// When the bounded read fails.
pub async fn listed(
    db: &DatabaseConnection,
    now: OffsetDateTime,
    days: u16,
    minimum: i64,
) -> Result<Cards, DbErr> {
    let reading = Reading::begin(db, now, days, &[]).await?;
    let read = reading.read();
    let ever = read
        .query_all_raw(Statement::from_sql_and_values(
            read.get_database_backend(),
            "SELECT DISTINCT card FROM card_day WHERE decks >= $1::bigint ORDER BY card",
            [minimum.into()],
        ))
        .await?
        .iter()
        .map(|row| row.try_get("", "card"))
        .collect::<Result<_, _>>()?;
    let [now, before] = reading
        .halves(&format!(
            "SELECT day >= ($2::timestamptz AT TIME ZONE 'UTC')::date AS now, card, \
                sum(decks)::bigint AS decks, sum(decided)::bigint AS decided, \
                sum(won)::bigint AS won, sum(cast_times)::bigint AS cast_times, \
                sum(used)::bigint AS used, sum(cut_off)::bigint AS cut_off, \
                sum(reported)::bigint AS reported \
             FROM card_day WHERE day >= ($1::timestamptz AT TIME ZONE 'UTC')::date \
                AND day < ($3::timestamptz AT TIME ZONE 'UTC')::date \
                AND ({minimum} <= 1 OR decks >= {minimum}) \
             GROUP BY 1, card ORDER BY card"
        ))
        .await?;
    reading.finish().await?;
    Ok(Cards { now, before, ever })
}
