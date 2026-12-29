//! Official execution of Central's immutable global tasks. No game rules run here.
use crate::{
    ErrorBody, HeaderMap, Json, Path, Shared, State, StatusCode, auth, authed, engine, err, lobby,
};
use baylee_protocol::v1::challenge_result::Outcome;
use central_api::challenges::{AttemptState, Completion, HostRequest, HostResponse};
use uuid::Uuid;

mod delivery;
pub(crate) use delivery::start as start_delivery;

/// @route POST /challenges/{attempt}/play
/// @scope public
/// @summary Play or resume a reserved global challenge
/// @description The official host claims the caller's Central attempt and supplies its frozen setup. Repeated requests resume the original game; no seed, deck, account ID or score is accepted from the player.
/// @tag Challenges
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param attempt: String "Central attempt `UUIDv7`"
/// @return 200: `$SeatGrant` "The player's official seat"
/// @return 400: `$ErrorBody` "Invalid attempt identity"
/// @return 403: `$ErrorBody` "Not the official host or no Central session"
/// @return 409: `$ErrorBody` "Attempt ended, another game is running, or the required executor is unavailable"
/// @return 429: `$ErrorBody` "Too many starts or another start is in progress"
/// @return 503: `$ErrorBody` "Central, storage or the executor is unavailable; the attempt is retained"
pub(crate) async fn play(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(attempt): Path<String>,
) -> Result<Json<crate::routes::SeatGrant>, (StatusCode, Json<ErrorBody>)> {
    let attempt = attempt_id(&attempt)?;
    let started = start(state, headers, attempt).await;
    // Every refusal leaves the attempt reserved at Central, and the player
    // only sees "try again later": the reason is in this log or nowhere
    // (04.12.2026: no Daily or Weekly started for five days, unlogged). The
    // attempt is an opaque identity, not an account.
    match &started {
        Ok(grant) => tracing::info!(%attempt, game_id = grant.game_id, "challenge started"),
        Err((status, body)) => tracing::warn!(
            %attempt,
            status = status.as_u16(),
            reason = %body.error,
            "challenge start refused"
        ),
    }
    started
}

async fn start(
    state: Shared,
    headers: HeaderMap,
    attempt: Uuid,
) -> Result<Json<crate::routes::SeatGrant>, (StatusCode, Json<ErrorBody>)> {
    let account = authed(&state, &headers).await?;
    if !state.game_limiter.allow(&account) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many games"));
    }
    // A bounded admission lock serializes claim/launch/resume, without holding the lobby across I/O.
    let _start = state.challenge_starts.try_lock().map_err(|_| {
        err(
            StatusCode::TOO_MANY_REQUESTS,
            "another challenge is starting",
        )
    })?;
    let bridge = state
        .central
        .get()
        .filter(|bridge| bridge.official())
        .ok_or_else(|| err(StatusCode::FORBIDDEN, "challenges run on the official host"))?;
    require_owner(&state)?;
    let bearer = crate::bearer_token(&headers)
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "missing session"))?;
    let live = state
        .sessions
        .by_bearer(&auth::token_digest(bearer), crate::sessions::now())
        .ok_or_else(|| err(StatusCode::FORBIDDEN, "a Central session is required"))?;
    let signed = live
        .signed()
        .filter(|signed| !signed.admin)
        .ok_or_else(|| err(StatusCode::FORBIDDEN, "a Central session is required"))?;
    let local = Uuid::parse_str(&account)
        .map_err(|_| err(StatusCode::SERVICE_UNAVAILABLE, "account unavailable"))?;
    let proposed = baylee_db::challenges::reserve(
        &state.db,
        attempt,
        Uuid::now_v7(),
        local,
        Uuid::from_bytes(signed.central),
    )
    .await
    .map_err(|_| {
        err(
            StatusCode::SERVICE_UNAVAILABLE,
            "challenge storage unavailable",
        )
    })?;
    let game_id = proposed.to_string();
    {
        let lobby = state.lobby.lock();
        crate::routes::participation::account(&lobby, &account, Some(&game_id))?;
        // Before Central is asked to begin it; one that runs is gone on with.
        if crate::keep::closed_to_new(&state) && !lobby.games.contains_key(&game_id) {
            return Err(err(
                StatusCode::SERVICE_UNAVAILABLE,
                crate::admission::UPDATING,
            ));
        }
    }
    let (executor, already) = executor(&state, &bridge, attempt, &game_id).await?;
    let (claimed, publication) = claim(
        &state,
        &bridge,
        attempt,
        signed.central,
        proposed,
        &executor,
    )
    .await?;
    require_owner(&state)?;
    if already {
        return crate::routes::take_seat(State(state.clone()), headers, Path(game_id)).await;
    }
    launch(
        &state,
        &account,
        live.key(),
        &claimed,
        proposed,
        &publication,
        &executor,
    )
    .await
}

