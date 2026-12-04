//! Authenticated Advent Calendar puzzle verification and gateway-attested
//! reward completion (`POST /v1/advent/complete`).
//!
//! The player submits the `Vec<PlayerAction>` recorded locally while solving an
//! Advent door (`1..=24`). The official gateway replays and verifies the trace
//! deterministically through `baylee_gamehost::advent_puzzles::verify_solution`
//! on a bounded blocking slot (typically <5 ms in release, <35 ms in debug).
//! Only on a verified win does the official gateway attest `(account_id, year,
//! door)` to Baylee Central (`POST /v1/advent/complete` under the bridge token),
//! never trusting a client-supplied account identity.

use crate::central::Bridge;
use crate::{ErrorBody, HeaderMap, Json, Shared, State, StatusCode, auth, authed, err};
use axum::body::Bytes;
use axum::http::header;
use axum::response::IntoResponse;
use baylee_engine::choice::PlayerAction;
use baylee_gamehost::advent_puzzles::{DOORS, MAX_SOLUTION_ACTIONS, verify_solution};
use central_api::advent::{DoorState, Reward};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

type Failure = (StatusCode, Json<ErrorBody>);

const PRIVATE: [(axum::http::HeaderName, &str); 1] = [(header::CACHE_CONTROL, "private, no-store")];

/// Bounds concurrent blocking puzzle verifications so bursts cannot starve the
/// Tokio blocking pool.
static VERIFICATIONS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(8);

/// Client request body for `POST /v1/advent/complete`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CompleteRequest {
    /// Campaign year (e.g. `2026`).
    pub(crate) year: u16,
    /// Advent door number (`1..=24`).
    pub(crate) door: u8,
    /// Recorded player actions from the local Advent puzzle match.
    pub(crate) actions: Vec<PlayerAction>,
}

/// Gateway response body for `POST /v1/advent/complete`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CompleteResponse {
    /// Whether `actions` was deterministically verified as a winning solution.
    pub(crate) verified: bool,
    /// Updated Central door state when verified and attested (`None` if unverified).
    pub(crate) door_state: Option<DoorState>,
    /// Granted (or previously claimed) cosmetic reward when verified (`None` if unverified).
    pub(crate) reward: Option<Reward>,
}

fn validate_request(body: &CompleteRequest) -> Result<(), Failure> {
    if !(2020..=2100).contains(&body.year) {
        return Err(err(StatusCode::BAD_REQUEST, "invalid advent campaign year"));
    }
    if !(1..=DOORS).contains(&body.door) {
        return Err(err(StatusCode::BAD_REQUEST, "invalid advent door"));
    }
    if body.actions.len() > MAX_SOLUTION_ACTIONS {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "too many actions in advent puzzle submission",
        ));
    }
    Ok(())
}

/// Logs why a submission was turned away before its win was attested: the
/// door, the status the player is answered with and the reason; never who
/// asked (`docs/privacy.md` §"Server logs"). A host without `RUST_LOG` logs
/// errors only, so these show where the operator asks for warnings.
fn refused(year: u16, door: u8, status: StatusCode, why: &dyn std::fmt::Display) {
    tracing::warn!(year, door, status = status.as_u16(), %why, "advent: door not credited");
}

/// Logs a verified win that was not credited: the gateway or Central failed a
/// player who solved the door, which the operator must see on any host.
fn failed(year: u16, door: u8, status: StatusCode, why: &dyn std::fmt::Display) {
    tracing::error!(
        year,
        door,
        status = status.as_u16(),
        %why,
        "advent: a verified win was not credited"
    );
}

