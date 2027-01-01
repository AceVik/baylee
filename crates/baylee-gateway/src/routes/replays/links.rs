//! A chat link authorises exactly one spectator projection. The issuer sends
//! a digest, never the secret. Redemption receives the secret as fixed-length
//! binary input. No URL, error or logging field contains either value.
use super::{
    HeaderMap, IntoResponse, Json, Lens, Path, Refusal, Response, Shared, State, StatusCode,
    TapeVerify, Uuid, check_service, err, goes_on, header, players::visitor, project,
};
use crate::{ConnectInfo, SocketAddr};
use axum::body::Bytes;
use baylee_db::records::{Seated, links};
use serde::Serialize;
use sha2::{Digest, Sha256};

fn missing() -> Refusal {
    err(StatusCode::NOT_FOUND, "no such replay link")
}
fn malformed() -> Refusal {
    err(StatusCode::BAD_REQUEST, "invalid replay link body")
}
fn unavailable<T>(_: T) -> Refusal {
    err(StatusCode::SERVICE_UNAVAILABLE, "replay links unavailable")
}

async fn admit<'a>(
    state: &'a Shared,
    addr: SocketAddr,
    headers: &HeaderMap,
) -> Result<(Uuid, tokio::sync::SemaphorePermit<'a>), Refusal> {
    let viewer = visitor(state, addr, headers).await?;
    let account = Uuid::parse_str(&viewer).map_err(|_| missing())?;
    let slot = state
        .replay_jobs
        .visitors
        .try_acquire()
        .map_err(|_| err(StatusCode::TOO_MANY_REQUESTS, "too many replay lookups"))?;
    Ok((account, slot))
}

/// @openapi
#[derive(Serialize)]
pub(crate) struct ReplayLink {
    /// @description Revocation id. Cannot open a replay.
    id: String,
    /// @description Hosted game in the player's own library.
    game: String,
}

fn response<T: Serialize>(body: T) -> Response {
    ([(header::CACHE_CONTROL, "private, no-store")], Json(body)).into_response()
}

/// @route POST /replays/{game}/links
/// @scope public
/// @summary Create a revocable spectator link
/// @description A registered seated player submits the 32-byte SHA-256 digest of a new random secret. Only completed open rooms are eligible.
/// @tag Replays
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param game: String "Game id"
/// @no-infer
/// @return 200: `$ReplayLink`
/// @return 400: `$ErrorBody` "Wrong digest size"
/// @return 403: `$ErrorBody` "Registration required"
/// @return 404: `$ErrorBody` "No eligible record or link slot"
/// @return 429: `$ErrorBody` "Too many lookups"
pub(crate) async fn create_replay_link(
    State(state): State<Shared>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Path(game): Path<String>,
    body: Bytes,
) -> Result<Response, Refusal> {
    let (owner, _slot) = admit(&state, addr, &headers).await?;
    let digest = body.as_ref().try_into().map_err(|_| malformed())?;
    if !baylee_protocol::social::valid_uuid(&game) || goes_on(&state, &game) {
        return Err(missing());
    }
    let id = links::create(&state.db, owner, &game, digest)
        .await
        .map_err(unavailable)?
        .ok_or_else(missing)?;
    Ok(response(ReplayLink {
        id: id.to_string(),
        game,
    }))
}

/// @openapi
#[derive(Serialize)]
pub(crate) struct ReplayLinks {
    /// @description Live links the caller can revoke.
    links: Vec<ReplayLink>,
    /// @description Latest eligible game ids and formats.
    games: Vec<EligibleReplay>,
}

/// @openapi
#[derive(Serialize)]
pub(crate) struct EligibleReplay {
    /// @description Eligible hosted game.
    game: String,
    /// @description Deck format when known.
    format: Option<String>,
}

