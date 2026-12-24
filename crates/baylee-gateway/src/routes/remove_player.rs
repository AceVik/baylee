//! `POST /lobby/games/{id}/remove`: the host takes a player's chair back.

use crate::{
    ErrorBody, HeaderMap, Json, Path, Shared, State, StatusCode, auth, authed, chair, err, listing,
    lobby::NotRemoved, routes::LobbyListing,
};
use serde::Deserialize;

/// The most a removal's body may hold: a chair and a handle.
pub(crate) const MAX_BODY: usize = 1024;

/// Whose chair the host takes back.
///
/// @description The chair, and the player the host saw in it.
/// @openapi
#[derive(Deserialize)]
pub(crate) struct RemoveBody {
    /// @description The chair, counted from 0.
    seat: usize,
    /// @description The handle the listing gives for the player in that
    /// chair (`seats[].player`). A chair somebody else sits in by now is
    /// left alone.
    player: String,
}

fn refusal(why: NotRemoved) -> (StatusCode, Json<ErrorBody>) {
    match why {
        NotRemoved::NotTheHost => err(StatusCode::FORBIDDEN, "only the host removes a player"),
        NotRemoved::Started => err(StatusCode::CONFLICT, "game already started"),
        NotRemoved::Fixed => err(StatusCode::CONFLICT, "this table's players are fixed"),
        NotRemoved::NoSuchSeat => err(StatusCode::NOT_FOUND, "no such seat"),
        NotRemoved::Yourself => err(StatusCode::CONFLICT, "leave the table yourself"),
        NotRemoved::Nobody => err(StatusCode::CONFLICT, "no player is sitting there"),
        NotRemoved::SomebodyElse => err(
            StatusCode::CONFLICT,
            "that player is no longer sitting there",
        ),
    }
}

/// Removes a player from the caller's waiting room.
///
/// @route POST /lobby/games/{id}/remove
/// @scope public
/// @summary Remove a player from a waiting room
/// @operation-id `remove_player`
/// @description The host frees the chair of a player who sits at their
/// table, before the game. The chair goes as if its player had stood up
/// (`POST /lobby/games/{id}/leave`), its seat token with it, and that
/// player's own listing says so (`removed`). They may sit down again. Never
/// for the host's own chair or one an AI plays, and only where the listing
/// says `removable` for the chair. Answers the whole listing as the caller
/// sees it.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "The room's game id"
/// @return 403: `$ErrorBody` "The account is banned (`ban`) or must accept the terms first (`terms_required`), or the caller is not the host (`only the host removes a player`)"
/// @return 404: `$ErrorBody` "No such room (`no such game`) or chair (`no such seat`)"
/// @return 409: `$ErrorBody` "The game has started, no player sits in that chair or another one does, it is the host's own, or the table's players are not the host's to choose"
/// @return 413: "The body is over 1 KiB"
/// @return 429: `$ErrorBody` "More than 30 removals asked for by this account in a minute"
pub(crate) async fn remove_player(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<RemoveBody>,
) -> Result<Json<LobbyListing>, (StatusCode, Json<ErrorBody>)> {
    let account_id = authed(&state, &headers).await?;
    // The one bound on removing a player who sits down again each time.
    if !state.chair_limiter.allow(&format!("remove:{account_id}")) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many attempts"));
    }
    // Read before the lobby is taken: a name the book does not have yet is
    // asked of the database.
    let names = super::seated_names(&state).await;
    let removed = {
        let mut lobby = state.lobby.lock();
        let game = lobby
            .games
            .get_mut(&id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        game.remove_player(
            &account_id,
            body.seat,
            &body.player,
            &names,
            auth::now_secs(),
        )
        .map_err(refusal)?
    };
    // As after the player's own `leave`.
    state.social.close_invites_of(&id, &removed);
    chair::revoke(&state, &id, &removed);
    crate::seathost::stop_unseated(&state);
    state.lobby_moved();
    tokio::spawn(crate::lobby::warnings::catch_up(state.clone()));
    Ok(Json(listing(&state, &account_id).await))
}
