//! `POST /ranked/check`: would this gateway take the deck, asked before the
//! queue.
//!
//! A player's own gateway may have no card table, or an old one, and the duel
//! is played elsewhere. Their client asks the official gateway here, so that
//! a deck its host would refuse is refused before anybody is matched, with the
//! host's reasons (`docs/protocol/ranked.md` §"Checking a deck before the
//! queue").
//!
//! For anybody, because a player has no session here: it answers about the
//! deck it is sent and about nothing else, keeps nothing and logs nothing.

use super::{Failure, RankedDeck, deck};
use crate::{Json, Shared, State, StatusCode, auth, err};
use axum::extract::ConnectInfo;
use axum::http::{HeaderMap, header};
use axum::response::{IntoResponse, Response};
use std::net::SocketAddr;
use std::time::Duration;

/// How many decks an address may have checked in [`WINDOW`].
const CHECKS: usize = 30;
const WINDOW: Duration = Duration::from_secs(60);
/// Decks checked at the same moment, whoever asks.
const AT_ONCE: usize = 8;

/// What this open door costs at most. Its own budget, apart from the
/// admission of matched players: a flood here takes nothing from them.
pub(crate) struct Budget {
    asks: auth::RateLimiter,
    slots: tokio::sync::Semaphore,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            asks: auth::RateLimiter::new(WINDOW, CHECKS),
            slots: tokio::sync::Semaphore::new(AT_ONCE),
        }
    }
}

/// @route POST /ranked/check
/// @scope public
/// @operation-id `checkRankedDeck`
/// @summary Would this gateway take the deck in a ranked duel
/// @description The check a host runs on a registered deck, before the queue:
/// the format's rules and list, the gateway's card blocks and the scripts of
/// its build. For anybody: no session, no cookie. The deck is not kept.
/// @tag Ranked
/// @body `$RankedDeck` "The deck as it would be registered"
/// @return 200: `$RankedCheck` "Whether it is taken, and every reason if not"
/// @return 400: `$ErrorBody` "Not a ranked format"
/// @return 429: `$ErrorBody` "More than thirty decks in a minute from this address (an IPv6 /64 counts as one), or too many at this moment"
/// @return-header 429 Retry-After: u64 "Seconds to wait"
/// @return 503: `$ErrorBody` "This gateway has no card table to check against, or its database is unavailable"
pub(crate) async fn check(
    State(state): State<Shared>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<RankedDeck>,
) -> Response {
    let budget = &state.ranked.checks;
    let ip = crate::rate_limit_ip(&state.trusted_proxies, addr.ip(), &headers);
    if !budget.asks.allow(&ip) {
        return busy("60");
    }
    let Ok(_slot) = budget.slots.try_acquire() else {
        return busy("2");
    };
    match answer(&state, &body).await {
        Ok(said) => Json(said).into_response(),
        Err(refused) => refused.into_response(),
    }
}

async fn answer(
    state: &Shared,
    body: &RankedDeck,
) -> Result<baylee_cardtext::RankedCheck, Failure> {
    let format = body.format()?;
    deck::check(
        state,
        format,
        [&body.cards, &body.sideboard, &body.commanders],
    )
    .await
}

fn busy(wait: &'static str) -> Response {
    let (status, body) = err(StatusCode::TOO_MANY_REQUESTS, "too many requests");
    (status, [(header::RETRY_AFTER, wait)], body).into_response()
}
