//! Who wins: shares over the finished games of a period.

use sea_orm::{DatabaseConnection, DbErr, FromQueryResult};
use time::OffsetDateTime;

use super::period::{Reading, chairs};

/// How many games a share must be of to be told.
pub const SHARE_FROM: i64 = 20;
/// The commanders told, and the formats and colours.
const AT_MOST: usize = 40;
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
    let among = if people_only {
        "AND people = chairs AND chairs > 0"
    } else {
        ""
    };
    let chairs = chairs(
        ", t.began = ANY(p.winners) AS first_won, k.cards",
        "LEFT JOIN game_tally t ON t.game_id = p.game_id \
         LEFT JOIN game_tally_seat k ON k.game_id = s.game_id AND k.seat = s.seat",
    );
    let rows = reading
        .halves::<Row>(&format!(
            "WITH {chairs}, \
             duel AS (SELECT * FROM c WHERE chairs = 2 AND cardinality(winners) = 1 \
                 AND ended IN ('won', 'given_up') {among}), \
             game AS (SELECT DISTINCT ON (game_id) * FROM duel ORDER BY game_id, seat), \
             told AS ( \
                 SELECT now, 'games' AS of, NULL::text AS what, count(*) AS games, \
                     0::bigint AS won, 0::bigint AS drawn, 0::bigint AS given_up \
                     FROM game GROUP BY now \
                 UNION ALL SELECT now, 'began', NULL, count(*), \
                     count(*) FILTER (WHERE first_won), 0, 0 \
                     FROM game WHERE first_won IS NOT NULL GROUP BY now \
                 UNION ALL SELECT now, 'format', format, count(*), \
                     count(*) FILTER (WHERE first_won), 0, 0 \
                     FROM game WHERE first_won IS NOT NULL GROUP BY now, format \
                 UNION ALL SELECT now, 'colours', colours, count(*), \
                     count(*) FILTER (WHERE won), 0, 0 \
                     FROM duel WHERE colours IS NOT NULL GROUP BY now, colours \
                 UNION ALL SELECT now, 'commander', commander::text, count(*), \
                     count(*) FILTER (WHERE won), 0, 0 \
                     FROM duel WHERE commander IS NOT NULL GROUP BY now, commander \
                 UNION ALL SELECT now, 'size', cards::text, count(*), \
                     count(*) FILTER (WHERE won), 0, 0 \
                     FROM duel WHERE cards IS NOT NULL GROUP BY now, cards \
                 UNION ALL SELECT now, 'turn', least(turn, {LAST_TURN} + 1)::text, count(*), \
                     count(*) FILTER (WHERE ended = 'won'), \
                     count(*) FILTER (WHERE ended = 'drawn'), \
                     count(*) FILTER (WHERE ended = 'given_up') \
                     FROM (SELECT DISTINCT ON (game_id) * FROM c \
                         WHERE done AND turn IS NOT NULL {among} ORDER BY game_id) c \
                     GROUP BY now, least(turn, {LAST_TURN} + 1)) \
             SELECT * FROM told ORDER BY games DESC, what"
        ))
        .await?;
    reading.finish().await?;
    Ok(rows.map(|rows| sums(&rows)))
}

/// A line of the one answer: how many of `what`, by the topic `of`.
#[derive(FromQueryResult)]
struct Row {
    of: String,
    what: Option<String>,
    games: i64,
    won: i64,
    drawn: i64,
    given_up: i64,
}

impl Row {
    fn share(&self) -> Share {
        Share {
            games: self.games,
            won: self.won,
        }
    }

    /// The number in `what`.
    fn number(&self) -> Option<i32> {
        self.what.as_deref()?.parse().ok()
    }

    fn of_card(&self) -> Option<CardShare> {
        Some(CardShare {
            which: self.number()?,
            games: self.games,
            won: self.won,
        })
    }
}

/// A period's shares from its `rows`, the largest first.
fn sums(rows: &[Row]) -> Balance {
    let mut all = Balance::default();
    for row in rows {
        // A share of a few games says nothing. Every size of a deck is told, to
        // be put together into steps by who shows them.
        let enough = row.games >= SHARE_FROM;
        let named = || ShareOf {
            what: row.what.clone(),
            games: row.games,
            won: row.won,
        };
        match &*row.of {
            "games" => all.games = row.games,
            "began" => all.began = row.share(),
            "format" if enough && all.formats.len() < AT_MOST => all.formats.push(named()),
            "colours" if enough && all.colours.len() < AT_MOST => all.colours.push(named()),
            "commander" if enough && all.commanders.len() < AT_MOST => {
                all.commanders.extend(row.of_card());
            }
            "size" => all.sizes.extend(row.of_card()),
            "turn" => all.turns.extend(row.number().map(|turn| Turn {
                turn,
                won: row.won,
                drawn: row.drawn,
                given_up: row.given_up,
                other: row.games - row.won - row.drawn - row.given_up,
            })),
            _ => {}
        }
    }
    all.sizes.sort_unstable_by_key(|size| size.which);
    all.turns.sort_unstable_by_key(|turn| turn.turn);
    all
}
