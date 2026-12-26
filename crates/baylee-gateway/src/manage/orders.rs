//! What every order of an administrator goes through: its body, and the token
//! Baylee Central signed for this very order. Central looks at the account, its
//! session and its right when it signs; the token names this session and the one
//! thing the order is about, is good for [`super::FRESH_SECS`] seconds and once.

use axum::body::Bytes;
use axum::http::StatusCode;
use central_crypto::jwt::OrderClaim;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use zeroize::Zeroizing;

use super::{FRESH_SECS, secret};
use crate::admin::Refusal;
use crate::central::{Administrator, Word};
use crate::moderation::By;
use crate::{Shared, auth, err};

/// An order that is about the thing in its address and says no more.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Just {
    /// @description A token Baylee Central signed for exactly this order from
    /// this session within the last 30 seconds, not used before.
    /// @openapi type: string
    #[serde(deserialize_with = "secret")]
    pub(super) token: Zeroizing<String>,
}

/// Reads an order; `shape` says what it should have been.
pub(super) fn read<T: DeserializeOwned>(body: &Bytes, shape: &'static str) -> Result<T, Refusal> {
    serde_json::from_slice(body).map_err(|_| err(StatusCode::BAD_REQUEST, shape))
}

/// Counts one order of `admin` and asks for Central's word of this moment on
/// their session and this order. The same count as ending and following games.
pub(super) async fn ordered(
    state: &Shared,
    admin: &Administrator,
    token: &str,
    order: OrderClaim,
) -> Result<Word, Refusal> {
    if !state.manage.acts.allow(&auth::hex_lower(admin.live.key())) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many attempts"));
    }
    match crate::central::orders(state, &admin.live, token, FRESH_SECS, order).await {
        Ok(Some(word)) => Ok(word),
        Ok(None) | Err(StatusCode::UNAUTHORIZED) => Err(err(
            StatusCode::FORBIDDEN,
            "Baylee Central did not confirm your right to order this just now",
        )),
        Err(status) => Err(err(status, "Baylee Central's keys are not here yet")),
    }
}

/// Who orders, for the store and the audit.
pub(super) fn by(admin: &Administrator) -> By {
    By {
        admin: admin.central.clone(),
        door: "client",
    }
}

/// The id in an address, or that there is no such `what`.
pub(super) fn id_of(text: &str, what: &'static str) -> Result<uuid::Uuid, Refusal> {
    uuid::Uuid::parse_str(text).map_err(|_| err(StatusCode::NOT_FOUND, what))
}
