//! In how many stored decks a card lies that no game takes yet
//! (`docs/protocol/orders.md` §"Wanted cards"). A deck is rows of text, so the
//! caller says which rows name such a card, and the store adds up. Beside them
//! stand the cards the accounts' decks at Baylee Central wait for, which those
//! accounts' clients said ([`crate::wanted`]): they count by account and never
//! by deck. What leaves the store are sums: no account, no deck and no title is
//! read out.

use std::collections::BTreeMap;

use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, FromQueryResult, Statement};
use time::OffsetDateTime;

use super::period::Reading;

/// The decks people keep, as one relation with all their rows.
const KEPT: &str = "(SELECT id, account_id, format, cards || sideboard || commanders AS rows \
    FROM deck WHERE kind = 'account')";

/// A reading of every stored deck, all of it as of one moment.
pub struct Decks(Reading);

/// In how many decks something is, and whose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, FromQueryResult)]
pub struct Sum {
    /// The decks.
    pub decks: i64,
    /// The accounts they belong to.
    pub accounts: i64,
}

/// One card's sums.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// Over all decks stored here, and every account that has the card in one
    /// or at Central, each once.
    pub all: Sum,
    /// The accounts that have it in a deck at Central.
    pub central: i64,
    /// Over those of each format, by Scryfall's key.
    pub formats: BTreeMap<String, Sum>,
}

/// What the decks here are waiting for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wanted {
    /// Every stored deck.
    pub stored: Sum,
    /// Those with at least one such card; the accounts with one at Central are
    /// among its accounts.
    pub waiting: Sum,
    /// The accounts with such a card in a deck at Central.
    pub central: i64,
    /// The cards, by `CardIndex`.
    pub cards: BTreeMap<u32, Held>,
}

/// A row of the count: a card's in one format, a card's in all, or everything.
#[derive(FromQueryResult)]
struct Counted {
    card: Option<i32>,
    format: Option<String>,
    /// Whether the row is over all formats.
    whole: bool,
    decks: i64,
    accounts: i64,
    central: i64,
}

impl Decks {
    /// Begins one.
    ///
    /// # Errors
    /// When the store does not answer.
    pub async fn read(db: &DatabaseConnection, now: OffsetDateTime) -> Result<Self, DbErr> {
        Reading::begin(db, now, 1, &[]).await.map(Self)
    }

    /// Every row there is in a deck, each once.
    ///
    /// # Errors
    /// When the query fails or takes too long.
    pub async fn rows(&self) -> Result<Vec<String>, DbErr> {
        let read = self.0.read();
        read.query_all_raw(Statement::from_string(
            read.get_database_backend(),
            format!("SELECT DISTINCT r.line FROM {KEPT} d, unnest(d.rows) AS r (line)"),
        ))
        .await?
        .iter()
        .map(|row| row.try_get("", "line"))
        .collect()
    }

    /// Every card an account said of its decks at Central, each once. Some may
    /// play by now.
    ///
    /// # Errors
    /// When the query fails or takes too long.
    pub async fn told(&self) -> Result<Vec<u32>, DbErr> {
        let read = self.0.read();
        let cards: Vec<i32> = read
            .query_all_raw(Statement::from_string(
                read.get_database_backend(),
                "SELECT DISTINCT unnest(cards) AS card FROM wanted_cards",
            ))
            .await?
            .iter()
            .map(|row| row.try_get("", "card"))
            .collect::<Result<_, _>>()?;
        Ok(cards
            .into_iter()
            .filter_map(|card| u32::try_from(card).ok())
            .collect())
    }

    /// Adds up the decks with one of `rows`, each with the card it names, and
    /// the accounts that said one of `told`, and lets the reading go.
    ///
    /// # Errors
    /// When the query fails or takes too long.
    pub async fn count(self, rows: Vec<(String, u32)>, told: &[u32]) -> Result<Wanted, DbErr> {
        let told: Vec<i32> = told
            .iter()
            .filter_map(|card| i32::try_from(*card).ok())
            .collect();
        let (lines, cards): (Vec<String>, Vec<i32>) = rows
            .into_iter()
            .filter_map(|(line, card)| Some((line, i32::try_from(card).ok()?)))
            .unzip();
        let read = self.0.read();
        let backend = read.get_database_backend();
        let stored = Sum::find_by_statement(Statement::from_string(
            backend,
            format!(
                "SELECT count(*)::bigint AS decks, \
                    count(DISTINCT account_id)::bigint AS accounts FROM {KEPT} d"
            ),
        ))
        .one(read)
        .await?
        .unwrap_or_default();
        // A card in two zones of a deck, or in two printings, is one deck.
        let counted = Counted::find_by_statement(Statement::from_sql_and_values(
            backend,
            format!(
                "WITH held AS ( \
                    SELECT m.card, d.id, d.format, d.account_id \
                    FROM {KEPT} d CROSS JOIN LATERAL unnest(d.rows) AS r (line) \
                    JOIN unnest($1::text[], $2::int[]) AS m (line, card) ON m.line = r.line \
                    UNION ALL \
                    SELECT c.card, NULL, NULL, w.account_id \
                    FROM wanted_cards w CROSS JOIN LATERAL unnest(w.cards) AS c (card) \
                    WHERE c.card = ANY($3::int[])) \
                 SELECT card, format, grouping(format) = 1 AS whole, \
                    count(DISTINCT id)::bigint AS decks, \
                    count(DISTINCT account_id)::bigint AS accounts, \
                    (count(DISTINCT account_id) FILTER (WHERE id IS NULL))::bigint AS central \
                 FROM held GROUP BY GROUPING SETS ((card, format), (card), ())"
            ),
            [lines.into(), cards.into(), told.into()],
        ))
        .all(read)
        .await?;
        let mut wanted = Wanted {
            stored,
            ..Wanted::default()
        };
        for row in counted {
            let sum = Sum {
                decks: row.decks,
                accounts: row.accounts,
            };
            let Some(card) = row.card.and_then(|card| u32::try_from(card).ok()) else {
                wanted.waiting = sum;
                wanted.central = row.central;
                continue;
            };
            let held = wanted.cards.entry(card).or_default();
            if row.whole {
                held.all = sum;
                held.central = row.central;
            } else if let Some(format) = row.format {
                held.formats.insert(format, sum);
            }
        }
        self.0.finish().await?;
        Ok(wanted)
    }
}
