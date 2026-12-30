//! Waiting-room operations for an authenticated MCP delegate.
use super::{
    DeckBody, ErrorBody, HeaderMap, Json, Path, Shared, State, StatusCode, by_seat_token,
    delegated_deck, err, lobby, validate_deck,
};
use baylee_core::mcp::{Chair, Controller, Mode, Profile, Table};
use baylee_protocol::MCP_CHAIR_PREFIX;

/// @route PUT /lobby/games/{id}/chair/mcp-deck
/// @scope public
/// @summary Choose a deck for an MCP seat
/// @description Validates and replaces this waiting delegate's own deck.
/// The delegate confirms readiness again after changing its deck.
/// @tag Chairs
/// @operation-id `configure_mcp_deck`
/// @security `seatToken`
/// @path-param id: String "The room's game id"
/// @body `$DeckBody`
/// @return 204: "Deck assigned"
/// @return 400: `$ErrorBody` "Invalid deck"
/// @return 401: `$ErrorBody` "Invalid seat capability"
/// @return 403: `$ErrorBody` "The seat is not an MCP delegate or the host assigned the deck"
/// @return 409: `$ErrorBody` "The room has started or the deck does not meet its rules"
/// @return 429: `$ErrorBody` "Too many chair changes"
pub(crate) async fn set_deck(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<DeckBody>,
) -> Result<StatusCode, (StatusCode, Json<ErrorBody>)> {
    let host = owner(&state, &id, &headers).await?;
    validate_deck(&body)?;
    let deck = delegated_deck(&host, body);
    let loaded = crate::routes::loaded_deck(&deck)?;
    if loaded
        .main
        .iter()
        .chain(&loaded.sideboard)
        .chain(&loaded.commanders)
        .any(|row| {
            !baylee_cards::by_index(row.index)
                .is_some_and(baylee_cards::dsl::CardDef::is_fully_read)
        })
    {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "choose Implemented or Generated cards",
        ));
    }
    state
        .blocks
        .check_loaded(&loaded, time::OffsetDateTime::now_utc())?;
    let guard = crate::routes::room_list::guard(&state, &id).await?;
    let facts = crate::routes::room_list::review_facts(&state, guard.as_ref()).await;
    {
        let mut lobby = state.lobby.lock();
        let (game, seat) = by_seat_token(&mut lobby, &id, &headers)?;
        check(game, seat)?;
        // Check at commit, after all awaits. A simultaneous host selection
        // takes precedence even if this upload started first.
        if game.setup.modes.same_deck || game.seats[seat].mcp_deck_locked() {
            return Err(err(StatusCode::FORBIDDEN, "the host assigned this deck"));
        }
        if let Some(guard) = &guard {
            guard.admit(&deck)?;
        }
        let chair = &mut game.seats[seat];
        chair.mcp_upload = Some(deck.id.clone());
        chair.brought = Some(Box::new(deck.clone()));
        chair.give_deck(deck.name.clone(), deck);
        if let Some(delegate) = chair.delegate.as_mut() {
            delegate.ready = false;
        }
        game.review_decks(facts.as_ref(), Some(seat));
    }
    state.lobby_moved();
    Ok(StatusCode::NO_CONTENT)
}

