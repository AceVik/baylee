//! Orders for a single account or running game.

use axum::http::StatusCode;
use sea_orm::TransactionTrait as _;
use uuid::Uuid;

use crate::admin::{Refusal, db_failed};
use crate::audit::Receipt;
use crate::central::Word;
use crate::manage::{close_barred, ranked_match, same_match, unseen};
use crate::moderation::By;
use crate::{Shared, db_down, err, store};

async fn known(state: &Shared, id: &str) -> Result<(), Refusal> {
    store::account(&state.db, id)
        .await
        .map_err(|e| db_down(&e))?
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such account"))?;
    Ok(())
}

pub(super) async fn tell(
    state: &Shared,
    account: Uuid,
    text: &str,
    receipt: &mut Receipt,
) -> Result<(), Refusal> {
    let id = account.to_string();
    known(state, &id).await?;
    let tx = state.db.begin().await.map_err(|e| db_failed(&e))?;
    receipt
        .commit(tx, "posted".into())
        .await
        .map_err(|e| db_failed(&e))?;
    state.board.private(id, text.to_owned());
    state.lobby_moved();
    Ok(())
}

pub(super) async fn remove(
    state: &Shared,
    caller: &str,
    account: Uuid,
    delete: bool,
    receipt: &mut Receipt,
) -> Result<(), Refusal> {
    let id = account.to_string();
    known(state, &id).await?;
    if id == caller || crate::central::administers(state, &id).await? {
        return Err(err(
            StatusCode::CONFLICT,
            "this account administers this gateway",
        ));
    }
    // Drain joins and starts before checking chairs. No player can sit
    // between this check and the retirement of their sessions.
    let _hold = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        state.central_barrier.write(),
    )
    .await
    .map_err(|_| err(StatusCode::SERVICE_UNAVAILABLE, "the gateway is busy"))?;
    if state.drafts.at(&id).is_some()
        || state
            .lobby
            .lock()
            .running()
            .any(|game| unseen::seated(game, &id) || game.hosted_by(&id))
    {
        return Err(err(StatusCode::CONFLICT, "this player is at a table"));
    }
    if delete {
        let gone = crate::account::depart(state, async {
            let tx = state.db.begin().await?;
            let gone = baylee_db::accounts::delete(&tx, account).await?;
            if !gone.accounts.is_empty() {
                receipt.commit(tx, "absent".into()).await?;
            }
            Ok(gone.into())
        })
        .await
        .map_err(|e| db_down(&e))?;
        if gone.accounts.is_empty() {
            return Err(err(StatusCode::NOT_FOUND, "no such account"));
        }
    } else {
        let tx = state.db.begin().await.map_err(|e| db_failed(&e))?;
        store::drop_sessions_of(&tx, account)
            .await
            .map_err(|e| db_down(&e))?;
        baylee_db::browser_sessions::end_account(&tx, account)
            .await
            .map_err(|e| db_failed(&e))?;
        receipt
            .commit(tx, "signed_out".into())
            .await
            .map_err(|e| db_failed(&e))?;
        state
            .sessions
            .end_account(&id, crate::sessions::Ended::SignedOut);
    }
    Ok(())
}

pub(super) async fn stop(
    state: &Shared,
    game: Uuid,
    by: &By,
    caller: &str,
    word: &Word,
) -> Result<(), Refusal> {
    let id = game.to_string();
    {
        let lobby = state.lobby.lock();
        let table = lobby
            .games
            .get(&id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        same_match(ranked_match(table), word)?;
        if table.state != crate::lobby::LobbyState::Playing {
            return Err(err(StatusCode::CONFLICT, "that game is not running"));
        }
        if let Some(why) = close_barred(table, caller) {
            return Err(err(StatusCode::CONFLICT, why.saying()));
        }
    }
    crate::moderation::close(state, &id, "Stopped by the administration", by.clone()).await
}
