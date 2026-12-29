use super::{
    ChairGrant, ErrorBody, GUEST_REFUSED, HeaderMap, Json, Path, SWITCHED_OFF, SeatGrant, Shared,
    State, StatusCode, auth, authed_session, err, lobby,
};
use baylee_protocol::{
    MCP_CHAIR_PREFIX,
    v1::{self, envelope::Msg},
};

pub(super) fn is_name(name: &str) -> bool {
    name.get(..MCP_CHAIR_PREFIX.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(MCP_CHAIR_PREFIX))
}

pub(crate) fn left(seat: usize) -> Msg {
    Msg::SeatDetached(v1::SeatDetached {
        seat: u32::try_from(seat).expect("lobby seat index"),
        left: true,
    })
}

/// Handle a retirement before the engine's first attachment.
pub(crate) fn retired(chair: &lobby::LobbySeat) -> Option<Msg> {
    let delegate = chair.delegate.as_ref()?;
    (delegate.mcp && !delegate.ready && chair.seat_token_hash.is_none()).then(|| left(chair.seat))
}

/// A new authority cannot attest offers and receipts issued by the old one.
/// Fence even a stored row from just before an unacknowledged retirement.
pub(crate) fn restore(chair: &mut lobby::LobbySeat) {
    if let Some(delegate) = chair.delegate.as_mut()
        && delegate.mcp
    {
        chair.seat_token_hash = None;
        delegate.ready = false;
    }
}

pub(super) fn pending_retirement(state: &Shared, id: &str, hash: &str) -> Option<usize> {
    state
        .lobby
        .lock()
        .games
        .get(id)?
        .seats
        .iter()
        .position(|chair| {
            chair
                .mcp_retirement
                .as_deref()
                .is_some_and(|pending| auth::ct_eq(pending, hash))
        })
}

