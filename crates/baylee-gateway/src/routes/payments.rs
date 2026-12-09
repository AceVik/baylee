//! Payment samples (`docs/protocol.md` §"Payment samples"): the payments
//! players confirmed at a table, as their clients described them, kept to
//! make the client's auto-tap better.
//!
//! The gateway runs no rules and cannot tell a true sample from an invented
//! one. What it holds a sample to is its shape and its bounds
//! ([`PaymentSample::check`], with the cost read as mana notation), a body
//! of at most [`payments::MAX_BYTES`], and an allowance an hour, for each
//! account and for the gateway as a whole, so that no account and no crowd
//! of them can fill the store. A guest's session is refused: a guest is made
//! with one request, so its allowance would bound nothing. The row it keeps
//! names no account, game or time, and the account is not logged.

use std::time::Duration;

use axum::body::Bytes;
use baylee_protocol::payments::{self, PaymentSample};

use crate::{
    ErrorBody, HeaderMap, Json, Shared, State, StatusCode, auth::RateLimiter, authed_session,
    db_down, err,
};

/// How many samples one account may send in an hour. A long game is some
/// sixty payments; this is a few games an hour of them.
pub(crate) const PER_ACCOUNT: usize = 300;

/// How many samples the gateway takes in an hour from everybody together:
/// at most some forty megabytes an hour, however many accounts send them.
pub(crate) const IN_ALL: usize = 5_000;

/// The hour both allowances count.
const HOUR: Duration = Duration::from_secs(3600);

/// The key the whole gateway's allowance counts under.
const EVERYBODY: &str = "";

/// What has been sent in the last hour, in memory only.
pub(crate) struct Allowance {
    per_account: RateLimiter,
    in_all: RateLimiter,
}

impl Default for Allowance {
    fn default() -> Self {
        Self {
            per_account: RateLimiter::new(HOUR, PER_ACCOUNT),
            in_all: RateLimiter::new(HOUR, IN_ALL),
        }
    }
}

impl Allowance {
    /// Whether `account` may send one more, counting it when so. The
    /// account's own allowance is asked first, so a refusal by the whole
    /// gateway's costs the account nothing.
    fn allow(&self, account: &str) -> bool {
        if !self.per_account.allow(account) {
            return false;
        }
        if self.in_all.allow(EVERYBODY) {
            return true;
        }
        self.per_account.give_back(account);
        false
    }
}

/// Reads and checks one sample: `None` with the refusal's sentence when it
/// is not JSON of its shape, breaks a bound, or its cost is not mana
/// notation.
fn read(body: &[u8]) -> Result<PaymentSample, &'static str> {
    let sample: PaymentSample = serde_json::from_slice(body).map_err(|_| "not a payment sample")?;
    sample.check().map_err(payments::Unfit::says)?;
    if sample.cost.parse::<baylee_core::mana::ManaCost>().is_err() {
        return Err(payments::Unfit::Cost.says());
    }
    Ok(sample)
}