/// Central's claim of a reserved attempt for this game, and its frozen
/// publication. A claim Central refuses outright gives up the local binding.
async fn claim(
    state: &Shared,
    bridge: &crate::central::Bridge,
    attempt: Uuid,
    account: [u8; 16],
    proposed: Uuid,
    executor: &str,
) -> Result<
    (
        central_api::challenges::Attempt,
        Box<central_api::challenges::Publication>,
    ),
    (StatusCode, Json<ErrorBody>),
> {
    let claimed = bridge
        .challenge(HostRequest::Claim {
            attempt: *attempt.as_bytes(),
            account,
            game: *proposed.as_bytes(),
            executor: executor.to_owned(),
        })
        .await;
    let claimed = match claimed {
        Ok(claimed) => claimed,
        Err(status) => {
            tracing::warn!(
                %attempt,
                status = status.as_u16(),
                executor,
                "Central refused the challenge claim"
            );
            if status.is_client_error() && status != StatusCode::TOO_MANY_REQUESTS {
                let _ = baylee_db::challenges::discard_unstarted(&state.db, attempt).await;
            }
            return Err(err(status, "challenge could not be claimed"));
        }
    };
    let HostResponse::Claimed {
        attempt: claimed,
        publication,
    } = claimed
    else {
        return Err(err(
            StatusCode::SERVICE_UNAVAILABLE,
            "unexpected challenge response",
        ));
    };
    if claimed.id != *attempt.as_bytes()
        || claimed.game != Some(*proposed.as_bytes())
        || claimed.state != AttemptState::Playing
    {
        return Err(err(StatusCode::CONFLICT, "challenge claim does not match"));
    }
    Ok((claimed, publication))
}

async fn executor(
    state: &Shared,
    bridge: &crate::central::Bridge,
    attempt: Uuid,
    game: &str,
) -> Result<(String, bool), (StatusCode, Json<ErrorBody>)> {
    let executor = bridge
        .challenge_executor(*attempt.as_bytes())
        .await
        .map_err(|status| {
            tracing::warn!(
                %attempt,
                status = status.as_u16(),
                "Central did not name the challenge's executor"
            );
            err(status, "challenge executor unavailable")
        })?;
    let already = state.lobby.lock().games.contains_key(game);
    if already {
        return Ok((executor, already));
    }
    let agents = state.agents.lock();
    if agents.pick_executor(Some(&executor)).is_some() {
        return Ok((executor, already));
    }
    // Which builds are there, so an operator sees at once whether the
    // retained engine is missing or merely busy.
    tracing::warn!(
        %attempt,
        executor,
        installed = ?agents.standard_loops_builds(),
        "no agent with room runs the challenge's executor"
    );
    Err(err(StatusCode::CONFLICT, "challenge executor unavailable"))
}

fn attempt_id(value: &str) -> Result<Uuid, (StatusCode, Json<ErrorBody>)> {
    Uuid::parse_str(value)
        .ok()
        .filter(|id| id.get_version_num() == 7 && id.get_variant() == uuid::Variant::RFC4122)
        .ok_or_else(|| err(StatusCode::BAD_REQUEST, "invalid challenge attempt"))
}

fn require_owner(state: &Shared) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    if state
        .challenge_owner
        .load(std::sync::atomic::Ordering::Acquire)
    {
        Ok(())
    } else {
        Err(err(
            StatusCode::SERVICE_UNAVAILABLE,
            "official challenge host is not ready",
        ))
    }
}

