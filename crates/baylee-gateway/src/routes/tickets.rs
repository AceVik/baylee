//! Opening a socket: the single-use tickets a session or seat token buys
//! (#294), and the old token in the address until its end.

use crate::{
    AppState, Deserialize, ErrorBody, HeaderMap, Json, Serialize, Shared, State, StatusCode, auth,
    authed_session, err, lobby, seat_of_token, wsticket,
};

/// What a seat socket is opened with (`/games/{id}/ws`).
///
/// Never logged, and deliberately no `Debug`: both secrets ride here.
#[derive(Deserialize)]
pub(crate) struct WsParams {
    #[serde(default)]
    pub(crate) game_types: String,
    /// A ticket from `POST /ws-ticket` (#294): what a client dials with.
    #[serde(default)]
    pub(crate) ticket: Option<String>,
    /// The seat token itself, as clients from before #294 send it; accepted
    /// until [`wsticket::LEGACY_UNTIL`] and then refused.
    #[serde(default)]
    pub(crate) token: Option<String>,
    /// The protocol the dialler speaks (#271). A client from before it was
    /// sent says nothing, which reads as 0 and is refused.
    #[serde(default)]
    pub(crate) protocol: u32,
}

/// What `/games/{game_id}/watch` is opened with.
///
/// Never logged, and deliberately no `Debug`: the ticket rides here.
#[derive(Deserialize)]
pub(crate) struct WatchParams {
    #[serde(default)]
    pub(crate) game_types: String,
    /// A ticket for watching this game.
    #[serde(default)]
    pub(crate) ticket: Option<String>,
    /// The protocol the dialler speaks, as at a seat ([`WsParams`]).
    #[serde(default)]
    pub(crate) protocol: u32,
    /// Whether an administrator wants what the public stream leaves out as
    /// well. With a spectator's ticket it says nothing.
    #[serde(default)]
    pub(crate) everything: bool,
}

/// What `/lobby/ws` is opened with: a ticket, and the same search a
/// `GET /lobby/games` would carry.
#[derive(Deserialize)]
pub(crate) struct LobbyWsParams {
    /// A ticket from `POST /ws-ticket` (#294), bound to the session that
    /// asked for it.
    #[serde(default)]
    pub(crate) ticket: Option<String>,
    /// The account's session token, as clients from before #294 send it;
    /// accepted until [`wsticket::LEGACY_UNTIL`] and then refused.
    #[serde(default)]
    pub(crate) token: Option<String>,
    /// The page and search this reader wants, flattened so the socket URL and
    /// the HTTP route take the identical parameters.
    #[serde(flatten)]
    pub(crate) query: lobby::LobbyQuery,
}

/// What an upgrade whose ticket opened nothing is answered, whatever the
/// reason: unknown, used, expired, or for another socket. One sentence, so a
/// stranger learns nothing from it, and a fixed one, so a client can tell it
/// from every other `401` and fetch a fresh ticket.
pub(crate) const TICKET_REFUSED: &str = baylee_protocol::TICKET_REFUSED;

/// Which socket a ticket is asked for (`POST /ws-ticket`).
///
/// @description Which socket the ticket opens, by `socket`.
/// @openapi
#[derive(Deserialize)]
#[serde(tag = "socket", rename_all = "snake_case")]
pub(crate) enum TicketFor {
    /// `/lobby/ws`, proven by the session in `Authorization`.
    Lobby,
    /// `/games/{game}/ws`, proven by that seat's token in `Authorization`.
    Seat {
        /// @description The game the seat is at.
        /// @internal
        /// The game.
        game: String,
    },
    /// `/social/ws`, proven by the session; refused `403` on a gateway
    /// without chat.
    Social,
    /// `/games/{game}/watch`, proven by the session; refused `403` at a
    /// table that allows no spectators.
    Watch {
        /// @description The game to watch.
        /// @internal
        /// The game.
        game: String,
    },
    /// @description A named visit to a friend's public game or ranked duel.
    FriendWatch {
        /// @description The game to watch.
        game: String,
        /// @description Public tag of the seated friend.
        tag: String,
    },
}

