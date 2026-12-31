//! `POST /games/{game}/mana` (`docs/protocol/records.md` §"Mana payments
//! for training", #574): the lines of a player's mana stream, kept beside
//! the game's record for the Mana-AI.
//!
//! The gateway runs no rules and cannot tell a true payment from an
//! invented one. What it holds a batch to is its contract, shape and bounds
//! ([`Batch::check`], with every cost read as mana notation), a body of at
//! most [`mana::MAX_BATCH_BYTES`], the seat the account sat at in that game,
//! and an allowance an hour for each account and for the gateway as a
//! whole. It writes each line back from what it read, so a field the
//! contract does not name is not kept.
//!
//! The stream's head is the gateway's own: the player as HMAC-SHA256 of the
//! account id under `BAYLEE_TRAINING_KEY`, the account's recorded games
//! before this one, the seat's kind, the client the first batch named, and
//! the terms of use the session accepted (the owner's decision of
//! 09.12.2026: the collection is always on, under the terms and their AI
//! training policy). Without a training key the route answers `404`, and a
//! client stops sending for that game.

use std::time::Duration;

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use baylee_protocol::mana::{self, Batch, Consent, Head, Line, Player, SeatKind};
use baylee_protocol::mana_compare;
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

use crate::{ErrorBody, Shared, auth::RateLimiter, err};

type Refusal = (StatusCode, Json<ErrorBody>);

/// How many batches one account may send in an hour: a client sends one a
/// payment or two, and a long game has some sixty.
pub(crate) const PER_ACCOUNT: usize = 600;

/// How many batches the gateway takes in an hour from everybody together:
/// at most some 1.3 GB an hour of the largest batches, however many
/// accounts send them, and far less in practice.
pub(crate) const IN_ALL: usize = 20_000;

/// How many comparison batches (`mana_compare_v1`) one account may send in an
/// hour: a client sends one a minute at most, and a game rarely needs more
/// than a handful. They also count against [`PER_ACCOUNT`] and [`IN_ALL`].
pub(crate) const COMPARE_PER_ACCOUNT: usize = 30;

/// The hour both allowances count.
const HOUR: Duration = Duration::from_secs(3600);

/// The key the whole gateway's allowance counts under.
const EVERYBODY: &str = "";

/// The collection's key and what has been sent in the last hour, in memory.
pub(crate) struct Training {
    /// SHA-256 of `BAYLEE_TRAINING_KEY`; `None`: this gateway collects no
    /// streams.
    key: Option<[u8; 32]>,
    per_account: RateLimiter,
    in_all: RateLimiter,
    compare_per_account: RateLimiter,
}

impl Training {
    /// From `BAYLEE_TRAINING_KEY`: unset or empty collects nothing.
    ///
    /// # Errors
    ///
    /// A key shorter than 32 characters, or one that is another of the
    /// gateway's secrets (`others`): a pseudonym under a guessable or shared
    /// key is a name.
    pub(crate) fn from_env(value: Option<&str>, others: &[Option<&str>]) -> Result<Self, String> {
        let key = match value.map(str::trim).filter(|v| !v.is_empty()) {
            None => None,
            Some(value) if value.len() < 32 => {
                return Err("BAYLEE_TRAINING_KEY: at least 32 characters".to_owned());
            }
            Some(value) if others.iter().flatten().any(|other| *other == value) => {
                return Err("BAYLEE_TRAINING_KEY: a secret of its own, not another's".to_owned());
            }
            Some(value) => {
                let mut digest = Sha256::new();
                digest.update(b"baylee training player key\0");
                digest.update(value.as_bytes());
                Some(digest.finalize().into())
            }
        };
        Ok(Self {
            key,
            per_account: RateLimiter::new(HOUR, PER_ACCOUNT),
            in_all: RateLimiter::new(HOUR, IN_ALL),
            compare_per_account: RateLimiter::new(HOUR, COMPARE_PER_ACCOUNT),
        })
    }

    /// Whether this gateway collects streams.
    pub(crate) const fn on(&self) -> bool {
        self.key.is_some()
    }

    /// The player key of `account_id`: HMAC-SHA256 under the training key,
    /// in hex; `None` without one.
    pub(crate) fn player_key(&self, account_id: &str) -> Option<String> {
        self.key
            .as_ref()
            .map(|key| crate::report::hex(&crate::report::hmac_sha256(key, account_id.as_bytes())))
    }