pub(super) async fn persist_retirement(
    state: &Shared,
    id: &str,
    seat: usize,
) -> Result<StatusCode, (StatusCode, Json<ErrorBody>)> {
    state.keeper.sync(id).await.map_err(|_| {
        err(
            StatusCode::SERVICE_UNAVAILABLE,
            "could not persist the retired chair; retry its leave request",
        )
    })?;
    if let Some(chair) = state
        .lobby
        .lock()
        .games
        .get_mut(id)
        .and_then(|game| game.seats.get_mut(seat))
    {
        chair.mcp_retirement = None;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// @description Claim an approved local agent offer. Omit the body for the host's own chair.
/// @openapi
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct McpClaim {
    /// @description The approved offer revision, absent for a host reservation.
    offer_id: Option<String>,
}

/// @route POST /lobby/games/{id}/chairs/{seat}/mcp
/// @scope public
/// @summary Reserve an online chair for a local MCP companion
/// @description The signed-in host or the author of an approved offer
/// reserves a waiting casual chair. The gateway assigns the
/// public `LLM-MCP-Pn` name and issues a bearer for that seat only.
/// @tag Chairs
/// @operation-id `reserve_mcp_chair`
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "The room's game id"
/// @path-param seat: usize "The opponent chair, counted from 0"
/// @body optional `$McpClaim`
/// @return 400: `$ErrorBody` "Invalid offer claim"
/// @return 200: `$ChairGrant` "The MCP delegate's seat capability"
/// @return 403: `$ErrorBody` "The caller cannot assign a model to this room"
/// @return 404: `$ErrorBody` "No such room or chair"
/// @return 409: `$ErrorBody` "The room is playing, the chair is occupied, or the caller was shown this table's hidden cards as an administrator"
/// @return 429: `$ErrorBody` "Too many chair reservations"
pub(crate) async fn reserve(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path((id, seat)): Path<(String, usize)>,
    body: axum::body::Bytes,
) -> Result<Json<ChairGrant>, (StatusCode, Json<ErrorBody>)> {
    let reservation = Reservation::authorize(&state, &headers).await?;
    let offer = if body.is_empty() {
        None
    } else {
        serde_json::from_slice::<McpClaim>(&body)
            .map_err(|_| err(StatusCode::BAD_REQUEST, "invalid chair claim"))?
            .offer_id
    };
    reservation
        .claim(&state, id, seat, offer.as_deref())
        .map(Json)
}

/// A checked host session before assigning a chair or claiming worker capacity.
pub(crate) struct Reservation {
    pub(super) host: String,
    central_session: Option<Vec<u8>>,
}

impl Reservation {
    pub(crate) async fn authorize(
        state: &Shared,
        headers: &HeaderMap,
    ) -> Result<Self, (StatusCode, Json<ErrorBody>)> {
        if !state.chair_tickets_enabled {
            return Err(err(StatusCode::FORBIDDEN, SWITCHED_OFF));
        }
        let session = authed_session(state, headers).await?;
        if session.guest {
            return Err(err(StatusCode::FORBIDDEN, GUEST_REFUSED));
        }
        let host = session.account_id;
        if !state.chair_limiter.allow(&format!("mint:{host}")) {
            return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many attempts"));
        }
        Ok(Self {
            host,
            central_session: crate::central::seat_binding(state, headers)?,
        })
    }

    pub(crate) fn assign(
        self,
        state: &Shared,
        id: String,
        seat: usize,
    ) -> Result<ChairGrant, (StatusCode, Json<ErrorBody>)> {
        self.claim(state, id, seat, None)
    }

    fn claim(
        self,
        state: &Shared,
        id: String,
        seat: usize,
        offer: Option<&str>,
    ) -> Result<ChairGrant, (StatusCode, Json<ErrorBody>)> {
        super::updating(state)?;
        let seat_token = auth::new_token();
        let mut lobby = state.lobby.lock();
        let game = lobby
            .games
            .get_mut(&id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        let allowed = match offer {
            None => game.hosted_by(&self.host),
            Some(revision) => game
                .seats
                .get(seat)
                .and_then(|chair| chair.mcp_offer.as_ref())
                .is_some_and(|o| o.permits(game, &self.host, revision)),
        };
        if game.ranked.is_some() || game.world.is_some() || game.challenge.is_some() || !allowed {
            return Err(err(
                StatusCode::FORBIDDEN,
                "a casual room's host must approve this agent",
            ));
        }
        if game.state != lobby::LobbyState::Waiting {
            return Err(err(StatusCode::CONFLICT, "game already started"));
        }
        game.refuse_who_saw(&self.host)?;
        // A host can hand the room on and leave chair zero free.
        let chair = game
            .seats
            .get_mut(seat)
            .filter(|s| seat < 8 && (seat != 0 || s.account_id.is_none()))
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such MCP chair"))?;
        if chair.occupied() {
            return Err(err(StatusCode::CONFLICT, "select an unoccupied chair"));
        }
        if offer.is_some() && chair.mcp_deck_locked() {
            return Err(err(StatusCode::CONFLICT, "the host assigned this deck"));
        }
        game.places.vacate(seat);
        chair.mcp_offer = None;
        if offer.is_some() {
            // Host approval never implicitly shares a preselected private deck.
            chair.deck = None;
            chair.review = None;
            chair.mcp_upload = None;
            chair.off_list = false;
        }
        chair.kind = lobby::SeatKind::Human;
        chair.ai = None;
        chair.hosted = None;
        if !chair.assigned() {
            chair.review = None;
            chair.deck_name.clear();
        }
        chair.delegate = Some(lobby::Delegate {
            mcp: true,
            by: self.host,
            name: format!("{MCP_CHAIR_PREFIX}P{}", seat + 1),
            ready: false,
            reported: false,
        });
        chair.seat_token_hash = Some(auth::token_hash(&seat_token));
        chair.central_session = self.central_session;
        let decide_secs = game.house_rules.decision_timeout_secs;
        drop(lobby);
        state.lobby_moved();
        Ok(ChairGrant {
            grant: SeatGrant::ordinary(id, seat, seat_token),
            decide_secs,
        })
    }
}
