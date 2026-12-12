//! The only place where a claimed waiting seat may change hands.
use crate::{
    ErrorBody, HeaderMap, Json, LobbyGame, LobbyState, Path, Shared, State, StatusCode, authed,
    err, listing,
    lobby::{LobbySeat, SeatKind},
    routes::LobbyListing,
};
use baylee_protocol::seating::{Occupant, Outcome, SeatCommand, Seating};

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