    /// Whether `account` may send one more batch, counting it when so; a
    /// refusal by the whole gateway's allowance costs the account nothing.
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

    /// [`Self::allow`], and the tighter allowance of comparison batches; a
    /// refusal by the shared allowances gives that one back.
    fn allow_compare(&self, account: &str) -> bool {
        if !self.compare_per_account.allow(account) {
            return false;
        }
        if self.allow(account) {
            return true;
        }
        self.compare_per_account.give_back(account);
        false
    }
}

/// Reads and checks one batch: the refusal's sentence when it is not JSON
/// of the contract's shape, breaks a bound, or a cost is not mana notation.
fn read(body: &[u8]) -> Result<Batch, &'static str> {
    let batch: Batch =
        serde_json::from_slice(body).map_err(|_| "not a batch of mana_payment_v1")?;
    batch.check().map_err(mana::Unfit::says)?;
    let notation = |cost: &str| cost.parse::<baylee_core::mana::ManaCost>().is_ok();
    for line in &batch.lines {
        if let Line::Payment(payment) = line {
            let converters = payment
                .sources
                .iter()
                .filter_map(|s| s.converter.as_ref())
                .all(|c| notation(&c.cost));
            if !notation(&payment.cost) || !converters {
                return Err("a cost is not mana notation");
            }
        }
    }
    Ok(batch)
}

/// What the route answers a kept batch, or one past the stream's end.
/// @openapi
#[derive(serde::Serialize)]
pub(crate) struct KeptBody {
    /// @description How many lines the seat's stream holds now: where the
    /// next batch starts.
    kept: u32,
}

/// Keeps a batch of a player's mana stream.
///
/// @route POST /games/{game}/mana
/// @scope public
/// @summary Keep lines of a mana stream
/// @description Lines of the caller's own seat's mana stream for the
/// Mana-AI (#574, contract `mana_payment_v1`): each payment's suggestion,
/// the sources as the client read them, how each tap was made, the
/// corrections and their times, joined to the game's record by the record
/// lines the engine told the seat. The gateway writes the stream's head
/// (a pseudonymous player key, the games played before, the terms it was
/// kept under). At most 64 KiB and 32 lines, 2,000 lines a stream, 600
/// batches an hour for an account and 20,000 for the whole gateway.
/// @tag Training
/// @security bearer
/// @insert `SessionRefusals`
/// @no-infer
/// @path-param game: String "The game's id"
/// @body `$Batch` "Lines of the stream, from index `from`"
/// @return 200: `$KeptBody` "Kept; how many lines the stream holds"
/// @return 400: `$ErrorBody` "Not a batch of the contract, or one over its bounds"
/// @return 403: `$ErrorBody` "The account did not sit at that seat of that game; or it is banned (`ban`) or must accept the terms in force first (`terms_required`)"
/// @return 404: `$ErrorBody` "This gateway collects no mana streams"
/// @return 409: `$KeptBody` "The batch starts past the stream's end; nothing was kept"
/// @return 413: `$ErrorBody` "Over 64 KiB"
/// @return 429: `$ErrorBody` "Over the account's or the gateway's allowance for the hour"
pub(crate) async fn keep_mana(
    State(state): State<Shared>,
    Path(game): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<(StatusCode, Json<KeptBody>), Refusal> {
    if !state.training.on() {
        return Err(err(StatusCode::NOT_FOUND, "no mana streams are kept here"));
    }
    let session = crate::authed_session(&state, &headers).await?;
    if !state.training.allow(&session.account_id) {
        return Err(err(
            StatusCode::TOO_MANY_REQUESTS,
            "too many mana batches this hour",
        ));
    }
    if body.len() > mana::MAX_BATCH_BYTES {
        return Err(err(StatusCode::PAYLOAD_TOO_LARGE, "batch too large"));
    }
    let batch = read(&body).map_err(|why| err(StatusCode::BAD_REQUEST, why))?;
    let account = Uuid::parse_str(&session.account_id)
        .map_err(|_| err(StatusCode::UNAUTHORIZED, "invalid or expired token"))?;
    // A game id is the gateway's own UUID: anything else names no game.
    if Uuid::parse_str(&game).is_err() {
        return Err(err(StatusCode::FORBIDDEN, "not a seat of yours"));
    }
    let db = &state.db;
    let db_down = |e: sea_orm::DbErr| crate::db_down(&anyhow::Error::from(e));
    if !baylee_db::mana::seated(db, &game, batch.seat, account)
        .await
        .map_err(db_down)?
    {
        return Err(err(StatusCode::FORBIDDEN, "not a seat of yours"));
    }
    let opening = if baylee_db::mana::kept(db, &game, batch.seat)
        .await
        .map_err(db_down)?
        .is_some()
    {
        None
    } else {
        let player_key = state
            .training
            .player_key(&session.account_id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no mana streams are kept here"))?;
        let games_before = baylee_db::mana::games_before(db, &game, account)
            .await
            .map_err(db_down)?;
        let head = Head {
            contract: mana::CONTRACT.to_owned(),
            game: game.clone(),
            seat: batch.seat,
            client: batch.client.clone(),
            player: Player {
                key: Some(player_key.clone()),
                games_before,
                // The game client writes the stream, and only for its own
                // seat: a person's. A house, net or model seat writes none.
                seat_kind: SeatKind::Human,
            },
            consent: Consent {
                basis: "terms".to_owned(),
                terms: state.terms.current().map(|terms| terms.version.clone()),
            },
        };
        let head = serde_json::to_string(&head)
            .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "an unwritable head"))?;
        Some(baylee_db::mana::Opening { player_key, head })
    };
    let lines = batch
        .lines
        .iter()
        .map(serde_json::to_string)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| err(StatusCode::BAD_REQUEST, "an unwritable line"))?;
    match baylee_db::mana::keep(db, &game, batch.seat, opening.as_ref(), batch.from, &lines)
        .await
        .map_err(db_down)?
    {
        baylee_db::mana::Kept::Lines(kept) => Ok((StatusCode::OK, Json(KeptBody { kept }))),
        baylee_db::mana::Kept::Gap(kept) => Ok((StatusCode::CONFLICT, Json(KeptBody { kept }))),
        // A stream that went between the look and the write: its record
        // went with it.
        baylee_db::mana::Kept::NoStream => Err(err(StatusCode::FORBIDDEN, "not a seat of yours")),
    }
}

