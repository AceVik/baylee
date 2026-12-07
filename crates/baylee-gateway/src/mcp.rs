//! The Gateway operator MCP endpoint on the loopback console listener.
mod measurements;

use std::collections::BTreeMap;
use std::future::{Future, ready};
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::{
    Router,
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse as _, Response},
    routing::post,
};
use baylee_mcp::{
    Tools, args,
    http::{BearerDigest, bearer, loopback_request, loopback_tools},
    tool,
};
use baylee_protocol::seathost::State as ProfileState;
use rmcp::model::{CallToolRequestParams, CallToolResult, ErrorData, Tool};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;

use crate::{Shared, admin, auth, routes};

use measurements::{EndpointEvent, Measurements, Operation};

const LIMIT_BYTES: usize = 16 * 1024;
const MAX_IN_FLIGHT: usize = 16;
const MAX_REQUESTS_PER_MINUTE: usize = 600;
const DEADLINE: Duration = Duration::from_secs(5);
const OPERATOR: &str = "mcp_operator";

/// The credential is provisioned out of band. The process retains its digest.
pub(crate) struct OperatorSettings {
    digest: BearerDigest,
    expires_at: Option<u64>,
}

impl OperatorSettings {
    /// Parse the opt-in settings without printing any credential material.
    pub(crate) fn read(
        digest: Option<&str>,
        expiry: Option<&str>,
        console_enabled: bool,
        other_credentials: &[Option<&str>],
    ) -> Result<Option<Self>, &'static str> {
        let Some(digest) = digest else {
            return if expiry.is_some() {
                Err("BAYLEE_MCP_OPERATOR_EXPIRES_UNIX requires BAYLEE_MCP_OPERATOR_SHA256")
            } else {
                Ok(None)
            };
        };
        if !console_enabled {
            return Err("Gateway MCP operator tools require the loopback admin listener");
        }
        let digest = BearerDigest::from_hex(digest)
            .ok_or("BAYLEE_MCP_OPERATOR_SHA256 must be a lowercase SHA-256 digest")?;
        if other_credentials
            .iter()
            .flatten()
            .any(|token| digest.matches(token))
        {
            return Err("Gateway MCP operator authorization requires a distinct credential");
        }
        let expires_at = expiry
            .map(|value| {
                value
                    .parse::<u64>()
                    .ok()
                    .filter(|timestamp| *timestamp > 0)
                    .ok_or("BAYLEE_MCP_OPERATOR_EXPIRES_UNIX must be a positive Unix timestamp")
            })
            .transpose()?;
        Ok(Some(Self { digest, expires_at }))
    }

    fn admitted_for(&self, token: &str, now: Duration) -> Option<Duration> {
        let duration = self.expires_at.map_or(DEADLINE, |at| {
            Duration::from_secs(at).saturating_sub(now).min(DEADLINE)
        });
        (!duration.is_zero() && self.digest.accepts(token)).then_some(duration)
    }
}

struct Admission {
    settings: OperatorSettings,
    measurements: Arc<Measurements>,
    requests: auth::RateLimiter,
    in_flight: Semaphore,
}

/// Attach only to the loopback listener. The console's existing bearer and
/// MCP's operator bearer are evaluated by independent middleware.
/// @route POST /mcp/operator
/// @scope admin
/// @summary Discover and call Gateway operator tools
/// @description MCP Streamable HTTP. A separately provisioned operator
/// bearer opens only bounded aggregate reads on this listener.
/// @tag Admin
/// @operation-id `gateway_mcp_operator`
/// @security `mcpOperator`
/// @return 200: "MCP JSON-RPC response"
/// @return 202: "MCP notification accepted"
/// @return 400: "Invalid MCP request or unsupported protocol edition"
/// @return 401: "Missing, invalid or expired operator bearer"
/// @return 403: "The request came from a browser or addressed a non-loopback host"
/// @return 408: "The request deadline expired"
/// @return 413: "The request body exceeds 16 KiB"
/// @return 429: "The request or concurrent call budget is exhausted"
pub(crate) fn operator(gateway: Shared, settings: OperatorSettings, listener_ip: IpAddr) -> Router {
    let measurements = Arc::new(Measurements::default());
    let tools = OperatorTools {
        gateway,
        measurements: measurements.clone(),
    };
    let service = loopback_tools(tools, LIMIT_BYTES, listener_ip);
    let admission = Arc::new(Admission {
        settings,
        measurements,
        requests: auth::RateLimiter::new(Duration::from_secs(60), MAX_REQUESTS_PER_MINUTE),
        in_flight: Semaphore::new(MAX_IN_FLIGHT),
    });

    Router::new()
        .route(
            "/mcp/operator",
            post(move |request: Request| async move { service.handle(request).await }),
        )
        .layer(middleware::from_fn_with_state(admission, guard))
        .layer(middleware::map_response(admin::never_stored))
}