/// A single-use ticket: what `POST /ws-ticket` and a host's chair ticket
/// answer.
///
/// @description A single-use ticket and how long it lives.
/// @openapi
#[derive(Serialize)]
pub(crate) struct TicketGrant {
    // In key order: the bytes the `json!` it replaced wrote (serde_json sorts keys).
    /// @description Seconds it lives unspent.
    pub(crate) expires_in: u64,
    /// @description The ticket: random, single use, and spent the moment
    /// it is shown, whether or not what it opens is still there.
    pub(crate) ticket: String,
}

/// `POST /ws-ticket` — trade a bearer token for a ticket to open one socket
/// with (#294).
///
/// The bearer is what proves the socket today: the session for the lobby
/// feed, the seat token for a seat. The ticket is bound to it and to the
/// socket it names; see `wsticket.rs`. Neither the bearer nor the ticket is
/// ever logged.
///
/// @route POST /ws-ticket
/// @scope public
/// @summary Buy a ticket to open a socket
/// @description A browser cannot put a header on a WebSocket, and a secret
/// must not ride in an address, so a socket is opened with a single-use
/// ticket bought here (`?ticket=`). The lobby feed, the social socket and a
/// spectator's socket are bought with the session; a seat's socket with
/// that seat's token, as `Authorization: Bearer`. A ticket opens only the
/// socket it was bought for, and only while what bought it still stands.
/// @tag Lobby
/// @security bearer
/// @security `seatToken`
/// @insert `SessionRefusals`
/// @return 401: `$ErrorBody` "No bearer, or one that opens nothing: an invalid or expired session, or a seat token that is not this game's (`invalid seat token`, `ticket expired or used`)"
/// @return 403: `$ErrorBody` "The account is banned (`ban`) or must accept the terms first (`terms_required`), the gateway has no chat (`social`), or the visit was refused (`friend_watch`)"
/// @return 404: `$ErrorBody` "No such game (`seat`) or no game open to this spectator (`watch`, `friend_watch`)"
/// @return 409: `$ErrorBody` "Two hosts run this ranked duel (`friend_watch`)"
/// @return 422: `$ErrorBody` "The friend's client predates named visits. Only public games allow fallback"
/// @return 429: `$ErrorBody` "More than 30 spectators' tickets for this account in a minute (`watch`, `friend_watch`)"
/// @return 503: `$ErrorBody` "The account store is unavailable, or too many sockets are being opened"
pub(crate) async fn ws_ticket(
    State(state): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<TicketFor>,
) -> Result<Json<TicketGrant>, (StatusCode, Json<ErrorBody>)> {
    let grant = match body {
        TicketFor::Lobby => {
            let session = authed_session(&state, &headers).await?;
            wsticket::Grant::Lobby {
                account_id: session.account_id,
                session: session.key,
            }
        }
        TicketFor::Social => {
            if !state.social.on() {
                return Err(err(StatusCode::FORBIDDEN, "this gateway has no chat"));
            }
            let session = authed_session(&state, &headers).await?;
            wsticket::Grant::Social {
                account_id: session.account_id,
                session: session.key,
            }
        }
        TicketFor::Watch { game } => watch_grant(&state, &headers, game, None).await?,
        TicketFor::FriendWatch { game, tag } => {
            watch_grant(&state, &headers, game, Some(tag)).await?
        }
        TicketFor::Seat { game } => {
            let bearer = bearer_token(&headers)
                .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "missing bearer token"))?;
            let token_hash = auth::token_hash(bearer);
            let lobby = state.lobby.lock();
            let table = lobby
                .games
                .get(&game)
                .ok_or_else(|| err(StatusCode::NOT_FOUND, baylee_protocol::NO_SUCH_GAME))?;
            let seated = seat_of_token(table, bearer)
                .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "invalid seat token"))?;
            wsticket::Grant::Seat {
                game_id: game,
                seat: seated,
                seat_token_hash: token_hash,
            }
        }
    };
    if let wsticket::Grant::Seat {
        game_id,
        seat,
        seat_token_hash,
    } = &grant
    {
        let authorization =
            super::seat_socket::SeatAuthorization::read(&state, game_id, *seat, seat_token_hash)
                .ok_or_else(|| err(StatusCode::UNAUTHORIZED, TICKET_REFUSED))?;
        if authorization
            .session(&state, game_id, *seat)
            .await
            .is_none()
        {
            return Err(err(StatusCode::UNAUTHORIZED, TICKET_REFUSED));
        }
    }
    let ticket = state
        .tickets
        .issue(grant, std::time::Instant::now())
        .map_err(|wsticket::Full| {
            tracing::warn!("the socket ticket store is full");
            err(
                StatusCode::SERVICE_UNAVAILABLE,
                "too many sockets are being opened",
            )
        })?;
    Ok(Json(TicketGrant {
        ticket,
        expires_in: state.tickets.ttl().as_secs(),
    }))
}