/// @route PUT /lobby/games/{id}/chair/mcp-profile
/// @scope public
/// @summary Set an MCP seat's display name and icon
/// @description Updates the waiting delegate's presentation while preserving
/// its gateway-assigned seat marker.
/// @tag Chairs
/// @operation-id `configure_mcp_profile`
/// @security `seatToken`
/// @path-param id: String "The room's game id"
/// @body `$McpProfile`
/// @return 204: "Profile updated"
/// @return 400: `$ErrorBody` "Invalid display name"
/// @return 401: `$ErrorBody` "Invalid seat capability"
/// @return 403: `$ErrorBody` "The seat is not an MCP delegate"
/// @return 409: `$ErrorBody` "The room has started"
/// @return 429: `$ErrorBody` "Too many chair changes"
pub(crate) async fn set_profile(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(profile): Json<Profile>,
) -> Result<StatusCode, (StatusCode, Json<ErrorBody>)> {
    owner(&state, &id, &headers).await?;
    if !profile.valid() {
        return Err(err(StatusCode::BAD_REQUEST, "invalid MCP display name"));
    }
    {
        let mut lobby = state.lobby.lock();
        let (game, seat) = by_seat_token(&mut lobby, &id, &headers)?;
        check(game, seat)?;
        if let Some(delegate) = game.seats[seat].delegate.as_mut() {
            delegate.name = profile.display(&format!("{MCP_CHAIR_PREFIX}P{}", seat + 1));
            delegate.ready = false;
        }
    }
    state.lobby_moved();
    Ok(StatusCode::NO_CONTENT)
}

async fn owner(
    state: &Shared,
    id: &str,
    headers: &HeaderMap,
) -> Result<String, (StatusCode, Json<ErrorBody>)> {
    crate::routes::seat_socket::authorize_seat_bearer(state, id, headers).await?;
    let lobby = &mut state.lobby.lock();
    let (game, seat) = by_seat_token(lobby, id, headers)?;
    let host = check(game, seat)?.by.clone();
    if !state.chair_limiter.allow(&format!("setup:{host}")) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many chair changes"));
    }
    Ok(host)
}

fn check(
    game: &lobby::LobbyGame,
    seat: usize,
) -> Result<&lobby::Delegate, (StatusCode, Json<ErrorBody>)> {
    if game.state != lobby::LobbyState::Waiting {
        return Err(err(StatusCode::CONFLICT, "game already started"));
    }
    game.seats[seat]
        .delegate
        .as_ref()
        .filter(|delegate| delegate.mcp && game.ranked.is_none())
        .ok_or_else(|| {
            err(
                StatusCode::FORBIDDEN,
                "only an MCP delegate can set up its seat",
            )
        })
}

pub(super) fn table(game: &lobby::LobbyGame) -> Table {
    let seats = game
        .seats
        .iter()
        .map(|chair| Chair {
            seat: u8::try_from(chair.seat + 1).expect("lobby seat index"),
            team: chair.team,
            starting_life: game
                .setup
                .seats
                .get(chair.seat)
                .and_then(|setup| setup.life)
                .unwrap_or(game.setup.starting_life),
            controller: if let Some(delegate) = &chair.delegate {
                if delegate.mcp {
                    Controller::Mcp
                } else {
                    Controller::Model
                }
            } else if chair.kind == lobby::SeatKind::Ai {
                Controller::House
            } else if chair.account_id.is_some() {
                Controller::Player
            } else {
                Controller::Open
            },
        })
        .collect::<Vec<_>>();
    Table {
        online: true,
        waiting: game.state == lobby::LobbyState::Waiting,
        preset: game.setup.clone(),
        format_policy: game.setup.format,
        mode: Mode::from_seats(&seats),
        deck_format: match &game.rules.formats[..] {
            [] => game.seats.first().and_then(|seat| seat.deck_format()),
            [one] => Some(one.format.as_str()),
            _ => None,
        }
        .map(str::to_owned),
        engine_format: game.preset.as_ref().map(|preset| preset.format),
        decision_secs: Some(game.house_rules.decision_timeout_secs).filter(|secs| *secs != 0),
        reconnect_secs: Some(game.house_rules.reconnect_window_secs).filter(|secs| *secs != 0),
        ban_list: game.rules.list_for(None).map(|list| {
            if list.body.row.builtin {
                list.body.row.name.clone()
            } else {
                "custom".into()
            }
        }),
        admitted_formats: game
            .rules
            .formats
            .iter()
            .map(|one| one.format.clone())
            .collect(),
        deck_rules_strict: game.rules.strict,
        seats,
    }
}
