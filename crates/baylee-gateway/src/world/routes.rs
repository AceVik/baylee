//! Native-only world handshakes use a header for the credential. There is
//! no URL fallback, no caller-selected player identity and no anonymous WS.
use super::{access::Role, relay::Principal, socket};
use crate::{
    ErrorBody, HeaderMap, Json, Query, Router, Shared, State, StatusCode, WebSocketUpgrade,
    authed_session, central, connection, err, get, presence, store,
};
use axum::{
    http::header,
    response::{IntoResponse, Response},
};
use baylee_world_protocol::{MAX_CLIENT, MAX_FRAME, Status, VERSION};
use serde::Deserialize;
use std::sync::atomic::Ordering;

type Error = (StatusCode, Json<ErrorBody>);

pub(crate) fn routes(state: &Shared) -> Router<Shared> {
    Router::new()
        .route("/world/status", get(world_status))
        .route("/world/realm", get(world_realm))
        .route("/world/worker", get(world_worker))
        .merge(connection::players(
            &state.player_sockets,
            connection::WORLD,
            Router::new().route("/world/ws", get(world_player)),
        ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Version {
    version: u16,
}

impl Version {
    fn check(&self) -> Result<(), Error> {
        if self.version == VERSION {
            Ok(())
        } else {
            Err(err(StatusCode::CONFLICT, "incompatible world protocol"))
        }
    }
}

fn operator(state: &Shared, headers: &HeaderMap, role: Role) -> Result<(), Error> {
    if state
        .world
        .access
        .as_ref()
        .is_some_and(|access| access.accepts(headers, role))
    {
        Ok(())
    } else {
        Err(err(StatusCode::UNAUTHORIZED, "world credential refused"))
    }
}

fn unavailable() -> Error {
    err(StatusCode::SERVICE_UNAVAILABLE, "world unavailable")
}

async fn player_session(state: &Shared, headers: &HeaderMap) -> Result<store::Session, Error> {
    if headers.get_all(header::AUTHORIZATION).iter().count() != 1 {
        return Err(err(
            StatusCode::UNAUTHORIZED,
            "expected one authorization header",
        ));
    }
    authed_session(state, headers).await
}

/// @route GET /world/status
/// @scope public
/// @summary Discover Adventure availability
/// @description Requires the gateway session in the Authorization header.
/// An absent or recovering realm answers online=false. The world protocol
/// version is independent of the protocol used at a table. Send
/// Accept: application/cbor for a binary status object.
/// @tag Gateway
/// @security bearer
/// @insert `SessionRefusals`
/// @return 200: `{ type: object, required: [version, online], properties: { version: { type: integer, minimum: 1 }, online: { type: boolean } } }` "World protocol and admission status"
async fn world_status(State(state): State<Shared>, headers: HeaderMap) -> Result<Response, Error> {
    player_session(&state, &headers).await?;
    let online = state.world.health().is_some_and(|world| world.online);
    let status = Status {
        version: VERSION,
        online,
    };
    let common = [
        (header::CACHE_CONTROL, "no-store"),
        (header::VARY, "Accept"),
    ];
    if headers
        .get(header::ACCEPT)
        .is_some_and(|h| h == "application/cbor")
    {
        let body = baylee_world_protocol::wire::encode(&status).map_err(|_| unavailable())?;
        return Ok((common, [(header::CONTENT_TYPE, "application/cbor")], body).into_response());
    }
    Ok((common, Json(status)).into_response())
}

/// @channel worldRealm /world/realm
/// @scope public
/// @summary The single trusted Adventure coordinator
/// @description Outbound from the realm. 401 on a disabled or incorrect role
/// credential, 409 on a protocol mismatch or occupied relay. Each binary
/// message carries one CBOR value of at most 262144 bytes. A disconnect ends every
/// player and worker link in that generation.
/// @ws-header Authorization: String required "Bearer `BAYLEE_REALM_TOKEN`"
/// @ws-query version: u16 required "World protocol version"
/// @receive `RealmOut`: `{ type: object, minProperties: 1, maxProperties: 1, propertyNames: { enum: [Ready, Player, Disconnect, Worker, Launch, Reconcile, Chat] } }` application/cbor "Only the gateway can issue a Seat or Chat event. Chat resolves a one-use request to live recipients. Launch requests carry an encounter ID, one to four entrants and the encounter tier."
/// @send `GatewayIn`: `{ type: object, minProperties: 1, maxProperties: 1, propertyNames: { enum: [Join, Input, Leave, Worker, Lost, Outcome, Chat] } }` application/cbor "Routed by opaque link IDs or encounter ID. Chat requests carry only session, channel and request ID."
async fn world_realm(
    State(state): State<Shared>,
    headers: HeaderMap,
    Query(version): Query<Version>,
    ws: WebSocketUpgrade,
) -> Result<Response, Error> {
    operator(&state, &headers, Role::Realm)?;
    version.check()?;
    let (realm, inbox) = socket::Realm::reserve(&state)
        .ok_or_else(|| err(StatusCode::CONFLICT, "world realm already connected"))?;
    Ok(ws
        .max_message_size(MAX_FRAME)
        .max_frame_size(MAX_FRAME)
        .on_upgrade(move |socket| realm.run(socket, inbox)))
}

/// @channel worldWorker /world/worker
/// @scope public
/// @summary One Adventure simulation worker
/// @description An outbound connection from an operator-approved machine.
/// The worker speaks only the simulation protocol. Requires an attached
/// coordinator. Each binary message carries one CBOR value of at most
/// 262144 bytes including the routing wrapper on the realm link.
/// @ws-header Authorization: String required "Bearer `BAYLEE_WORLD_TOKEN`"
/// @ws-query version: u16 required "World protocol version"
/// @receive `WorkerUp`: `{ oneOf: [ { type: string, enum: [Heartbeat] }, { type: object, minProperties: 1, maxProperties: 1, propertyNames: { enum: [Hello, Frame] } } ] }` application/cbor "Capacity and content fingerprint, simulation update or liveness probe."
/// @send `WorkerDown`: `{ oneOf: [ { type: string, enum: [Heartbeat] }, { type: object, minProperties: 1, maxProperties: 1, propertyNames: { enum: [Assign, Revoke, Enter, Leave, Move, Steer, Orders] } } ] }` application/cbor "Region assignments, movement, temporary NPC orders, or liveness probe."
async fn world_worker(
    State(state): State<Shared>,
    headers: HeaderMap,
    Query(version): Query<Version>,
    ws: WebSocketUpgrade,
) -> Result<Response, Error> {
    operator(&state, &headers, Role::Worker)?;
    version.check()?;
    let link = state.world.link().ok_or_else(unavailable)?;
    Ok(ws
        .max_message_size(MAX_FRAME)
        .max_frame_size(MAX_FRAME)
        .on_upgrade(move |socket| socket::serve(socket, link, Principal::Worker, state)))
}

/// @channel worldPlayer /world/ws
/// @scope public
/// @summary A signed-in player's Adventure link
/// @description The native client uses a bearer header on upgrade. Refused
/// with 401 or 403 for an invalid session, 409 on version mismatch, 429
/// at the socket limit and 503 without a ready realm. Each binary message
/// carries one CBOR value. Events are limited to 262144 bytes. Client intents
/// are limited to 4096 bytes, 60 in a burst and 30 per second thereafter.
/// Only a public display name, owner
/// pseudonym and fresh link ID accompany admission to the coordinator.
/// @ws-header Authorization: String required "Bearer gateway session"
/// @ws-query version: u16 required "World protocol version"
/// @receive `WorldCommand`: `{ oneOf: [ { type: string, enum: [Travel, TownPortal, LeaveParty] }, { type: object, minProperties: 1, maxProperties: 1, propertyNames: { enum: [Create, CreateNamed, Select, UseDeck, SaveDeck, Move, Steer, Talk, EndDialogue, Accept, Complete, Buy, Pickup, MoveItem, UnequipTo, Sell, SellCard, Equip, Invite, Answer, Challenge, Ready, Barter, Respond, Chat, Market, Guild] } } ] }` application/cbor "No owner, session, reward, seat or outcome can be supplied. Chat takes a Zone, Party or Guild channel and up to 240 characters of plain text."
/// @send `WorldEvent`: `{ oneOf: [ { type: string, enum: [Create] }, { type: object, minProperties: 1, maxProperties: 1, propertyNames: { enum: [Roster, View, Motion, Dialogue, Reunion, Greeting, Notice, Seat, Chat, Market, Guild] } } ] }` application/cbor "Updates for this player. Keep private seat credentials, conversations and chat out of logs."
async fn world_player(
    State(state): State<Shared>,
    headers: HeaderMap,
    Query(version): Query<Version>,
    ws: WebSocketUpgrade,
) -> Result<Response, Error> {
    let session = player_session(&state, &headers).await?;
    version.check()?;
    let link = state
        .world
        .link()
        .filter(|link| link.ready.load(Ordering::Acquire))
        .ok_or_else(unavailable)?;
    let place = presence::socket_place(&state, &session.account_id)?;
    let live = central::watched(&state, &session)
        .map_err(|status| err(status, "world session unavailable"))?;
    // A local bearer can be revoked between its database lookup and the
    // new watch. Confirm it once with that watch in place. Central sessions
    // are already watched when the bearer is resolved.
    if !session.central {
        let current = player_session(&state, &headers).await?;
        if current.account_id != session.account_id || current.key != session.key {
            return Err(err(StatusCode::UNAUTHORIZED, "world session changed"));
        }
    }
    let account = store::account(&state.db, &session.account_id)
        .await
        .map_err(|_| unavailable())?
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "world session ended"))?;
    let principal = Principal::Player {
        live,
        name: account.display_name,
        tag: crate::handle::tag_text(account.tag),
        guest: account.guest,
    };
    Ok(ws
        .max_message_size(MAX_CLIENT)
        .max_frame_size(MAX_CLIENT)
        .read_buffer_size(crate::routes::PLAYER_READ_BUFFER)
        .on_upgrade(move |socket| async move {
            let _place = place;
            socket::serve(socket, link, principal, state).await;
        }))
}
