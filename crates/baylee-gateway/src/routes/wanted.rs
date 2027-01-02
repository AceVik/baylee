//! What an account's decks at Baylee Central wait for: `PUT /cards/wanted`
//! (`docs/protocol/orders.md` §"Wanted cards").
//!
//! Those decks are encrypted, so this gateway cannot read which cards are missing
//! in them, and a card nobody knows of is not built first. The account's client
//! says the cards, all its decks together: no deck, no title and no number. The
//! answer is only ever read as a sum (`manage/wanted.rs`).

use axum::Router;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Json;
use axum::routing::put;
use baylee_core::ids::CardIndex;
use baylee_db::wanted::MOST;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{ErrorBody, Shared, err};

/// 200 cards take a third of it.
const MAX_BODY: usize = 4 * 1024;

pub(crate) fn routes() -> Router<Shared> {
    Router::new().route(
        "/cards/wanted",
        put(tell).layer(DefaultBodyLimit::max(MAX_BODY)),
    )
}

/// `PUT /cards/wanted`.
/// @openapi
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WantedTold {
    /// @description Their `CardIndex`es, in any order, at most 200. One that is
    /// no card, or that games take, is left out without a word.
    cards: Vec<u32>,
}

/// What of `cards` is kept: each card once, and only those no game takes. The
/// list comes from outside, and what is kept of it is counted for everybody.
fn missing(mut cards: Vec<u32>) -> Vec<u32> {
    cards.sort_unstable();
    cards.dedup();
    cards.retain(|card| waits(*card));
    cards
}

/// Whether `card` is one that no game takes yet.
pub(crate) fn waits(card: u32) -> bool {
    let card = CardIndex::new(card);
    baylee_cards::known(card).is_some() && !baylee_cards::plays(card)
}

/// `PUT /cards/wanted`: the cards this account's decks at Central wait for.
///
/// @route PUT /cards/wanted
/// @scope public
/// @operation-id `tell_wanted_cards`
/// @summary Say which cards the account's decks at Baylee Central wait for
/// @description Decks kept at Baylee Central are encrypted, so a gateway cannot
/// see which cards are missing in them. The client says the cards that no game
/// takes yet, all decks together, and nothing else: no deck, no title and no
/// number of copies. The list takes the place of the one before, an empty one
/// deletes it, and one that is not renewed for 90 days is deleted. It is only
/// ever shown as a sum over all accounts.
/// @tag Decks
/// @security bearer
/// @body `$WantedTold` "The cards"
/// @return 204: "Kept"
/// @return 400: `$ErrorBody` "More than 200 cards"
/// @return 403: `$ErrorBody` "The session is a guest's or not Baylee Central's"
/// @return 413: "The body is over 4 KiB"
/// @return 429: `$ErrorBody` "More than 30 lists of this account in an hour"
/// @insert `SessionRefusals`
async fn tell(
    State(state): State<Shared>,
    headers: HeaderMap,
    Json(told): Json<WantedTold>,
) -> Result<StatusCode, (StatusCode, Json<ErrorBody>)> {
    let session = crate::authed_session(&state, &headers).await?;
    if session.guest || !session.central {
        return Err(err(
            StatusCode::FORBIDDEN,
            "only for an account that keeps its decks at Baylee Central",
        ));
    }
    let account = Uuid::parse_str(&session.account_id)
        .map_err(|_| err(StatusCode::UNAUTHORIZED, "invalid or expired token"))?;
    if !state.wanted.allow(&session.account_id) {
        return Err(err(
            StatusCode::TOO_MANY_REQUESTS,
            "too many lists of cards this hour",
        ));
    }
    if told.cards.len() > MOST {
        return Err(err(StatusCode::BAD_REQUEST, "at most 200 cards"));
    }
    let today = OffsetDateTime::now_utc().date();
    baylee_db::wanted::tell(&state.db, account, &missing(told.cards), today)
        .await
        .map_err(|e| crate::db_down(&e.into()))?;
    Ok(StatusCode::NO_CONTENT)
}

/// Deletes the lists no account renewed for 90 days.
pub(crate) async fn sweep(state: &Shared) {
    let today = OffsetDateTime::now_utc().date();
    match baylee_db::wanted::sweep(&state.db, today).await {
        Ok(0) => {}
        Ok(swept) => tracing::debug!(swept, "old lists of wanted cards swept"),
        Err(e) => tracing::warn!("old lists of wanted cards were not swept: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn of_a_hostile_list_only_cards_no_game_takes_are_kept() {
        let index = |name| baylee_cards::decks::known_by_name(name).unwrap().get();
        let (orb, star) = (index("Chaos Orb"), index("Falling Star"));
        let past = u32::try_from(baylee_cards_index::ROWS.len()).unwrap();
        let ante = baylee_cards_index::ROWS
            .iter()
            .find(|row| row.name == "Contract from Below")
            .unwrap()
            .index
            .get();
        let told = vec![
            star,
            orb,
            orb,
            index("Forest"),
            ante,
            past,
            i32::MAX as u32 + 1,
            u32::MAX,
        ];
        let mut kept = vec![orb, star];
        kept.sort_unstable();
        assert_eq!(missing(told), kept);
        assert!(missing(vec![index("Forest"); MOST]).is_empty());
    }
}
