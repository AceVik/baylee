//! The decks an account keeps at this gateway, and what is on record of those a
//! finished game was played with.

use sea_orm::{ConnectionTrait, DbErr, FromQueryResult, Statement};
use uuid::Uuid;

use super::iso;

/// The most decks one account's list holds.
pub const MOST: u32 = 200;

/// A deck: whose it is says who asked for it.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Deck {
    /// Its id.
    pub id: Uuid,
    /// What its player calls it.
    pub name: String,
    /// Its format, by Scryfall's key.
    pub format: String,
    /// When it was last saved, RFC 3339 in UTC.
    pub updated_at: String,
    /// `4 Forest`, a line each.
    pub cards: Vec<String>,
    /// The sideboard, in the same form.
    pub sideboard: Vec<String>,
    /// The commanders, in the same form.
    pub commanders: Vec<String>,
}

/// The decks of `account`, those saved last first, at most [`MOST`].
///
/// # Errors
///
/// When the query fails.
pub async fn of(db: &impl ConnectionTrait, account: Uuid) -> Result<Vec<Deck>, DbErr> {
    let rows = db
        .query_all_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            format!(
                "SELECT d.id, d.name, d.format, {} AS updated_at, d.cards, d.sideboard, \
                     d.commanders \
                 FROM deck d WHERE d.account_id = $1 \
                 ORDER BY d.updated_at DESC, d.id DESC LIMIT {MOST}",
                iso!("d.updated_at"),
            ),
            [account.into()],
        ))
        .await?;
    rows.iter()
        .map(|row| Deck::from_query_result(row, ""))
        .collect()
}

/// The record of a finished game: how much there is of it, and who sat there.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Recorded {
    /// Only known ordinary games may disclose their inputs.
    pub kind: Option<String>,
    /// Number of seats, including ones no account holds.
    pub seats: i64,
    /// Its bytes, compressed; 0 where it is gone.
    pub bytes: i64,
    /// The accounts that sat there and still are.
    pub sat: Vec<Uuid>,
}

/// The record of `game` once it is whole: the last piece is written when the game
/// is over, so until then somebody may still be playing with these decks.
///
/// # Errors
///
/// When the query fails.
pub async fn recorded(db: &impl ConnectionTrait, game: &str) -> Result<Option<Recorded>, DbErr> {
    db.query_one_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT r.kind, (SELECT count(*) FROM game_record_seat s WHERE s.game_id = r.game_id) AS seats, \
             (SELECT coalesce(sum(octet_length(c.data)), 0)::bigint \
                 FROM game_record_chunk c WHERE c.game_id = r.game_id) AS bytes, \
             ARRAY(SELECT who FROM game_record_seat s, \
                 LATERAL unnest(ARRAY[s.account_id, s.delegated_by]) who \
                 WHERE s.game_id = r.game_id AND who IS NOT NULL ORDER BY s.seat) AS sat \
         FROM game_record r WHERE r.game_id = $1 AND r.complete",
        [game.into()],
    ))
    .await?
    .map(|row| Recorded::from_query_result(&row, ""))
    .transpose()
}
