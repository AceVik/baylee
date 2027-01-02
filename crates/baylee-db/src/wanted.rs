//! Which cards an account's decks at Baylee Central wait for
//! (`docs/protocol/orders.md` §"Wanted cards").
//!
//! Central keeps those decks sealed, so nobody but the account's own client can
//! say it. It says the cards and nothing else: no deck, no title and no number.
//! One row an account, replaced each time, and read only to be added up
//! ([`crate::manage::wanted`]).

use sea_orm::{ConnectionTrait, DbErr, Statement};
use time::{Date, Duration};
use uuid::Uuid;

/// The cards of one account that are kept at most.
pub const MOST: usize = 200;

/// For how many days a set stands that its account did not renew.
pub const KEPT_DAYS: i64 = 90;

/// Puts `cards` in the place of what the account said before; none takes its
/// row away. Whoever calls has left out what is no card a game refuses.
///
/// # Errors
/// When the store refuses, as it does more than [`MOST`] cards.
pub async fn tell(
    db: &impl ConnectionTrait,
    account: Uuid,
    cards: &[u32],
    today: Date,
) -> Result<(), DbErr> {
    let backend = db.get_database_backend();
    if cards.is_empty() {
        db.execute_raw(Statement::from_sql_and_values(
            backend,
            "DELETE FROM wanted_cards WHERE account_id = $1",
            [account.into()],
        ))
        .await?;
        return Ok(());
    }
    let cards = cards
        .iter()
        .map(|card| i32::try_from(*card))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| DbErr::Custom("a card past the ledger".into()))?;
    db.execute_raw(Statement::from_sql_and_values(
        backend,
        "INSERT INTO wanted_cards (account_id, cards, renewed_on) VALUES ($1, $2, $3) \
         ON CONFLICT (account_id) DO UPDATE \
         SET cards = excluded.cards, renewed_on = excluded.renewed_on",
        [account.into(), cards.into(), today.into()],
    ))
    .await?;
    Ok(())
}

/// Deletes what no account renewed for [`KEPT_DAYS`], answering how many went.
///
/// # Errors
/// When the delete fails.
pub async fn sweep(db: &impl ConnectionTrait, today: Date) -> Result<u64, DbErr> {
    let last = today.saturating_sub(Duration::days(KEPT_DAYS));
    Ok(db
        .execute_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            "DELETE FROM wanted_cards WHERE renewed_on < $1",
            [last.into()],
        ))
        .await?
        .rows_affected())
}
