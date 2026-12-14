//! The only place where a claimed waiting seat may change hands.
use crate::{
    ErrorBody, HeaderMap, Json, LobbyGame, LobbyState, Path, Shared, State, StatusCode, authed,
    err, listing,
    lobby::{LobbySeat, SeatKind},
    routes::LobbyListing,
};
use baylee_protocol::seating::{Occupant, Outcome, SeatCommand, Seating};
use baylee_protocol::seating::{TeamNameCommand, TeamNameFault};

fn occupant(seat: &LobbySeat) -> Occupant {
    if seat.delegate.is_some()
        || seat
            .hosted
            .as_ref()
            .is_some_and(crate::lobby::HostedChair::standing)
        || seat.mcp_retirement.is_some()
    {
        Occupant::Bound
    } else if seat.kind == SeatKind::Ai {
        Occupant::House
    } else if seat.account_id.is_none() {
        Occupant::Open
    } else if seat.seat_token_hash.is_some() && !seat.participation_ended {
        Occupant::Player
    } else {
        Occupant::Bound
    }
}

fn apply(game: &mut LobbyGame, account: &str, cmd: SeatCommand) -> Option<Outcome> {
    if game.state != LobbyState::Waiting || game.parent.is_some() || game.host.is_none() {
        return None;
    }
    let actor = u8::try_from(game.resumable_seat(account)?).ok()?;
    let chairs: Vec<_> = game.seats.iter().map(occupant).collect();
    let context = Seating {
        actor,
        host: game.hosted_by(account),
        chairs: &chairs,
    };
    let outcome = game.places.apply(context, cmd, &mut game.setup.seats)?;
    if outcome == Outcome::Exchange {
        // Keep each personal grant with its owner. No token is copied,
        // reissued or included in the response.
        let (a, b) = (usize::from(cmd.from), usize::from(cmd.to));
        let teams = (game.seats[a].team, game.seats[b].team);
        game.seats.swap(a, b);
        for (i, team) in [(a, teams.0), (b, teams.1)] {
            game.seats[i].seat = i;
            game.seats[i].team = team;
        }
    }
    if outcome != Outcome::Layout {
        for seat in &mut game.seats {
            seat.said_ready = false;
        }
    }
    Some(outcome)
}

/// Act on the seating plan.
///
/// @route POST /lobby/games/{id}/seating
/// @scope public
/// @summary Choose a seat or resolve a seating request
/// @description A seated player may move to an open seat, exchange with
/// the house, or ask another person for a swap. The host can fix or release
/// a seat, assign a player and resolve individual starting positions.
/// A stale revision cannot approve another request.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "The waiting room's game id"
/// @return 200: `$LobbyListing` "The caller's current listing"
/// @return 403: `$ErrorBody` "The caller has no claimed seat"
/// @return 404: `$ErrorBody` "No such room"
/// @return 409: `$ErrorBody` "The command is no longer available"
pub(crate) async fn change(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(cmd): Json<SeatCommand>,
) -> Result<Json<LobbyListing>, (StatusCode, Json<ErrorBody>)> {
    let account = authed(&state, &headers).await?;
    {
        let mut lobby = state.lobby.lock();
        let game = lobby
            .games
            .get_mut(&id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        if game.resumable_seat(&account).is_none() {
            return Err(err(StatusCode::FORBIDDEN, "not your seat"));
        }
        apply(game, &account, cmd).ok_or_else(|| err(StatusCode::CONFLICT, "seating changed"))?;
    }
    state.lobby_moved();
    Ok(Json(listing(&state, &account).await))
}

fn rename(game: &mut LobbyGame, account: &str, cmd: &TeamNameCommand) -> Result<bool, StatusCode> {
    if !game.hosted_by(account) || game.resumable_seat(account).is_none() {
        return Err(StatusCode::FORBIDDEN);
    }
    if game.state != LobbyState::Waiting || game.parent.is_some() {
        return Err(StatusCode::CONFLICT);
    }
    game.team_names
        .rename(cmd, game.seats.iter().filter_map(|s| s.team))
        .map_err(|why| match why {
            TeamNameFault::Changed => StatusCode::CONFLICT,
            TeamNameFault::Duplicate | TeamNameFault::Invalid => StatusCode::BAD_REQUEST,
        })
}

/// @route POST /lobby/games/{id}/team-name
/// @scope public
/// @summary Name an existing team in a waiting room
/// @description Only the seated host may set or clear a name. The display
/// change preserves player readiness, seating requests and game rules.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "The waiting room's game id"
/// @return 200: `$LobbyListing` "The caller's current listing"
/// @return 400: `$ErrorBody` "Invalid or duplicate name"
/// @return 403: `$ErrorBody` "The caller is not the seated host"
/// @return 404: `$ErrorBody` "No such room"
/// @return 409: `$ErrorBody` "The room or team has changed"
pub(crate) async fn rename_team(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(cmd): Json<TeamNameCommand>,
) -> Result<Json<LobbyListing>, (StatusCode, Json<ErrorBody>)> {
    let account = authed(&state, &headers).await?;
    let changed = {
        let mut lobby = state.lobby.lock();
        let game = lobby
            .games
            .get_mut(&id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        rename(game, &account, &cmd).map_err(|status| {
            err(
                status,
                match status {
                    StatusCode::FORBIDDEN => "only the seated host can name a team",
                    StatusCode::CONFLICT => "team changed",
                    _ => "invalid or duplicate team name",
                },
            )
        })?
    };
    if changed {
        state.lobby_moved();
    }
    Ok(Json(listing(&state, &account).await))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn team_names_require_the_current_host_and_leave_readiness_and_consent_alone() {
        let mut room = LobbyGame::blank("room".into(), 0);
        room.host = Some("host".into());
        room.seats = ["host", "guest"]
            .into_iter()
            .enumerate()
            .map(|(i, name)| {
                let mut s = LobbySeat::open(i);
                s.account_id = Some(name.into());
                s.seat_token_hash = Some("test".into());
                s.said_ready = true;
                s.team = Some(1);
                s
            })
            .collect();
        let cmd = TeamNameCommand {
            revision: 0,
            name: "Lions".into(),
            team: 1,
        };
        assert_eq!(rename(&mut room, "guest", &cmd), Err(StatusCode::FORBIDDEN));
        assert_eq!(rename(&mut room, "host", &cmd), Ok(true));
        assert_eq!(room.team_names.get(1), Some("Lions"));
        assert_eq!(room.places.revision, 0);
        assert!(room.seats.iter().all(|s| s.said_ready));
        assert_eq!(rename(&mut room, "host", &cmd), Err(StatusCode::CONFLICT));
        let cmd = TeamNameCommand {
            revision: 1,
            name: "Birds".into(),
            team: 1,
        };
        room.state = LobbyState::Playing;
        assert_eq!(rename(&mut room, "host", &cmd), Err(StatusCode::CONFLICT));
        assert_eq!(room.team_names.get(1), Some("Lions"));
    }
}
