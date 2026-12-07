//! HTTP contract and admission for Gateway-managed MCP seats.
use super::{BODY_DEADLINE, Invitation, proxy};
use crate::{ErrorBody, Shared, chair, err};
use axum::{
    Json, Router,
    body::to_bytes,
    extract::{Path, Request, State},
    http::StatusCode,
    response::{IntoResponse as _, Response},
    routing::post,
};
use serde::Deserialize;
use tokio::sync::oneshot;
use uuid::Uuid;

const MAX_BOOT_REQUEST: usize = 512;

pub(crate) fn routes() -> Router<Shared> {
    Router::new()
        .route(
            "/lobby/games/{id}/chairs/{seat}/mcp/hosted",
            post(provision).delete(revoke),
        )
        .route("/mcp/seat/{allocation}/enroll", post(enroll))
        .route("/mcp/seat/{allocation}", post(tools))
        .layer(axum::middleware::map_response(crate::admin::never_stored))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Setup {
    #[serde(default)]
    forward_reports: bool,
}

type Refusal = (StatusCode, Json<ErrorBody>);

async fn account_barrier(
    state: &Shared,
) -> Result<Option<tokio::sync::RwLockReadGuard<'_, ()>>, Refusal> {
    if state.central.is_some() {
        tokio::time::timeout(BODY_DEADLINE, state.central_barrier.read())
            .await
            .map(Some)
            .map_err(|_| {
                err(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "the account service is busy",
                )
            })
    } else {
        Ok(None)
    }
}

/// @route POST /lobby/games/{id}/chairs/{seat}/mcp/hosted
/// @scope public
/// @operation-id `host_mcp_chair`
/// @summary Create a one-use invitation to a hosted MCP chair
/// @description The authenticated room host reserves a waiting casual chair
/// and starts one bounded worker. Optional JSON `forward_reports: true`
/// permits that chair to file a report through the Gateway.
/// @security bearer
/// @path-param id: String "The game UUID"
/// @path-param seat: usize "The opponent chair, counted from 0"
/// @insert `SessionRefusals`
/// @return 201: `$Invitation` "The invitation for this seat"
/// @return 404: `$ErrorBody` "Hosted MCP is disabled or the chair was not found"
/// @return 409: `$ErrorBody` "The chair is occupied or its game has started"
/// @return 429: `$ErrorBody` "The worker or chair reservation budget is exhausted"
pub(crate) async fn provision(
    State(state): State<Shared>,
    Path((game, seat)): Path<(String, usize)>,
    request: Request,
) -> Result<(StatusCode, Json<Invitation>), Refusal> {
    let hosted = state.hosted_mcp.clone().ok_or_else(disabled)?;
    if !hosted.addressed(&request) {
        return Err(err(
            StatusCode::FORBIDDEN,
            "the request must use the configured Gateway origin",
        ));
    }
    let (parts, body) = request.into_parts();
    if baylee_mcp::http::bearer(&parts.headers).is_none() {
        return Err(err(StatusCode::UNAUTHORIZED, "a host session is required"));
    }
    let body = tokio::time::timeout(BODY_DEADLINE, to_bytes(body, MAX_BOOT_REQUEST))
        .await
        .map_err(|_| {
            err(
                StatusCode::REQUEST_TIMEOUT,
                "the reservation body timed out",
            )
        })?
        .map_err(|_| {
            err(
                StatusCode::PAYLOAD_TOO_LARGE,
                "the reservation body is too large",
            )
        })?;
    let setup: Setup = serde_json::from_slice(if body.is_empty() { b"{}" } else { &body })
        .map_err(|_| err(StatusCode::BAD_REQUEST, "the reservation body is invalid"))?;
    let (permit, grant) = {
        // As for the desktop reservation, the host's session stays under
        // Central's request barrier while the Gateway assigns the chair.
        let _guard = account_barrier(&state).await?;
        let reservation = chair::McpReservation::authorize(&state, &parts.headers).await?;
        let permit = hosted.capacity.clone().try_acquire_owned().map_err(|_| {
            err(
                StatusCode::TOO_MANY_REQUESTS,
                "hosted MCP worker capacity is full",
            )
        })?;
        (permit, reservation.assign(&state, game, seat)?.grant)
    };
    let (send, receive) = oneshot::channel();
    tokio::spawn(async move {
        let launched = hosted
            .launch(state, grant, setup.forward_reports, permit)
            .await;
        let _ = send.send(launched);
    });
    let launched = receive
        .await
        .map_err(|_| launch_failed())?
        .map_err(|()| launch_failed())?;
    Ok((StatusCode::CREATED, Json(launched.into_invitation())))
}