/// Reads and checks one comparison batch: the refusal's sentence when it is
/// not JSON of the contract's shape or breaks a bound.
fn read_compare(body: &[u8]) -> Result<mana_compare::Batch, &'static str> {
    let batch: mana_compare::Batch =
        serde_json::from_slice(body).map_err(|_| "not a batch of mana_compare_v1")?;
    batch.check()?;
    Ok(batch)
}

/// Keeps a batch of the Mana-AI's comparison data.
///
/// @route POST /games/{game}/mana/compare
/// @scope public
/// @summary Keep a mana comparison batch
/// @description Counts and a few samples of where the client's Mana-net and
/// the heuristic planner parted in a payment (contract `mana_compare_v1`),
/// of the caller's own seat; a sibling of the mana stream
/// (`POST /games/{game}/mana`) with the same gate: no training key, `404`.
/// The gateway attaches the same pseudonymous player key and terms version.
/// At most 8 samples and 48 KiB a batch, 40 batches and 200 samples a seat
/// of a game, 30 batches an hour for an account; they also count against the
/// mana stream's allowances.
/// @tag Training
/// @security bearer
/// @insert `SessionRefusals`
/// @no-infer
/// @path-param game: String "The game's id"
/// @body `{ type: object, additionalProperties: true }` "A `mana_compare_v1` batch (`docs/protocol.md`)"
/// @return 200: `$KeptBody` "Kept"
/// @return 400: `$ErrorBody` "Not a batch of the contract, or one over its bounds"
/// @return 403: `$ErrorBody` "The account did not sit at that seat of that game; or it is banned (`ban`) or must accept the terms in force first (`terms_required`)"
/// @return 404: `$ErrorBody` "This gateway collects no mana data"
/// @return 409: `$ErrorBody` "The seat's share of this game is full; nothing was kept"
/// @return 413: `$ErrorBody` "Over 48 KiB"
/// @return 429: `$ErrorBody` "Over the account's or the gateway's allowance for the hour"
pub(crate) async fn keep_mana_compare(
    State(state): State<Shared>,
    Path(game): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<(StatusCode, Json<KeptBody>), Refusal> {
    if !state.training.on() {
        return Err(err(StatusCode::NOT_FOUND, "no mana data is kept here"));
    }
    let session = crate::authed_session(&state, &headers).await?;
    if !state.training.allow_compare(&session.account_id) {
        return Err(err(
            StatusCode::TOO_MANY_REQUESTS,
            "too many mana batches this hour",
        ));
    }
    if body.len() > mana_compare::MAX_BATCH_BYTES {
        return Err(err(StatusCode::PAYLOAD_TOO_LARGE, "batch too large"));
    }
    let batch = read_compare(&body).map_err(|why| err(StatusCode::BAD_REQUEST, why))?;
    let account = Uuid::parse_str(&session.account_id)
        .map_err(|_| err(StatusCode::UNAUTHORIZED, "invalid or expired token"))?;
    if Uuid::parse_str(&game).is_err() {
        return Err(err(StatusCode::FORBIDDEN, "not a seat of yours"));
    }
    let db = &state.db;
    let db_down = |e: sea_orm::DbErr| crate::db_down(&anyhow::Error::from(e));
    if !baylee_db::mana::seated(db, &game, batch.seat, account)
        .await
        .map_err(db_down)?
    {
        return Err(err(StatusCode::FORBIDDEN, "not a seat of yours"));
    }
    let player_key = state
        .training
        .player_key(&session.account_id)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no mana data is kept here"))?;
    let unwritable = |_| err(StatusCode::BAD_REQUEST, "an unwritable batch");
    let row = baylee_db::mana_compare::Row {
        seat: batch.seat,
        player_key,
        terms: state.terms.current().map(|terms| terms.version.clone()),
        client: serde_json::to_string(&batch.client).map_err(unwritable)?,
        model: batch.model.clone(),
        mode: batch.mode.clone(),
        format: batch.format,
        seats: batch.seats,
        counts: serde_json::to_string(&batch.counts).map_err(unwritable)?,
        samples: serde_json::to_string(&batch.samples).map_err(unwritable)?,
        n_samples: u32::try_from(batch.samples.len()).unwrap_or(u32::MAX),
    };
    match baylee_db::mana_compare::keep(
        db,
        &game,
        &row,
        mana_compare::MAX_BATCHES_PER_SEAT,
        mana_compare::MAX_SAMPLES_PER_SEAT,
    )
    .await
    .map_err(db_down)?
    {
        baylee_db::mana_compare::Kept::Kept => Ok((
            StatusCode::OK,
            Json(KeptBody {
                kept: row.n_samples,
            }),
        )),
        baylee_db::mana_compare::Kept::Full => Err(err(
            StatusCode::CONFLICT,
            "this seat's share of the game is full",
        )),
    }
}

/// The route, with its body limit.
pub(crate) fn routes() -> axum::Router<Shared> {
    // The pattern written out, as the API documents read it
    // (`mana::ROUTE`, which a test holds to `mana::path`).
    axum::Router::new()
        .route(
            "/games/{game}/mana",
            axum::routing::post(keep_mana)
                .layer(axum::extract::DefaultBodyLimit::max(mana::MAX_BATCH_BYTES)),
        )
        .route(
            "/games/{game}/mana/compare",
            axum::routing::post(keep_mana_compare).layer(axum::extract::DefaultBodyLimit::max(
                mana_compare::MAX_BATCH_BYTES,
            )),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn batch() -> serde_json::Value {
        serde_json::json!({
            "contract": "mana_payment_v1",
            "seat": 1,
            "from": 0,
            "client": {"build": "0.3.4", "planner": "manaplan", "planner_revision": 1},
            "lines": [{
                "kind": "payment", "id": 0, "t": 10,
                "for": {"what": "spell", "object": 412, "card": {"index": 9, "face": 0}},
                "route": "tap_first", "offered": "castable", "after_n": 3,
                "cost": "{1}{G}", "pool": [0, 0, 0, 0, 0, 0], "life": 20, "own_turn": true,
                "suggestion": [{"source": 51, "tap": "intrinsic", "color": null, "second": null}],
                "sources": [{"id": 51, "card": null, "tap": "intrinsic", "colors": "G", "amount": 1,
                             "bundle": false, "priced": false, "snow": false, "dear": null,
                             "converter": null, "bonus": "", "fodder": null, "preserve": 0}],
                "hand": [], "struck": [],
                "taps": [{"source": 51, "tap": "intrinsic", "color": null, "second": null,
                          "how": "plan", "n": 4}],
                "paid_n": [4, 5], "result": "taken_whole",
                "times": {"first_touch": null, "pay": 300, "first_tap": 320, "done": 350},
                "events": [{"dt": 0, "e": "shown"}, {"dt": 300, "e": "pay"}]
            }]
        })
    }

    fn bytes(value: &serde_json::Value) -> Vec<u8> {
        serde_json::to_vec(value).expect("json")
    }

    /// A batch of the contract is read; a field it does not name, a cost
    /// that is not mana notation, another contract or too many lines are
    /// refused with the sentence that says which.
    #[test]
    fn a_batch_is_read_only_in_its_contract() {
        assert!(read(&bytes(&batch())).is_ok());
        let mut extra = batch();
        extra["lines"][0]["player"] = "Alice".into();
        assert_eq!(
            read(&bytes(&extra)).err(),
            Some("not a batch of mana_payment_v1")
        );
        let mut cost = batch();
        cost["lines"][0]["cost"] = "1}{G".into();
        assert_eq!(
            read(&bytes(&cost)).err(),
            Some("a cost is not mana notation")
        );
        let mut contract = batch();
        contract["contract"] = "mana_payment_v0".into();
        assert_eq!(
            read(&bytes(&contract)).err(),
            Some(mana::Unfit::Contract.says())
        );
        let mut empty = batch();
        empty["lines"] = serde_json::json!([]);
        assert_eq!(
            read(&bytes(&empty)).err(),
            Some(mana::Unfit::TooMany.says())
        );
        assert!(read(b"{").is_err());
    }

    /// The key: none collects nothing; a short one or one shared with
    /// another secret refuses startup; the same account is the same key,
    /// another account another, and neither is the account's id.
    #[test]
    fn the_training_key_makes_one_pseudonym_an_account() {
        assert!(!Training::from_env(None, &[]).unwrap().on());
        assert!(!Training::from_env(Some("  "), &[]).unwrap().on());
        assert!(Training::from_env(Some("short"), &[]).is_err());
        let secret = "a training key of more than thirty-two characters";
        assert!(Training::from_env(Some(secret), &[Some(secret)]).is_err());
        let training = Training::from_env(Some(secret), &[None, Some("other")]).unwrap();
        assert!(training.on());
        let account = "019b0000-0000-7000-8000-000000000001";
        let key = training.player_key(account).unwrap();
        assert_eq!(key.len(), 64);
        assert!(key.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_eq!(training.player_key(account), Some(key.clone()));
        assert_ne!(
            training.player_key("019b0000-0000-7000-8000-000000000002"),
            Some(key.clone())
        );
        assert!(!key.contains("019b"));
        let other = Training::from_env(Some(&format!("{secret}!")), &[]).unwrap();
        assert_ne!(
            other.player_key(account),
            Some(key),
            "another key, another pseudonym"
        );
    }

    /// The router serves the pattern the client posts to.
    #[test]
    fn the_route_is_the_contracts() {
        assert_eq!(mana::ROUTE, "/games/{game}/mana");
    }

    /// Each account has its own hour, and the gateway one for all of them.
    #[test]
    fn the_allowance_counts_each_account_and_everybody() {
        let mut training = Training::from_env(None, &[]).unwrap();
        training.per_account = RateLimiter::new(HOUR, 2);
        training.in_all = RateLimiter::new(HOUR, 3);
        assert!(training.allow("a"));
        assert!(training.allow("a"));
        assert!(!training.allow("a"), "the account's two are spent");
        assert!(training.allow("b"));
        assert!(!training.allow("c"), "the gateway's three are spent");
    }

    /// J6 (`MANA-CLIENT-TESTPLAN.md`): an account has 30 comparison batches
    /// an hour, and a batch the payment stream's allowances refuse costs it
    /// none of them.
    #[test]
    fn a_comparison_refused_by_the_shared_allowance_costs_none_of_its_thirty() {
        let mut training = Training::from_env(None, &[]).unwrap();
        training.per_account = RateLimiter::new(HOUR, 2);
        assert!(training.allow("a"));
        assert!(training.allow("a"));
        for _ in 0..50 {
            assert!(
                !training.allow_compare("a"),
                "the account's stream allowance is spent"
            );
        }
        training.per_account = RateLimiter::new(HOUR, PER_ACCOUNT);
        for at in 0..COMPARE_PER_ACCOUNT {
            assert!(training.allow_compare("a"), "comparison {at} of the hour");
        }
        assert!(!training.allow_compare("a"), "the 31st of the hour");
        assert!(training.allow("a"), "the payment stream still has its own");
    }
}
