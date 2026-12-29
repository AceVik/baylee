//! The decks an account keeps at this gateway.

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