/// Replays `body.actions` on a bounded blocking slot and, iff Seat 0 wins,
/// forwards the attested completion to Central via `bridge`.
async fn verify_and_complete(
    bridge: Arc<Bridge>,
    account_id: [u8; 16],
    body: CompleteRequest,
    accept_framing: bool,
) -> Result<CompleteResponse, Failure> {
    validate_request(&body)?;
    if !bridge.official() {
        return Err(err(
            StatusCode::FORBIDDEN,
            "advent puzzle completion runs on the official host",
        ));
    }
    let (year, door) = (body.year, body.door);
    let _permit = VERIFICATIONS.try_acquire().map_err(|_| {
        refused(
            year,
            door,
            StatusCode::TOO_MANY_REQUESTS,
            &"all verifier slots busy",
        );
        err(
            StatusCode::TOO_MANY_REQUESTS,
            "advent verification service busy",
        )
    })?;
    let actions = body.actions;
    let count = actions.len();
    let verified = tokio::task::spawn_blocking(move || verify_solution(door, &actions))
        .await
        .map_err(|_| {
            failed(
                year,
                door,
                StatusCode::SERVICE_UNAVAILABLE,
                &"the verifier stopped",
            );
            err(StatusCode::SERVICE_UNAVAILABLE, "advent verifier failed")
        })?
        .map_err(|why| {
            refused(year, door, StatusCode::BAD_REQUEST, &why);
            err(StatusCode::BAD_REQUEST, "invalid advent submission")
        })?;
    if !verified {
        tracing::warn!(
            year,
            door,
            actions = count,
            "advent: the replay of a submitted trace did not win"
        );
        return Ok(CompleteResponse {
            verified: false,
            door_state: None,
            reward: None,
        });
    }
    let attested = bridge
        .complete_advent(account_id, year, door, accept_framing)
        .await
        .map_err(|refusal| {
            let status = refusal.status();
            failed(year, door, status, &refusal);
            let msg = match status {
                StatusCode::CONFLICT => "advent door is locked, expired, or unavailable",
                StatusCode::TOO_MANY_REQUESTS => "central advent service busy",
                StatusCode::FORBIDDEN => "advent puzzle completion runs on the official host",
                StatusCode::UNAUTHORIZED => "gateway advent attestation unauthorized",
                _ => "central advent service unavailable",
            };
            err(status, msg)
        })?;
    Ok(CompleteResponse {
        verified: true,
        door_state: Some(attested.door_state),
        reward: Some(attested.reward),
    })
}

/// Verify a local Advent puzzle win and claim its Central cosmetic reward
/// through the official gateway bridge.
///
/// @route POST /v1/advent/complete
/// @scope public
/// @summary Verify a local Advent puzzle solution and claim its reward
/// @description Replays the submitted `PlayerAction` trace against the deterministic
/// `baylee-engine` Advent preset (`1..=24`). Only on a verified win does the official
/// gateway attest completion for the caller's Central session and return the unlocked
/// cosmetic reward.
/// @tag Central
/// @security bearer
/// @operation-id `complete_advent_puzzle`
/// @insert `SessionRefusals`
/// @body `$AdventCompleteRequest`
/// @return 200: `$AdventCompleteResponse` "Verification outcome and, when verified, the updated door state and cosmetic reward"
/// @return 400: `$ErrorBody` "Invalid campaign year, door number, or oversized action trace"
/// @return 403: `$ErrorBody` "Not the official host or no Central session"
/// @return 409: `$ErrorBody` "Advent door is locked, expired, or unavailable at Central"
/// @return 429: `$ErrorBody` "Too many advent attempts or verification service busy"
pub(crate) async fn complete(
    State(state): State<Shared>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<impl IntoResponse, Failure> {
    // A body this build cannot read (a client newer than its gateway, say)
    // answers as `Json` would, and the log says which kind of body it was.
    let body = read(&body).map_err(|(status, why)| {
        refused(0, 0, status, &why);
        err(status, "invalid advent submission")
    })?;
    let (year, door) = (body.year, body.door);
    let turned = |status: StatusCode, message: &'static str| {
        refused(year, door, status, &message);
        err(status, message)
    };
    let account = authed(&state, &headers).await.inspect_err(|(status, _)| {
        refused(year, door, *status, &"no session at this gateway");
    })?;
    if !state.game_limiter.allow(&account) {
        return Err(turned(
            StatusCode::TOO_MANY_REQUESTS,
            "too many advent attempts",
        ));
    }
    validate_request(&body).inspect_err(|(status, Json(refusal))| {
        refused(year, door, *status, &refusal.error);
    })?;
    let bridge = state
        .central
        .get()
        .filter(|bridge| bridge.official())
        .ok_or_else(|| {
            turned(
                StatusCode::FORBIDDEN,
                "advent puzzle completion runs on the official host",
            )
        })?;
    let bearer = crate::bearer_token(&headers)
        .ok_or_else(|| turned(StatusCode::UNAUTHORIZED, "missing session"))?;
    let live = state
        .sessions
        .by_bearer(&auth::token_digest(bearer), crate::sessions::now())
        .ok_or_else(|| turned(StatusCode::FORBIDDEN, "a Central session is required"))?;
    let signed = live
        .signed()
        .filter(|signed| !signed.admin && signed.ranked_match.is_none())
        .ok_or_else(|| turned(StatusCode::FORBIDDEN, "a Central session is required"))?;
    let accept_framing = true;
    let reply = verify_and_complete(bridge, signed.central, body, accept_framing).await?;
    Ok((PRIVATE, Json(reply)))
}

