//! Host-only, atomic edits of a waiting room.
use crate::{
    ErrorBody, Shared, authed, door, err, err_saying, listing, lobby, routes::LobbyListing,
};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use baylee_core::preset::RoomUpdate;

/// The host's edit of a waiting room, checked whole before any of it is
/// made.
///
/// @route POST /lobby/games/{id}/configure
/// @scope public
/// @summary Change a waiting room's settings
/// @operation-id `configure_room`
/// @description The host sets the room's name, its number of chairs, its
/// password (`null` keeps it, empty removes it) and its shared rules
/// (starting life, free mulligans, each seat's own life and starting
/// permanents, the table format), all at once or not at all. A chair
/// someone sits in cannot be removed; a change to the rules or the chairs
/// takes back every chair's ready. Answers the whole listing as the caller
/// sees it.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "The room's game id"
/// @return 400: `$ErrorBody` "A setting out of bounds (life 1 to 999, free mulligans 0 to 7, 2 to 8 chairs, at most 32 starting permanents a seat), a name over 60 characters or with a control character, a password over 128 bytes, or a starting permanent that does not resolve"
/// @return 403: `$ErrorBody` "The account is banned (`ban`) or must accept the terms first (`terms_required`), or the caller is not the host (`only the host arranges seats`)"
/// @return 404: `$ErrorBody` "No such room"
/// @return 409: `$ErrorBody` "The game has started, or someone sits in a chair the edit removes"
/// @return 500: `$ErrorBody` "The house deck is missing from this build"
pub(crate) async fn configure(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<RoomUpdate>,
) -> Result<Json<LobbyListing>, (StatusCode, Json<ErrorBody>)> {
    let account = authed(&state, &headers).await?;
    crate::routes::game_types::require(&headers, body.setup.game_type.as_ref())?;
    let facts = state.pool_table().await;
    body.setup
        .validate_for_host(body.chairs)
        .map_err(|why| err_saying(StatusCode::BAD_REQUEST, why))?;
    if body.name.chars().count() > 60
        || body
            .name
            .chars()
            .any(|c| c.is_control() || crate::is_bidi_control(c))
    {
        return Err(err(StatusCode::BAD_REQUEST, "room name is too long"));
    }
    let lock = body.password.as_deref().map(door::lock).transpose()?;
    // Another setup reads every deck by other rules: worked out here, so that
    // the change below only looks it up.
    let table = {
        let lobby = state.lobby.lock();
        let game = lobby.games.get(&id);
        game.filter(|game| game.hosted_by(&account))
            .map(lobby::LobbyGame::ahead)
    };
    if let Some(mut table) = table {
        table.terms.set_up(&body.setup);
        table.judge(facts.as_ref());
    }
    {
        let mut lobby = state.lobby.lock();
        let game = lobby
            .games
            .get_mut(&id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        if !game.hosted_by(&account) {
            return Err(err(StatusCode::FORBIDDEN, "only the host arranges seats"));
        }
        if game.state != lobby::LobbyState::Waiting {
            return Err(err(StatusCode::CONFLICT, "game already started"));
        }
        crate::routes::game_types::admit(&headers, game)?;
        may_become(game, &body)?;
        // Resolve all cards on a bounded scratch preset before mutating the room.
        let house = crate::house_deck()?;
        let decks = vec![&house; body.chairs];
        let mut probe = baylee_cards::decks::preset_for_all(0, &decks);
        baylee_cards::decks::apply_room_setup(&mut probe, &body.setup)
            .map_err(|why| err_saying(StatusCode::BAD_REQUEST, why))?;
        if body
            .setup
            .game_type
            .as_ref()
            .is_some_and(baylee_core::preset::SpecialGameType::limits_range)
        {
            crate::routes::game_types::check_emperor_cards(
                probe
                    .seats
                    .iter()
                    .flat_map(|s| &s.starting_battlefield)
                    .map(|c| c.card),
            )?;
        }
        let rules_changed = game.setup != body.setup || game.seats.len() != body.chairs;
        if rules_changed {
            if body.setup.modes.same_deck || game.setup.modes.same_deck {
                game.reset_shared_ready();
            }
            game.places.changed();
            game.places.locked &= u8::MAX >> (8 - body.chairs.min(8));
        }
        let previous_chairs = game.seats.len();
        game.seats.truncate(body.chairs);
        while game.seats.len() < body.chairs {
            game.seats.push(lobby::LobbySeat::open(game.seats.len()));
        }
        game.team_names.configure(
            previous_chairs,
            game.setup.two_headed_giant,
            body.setup.two_headed_giant,
            game.seats.iter_mut().map(|seat| &mut seat.team),
        );
        game.name = body.name;
        game.setup = body.setup;
        game.review_decks(facts.as_ref(), None);
        if let Some(lock) = lock {
            game.password_hash = lock;
            game.settle_spectators();
        }
        if rules_changed {
            for seat in &mut game.seats {
                seat.said_ready = false;
            }
        }
    }
    state.lobby_moved();
    Ok(Json(listing(&state, &account).await))
}

/// Whether this room, with who sits in it, can take what the host asks for.
fn may_become(
    game: &lobby::LobbyGame,
    body: &RoomUpdate,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    if game.lab.is_some()
        && (body.setup.two_headed_giant
            || body.setup.game_type.is_some()
            || !body.setup.modes.is_none())
    {
        return Err(err(StatusCode::BAD_REQUEST, "a lab table has fixed rules"));
    }
    if body.setup.game_type.is_some()
        && game
            .seats
            .iter()
            .take(body.chairs)
            .any(|s| s.team.is_some())
    {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "this game type requires individual seats",
        ));
    }
    if game
        .seats
        .iter()
        .skip(body.chairs)
        .any(|s| s.account_id.is_some())
    {
        return Err(err(StatusCode::CONFLICT, "someone is sitting there"));
    }
    Ok(())
}
