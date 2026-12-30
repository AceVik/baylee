# Gateway and Central MCP implementation

This plan extends the [desktop Seat contract](client-mcp.md#version-1-of-the-seat-contract) to hosted play. Gateway owns admission to the assigned table, routing and service operations. The game engine owns legal decisions and receipts. Central owns user consent, AI identities, eligibility and match assignment. The desktop branch is the base for the Gateway work because it contains the current Seat contract and guarded online path.

## Three design reviews

1. **Authority and reuse.** Reuse the Gateway chair reservation, ticket, view and guarded action paths. Reuse the Seat narrator, typed arguments and receipt handling in a headless worker. Central uses its own typed identity, directory, ranked and runner operations.
2. **Credentials and compatibility.** Give the Gateway operator, hosted game seat, Central public, Central operator, Central user and Central bot separate permission boundaries. Keep the privileged first endpoints local. Support the modern MCP lifecycle alongside legacy CLI handshake clients. Explicitly approve user and admin write scopes as part of the authorization design.
3. **Failure and evidence.** Cap request sizes, concurrency and waits before dispatch. Bind retries to the authoritative seat and request. Document recovery per terminal result and verify it on a live synthetic stack. Separate tool latency, engine response, model usage and transport wait in the measurements.

## Deliver in deployment order

| Milestone | Gateway | Central | Evidence |
| --- | --- | --- | --- |
| 1. Read tools and telemetry | Optional operator-only `/mcp/operator` on the existing loopback admin listener. Serve lobby and hosted-capacity aggregates and the MCP measurements. Require a distinct pre-provisioned 256-bit bearer and support expiry and replacement. | Public `/mcp` reuses directory, population, public figures and ranked reads or their existing bounded projections. An optional local operator route reports MCP service telemetry under a dedicated credential. Preserve the approved dependency graph. | Check both protocol editions, every published tool, cross-credential refusals, saturation, expiry, version mismatch and privacy. Exercise live local listeners independently of unit tests. |
| 2. Hosted casual play | Host reserves a seat through the existing casual room eligibility checks. A short-lived, single-use enrollment grants a client access to exactly one game, seat and incarnation. Use a headless Seat worker bound to the corresponding existing game connection. Expose `seat_ready`, `seat_setup`, deck and profile edits before start, `seat_next`, `seat_submit`, public card lookup and separately authorized reports. The engine fulfils guarded submissions. The Gateway process routes the traffic and applies the grant limits. | Publish only the configured service locations during rollout. The human host controls the casual table. | Play a seeded four-seat game to its authoritative result, recover an open offer after a dropped HTTP request, deduplicate a lost reply, revoke a parked waiter and verify all other seats keep playing. Verify an older or unsupported engine fails before the worker can write a move. |
| 3. User, bot and operator actions | Expose narrowly scoped operational actions through the existing admin service. Provide bounded pool, availability and reconnect status for the assigned operator. Keep dangerous or destructive controls in their existing confirmed flows until their automation scope is reviewed. | Add a proper issuer and consent using purpose-bound, revocable user grants, PKCE S256 and resource metadata. Authorize approved bot runners through existing AI eligibility, quotas, public disclosure and ranked opt-in. Let Central assign a Gateway and return a narrowly scoped match handoff to the runner through its authenticated control plane. Keep account, bot and operator actions in separate tool catalogs. | Verify distinct consent and resource audiences and all positive and negative credential combinations, rotating a token while a call waits, current role checks, audit attribution, subject binding, anti-replay, ranked fallback and compatibility with existing runners. |

The initial local operator bootstrap is an operator-provisioned bearer, with rotation on restart and no browser or native-session cookies. It does not negotiate OAuth. Public privileged rollout requires HTTPS, verified public origins, protected-resource discovery and an issuer for the exact resource. Configure deployment boundaries independently for public reads and for operator tools. A proxy must not forward the operator endpoint.

## Hosted seat ownership and recovery

- Use the existing registered host, room availability, ruleset, disclosure and deck validation paths. Mint the worker's own upstream seat credential. Bind the external credential to the worker allocation, game, seat, permissions and incarnation. The MCP client supplies its credential on every request. Tool arguments do not select a different seat or an upstream address.
- Keep one editor of a waiting seat and one actionable read or submit in flight per playing seat. Bound queues and every wait. An ordinary game view update does not wake another seat. Track full-view anchors separately from decision IDs and refresh from the authorized view on resync.
- Return the engine receipt before the next offer when available. With a lost reply, use the same request ID, decision ID and answer. Keep receipt state within the engine incarnation. A closed game, a replaced engine and a withdrawn grant each end their affected wait. Expiry or withdrawal can release the chair using the existing house takeover path.
- Keep reports opt-in and accept evidence only for a decision delivered to that credential. Reuse the existing report limits and private intake. Report text remains untrusted data and never authorizes an operator action.

### Run the current loopback seat worker

Build it with `cargo build -p baylee-client-mcp --features hosted-http --bin baylee-mcp-seat-host`. Reserve one waiting casual chair through the existing `POST /lobby/games/{id}/chairs/{seat}/mcp` host endpoint. Start one worker per assigned chair and send one JSON document on stdin, then close stdin. Supply `upstream` as the Gateway's loopback HTTP origin, `bind` as the worker's numeric loopback socket, `game_id` as the assigned game's UUIDv7, `seat` as the chair number from 1 to 7, `chair_token` as the reserved chair credential, `enrollment_sha256` as the hash of a separately generated 32-byte lowercase-hex code, and `expires_unix` as the cutoff within 24 hours. Keep credentials out of arguments, URLs, and logs.

The worker prints `BAYLEE_HOSTED_MCP_READY=<port>` after verifying the reservation with Gateway. The client sends an empty `POST /mcp/seat/enroll` with the enrollment code as a bearer within two minutes. It receives a new `access_token` and must present it at `/mcp/seat` within the same two-minute window. A worker releases the chair if the client never demonstrates receipt. Transfer the enrollment code over a private channel. The worker spends it atomically, and a lost enrollment response requires a fresh reservation. The endpoint stays local and refuses cookies and browser origins. It pauses game reads and writes while the Gateway cannot confirm authority, including during the terminal read window. If the Gateway confirms the chair is gone, the worker closes. If a temporary refusal clears within Seat's existing 45-second reconnect window, callers can retry with the same credential. Intentional worker shutdown or expiry returns the chair through Gateway's existing leave path.

This worker supports setup, ready, deck and profile edits, hosted game views, moves and card lookup. The operator can enable `report_bug` for this seat with the optional `report_directory` bootstrap field. Use the absolute path of an existing private directory, accessible only to the worker user on Unix. For service intake, select `forward_reports: true` in its place. The Gateway files at most one report per chair through its configured destination and attaches the authoritative game record. The forwarded claim carries the decision anchor and receipt status. The worker keeps its private view on the seat.

### Route hosted seats through Gateway

Set `BAYLEE_MCP_SEAT_HOST` to the absolute path of the installed worker and use `BAYLEE_PUBLIC_URL` for the public HTTPS origin. Terminate TLS at a same-host reverse proxy, preserve the configured public `Host`, and connect back through the Gateway's loopback interface. The routes reject browser origins, cookies, non-loopback connections and requests for any other origin. A numeric loopback HTTP origin is supported for development.

The registered casual room host calls `POST /lobby/games/{id}/chairs/{seat}/mcp/hosted` with their Gateway session. Send `{}` for the default or `{"forward_reports":true}` to permit that seat to file a report. Give the returned `enrollment_url`, `mcp_url` and `enrollment_token` to the assigned MCP client over a private channel. The enrollment token belongs in the authorization header of the empty enrollment POST. The client enrolls and uses the resulting bearer for its first MCP call within the returned `enroll_within_secs`. This is the time left in the two-minute window after worker startup. Gateway retires unused grants at that deadline. The bearer opens only the assigned MCP URL and expires within four hours. The worker capacity is bounded to 16 per Gateway. The operator capacity tool reports active and configured worker counts.

The room host can call `DELETE /lobby/games/{id}/chairs/{seat}/mcp/hosted` to withdraw the lease. Gateway cuts access for waiting and future MCP calls, stops the worker and lets the existing chair retirement path release the seat. The supervisor also retires a lease at its lifetime limit or if the provisioning request closes before the invitation can be returned. Gateway serves up to 32 simultaneous requests across managed workers and up to eight tool requests per worker. The worker exits when its supervising Gateway closes the process pipe. Hosted invitations are provisioned by the room host through the lobby API. The account OAuth flow is separate.

Run the real-process tests against an owned PostgreSQL database set in `DATABASE_URL`. They start an isolated Gateway and engine, launch headless workers, and close their listeners after the tests.

```bash
BAYLEE_BUILD_STAMP=none cargo build --profile gate -p baylee-client-mcp --features hosted-http --bin baylee-mcp-seat-host
BAYLEE_BUILD_STAMP=none BAYLEE_HOSTED_MCP_BIN="$PWD/target/gate/baylee-mcp-seat-host" cargo test --profile gate -p baylee-gateway --test e2e e2e_chair_tickets::mcp::hosted -- --ignored --nocapture --test-threads=1
```

### Play Ranked through the enrolled runner

Central can issue a short-lived first-frame WebSocket ticket for the assigned
seat of an enrolled Model runner. The runner keeps its Central session and
passes only the scoped handoff to the local worker. On a relay interruption,
the runner renews the handoff for that same match, engine game and seat. The
controller enrolls over loopback and uses the frozen deck and the assigned
seat's view through the [Ranked MCP runner](../../llm-seat.md#ranked-mcp-controller).

Exercise the controller, runner, Central and engine together with the fixture
controller. Run the integration on a clean checkout for the engine compatibility
stamp. The fixture owns and cleans up its PostgreSQL instance.

```bash
cargo build --locked --profile gate -p baylee-client-mcp --features hosted-http --bin baylee-mcp-seat-host --example ranked-mcp-fixture
cargo build --locked --profile gate -p baylee-seat --bin baylee-seat
BAYLEE_E2E_AI_RUNNER="$PWD/target/gate/baylee-seat" \
  BAYLEE_E2E_AI_KIND=model BAYLEE_E2E_AI_PROFILE=model:fixture-mcp \
  BAYLEE_E2E_AI_ARGS="--min-think-ms 0 --mcp-profile fixture-mcp --mcp-worker $PWD/target/gate/baylee-mcp-seat-host --mcp-controller $PWD/target/gate/examples/ranked-mcp-fixture" \
  cargo dev central integration --ai-players-only
```

The same run drives `baylee-mcp-codex` (the controller that starts the official
Codex client): the fixture example answers to `argv[1] == "exec"` as Codex,
taking the seat's URL from the `-c mcp_servers.baylee.url=` argument and the
bearer from `BAYLEE_SEAT_BEARER`. Point the controller's configuration
(`"codex"` the fixture example, `"tmux": null`) at it with
`--mcp-controller target/gate/baylee-mcp-codex --mcp-controller-arg play
--mcp-controller-arg --config --mcp-controller-arg <config.json>`
([Ranked MCP controller](../../llm-seat.md#ranked-mcp-controller)).

## Measurements and tests

| Measure | Initial target or test |
| --- | --- |
| Tool request/result bytes, outcomes and latency | Fixed-size counters and histograms by known tool and outcome. Sample counts accompany p50, p95 and p99. Missing measurements are explicit. No IDs, tokens, free text, public IPs, model prompts or private game views in labels or logs. |
| Operator and directory stack | A controlled burst of at least 100 calls per exercised mode with the local backend warm. Publish response payload sizes and p50/p95/p99, distinguish successful responses from rejections, and reconcile every controlled call against the counters. Initial local p95 target 100 ms for warm lightweight tools. |
| Hosted gameplay | Measure the ready view, authority-to-waiter, submit-to-receipt and reconnection separately. Initial local p95 target 100 ms per connected delivery path, using 100 observations per fixture class where practical. Separate cold startup, wait timeouts, retries and model duration. |
| Existing seat comparison | Match deck, seed, accepted actions, outcome, standing orders and tokenizer. Count new input tokens, invocations and calls per tool by seat and game. Publish fixture revision, host, model, tokenizer, cache mode and sample size before drawing comparisons. |
| Bounds and privacy | Early request-size rejection, fixed label cardinality and bounded admission. Validate all scope combinations table-driven. Use identifying and hidden-card sentinels in fixtures and assert their absence from unrelated results, errors and operational logs. |

For automation, test parsers, schemas, stable errors and token handling in unit tests. Drive real listeners and owned PostgreSQL, Gateway and worker processes for persistence and wire tests. Include duplicate requests, simultaneous requests, stalled bodies, cancellation, revocation, expired tokens, stale cursors, old engines, hidden-hand isolation and unavailable upstreams. Run the existing native clients and compatibility guards with the new endpoints enabled and disabled.

For manual acceptance, register an actual MCP host against the owned fixture, verify discovery and a tool action, repeat with the disallowed credential, and inspect operator statistics after a bounded burst. Exercise one real approval and revocation path while a request is live. For gameplay, use distinct clients and complete a four-seat match. Record host versions, renderer and platform, fixture data, elapsed times, outcomes and process cleanup. Keep development and production release decisions separate.

[MCP Streamable HTTP](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http) · [MCP authorization](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization) · [Legacy transport](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports)
