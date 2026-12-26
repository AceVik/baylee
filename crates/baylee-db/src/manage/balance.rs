//! Who wins: shares over the finished games of a period.

use sea_orm::{DatabaseConnection, DbErr, FromQueryResult};
use time::OffsetDateTime;

use super::period::{Period, Reading, over};
use super::{END, SAT};

/// How many games a share must be of to be told.
pub const SHARE_FROM: i64 = 20;
/// The commanders told, and the formats and colours.
const AT_MOST: i64 = 40;
/// The last turn with a row of its own; later ones are one row.
pub const LAST_TURN: i32 = 30;

/// A period's shares.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Balance {
    /// How many games between two were won.
    pub games: i64,
    /// Of those that say who began, how many, and how many the first won.
    pub began: Share,
    /// The same by format; `what` is `None` for games that say none.
    pub formats: Vec<ShareOf>,
    /// The decks by their colours.
    pub colours: Vec<ShareOf>,
    /// The decks by their commander.
    pub commanders: Vec<CardShare>,
    /// The decks by their number of cards.
    pub sizes: Vec<CardShare>,
    /// Every finished game by the turn it ended on.
    pub turns: Vec<Turn>,
}

/// How many, and how many of them won.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, FromQueryResult)]
pub struct Share {
    /// How many.
    pub games: i64,
    /// How many won.
    pub won: i64,
}

/// A share of what a word names.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct ShareOf {
    /// Of what.
    pub what: Option<String>,
    /// How many.
    pub games: i64,
    /// How many won.
    pub won: i64,
}

/// A share of what a number names: a `CardIndex`, or how many cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq, FromQueryResult)]
pub struct CardShare {
    /// Which.
    pub which: i32,
    /// How many.
    pub games: i64,
    /// How many won.
    pub won: i64,
}

/// The games that ended on one turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Turn {
    /// Which; one after [`LAST_TURN`] stands for every later one.
    pub turn: i32,
    /// Somebody won.
    pub won: i64,
    /// Nobody won, by the rules.
    pub drawn: i64,
    /// Somebody won because the others gave up.
    pub given_up: i64,
    /// Another end.
    pub other: i64,
}

/// The balance of the last `days` UTC days and of as many before; of games with
/// nobody but people when `people_only`.
///
/// # Errors
///
/// When a query fails.
pub async fn of(
    db: &DatabaseConnection,
    now: OffsetDateTime,
    days: u16,
    people_only: bool,
) -> Result<[Balance; 2], DbErr> {
    let reading = Reading::begin(db, now, days, &[]).await?;
    let both = [
        sums(reading.now(), people_only).await?,
        sums(reading.before(), people_only).await?,
    ];
    reading.finish().await?;
    Ok(both)
}

/// `g`: the games of a period that one of two chairs won, with who began.
fn duels(people_only: bool) -> String {
    let among = if people_only {
        " AND bool_and(s.seated IS NOT DISTINCT FROM 'person')"
    } else {
        ""
    };
    format!(
        "g AS (SELECT p.game_id, p.format, p.winners, t.began \
            FROM {} AND {END} IN ('won', 'given_up') AND cardinality(p.winners) = 1 \
                AND (SELECT count(*) = 2{among} FROM {SAT} s WHERE s.game_id = p.game_id))",
        over("LEFT JOIN game_tally t ON t.game_id = p.game_id")
    )
}

async fn sums(period: Period<'_>, people_only: bool) -> Result<Balance, DbErr> {
    const WON: &str = "count(*) FILTER (WHERE s.seat = ANY(g.winners)) AS won";
    #[derive(Default, FromQueryResult)]
    struct Games {
        n: i64,
    }
    let duels = duels(people_only);
    let games: Games = period
        .one(&format!("WITH {duels} SELECT count(*) AS n FROM g"))
        .await?;
    let began = "count(*) AS games, count(*) FILTER (WHERE g.began = ANY(g.winners)) AS won \
         FROM g WHERE g.began IS NOT NULL";
    let by_seat = |what: &str, from: &str, order: &str, limit: i64| {
        format!(
            "WITH {duels} SELECT {what}, count(*) AS games, {WON} FROM g JOIN {from} s \
                 ON s.game_id = g.game_id WHERE {} IS NOT NULL \
             GROUP BY 1 HAVING count(*) >= {SHARE_FROM} ORDER BY {order} LIMIT {limit}",
            what.split(" AS ").next().unwrap_or(what)
        )
    };
    Ok(Balance {
        games: games.n,
        began: period.one(&format!("WITH {duels} SELECT {began}")).await?,
        formats: period
            .all(&format!(
                "WITH {duels} SELECT g.format AS what, {began} GROUP BY 1 \
                 HAVING count(*) >= {SHARE_FROM} ORDER BY 2 DESC, 1 LIMIT {AT_MOST}"
            ))
            .await?,
        colours: period
            .all(&by_seat("s.colours AS what", SAT, "2 DESC, 1", AT_MOST))
            .await?,
        commanders: period
            .all(&by_seat("s.commander AS which", SAT, "2 DESC, 1", AT_MOST))
            .await?,
        // Every size, to be put together into steps by who shows them.
        sizes: period
            .all(&format!(
                "WITH {duels} SELECT s.cards AS which, count(*) AS games, {WON} \
                 FROM g JOIN game_tally_seat s ON s.game_id = g.game_id \
                 GROUP BY 1 ORDER BY 1 LIMIT 1000"
            ))
            .await?,
        turns: turns(period, people_only).await?,
    })
}

async fn turns(period: Period<'_>, people_only: bool) -> Result<Vec<Turn>, DbErr> {
    let among = if people_only {
        format!(
            " AND (SELECT bool_and(s.seated IS NOT DISTINCT FROM 'person') FROM {SAT} s \
             WHERE s.game_id = p.game_id)"
        )
    } else {
        String::new()
    };
    period
        .all(&format!(
            "SELECT turn, count(*) FILTER (WHERE ended = 'won') AS won, \
                count(*) FILTER (WHERE ended = 'drawn') AS drawn, \
                count(*) FILTER (WHERE ended = 'given_up') AS given_up, \
                count(*) FILTER (WHERE ended NOT IN ('won', 'drawn', 'given_up')) AS other \
             FROM (SELECT least(p.turn, {LAST_TURN} + 1) AS turn, {END} AS ended \
                FROM {} AND p.ended_at IS NOT NULL AND p.turn IS NOT NULL{among}) t \
             GROUP BY 1 ORDER BY 1",
            over("")
        ))
        .await
}
