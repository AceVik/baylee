//! A period in counts. No row, id or name of an account leaves this module:
//! every answer is a sum.

use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, FromQueryResult, Statement};
use time::OffsetDateTime;

use super::iso;
pub use super::period::MAX_DAYS;
use super::period::{Reading, chairs, games};

/// The commanders listed.
const COMMANDERS: usize = 20;
/// How many decks a commander or a colour identity must have been played with
/// to be listed: fewer would tell of a person, not of a period.
pub const LISTED_FROM: i64 = 5;
/// The name of the migration that taught the records their kind.
const KINDS: &str = "m20261225_000044_administration";

/// A period in counts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Statistics {
    /// The first day; the last is `days` later less one.
    pub first: Option<time::Date>,
    /// Since when every game says its kind.
    pub kinds_since: Option<String>,
    /// The games begun each day, by kind.
    pub kinds: Vec<Counted>,
    /// And by format.
    pub formats: Vec<Counted>,
    /// The accounts that sat in a game begun each day.
    pub players: Vec<Counted>,
    /// The accounts that sat in any of them.
    pub accounts: i64,
    /// How long the games that ended were, all together (`kind` is `None`) and
    /// by kind.
    pub lengths: Vec<Lengths>,
    /// How many ended how.
    pub ends: Vec<Sum>,
    /// Against whom people played.
    pub against: Vec<Sum>,
    /// The commanders people played most, by `CardIndex`.
    pub commanders: Vec<CardSum>,
    /// The colours of the decks people played.
    pub colours: Vec<Sum>,
    /// The period before.
    pub before: Before,
}

/// The sums of the period before.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Before {
    /// The games begun, by kind.
    pub kinds: Vec<Sum>,
    /// The accounts that sat in them.
    pub accounts: i64,
    /// How long those that ended were.
    pub lengths: Vec<Lengths>,
    /// How many ended how.
    pub ends: Vec<Sum>,
    /// Against whom people played.
    pub against: Vec<Sum>,
}

/// Something counted on one day.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Counted {
    /// The day, counted from the period's first, which is 0.
    pub day: i32,
    /// What was counted.
    pub what: Option<String>,
    /// How many.
    pub n: i64,
}

/// How many of something.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Sum {
    /// Of what.
    pub what: String,
    /// How many.
    pub n: i64,
}

/// How many decks had a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, FromQueryResult)]
pub struct CardSum {
    /// Its `CardIndex`.
    pub card: i32,
    /// How many.
    pub n: i64,
}

/// How long games were.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Lengths {
    /// Of which kind; all of them for `None`.
    pub kind: Option<String>,
    /// How many games.
    pub games: i64,
    /// The median, in seconds.
    pub median_secs: Option<i64>,
    /// Nine of ten took at most this long.
    pub p90_secs: Option<i64>,
    /// The median of their turns.
    pub median_turns: Option<i32>,
    /// Nine of ten had at most this many.
    pub p90_turns: Option<i32>,
}