async fn guard(State(admission): State<Arc<Admission>>, request: Request, next: Next) -> Response {
    let headers = request.headers();
    if !loopback_request(request.uri(), headers) {
        admission.measurements.endpoint(EndpointEvent::Forbidden);
        return StatusCode::FORBIDDEN.into_response();
    }
    let grant = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|now| admission.settings.admitted_for(bearer(headers)?, now));
    let Some(duration) = grant else {
        admission.measurements.endpoint(EndpointEvent::Unauthorized);
        return unauthorized();
    };
    if !admission.requests.allow(OPERATOR) {
        admission.measurements.endpoint(EndpointEvent::Limited);
        return limited();
    }
    let Ok(_permit) = admission.in_flight.try_acquire() else {
        admission.measurements.endpoint(EndpointEvent::Limited);
        return limited();
    };
    let result = tokio::time::timeout(duration, next.run(request)).await;
    let (event, response) = if admission
        .settings
        .expires_at
        .is_some_and(|at| auth::now_secs() >= at)
    {
        (EndpointEvent::Unauthorized, unauthorized())
    } else {
        match result {
            Ok(response) if response.status().is_success() => (EndpointEvent::Served, response),
            Ok(response) => (EndpointEvent::Rejected, response),
            Err(_) => (
                EndpointEvent::Timeout,
                StatusCode::REQUEST_TIMEOUT.into_response(),
            ),
        }
    };
    admission.measurements.endpoint(event);
    response
}

fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        [(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"))],
    )
        .into_response()
}

fn limited() -> Response {
    (
        StatusCode::TOO_MANY_REQUESTS,
        [(header::RETRY_AFTER, HeaderValue::from_static("60"))],
    )
        .into_response()
}

#[derive(Clone)]
struct OperatorTools {
    gateway: Shared,
    measurements: Arc<Measurements>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Serialize)]
struct HostedCapacity {
    connected_hosts: usize,
    advertised_profiles: usize,
    available_profiles: usize,
    reported_games: u64,
    mcp_workers: usize,
    mcp_worker_limit: usize,
}

impl OperatorTools {
    fn capacity(&self) -> HostedCapacity {
        let (mcp_workers, mcp_worker_limit) = self
            .gateway
            .hosted_mcp
            .as_ref()
            .map_or((0, 0), |hosted| hosted.capacity());
        let registry = self.gateway.seathosts.lock();
        let mut profiles = BTreeMap::new();
        let mut reported_games = 0;
        for profile in registry.hosts.values().flat_map(|host| &host.profiles) {
            *profiles.entry(profile.id.as_str()).or_insert(false) |=
                profile.state == ProfileState::Available;
            reported_games += u64::from(profile.games);
        }
        HostedCapacity {
            connected_hosts: registry.hosts.len(),
            advertised_profiles: profiles.len(),
            available_profiles: profiles.values().filter(|available| **available).count(),
            reported_games,
            mcp_workers,
            mcp_worker_limit,
        }
    }

    fn read(&self, request: CallToolRequestParams) -> Result<CallToolResult, ErrorData> {
        let started = Instant::now();
        let Some(operation) = Operation::named(request.name.as_ref()) else {
            self.measurements.endpoint(EndpointEvent::UnknownTool);
            return Err(ErrorData::invalid_params("Unknown operator tool.", None));
        };
        let input_bytes = request
            .arguments
            .as_ref()
            .and_then(encoded_size)
            .unwrap_or_default();
        if let Err(error) = args::<Empty>(request) {
            self.measurements
                .tool(operation, false, started.elapsed(), input_bytes, 0);
            return Err(error);
        }
        let result = match operation {
            Operation::Lobby => serde_json::to_value(routes::current_stats(&self.gateway)),
            Operation::Hosted => serde_json::to_value(self.capacity()),
            Operation::Metrics => serde_json::to_value(self.measurements.snapshot()),
        }
        .map_err(|_| {
            ErrorData::internal_error("The operator result could not be encoded.", None)
        })?;
        let result_bytes = encoded_size(&result).unwrap_or_default();
        self.measurements.tool(
            operation,
            true,
            started.elapsed(),
            input_bytes,
            result_bytes,
        );
        Ok(CallToolResult::structured(result))
    }
}

impl Tools for OperatorTools {
    const NAME: &'static str = "baylee-gateway-operator";
    const BRIEF: &'static str =
        "Use these read tools for aggregate Baylee Gateway operations and transport measurements.";

    fn list(&self) -> Vec<Tool> {
        Operation::ALL
            .into_iter()
            .map(|operation| tool::<Empty>(operation.name(), operation.description(), true))
            .collect()
    }

    fn call(
        &self,
        request: CallToolRequestParams,
    ) -> impl Future<Output = Result<CallToolResult, ErrorData>> + Send {
        ready(self.read(request))
    }
}

fn encoded_size(value: &impl Serialize) -> Option<usize> {
    serde_json::to_vec(value).ok().map(|bytes| bytes.len())
}

#[cfg(test)]
mod tests;
