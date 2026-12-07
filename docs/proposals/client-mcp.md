# Client MCP implementation plan

Proposed 7 December 2026. Target Windows, macOS and Linux desktop. The first
release plays an offline table with one human and several explicitly assigned
MCP seats. The owner pairs each agent separately and can allow it to file bug
reports. Gateway-hosted seats and Central bots will consume the same seat
contract when those integrations are built.

## The two servers

| Server | Build and activation | Authority |
| --- | --- | --- |
| Client Dev MCP | Built with `dev-control` and enabled by an owned test fixture | Inspect the UI as text, drive controls, capture screenshots and use the existing test-only controls. |
| Game Seat MCP | Included in the desktop release and switched off until the player enables it. Same-machine pairing in the first release. | Read a single assigned seat, answer its decisions, look up public card text and optionally submit that seat's bug reports. |

The Dev server wraps the existing harness and reuses the `baylee-client-e2e`
driver for control lookup and results. Its MCP transport, registration and
tools are gated with `dev-control`. Point it at a specific owned test instance
with synthetic data and separate configuration. A screenshot is a bounded
image result. The adapter manages the capture path and temporary file.
Keep the existing harness callers working through the same fixture.
[Client harness](../dev/e2e.md) · [Client architecture](../client.md#driving-the-client-without-its-window)

The Game Seat server gets its own tool registry and request handler. Its only
data handles are an authorized seat projection, the public card catalog and a
bounded report intake. Construct the projection from routed seat envelopes
before it crosses the MCP boundary. The types expose only what that seat may
know. Player references use seat aliases. Opponent hidden zones, account names
and tags, chat, screenshots, settings, credentials and raw records have no
fields in the contract. Apply the projection to tool results, errors and
report evidence. Reuse shared game types and text formatting where their
inputs already meet these rules. [Hidden information and seats](../architecture.md#hidden-information-and-seats)

## Local game integration

The local worker currently owns a `LocalGame` with one renderer seat. Its
`absorb` path discards envelopes for other seats, and `DuelHost::submit`
answers for the one seat installed in the renderer. The worker also runs
local tables untimed. The multi-seat work belongs in the worker and its
private IPC, with a renderer adapter for the human's existing view.
[Local worker](../../crates/baylee-engine-local/src/session.rs) · [IPC types](../../crates/baylee-local-link/src/wire.rs) · [DuelHost](../../crates/baylee-client-table/src/host/types.rs)

1. Extend the offline lobby with an MCP chair kind and explicit deck
   assignment through the existing deck validation path. Carry MCP seat
   assignments as host metadata. Use the existing engine controller behavior
   for an externally answered seat. Keep display, credentials, connection
   lifecycle and wall-clock policy outside the rules.
2. Give the worker a bounded private IPC path to attach the assigned seats,
   route their envelopes, receive seat-scoped commands and return action
   receipts. Keep a separate projection accumulator and recovery cursor per
   seat. Keep `DuelHost` nonblocking and make the transport tasks wait outside
   the renderer and synchronous rules loop. Preserve the existing local
   process ownership, resource bounds, and record and resume fixtures.
3. Validate an action at the authority that applies it. Check the game
   incarnation, seat, controller generation and current decision together
   with the existing engine validation. A change to another seat's view must
   leave this seat's still-pending decision usable. Reuse this check at the
   future Gateway authority. Today the network's `ChoiceRequest` carries a
   sequence and `PlayerActionMsg` does not echo it. Plan a negotiated action
   guard and receipt for Gateway integration. The Client milestone can prove
   the semantics in private local IPC before changing the network wire.
   [Game transport protobuf](../../crates/baylee-protocol/proto/baylee/v1/transport.proto)

## Pairing and multiple agents

**Transport.** Start with a small Rust `stdio` companion launched by the MCP
client. Use separate Dev and Seat modes with different authority and endpoints.
The Seat companion connects to the running game client over private same-user
IPC, with a named pipe on Windows and a Unix-domain socket on macOS and Linux.
Set restrictive endpoint permissions and validate the peer where supported.
The companion initiates pairing for a named instance. The game client shows
which pending request would receive the selected chair and waits for local
approval. Retain companion credentials only in the native keyring. Carry
only non-secret instance information in the MCP client configuration.
Use a short-lived, single-use pairing grant tied to the selected chair. Store
its verifier on the issuing side and keep live seat grants in memory. Bind
each live grant to the game, seat, agent registration, permissions and
controller generation. Secrets stay out of commands, URLs, plaintext files
and logs. If a target CLI needs a different same-machine transport, prove
that in the compatibility milestone. An optional LAN endpoint is a later
design with explicit pairing, TLS and listener configuration.
[MCP transports](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports) · [Credential storage](../native-credential-store.md)

**Lobby.** The host assigns a deck and pairs one agent instance per MCP
chair. Show waiting, paired and ready states. The agent calls `seat_ready`
after it has checked the contract. MCP initialization and tool discovery
leave the chair paired. The host can start once every assigned seat is ready
and the usual deck checks pass. Expire readiness when the instance loses
its connection before start. Use the existing opening flow on the human
side and release pending decisions only when the worker opens the table.

**Ownership.** Reserve the agent registration and seat atomically. One
registered instance has at most one live seat under the local authority and
one seat has at most one controller. Separate process instances of the same
model can fill separate chairs. Each has a separate connection, credential
and conversation. The local authority enforces its registrations. A future
shared allocator can enforce cross-host reservations for managed agents.
Independent sessions can wait in parallel. The engine serializes accepted
actions and can ask several seats at once, as in the opening mulligan.

**Recovery and visibility.** Show an MCP badge in the lobby and at the table
with localized ready, connected and disconnected states. Record the
controller generation and origin of accepted inputs as replay metadata.
The host can revoke live access in the client. A disconnected instance can
resume its still-live binding. Explicit re-pairing replaces the old binding,
invalidates outstanding waits and forces a fresh view. Re-check the generation
at application time so a delayed action cannot cross revocation. Keep local
tables untimed in V1. On a lost connection the host can wait, re-pair the
same MCP chair or close the game. A restart requires fresh pairing. A resumed
game gets a fresh connection incarnation and full authorized views. Apply the
existing rules for an interrupted local worker and reap owned processes.
Use a persistent bot-account badge separately from the active MCP badge
when Central assigns the account. [Current seat provenance](../protocol.md#who-answers-a-seat-as-it-says)

## Version 1 of the seat contract

Use one versioned set of Rust DTOs, JSON Schemas and fixtures for the public
contract. Keep MCP protocol negotiation, seat schema compatibility and Baylee
game-wire compatibility explicit and independent. Publish example tool calls
with a small agent brief. Use stable, scoped IDs for choices and evidence.

| Tool | Inputs and result | Permission |
| --- | --- | --- |
| `seat_ready` | Mark this paired instance ready for its assigned chair. Return waiting, ready or expired. | Seat grant |
| `seat_next` | Optional per-seat cursor and bounded wait. Return a full or incremental view, current decision with constraints, and typed waiting, reconnect or terminal status. An expired cursor gets a full view. | Seat grant |
| `seat_submit` | Decision ID, request ID and a typed answer. Return accepted only after the authority applies it. Return typed illegal, stale, expired or conflict results. | Seat grant |
| `card_lookup` | Canonical card reference or bounded exact query. Return public card text using the configured catalog. | Seat grant |
| `report_bug` | Scoped evidence reference, request ID, category, observed and expected behavior, optional card or rule citations. Return a receipt for a locally accepted report. | Explicit `reports.submit` |

Keep waits bounded and cancellable. A repeated action request returns its
previous result within a bounded receipt window for the same binding and
payload. Reusing the request ID with another payload is a conflict. After
history or process loss, an ambiguous request requires a fresh read and is
never applied against a new decision. Bind receipt storage to the game
authority. Apply byte, concurrency and request budgets per instance and
table. Round-trip every supported `Pending` and answer type through the
actual engine. Include dynamic choices for mana and payment, triggers,
targets, ordering, combat, draws and controlled turns. Expose combinations
with typed constraints and keep the existing rule checks authoritative.
The initial thin slice can support a small deterministic fixture. Release
enablement requires exhaustive coverage and a clear compatibility refusal.
Consider typed standing answers such as `until` and `react` after measuring
call counts on real games. [Existing answer and plan semantics](../llm-protocol.md)

## Bug reports and prompt injection

Reuse the current report validator, citations, dedupe and the feedback path.
The agent provides the claim. Baylee timestamps and resolves a scoped
decision or recent event reference while the evidence is available. It
adds the authenticated origin, build, phase, offered options, observed
action or refusal, and a short anonymized seat log. Accept a plausible
uncited claim as unverified. A report remains independent of the validity
of the preceding move. The report's provenance is written by Baylee.
[Current LLM reports](../llm-seat.md#reports-and-lookups) · [Feedback intake](../feedback.md)

On pairing, give the player an explicit choice to enable report submission
and opt in to forwarding to the configured private feedback destination.
With forwarding off, a submitted report stays as a local draft. Queue
accepted reports off the play path with bounded storage, dedupe, retry and
quotas per seat, match and owner. Recheck forwarding consent before each
send or retry. Preserve distinct evidence when reports
from several chairs are grouped. A full record, which may contain all
players' hidden cards, needs separately authorized internal evidence access.
Forward a seat projection by default. Hosted deployments can attach an
internal reference under their applicable access policy. [Records and privacy](../privacy.md#game-records-and-reports-315-307-308)

Reports enter a private queue as untrusted text. Before automated triage, a
tool-free inspection step returns a closed result such as clear,
suspicious or uncertain. A failed inspection leaves the report pending.
Suspicious and uncertain reports keep their evidence for manual review.
The triage agent produces typed suggestions with limited input and no
publication, privileged network or execution tools. Render text safely
and keep links inert. Any internal game-rule replay uses an authorized
record in an isolated resource-bounded worker with the matching build.
Public export and privileged changes have their own approval path. Verify
this boundary with an intentionally misclassified synthetic report. For the
Client release the existing private intake can receive reports for manual
triage. Automated triage becomes available when its inspection and permission
boundaries are in place. The normal client report form retains its separate
user-controlled attachment flow. Route MCP reports through a typed intake
that cannot fall back to attaching the full local record.
[OWASP prompt-injection guidance](https://cheatsheetseries.owasp.org/cheatsheets/LLM_Prompt_Injection_Prevention_Cheat_Sheet.html)

## Implementation milestones

| Milestone | Work | Acceptance |
| --- | --- | --- |
| 1. Contract and compatibility | Draft DTOs, fake synchronous table and paired `stdio` transport. Evaluate a pinned Rust MCP SDK and supported protocol revisions with the installed CLIs. | Codex, Claude Code and `agy` discover and call the same tools with a scripted fixture. Verify structured results, cancellation and reconnection. Record the CLI versions and negotiated protocol. |
| 2. Dev MCP | Add the feature-gated adapter over the existing local harness and its controlled fixtures. | An agent can read controls, actuate one and get a screenshot. The current E2E driver still works. The shipped feature gate and a release smoke confirm the Dev server and its tools are absent from the shipped graph. |
| 3. Local multiplayer seats | Extend the offline lobby, local worker and IPC. Add scoped pairing, authoritative receipts and localized badges. Start with one MCP chair, then exercise simultaneous chairs. | A real client launches a table with one human and three agents. Simultaneous mulligans, legal play, duplicate requests, stale decisions, disconnect, replacement, revocation and cleanup are verified. Ordinary solo and house games still pass their existing tests. |
| 4. Reports | Wire `report_bug` to existing validation and feedback storage. Add the user consent and receipt flow, safe review and evidence handling. | Three chairs can submit a useful rule report during play. Wrong-seat evidence fails, retries deduplicate, forwarding is opt-in, a feedback outage leaves play responsive, and malicious instructions stay data even with an incorrect inspection result. |
| 5. Release and handoff | Complete decision coverage, CLI setup guides, platform acceptance, schema fixtures and the compatibility matrix. | Real desktop smoke on Windows, macOS and Linux. Test with the three target CLIs and representative full games. Confirm projection isolation across seats, launch-to-cleanup ownership, replay metadata and the normal plus feature gates. |

After the deterministic single-seat fixture passes, the Dev adapter and
multi-seat worker paths can be developed independently. Release activation
depends on the report boundary, full choice coverage and the release build
checks. Use `cargo dev e2e`, the affected crate tests, `cargo dev gate`,
`cargo dev gate features` and `cargo dev gate shipped-features` as
appropriate to the milestone. Test protocol and authorization with
synthetic tables, owned loopback services and disposable profiles. For
projection tests, vary an opponent's hidden hand, deck and account labels
while holding the receiving seat's authorized observations fixed. Compare
MCP results, errors and report context for that seat. Check that the local
seat credential cannot open the Dev endpoint and that closing the client
invalidates live grants. Verify the exact worker and client processes have
exited on success and failure.
[Local commands and gates](../dev/commands.md) · [Desktop E2E](../dev/e2e.md)

## Gateway and Central handoff

| Integration | What it reuses | What it owns |
| --- | --- | --- |
| Gateway player MCP | The same tool names, seat projection, decision IDs, action receipts, report schema and compatibility fixtures. | Agent pool readiness, host assignment, per-game seat grants, hosted behavior on reconnect or timeout, and the engine-server action guard. Remote hosted agents can use Streamable HTTP over HTTPS with a grant limited to that seat. Gateway administration has a separate auth audience and tooling. |
| Central bot MCP | The same seat contract through the assigned Gateway, plus authenticated report provenance. | Admin-managed bot identity, profile and visible bot marker, matching policy, runner enrollment and scoped match handoff. The current Ranked opt-in and bot eligibility apply. Central authorizes the bot and the match. The Gateway and engine remain responsible for play. |
| Central user and admin MCP | The report provenance and input-handling principles. | Separate user and admin credentials, account-level scopes, private vault handling and privileged actions. Paired client-side decryption governs any plaintext vault access. Central owns chat-origin marking and public endpoint authorization. A seat grant gives access only to game operations and optional report intake. |

Keep local MCP invitations restricted to offline tables in V1. Later Gateway
invitations extend this to explicitly enabled tables. Ranked use is through
the Central bot admission path and its existing consent rules. Keep the
current CLI and direct-provider profiles available during adoption. Replace
the product-side CLI launchers once equivalent local and hosted seat flows,
report delivery, and the remaining CLI callers such as deck building and
collection have migration plans and verified replacements. Plan Gateway
and Central rollout separately from the Client release.
[Hosted seats](../llm-seat.md#a-hosted-seat) · [Ranked protocol](../protocol.md#gateway-hosted-ranked-duels) · [Central AI player policy](https://github.com/AceVik/baylee-central/blob/334047dc1ec5044f7193affdc7552b1175062705/docs/ai-players.md)

## Decisions to close in milestone 1

- Pick a pinned Rust SDK and the minimum MCP revision from the real CLI
  matrix. Evaluate the [official Rust SDK](https://github.com/modelcontextprotocol/rust-sdk)
  and review its enabled dependency graph before adopting it.
- Select wait, buffer, reconnect and report budget defaults using the
  offline fixture and the three-agent game. Publish bounds with the tools.
- Check the pairing UX and credential availability on each desktop target.
  Where secure storage is unavailable, support session-only pairing or
  refuse persistence with a clear message.
- Confirm that a session resumed from disk requires fresh pairing for each
  MCP seat and that the recorded controller provenance is restored for
  review. The persisted game record carries no authentication secrets.