/// The games begun in the last `days` UTC days, today among them, in counts.
/// Everything is read as of one moment, so the sums agree. A game without an
/// end is counted as cut off unless it is among `running`; those have not ended
/// and are in the daily counts alone.
///
/// # Errors
///
/// When a query fails.
pub async fn of(
    db: &DatabaseConnection,
    now: OffsetDateTime,
    days: u16,
    running: &[String],
) -> Result<Statistics, DbErr> {
    let reading = Reading::begin(db, now, days, running).await?;
    let first = Some(reading.from().date());
    let kinds_since = kinds_since(&reading).await?;
    let (games, chairs) = (games(), chairs("", ""));
    let [now_games, before_games] = reading
        .halves::<Told>(&format!(
            "WITH {games} \
             SELECT now, 'kind' AS of, CASE WHEN now THEN day END AS day, kind AS what, \
                    count(*) AS n FROM g GROUP BY 1, 3, 4 \
             UNION ALL SELECT now, 'format', day, format, count(*) FROM g WHERE now \
                 GROUP BY 1, 3, 4 \
             UNION ALL SELECT now, 'end', NULL, ended, count(*) FROM g WHERE over GROUP BY 1, 4 \
             ORDER BY 3, 4"
        ))
        .await?;
    let [lengths, lengths_before] = reading
        .halves(&format!(
            "WITH {games} SELECT now, kind, count(*) AS games, \
                percentile_disc(0.5) WITHIN GROUP (ORDER BY secs) AS median_secs, \
                percentile_disc(0.9) WITHIN GROUP (ORDER BY secs) AS p90_secs, \
                percentile_disc(0.5) WITHIN GROUP (ORDER BY turn) AS median_turns, \
                percentile_disc(0.9) WITHIN GROUP (ORDER BY turn) AS p90_turns \
             FROM g WHERE done GROUP BY GROUPING SETS ((now), (now, kind)) \
             ORDER BY kind NULLS FIRST"
        ))
        .await?;
    let [now_chairs, before_chairs] = reading
        .halves::<Told>(&format!(
            "WITH {chairs}, \
             game AS (SELECT now, CASE \
                     WHEN people >= 2 THEN 'people' \
                     WHEN people = 1 AND bool_or(seated = 'model') THEN 'models' \
                     WHEN people = 1 AND bool_or(seated = 'house') THEN 'house' \
                     WHEN bool_or(seated IS NULL) THEN 'unknown' \
                     ELSE 'nobody' END AS what \
                 FROM c WHERE over GROUP BY game_id, now, people) \
             SELECT now, 'against' AS of, NULL::integer AS day, what, count(*) AS n \
                 FROM game GROUP BY 1, 4 \
             UNION ALL SELECT now, 'player', day, NULL, count(DISTINCT account_id) FROM c \
                 WHERE now AND account_id IS NOT NULL GROUP BY 1, 3 \
             UNION ALL SELECT now, 'account', NULL, NULL, count(DISTINCT account_id) FROM c \
                 GROUP BY 1 \
             UNION ALL SELECT now, 'commander', NULL, commander::text, count(*) FROM c \
                 WHERE now AND seated = 'person' AND commander IS NOT NULL \
                 GROUP BY 1, 4 HAVING count(*) >= {LISTED_FROM} \
             UNION ALL SELECT now, 'colours', NULL, colours, count(*) FROM c \
                 WHERE now AND seated = 'person' AND colours IS NOT NULL \
                 GROUP BY 1, 4 HAVING count(*) >= {LISTED_FROM} \
             ORDER BY 3, 4"
        ))
        .await?;
    reading.finish().await?;
    let mut commanders: Vec<CardSum> = sums(&now_chairs, "commander")
        .into_iter()
        .filter_map(|sum| {
            Some(CardSum {
                card: sum.what.parse().ok()?,
                n: sum.n,
            })
        })
        .collect();
    commanders.sort_unstable_by_key(|sum| (std::cmp::Reverse(sum.n), sum.card));
    commanders.truncate(COMMANDERS);
    let mut colours = sums(&now_chairs, "colours");
    colours.sort_by_key(|sum| std::cmp::Reverse(sum.n));
    Ok(Statistics {
        first,
        kinds_since,
        kinds: daily(&now_games, "kind"),
        formats: daily(&now_games, "format"),
        players: daily(&now_chairs, "player"),
        accounts: number(&now_chairs, "account"),
        lengths,
        ends: sums(&now_games, "end"),
        against: sums(&now_chairs, "against"),
        commanders,
        colours,
        before: Before {
            kinds: sums(&before_games, "kind"),
            accounts: number(&before_chairs, "account"),
            lengths: lengths_before,
            ends: sums(&before_games, "end"),
            against: sums(&before_chairs, "against"),
        },
    })
}

/// A line of an answer: how many of `what` on a `day`, by the topic `of`.
#[derive(FromQueryResult)]
struct Told {
    of: String,
    day: Option<i32>,
    what: Option<String>,
    n: i64,
}

/// The lines about `of`, by the day.
fn daily(told: &[Told], of: &str) -> Vec<Counted> {
    told.iter()
        .filter(|line| line.of == of)
        .filter_map(|line| {
            Some(Counted {
                day: line.day?,
                what: line.what.clone(),
                n: line.n,
            })
        })
        .collect()
}

/// The lines about `of`, by what they are of.
fn sums(told: &[Told], of: &str) -> Vec<Sum> {
    told.iter()
        .filter(|line| line.of == of)
        .filter_map(|line| {
            Some(Sum {
                what: line.what.clone()?,
                n: line.n,
            })
        })
        .collect()
}

/// The one number about `of`.
fn number(told: &[Told], of: &str) -> i64 {
    told.iter()
        .find(|line| line.of == of)
        .map_or(0, |line| line.n)
}

async fn kinds_since(reading: &Reading) -> Result<Option<String>, DbErr> {
    let read = reading.read();
    read.query_one_raw(Statement::from_sql_and_values(
        read.get_database_backend(),
        format!(
            "SELECT {} AS since FROM seaql_migrations WHERE version = $1",
            iso!("to_timestamp(applied_at)")
        ),
        [KINDS.into()],
    ))
    .await?
    .map(|row| row.try_get("", "since"))
    .transpose()
}