/// Keeps one payment a player confirmed at the table.
///
/// @route POST /training/payments
/// @scope public
/// @summary Keep a payment sample
/// @description One payment the player confirmed at a table: what was owed,
/// the sources that could pay it, the taps the client suggested, the taps
/// paid after the player's corrections and the sources the player struck,
/// for making the client's auto-tap better. Cards are named by their rules
/// identity; nothing names an account, game, seat or time, and the gateway
/// keeps the sample without one. At most 8 KiB, 300 an hour for an account
/// and 5000 an hour for the whole gateway; a guest's session is refused.
/// @tag Training
/// @security bearer
/// @insert `SessionRefusals`
/// @body `$PaymentSample` "The payment, as the client saw it"
/// @return 204: "Kept"
/// @return 400: `$ErrorBody` "Not a payment sample of this format, or one over its bounds"
/// @return 403: `$ErrorBody` "A guest's session"
/// @return 413: `$ErrorBody` "Over 8 KiB"
/// @return 429: `$ErrorBody` "Over the account's or the gateway's allowance for the hour"
pub(crate) async fn keep_payment(
    State(state): State<Shared>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<StatusCode, (StatusCode, Json<ErrorBody>)> {
    let session = authed_session(&state, &headers).await?;
    if session.guest {
        return Err(err(StatusCode::FORBIDDEN, "guests send no samples"));
    }
    if !state.payment_samples.allow(&session.account_id) {
        return Err(err(
            StatusCode::TOO_MANY_REQUESTS,
            "too many samples this hour",
        ));
    }
    if body.len() > payments::MAX_BYTES {
        return Err(err(StatusCode::PAYLOAD_TOO_LARGE, "sample too large"));
    }
    let sample = read(&body).map_err(|why| err(StatusCode::BAD_REQUEST, why))?;
    // Written back from what was read, so the row holds only what the shape
    // names, in the gateway's own spelling.
    let json =
        serde_json::to_string(&sample).map_err(|_| err(StatusCode::BAD_REQUEST, "unwritable"))?;
    baylee_db::payments::keep(
        &state.db,
        i16::try_from(sample.format).unwrap_or(i16::MAX),
        &json,
    )
    .await
    .map_err(|e| db_down(&anyhow::Error::from(e)))?;
    Ok(StatusCode::NO_CONTENT)
}

/// The route, with its body limit.
pub(crate) fn routes() -> axum::Router<Shared> {
    axum::Router::new().route(
        payments::PATH,
        axum::routing::post(keep_payment)
            .layer(axum::extract::DefaultBodyLimit::max(payments::MAX_BYTES)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> serde_json::Value {
        serde_json::json!({
            "format": 1,
            "planner": 1,
            "paying": "spell",
            "card": {"index": 9, "face": 0},
            "cost": "{1}{G}",
            "pool": [0, 0, 0, 0, 0, 0],
            "life": 20,
            "own_turn": true,
            "sources": [
                {"card": {"index": 7, "face": 0}, "ability": null, "colors": 16, "amount": 1, "priced": false},
                {"card": null, "ability": 0, "colors": 63, "amount": 1, "priced": true}
            ],
            "hand": [],
            "first": [{"source": 0, "color": null}, {"source": 1, "color": 4}],
            "paid": [{"source": 0, "color": null}, {"source": 1, "color": 4}],
            "struck": []
        })
    }

    fn bytes(value: &serde_json::Value) -> Vec<u8> {
        serde_json::to_vec(value).expect("json")
    }

    /// A sample of its shape is read; one with a field it does not know, a
    /// cost that is not mana notation, or a tap that names no source is
    /// refused with the sentence that says which.
    #[test]
    fn a_sample_is_read_only_in_its_own_shape() {
        assert!(read(&bytes(&sample())).is_ok());
        let mut extra = sample();
        extra["player"] = "Alice".into();
        assert_eq!(read(&bytes(&extra)).err(), Some("not a payment sample"));
        let mut cost = sample();
        cost["cost"] = "1}{G".into();
        assert_eq!(
            read(&bytes(&cost)).err(),
            Some(payments::Unfit::Cost.says()),
            "notation's characters that make no cost"
        );
        let mut tap = sample();
        tap["paid"][0]["source"] = 5.into();
        assert_eq!(
            read(&bytes(&tap)).err(),
            Some(payments::Unfit::NoSuchSource.says())
        );
        assert!(read(b"{").is_err());
    }

    /// Each account has its own hour, and the gateway one for all of them;
    /// a refusal by the gateway's leaves the account's untouched.
    #[test]
    fn the_allowance_counts_each_account_and_everybody() {
        let allowance = Allowance {
            per_account: RateLimiter::new(HOUR, 2),
            in_all: RateLimiter::new(HOUR, 3),
        };
        assert!(allowance.allow("a"));
        assert!(allowance.allow("a"));
        assert!(!allowance.allow("a"), "the account's two are spent");
        assert!(allowance.allow("b"));
        assert!(!allowance.allow("c"), "the gateway's three are spent");
        assert!(
            !allowance.per_account.spent("c"),
            "and the account that was refused by them kept its own"
        );
    }
}