/// @route GET /replay-links
/// @scope public
/// @summary List the caller's live spectator links
/// @tag Replays
/// @security bearer
/// @insert `SessionRefusals`
/// @no-infer
/// @return 200: `$ReplayLinks`
/// @return 403: `$ErrorBody` "Registration required"
/// @return 429: `$ErrorBody` "Too many lookups"
pub(crate) async fn list_replay_links(
    State(state): State<Shared>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<Response, Refusal> {
    let (owner, _slot) = admit(&state, addr, &headers).await?;
    let rows = links::list(&state.db, owner).await.map_err(unavailable)?;
    let games = links::available(&state.db, owner)
        .await
        .map_err(unavailable)?
        .into_iter()
        .filter(|(game, _)| !goes_on(&state, game))
        .map(|(game, format)| EligibleReplay { game, format })
        .collect();
    Ok(response(ReplayLinks {
        games,
        links: rows
            .into_iter()
            .map(|link| ReplayLink {
                id: link.id.to_string(),
                game: link.game,
            })
            .collect(),
    }))
}

/// @route DELETE /replay-links/{id}
/// @scope public
/// @summary Revoke one of the caller's spectator links
/// @tag Replays
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "Revocation id"
/// @no-infer
/// @return 204: "No link of that id remains under this account"
/// @return 403: `$ErrorBody` "Registration required"
/// @return 429: `$ErrorBody` "Too many lookups"
pub(crate) async fn revoke_replay_link(
    State(state): State<Shared>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<StatusCode, Refusal> {
    let (owner, _slot) = admit(&state, addr, &headers).await?;
    let id = Uuid::parse_str(&id).map_err(|_| missing())?;
    links::revoke(&state.db, owner, id)
        .await
        .map_err(unavailable)?;
    Ok(StatusCode::NO_CONTENT)
}

fn read(body: &[u8]) -> Option<(Uuid, [u8; 32])> {
    let bytes: &[u8; 48] = body.try_into().ok()?;
    let (id, secret) = bytes.split_at(16);
    Some((Uuid::from_slice(id).ok()?, Sha256::digest(secret).into()))
}

async fn authorised(
    state: &Shared,
    id: Uuid,
    digest: [u8; 32],
) -> Result<(links::Link, u64), Refusal> {
    let (link, bytes) = links::resolve(&state.db, digest)
        .await
        .map_err(unavailable)?
        .ok_or_else(missing)?;
    if link.id != id || goes_on(state, &link.game) {
        return Err(missing());
    }
    Ok((link, bytes))
}

/// @route POST /replay-links/tape
/// @scope public
/// @summary Redeem a spectator link
/// @description Supply the 16-byte revocation id and the 32-byte secret in the body. There is no seat or perspective parameter.
/// @tag Replays
/// @security bearer
/// @insert `SessionRefusals`
/// @no-infer
/// @return 200: { type: string, format: binary } application/gzip
/// @return 400: `$ErrorBody` "Invalid request length"
/// @return 403: `$ErrorBody` "Registration required"
/// @return 404: `$ErrorBody` "Missing, revoked or ineligible"
/// @return 413: `$ErrorBody` "Record exceeds 8 MiB"
/// @return 429: `$ErrorBody` "Too many lookups or jobs"
/// @return 502: `$ErrorBody` "Projection failed"
/// @return 503: `$ErrorBody` "Replay service unavailable"
/// @return 504: `$ErrorBody` "Projection timed out"
pub(crate) async fn linked_tape(
    State(state): State<Shared>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, Refusal> {
    let (viewer, _slot) = admit(&state, addr, &headers).await?;
    let (id, digest) = read(&body).ok_or_else(malformed)?;
    let (link, bytes) = authorised(&state, id, digest).await?;
    check_service(&state)?;
    let seats = baylee_db::records::seats_of(&state.db, &link.game)
        .await
        .map_err(unavailable)?;
    let names = seats
        .into_iter()
        .map(|s| {
            match s.seated {
                Seated::House => super::HOUSE,
                Seated::Model => super::MODEL,
                Seated::Person | Seated::Unknown => super::NAMELESS,
            }
            .to_owned()
        })
        .collect();
    let tape = project(
        &state,
        &viewer.to_string(),
        link.game.clone(),
        bytes,
        Lens::public(names),
        TapeVerify::Stop,
    )
    .await?;
    // A revocation, unlinked seat or account deletion can race the engine.
    if authorised(&state, id, digest).await?.0 != link {
        return Err(missing());
    }
    Ok(tape)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn redemption_is_fixed_size_and_has_no_place_for_a_seat() {
        for n in [0, 16, 31, 32, 47, 49, 1024] {
            assert!(read(&vec![0; n]).is_none());
        }
        let mut bytes = [0; 48];
        let id = Uuid::now_v7();
        bytes[..16].copy_from_slice(id.as_bytes());
        let (got, before) = read(&bytes).unwrap();
        assert_eq!(got, id);
        bytes[47] = 1;
        assert_ne!(before, read(&bytes).unwrap().1);
    }
    #[test]
    fn a_spectator_never_uses_hidden_hand_consent() {
        let lens = Lens::public(vec![super::super::NAMELESS.to_owned()]);
        assert_eq!(
            lens.perspective,
            baylee_protocol::v1::project_record::Perspective::Public
        );
        assert!(!lens.own && lens.hands.is_empty() && lens.others.is_empty());
    }
}