/// @route DELETE /lobby/games/{id}/chairs/{seat}/mcp/hosted
/// @scope public
/// @operation-id `revoke_hosted_mcp_chair`
/// @summary Withdraw a hosted MCP chair and its invitation
/// @security bearer
/// @path-param id: String "The game UUID"
/// @path-param seat: usize "The opponent chair, counted from 0"
/// @insert `SessionRefusals`
/// @return 202: "The seat grant was withdrawn and its worker was asked to stop"
/// @return 404: `$ErrorBody` "No managed worker for this chair"
pub(crate) async fn revoke(
    State(state): State<Shared>,
    Path((game, seat)): Path<(String, usize)>,
    request: Request,
) -> Result<StatusCode, Refusal> {
    let hosted = state.hosted_mcp.as_ref().ok_or_else(disabled)?;
    if !hosted.addressed(&request) {
        return Err(err(
            StatusCode::FORBIDDEN,
            "the request must use the configured Gateway origin",
        ));
    }
    if baylee_mcp::http::bearer(request.headers()).is_none() {
        return Err(err(StatusCode::UNAUTHORIZED, "a host session is required"));
    }
    let _guard = account_barrier(&state).await?;
    let owner = crate::authed_session(&state, request.headers()).await?;
    let lobby = state.lobby.lock();
    if owner.guest
        || !lobby
            .games
            .get(&game)
            .is_some_and(|table| table.hosted_by(&owner.account_id))
    {
        return Err(err(
            StatusCode::FORBIDDEN,
            "only the room's current host can withdraw its worker",
        ));
    }
    let mut workers = hosted.workers.lock();
    let allocation = workers
        .iter()
        .find_map(|(id, lease)| (lease.game == game && lease.seat == seat).then_some(*id))
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no hosted MCP worker for this chair"))?;
    if let Some(lease) = workers.remove(&allocation) {
        lease.revoke();
    }
    Ok(StatusCode::ACCEPTED)
}

fn disabled() -> Refusal {
    err(StatusCode::NOT_FOUND, "hosted MCP is disabled")
}

fn launch_failed() -> Refusal {
    err(
        StatusCode::SERVICE_UNAVAILABLE,
        "the hosted MCP worker could not start",
    )
}

/// @route POST /mcp/seat/{allocation}/enroll
/// @scope public
/// @operation-id `enroll_hosted_mcp_seat`
/// @summary Trade a one-use invitation for an assigned seat bearer
/// @path-param allocation: String "The allocation from the host's invitation"
/// @return 200: "An expiring seat bearer"
/// @return 401: "Missing, invalid or spent enrollment credential"
pub(crate) async fn enroll(
    State(state): State<Shared>,
    Path(allocation): Path<Uuid>,
    request: Request,
) -> Response {
    forward(state, allocation, request, proxy::Route::Enroll).await
}

/// @route POST /mcp/seat/{allocation}
/// @scope public
/// @operation-id `hosted_mcp_seat_tools`
/// @summary Discover and call an assigned seat's MCP tools
/// @path-param allocation: String "The allocation from the host's invitation"
/// @return 200: "An MCP JSON-RPC response for this seat"
/// @return 401: "Missing, invalid or expired seat bearer"
pub(crate) async fn tools(
    State(state): State<Shared>,
    Path(allocation): Path<Uuid>,
    request: Request,
) -> Response {
    forward(state, allocation, request, proxy::Route::Tools).await
}

async fn forward(
    state: Shared,
    allocation: Uuid,
    request: Request,
    route: proxy::Route,
) -> Response {
    let Some(hosted) = &state.hosted_mcp else {
        return disabled().into_response();
    };
    if !hosted.addressed(&request) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let lease = hosted.workers.lock().get(&allocation).cloned();
    let Some(lease) = lease else {
        return proxy::unauthorized();
    };
    lease
        .forward(&hosted.client, &hosted.requests, request, route)
        .await
}