/// The submission in `body`, read as JSON whatever its `Content-Type` says.
///
/// The 0.3 clients send two: `text/plain` (which `ehttp::Request::post`
/// sets) and `application/json` after it, and axum's `Json` reads the first
/// and answered every door `415` before this route ran (04.12.2026). Nothing
/// rides on the header here: the route answers only a bearer in
/// `Authorization`, which no page of another origin can send without asking
/// first. A body that is not the submission is refused as `Json` refuses it
/// (`400` for broken JSON, `422` for another shape), with the reason in our
/// own words, since serde's text can quote what the sender wrote.
fn read(body: &[u8]) -> Result<CompleteRequest, (StatusCode, &'static str)> {
    serde_json::from_slice(body).map_err(|error| match error.classify() {
        serde_json::error::Category::Data => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "the body is JSON of another shape than this build reads",
        ),
        serde_json::error::Category::Syntax
        | serde_json::error::Category::Eof
        | serde_json::error::Category::Io => (StatusCode::BAD_REQUEST, "the body is not JSON"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Router, extract::Request, routing::post};
    use baylee_account::{Endpoint, Token};
    use baylee_core::ids::{Defender, ObjectId, PlayerId};
    use baylee_engine::choice::Pending;
    use baylee_engine::zone::ZoneLocation;
    use baylee_gamehost::advent_puzzles::launch_local;
    use central_api::advent::{AssetMeta, Finish, Kind, Mime, Text};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use zeroize::Zeroizing;

    fn sample_reward(year: u16, door: u8) -> Reward {
        Reward {
            id: [7u8; 16],
            kind: Kind::Sleeve,
            title: Text {
                de: "Winterstern-Hülle".into(),
                en: "Winter Star Sleeve".into(),
            },
            asset: AssetMeta {
                mat_framing: None,
                tier: Finish::Standard,
                digest: [9u8; 32],
                size: 4096,
                mime: Mime::Webp,
                width: 512,
                height: 716,
            },
            year,
            door,
            earned_at: 1_796_126_400,
        }
    }

    /// Generates a real winning `Vec<PlayerAction>` witness for Door 1 via `baylee-gamehost`.
    fn door_1_winning_actions() -> Vec<PlayerAction> {
        let mut session = launch_local(1).unwrap();
        session.discard_frames();
        let _ = session.pump();
        let p0 = PlayerId::new(0);
        let p1 = PlayerId::new(1);
        let mut actions = Vec::new();
        let mut submit = |s: &mut baylee_gamehost::Session, a: PlayerAction| {
            actions.push(a.clone());
            s.act(p0, a).unwrap();
            if s.needs_pump() {
                let _ = s.pump();
            }
        };
        let find_bf = |s: &baylee_gamehost::Session, name: &str| -> ObjectId {
            let st = s.state();
            st.zones
                .list(ZoneLocation::Battlefield)
                .iter()
                .copied()
                .find(|&id| {
                    st.object(id).is_some_and(|o| {
                        o.controller == p0 && st.names.get(o.characteristics().name) == name
                    })
                })
                .unwrap()
        };
        let mtn = find_bf(&session, "Mountain");
        let bear = find_bf(&session, "Grizzly Bears");
        let bolt = session.state().zones.list(ZoneLocation::Hand(p0))[0];

        submit(
            &mut session,
            PlayerAction::ActivateManaAbility { source: mtn },
        );
        submit(&mut session, PlayerAction::CastSpell { card: bolt });
        submit(
            &mut session,
            PlayerAction::ChooseTargets {
                objects: Vec::new(),
                players: vec![p1],
            },
        );
        while !matches!(session.pending(), Pending::ChooseAttackers { .. }) {
            submit(&mut session, PlayerAction::PassPriority);
        }
        submit(
            &mut session,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bear, Defender::Player(p1))],
            },
        );
        while !matches!(session.pending(), Pending::GameOver(_)) {
            submit(&mut session, PlayerAction::PassPriority);
        }
        actions
    }

    async fn spawn_mock_central(
        expected_bearer: String,
        expected_account: [u8; 16],
        status: StatusCode,
        hits: Arc<AtomicUsize>,
    ) -> Endpoint {
        let app = Router::new().route(
            "/v1/advent/complete",
            post(move |req: Request| {
                let expected_bearer = expected_bearer.clone();
                let hits = Arc::clone(&hits);
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    let headers = req.headers().clone();
                    assert_eq!(
                        headers
                            .get(header::AUTHORIZATION)
                            .and_then(|v| v.to_str().ok()),
                        Some(expected_bearer.as_str())
                    );
                    assert_eq!(
                        headers
                            .get(central_api::PROTOCOL_HEADER)
                            .and_then(|v| v.to_str().ok()),
                        Some(central_api::PROTOCOL_VERSION)
                    );
                    assert_eq!(
                        headers
                            .get(central_api::advent::framing::CAPABILITY_HEADER)
                            .and_then(|v| v.to_str().ok()),
                        Some("1")
                    );
                    let body_bytes = axum::body::to_bytes(req.into_body(), 4096).await.unwrap();
                    let json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
                    let acct: [u8; 16] =
                        serde_json::from_value(json["account_id"].clone()).unwrap();
                    assert_eq!(acct, expected_account);
                    let year = u16::try_from(json["year"].as_u64().unwrap()).unwrap();
                    let door = u8::try_from(json["door"].as_u64().unwrap()).unwrap();
                    if status != StatusCode::OK {
                        return (status, Json(serde_json::json!({ "error": "refused" })))
                            .into_response();
                    }
                    let reply = crate::central::CentralAdventCompletion {
                        door_state: DoorState::Claimed,
                        reward: sample_reward(year, door),
                    };
                    (StatusCode::OK, Json(reply)).into_response()
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Endpoint::development(&format!("http://127.0.0.1:{}", addr.port())).unwrap()
    }

    #[tokio::test]
    async fn verified_win_attests_to_central_with_exact_protocol_and_returns_reward() {
        let token = Token::from_secret_bytes(Zeroizing::new([0xAB; 32]));
        let account = [0x42u8; 16];
        let hits = Arc::new(AtomicUsize::new(0));
        let endpoint = spawn_mock_central(
            token.bearer().as_str().to_owned(),
            account,
            StatusCode::OK,
            Arc::clone(&hits),
        )
        .await;
        let bridge = Bridge::for_test(endpoint, token, true);
        let req = CompleteRequest {
            year: 2026,
            door: 1,
            actions: door_1_winning_actions(),
        };
        let started = std::time::Instant::now();
        let Ok(reply) = verify_and_complete(bridge, account, req, true).await else {
            panic!("verified win succeeds");
        };
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
        assert!(reply.verified);
        assert_eq!(reply.door_state, Some(DoorState::Claimed));
        assert_eq!(reply.reward, Some(sample_reward(2026, 1)));
        assert_eq!(hits.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn unverified_actions_return_false_without_calling_central() {
        let token = Token::from_secret_bytes(Zeroizing::new([0xCD; 32]));
        let account = [0x11u8; 16];
        let hits = Arc::new(AtomicUsize::new(0));
        let endpoint = spawn_mock_central(
            token.bearer().as_str().to_owned(),
            account,
            StatusCode::OK,
            Arc::clone(&hits),
        )
        .await;
        let bridge = Bridge::for_test(endpoint, token, true);
        let req = CompleteRequest {
            year: 2026,
            door: 1,
            actions: vec![PlayerAction::PassPriority],
        };
        let Ok(reply) = verify_and_complete(bridge, account, req, true).await else {
            panic!("unverified solution returns 200 verified=false");
        };
        assert!(!reply.verified);
        assert_eq!(reply.door_state, None);
        assert_eq!(reply.reward, None);
        assert_eq!(
            hits.load(Ordering::SeqCst),
            0,
            "must never attest a failed attempt"
        );
    }

    #[tokio::test]
    async fn non_official_gateway_is_forbidden_before_verification() {
        let token = Token::from_secret_bytes(Zeroizing::new([0xEF; 32]));
        let endpoint = Endpoint::development("http://127.0.0.1:9").unwrap();
        let bridge = Bridge::for_test(endpoint, token, false);
        let req = CompleteRequest {
            year: 2026,
            door: 1,
            actions: door_1_winning_actions(),
        };
        let err = verify_and_complete(bridge, [1u8; 16], req, true)
            .await
            .unwrap_err();
        assert_eq!(err.0, StatusCode::FORBIDDEN);
    }

    /// The body is read whatever its `Content-Type` says (the 0.3 clients
    /// send two), and refused as `Json` would refuse it.
    #[test]
    fn a_submission_is_read_from_the_body_alone() {
        let submission =
            read(br#"{"year":2026,"door":1,"actions":["PassPriority"]}"#).expect("a submission");
        assert_eq!(
            (submission.year, submission.door, submission.actions.len()),
            (2026, 1, 1)
        );
        assert_eq!(read(b"{").unwrap_err().0, StatusCode::BAD_REQUEST);
        assert_eq!(read(b"").unwrap_err().0, StatusCode::BAD_REQUEST);
        assert_eq!(
            read(br#"{"year":2026}"#).unwrap_err().0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            read(br#"{"year":2026,"door":1,"actions":[],"extra":1}"#)
                .unwrap_err()
                .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }

    #[tokio::test]
    async fn central_conflict_and_bounds_map_cleanly() {
        let token = Token::from_secret_bytes(Zeroizing::new([0x55; 32]));
        let account = [0x99u8; 16];
        let hits = Arc::new(AtomicUsize::new(0));
        let endpoint = spawn_mock_central(
            token.bearer().as_str().to_owned(),
            account,
            StatusCode::CONFLICT,
            Arc::clone(&hits),
        )
        .await;
        let bridge = Bridge::for_test(endpoint, token, true);

        // Bounds checks before touching Central:
        for bad in [
            CompleteRequest {
                year: 2026,
                door: 0,
                actions: vec![],
            },
            CompleteRequest {
                year: 2026,
                door: 25,
                actions: vec![],
            },
            CompleteRequest {
                year: 1999,
                door: 1,
                actions: vec![],
            },
            CompleteRequest {
                year: 2026,
                door: 1,
                actions: vec![PlayerAction::PassPriority; MAX_SOLUTION_ACTIONS + 1],
            },
        ] {
            let err = verify_and_complete(Arc::clone(&bridge), account, bad, true)
                .await
                .unwrap_err();
            assert_eq!(err.0, StatusCode::BAD_REQUEST);
        }
        assert_eq!(hits.load(Ordering::SeqCst), 0);

        // Locked/expired door at Central maps to 409 Conflict:
        let req = CompleteRequest {
            year: 2026,
            door: 1,
            actions: door_1_winning_actions(),
        };
        let err = verify_and_complete(bridge, account, req, true)
            .await
            .unwrap_err();
        assert_eq!(err.0, StatusCode::CONFLICT);
        assert_eq!(hits.load(Ordering::SeqCst), 1);
    }
}