async fn watch_grant(
    state: &Shared,
    headers: &HeaderMap,
    game: String,
    target: Option<String>,
) -> Result<wsticket::Grant, (StatusCode, Json<ErrorBody>)> {
    let session = authed_session(state, headers).await?;
    // Each spectator that opens asks the engine for a whole snapshot,
    // sent to everybody watching, however briefly it stays.
    if !state.watch_tickets.allow(&session.account_id) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many attempts"));
    }
    let world = {
        let lobby = state.lobby.lock();
        let table = lobby
            .games
            .get(&game)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, baylee_protocol::NO_SUCH_GAME))?;
        let pass = table.world.as_ref().and_then(|_| {
            state
                .world
                .watch_pass(&game, &session.account_id, &session.key)
        });
        super::watch::watch_door(table, pass, target.is_some())?;
        pass
    };
    let friend = if let Some(tag) = target {
        let (account, _) = crate::social::follow::authorize(state, &session, &game, &tag).await?;
        Some((tag, account))
    } else {
        None
    };
    Ok(wsticket::Grant::Watch {
        game_id: game,
        session: session.key,
        world,
        friend,
    })
}

/// The bearer token of a request, if it names one.
pub(crate) fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
}

/// Spends an upgrade's ticket on `door`, or says why it opened nothing.
///
/// The reason goes to the debug log for whoever runs the gateway; the
/// caller gets [`TICKET_REFUSED`] whichever it was.
pub(crate) fn spend_ticket(
    state: &AppState,
    ticket: &str,
    door: &wsticket::Door,
) -> Result<wsticket::Grant, (StatusCode, Json<ErrorBody>)> {
    state
        .tickets
        .consume(ticket, door, std::time::Instant::now())
        .map_err(|why| {
            tracing::debug!(?why, "a socket ticket opened nothing");
            err(StatusCode::UNAUTHORIZED, TICKET_REFUSED)
        })
}

/// A token in the query string, from a client older than #294, while the
/// window for those is still open ([`wsticket::LEGACY_UNTIL`]).
///
/// Said at `info` each time, naming the route and never the token, so an
/// operator can see when the last old client stopped dialling.
pub(crate) fn legacy_token<'a>(
    state: &AppState,
    token: Option<&'a str>,
    route: &'static str,
) -> Result<&'a str, (StatusCode, Json<ErrorBody>)> {
    let token = token.ok_or_else(|| err(StatusCode::UNAUTHORIZED, "missing ticket"))?;
    if !wsticket::legacy_open(state.legacy_until, auth::now_secs()) {
        return Err(err(
            StatusCode::UNAUTHORIZED,
            "a token in the address is no longer accepted; update the client",
        ));
    }
    tracing::info!(
        route,
        until = wsticket::LEGACY_UNTIL_DATE,
        "opened with a token in the query string (#294)"
    );
    Ok(token)
}