async fn launch(
    state: &Shared,
    account: &str,
    session: &[u8],
    attempt: &central_api::challenges::Attempt,
    proposed: Uuid,
    publication: &central_api::challenges::Publication,
    executor: &str,
) -> Result<Json<crate::routes::SeatGrant>, (StatusCode, Json<ErrorBody>)> {
    let challenge = attempt.challenge;
    let attempt = Uuid::from_bytes(attempt.id);
    let game_id = proposed.to_string();
    let package =
        baylee_challenges::Package::from_publication_for(publication, executor).map_err(|_| {
            tracing::warn!(
                %attempt,
                executor,
                "this gateway cannot read the challenge's package"
            );
            err(StatusCode::CONFLICT, "challenge executor unavailable")
        })?;
    {
        let lobby = state.lobby.lock();
        crate::routes::participation::account(&lobby, account, None)?;
    }
    if !baylee_db::challenges::launch_once(&state.db, attempt, proposed)
        .await
        .map_err(|_| {
            err(
                StatusCode::SERVICE_UNAVAILABLE,
                "challenge storage unavailable",
            )
        })?
    {
        return Err(err(StatusCode::CONFLICT, "challenge recovery is pending"));
    }
    let seat_token = auth::new_token();
    let mut seats = vec![lobby::LobbySeat::open(0), lobby::LobbySeat::open(1)];
    seats[0].account_id = Some(account.to_owned());
    seats[0].seat_token_hash = Some(auth::token_hash(&seat_token));
    seats[0].central_session = Some(session.to_vec());
    seats[0]
        .deck_name
        .clone_from(&publication.description.title.en);
    seats[1].kind = lobby::SeatKind::Ai;
    let rules = package.preset.house_rules.clone();
    let mut game =
        lobby::LobbyGame::playing(game_id.clone(), seats, package.preset, auth::now_secs());
    game.challenge = Some(*attempt.as_bytes());
    game.challenge_task = Some(challenge);
    game.challenge_executor = Some(package.executor);
    game.house_rules = rules;
    game.allow_spectators = false;
    {
        let mut lobby = state.lobby.lock();
        require_owner(state)?;
        crate::routes::participation::account(&lobby, account, None)?;
        lobby.games.insert(game_id.clone(), game);
    }
    if let Err(reason) = engine::start_engine(state, &game_id) {
        engine::end_game(state, &game_id);
        return Err(err(
            StatusCode::SERVICE_UNAVAILABLE,
            if crate::admission::code(reason).is_some() {
                reason
            } else {
                "challenge engine unavailable"
            },
        ));
    }
    state.lobby_moved();
    Ok(Json(crate::routes::SeatGrant {
        challenge: Some(challenge),
        tower: None,
        game_id,
        seat: 0,
        seat_token,
    }))
}

/// What the engine's `outcome` of a challenge makes of the attempt. A game an
/// administrator ended is void, which Central counts as no attempt.
fn settled(outcome: i32, ended: &baylee_protocol::v1::GameEnded) -> Option<AttemptState> {
    match Outcome::try_from(outcome).ok()? {
        Outcome::Void => Some(AttemptState::Void),
        Outcome::Won if ended.winners == [0] && ended.turn > 0 => Some(AttemptState::Won),
        Outcome::Lost if !ended.winners.contains(&0) && ended.turn > 0 => Some(AttemptState::Lost),
        Outcome::Abandoned => Some(AttemptState::Abandoned),
        _ => None,
    }
}

/// Translate only authenticated engine evidence for this exact bound game.
pub(crate) fn completion(
    state: &Shared,
    game_id: &str,
    ended: &baylee_protocol::v1::GameEnded,
) -> Option<Completion> {
    let attempt = state.lobby.lock().games.get(game_id)?.challenge?;
    if ended.game_id != game_id {
        return None;
    }
    let result = ended.challenge.as_ref()?;
    let outcome = settled(result.outcome, ended)?;
    let completion = Completion {
        attempt,
        game: *Uuid::parse_str(game_id).ok()?.as_bytes(),
        state: outcome,
        turn: ended.turn,
        finished_at: i64::try_from(result.finished_at_unix_ms / 1000).ok()?,
        milliseconds: result.human_ms,
        record_digest: result.record_sha256.as_slice().try_into().ok()?,
    };
    completion.validate().ok()?;
    Some(completion)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_attempt_is_named_by_a_version_seven_uuid() {
        let id = "0190b7c4-9a3e-7d1f-8abc-0123456789ab";
        assert_eq!(
            attempt_id(id).ok().map(|id| id.to_string()).as_deref(),
            Some(id)
        );
        for bad in [
            "",
            "x",
            "00000000-0000-0000-0000-000000000000",
            "ffffffff-ffff-ffff-ffff-ffffffffffff",
            // Version 4, and a version 7 of another variant.
            "f47ac10b-58cc-4372-a567-0e02b2c3d479",
            "0190b7c4-9a3e-7d1f-0abc-0123456789ab",
            "0190b7c4-9a3e-7d1f-cabc-0123456789ab",
        ] {
            let (status, _) = attempt_id(bad).expect_err(bad);
            assert_eq!(status, StatusCode::BAD_REQUEST, "{bad}");
        }
    }

    /// The reports the engine makes of a game an administrator ended, and of one
    /// its player walked out of.
    #[test]
    fn a_challenge_that_was_ended_is_void_and_one_that_was_left_is_not() {
        let ended = baylee_protocol::v1::GameEnded::default();
        let said = |outcome: Outcome| settled(outcome as i32, &ended);
        assert_eq!(said(Outcome::Void), Some(AttemptState::Void));
        assert_eq!(said(Outcome::Abandoned), Some(AttemptState::Abandoned));
        assert_eq!(said(Outcome::Won), None, "nobody won it");
    }
}
