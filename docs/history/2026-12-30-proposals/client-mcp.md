# Client MCP implementation plan

Proposed 7 December 2026. Target Windows, macOS and Linux desktop. The
desktop supports explicit MCP seats at offline and online casual tables.
The host pairs each agent separately. Gateway-managed agents and Central
bot accounts can reuse the same seat contract in later integrations.
[Desktop guide](../../client-mcp.md)

## The two servers

| Server | Build and activation | Authority |
| --- | --- | --- |
| Client Dev MCP | Built with `dev-control` and enabled by an owned test fixture | Inspect the UI as text, drive controls, capture screenshots and use the existing test-only controls. |
| Game Seat MCP | Included in the desktop release and switched off until the player enables it. Same-machine pairing in the first release. | Read a single assigned seat, answer its decisions, look up public card text and save its private report drafts. |

The Dev server wraps the existing harness and reuses the `baylee-client-e2e`
driver for control lookup and results. Its MCP transport, registration and
tools are gated with `dev-control`. Point it at a specific owned test instance
with synthetic data and separate configuration. A screenshot is a bounded
image result. The adapter manages the capture path and temporary file.
Keep the existing harness callers working through the same fixture.
[Client harness](../../dev/e2e.md) · [Client architecture](../../client.md#driving-the-client-without-its-window)

The Game Seat server gets its own tool registry and request handler. Its only
data handles are an authorized seat projection, the public card catalog and a
bounded report intake. Construct the projection from routed seat envelopes
before it crosses the MCP boundary. The types expose only what that seat may
know, including a hand or card the rules explicitly reveal to it. Player
references use seat aliases. Unrevealed cards, account names and tags, chat,
screenshots, settings, credentials and raw records have no fields in the
contract. Apply the projection to tool results, errors, wake reasons and
report evidence. Reuse shared game types and text formatting where their
inputs already meet these rules. [Hidden information and seats](../../architecture.md#hidden-information-and-seats)

## Local game integration

The local worker currently owns a `LocalGame` with one renderer seat. Its
`absorb` path discards envelopes for other seats, and `DuelHost::submit`
answers for the one seat installed in the renderer. The worker also runs
local tables untimed. The multi-seat work belongs in the worker and its
private IPC, with a renderer adapter for the human's existing view.
[Local worker](../../../crates/baylee-engine-local/src/session.rs) · [IPC types](../../../crates/baylee-local-link/src/wire.rs) · [DuelHost](../../../crates/baylee-client-table/src/host/types.rs)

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
   leave this seat's still-pending decision usable. Online casual engines
   advertise a per-seat decision ID in `ChoiceRequest` and check it in
   `GuardedAction` before applying the move. The desktop uses its assigned
   gateway chair to exchange guarded actions and receipts.
   [Game transport protobuf](../../../crates/baylee-protocol/proto/baylee/v1/transport.proto)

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
[MCP transports](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports) · [Credential storage](../../native-credential-store.md)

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
same MCP chair or close the game. Restarting the game authority requires
fresh pairing. A resumed game gets a fresh incarnation and full authorized
views. A companion or CLI that restarts can reattach to a live binding
after authenticating. Apply the existing local worker recovery and cleanup
rules.
Use a persistent bot-account badge separately from the active MCP badge
when Central assigns the account. [Current seat provenance](../../protocol.md#who-answers-a-seat-as-it-says)

## Version 1 of the seat contract

Derive the published tool schemas from one versioned set of Rust DTOs. The
engine owns the offer and the legality of its answer. The seat contract
owns how the offer is addressed and presented. Negotiate the seat contract
once before readiness. Record supported MCP revisions and Baylee game-wire
versions separately. Refuse an unsupported required decision type before
play. Keep one stable tool catalog per negotiated capability set. The play
tools infer the game and seat from the binding.

| Tool | Inputs and result | Permission |
| --- | --- | --- |
| `seat_ready` | Confirm compatibility and mark the paired chair ready. Return its seat alias, capabilities, limits and lobby status. | Seat grant |
| `seat_next` | Bootstrap, resume or request a full view. Accept the last seen cursor, last full snapshot ID and a bounded wait. Return decision, waiting or terminal. | Seat grant |
| `seat_submit` | Accept a decision ID, request ID, typed answer and optional standing order. After application, return its receipt **and the next decision, waiting or terminal result** in one call. Accept the same read options as `seat_next`. | Seat grant |
| `card_lookup` | Canonical card reference or bounded exact query. Return public card text using the configured catalog. | Seat grant |
| `report_bug` | Scoped evidence reference, request ID, category, observed and expected behavior, optional card or rule citations. Return a receipt for a locally accepted report. | Paired desktop seat or hosted grant with `reports.submit` |

### How the agent knows it has priority

After readiness the agent calls `seat_next` with a positive wait. When the
engine offers priority to its seat, the pending tool call returns immediately
with `status: decision`, `kind: priority`, the deciding player, decision ID
and legal options. This works on an opponent's turn too. The agent answers
with `seat_submit`, which can wait for the next offer in the same call.
Drive this from the authority's pending question for the bound seat.
The same path delivers a mulligan, target choice or payment under its own
kind. Direct delivery exposes every open offer. An opted-in standing policy
can answer the offers it covers and wakes the agent at its first stop.
[Simultaneous seat questions](../../protocol.md#every-seat-is-asked-its-mulligan-at-once-view-version-32)

Keep the current offer available until the authority applies an answer,
supersedes it or ends play. Check the current offer and register the waiter
atomically with respect to updates, or subscribe first and recheck under
the same seat revision. An open offer returns even if the caller has seen
its cursor. This also covers a decision arriving between submission and
waiting, during resync, or just after timeout. Only this binding's actionable
offer, game end or loss of access interrupts its wait. Coalesce ordinary
visible updates until delivery. Keep one cancellable waiter per binding
outside the engine loop and release it on connection loss.

Set the wait below the tested CLI tool deadline with time for the response.
Check the host's foreground limit too. Codex exposes `tool_timeout_sec`
and Claude Code can move a long tool call into the background. On timeout
return a compact `waiting` status and cursor alongside any submit receipt.
The agent renews the bounded wait immediately with `seat_next` and that
cursor. A host timeout with a missing submit receipt uses the lost-reply
procedure below. Idle timeouts consume no offer, cancellations leave applied
moves in force, and retries preserve any authority-owned match deadline.
The normal loop uses one outstanding request while other players think.
[Codex MCP configuration](https://learn.chatgpt.com/docs/extend/mcp?surface=cli#other-configuration-options) · [Claude Code tool deadlines](https://code.claude.com/docs/en/mcp#time-limits-on-mcp-tool-calls)

The active CLI turn receives the answer over the existing stdio tool call.
The agent brief keeps that turn playing until
game end or a user stop. With an idle host and no outstanding call, the
authority retains the open offer for the next read. If the CLI exits, its
owner or runner must resume it and reattach. A later host integration may
treat an authorized resource-update subscription as a hint to call
`seat_next`. MCP leaves model scheduling to the host. Claude Code channels,
for example, target a running session. V1 works through ordinary tool
results without a vendor-specific launcher.
[MCP transports](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports) · [MCP subscriptions](https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/subscriptions) · [MCP timeouts](https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/cancellation#timeouts) · [Claude Code channels](https://code.claude.com/docs/en/channels)

### Decision and board data

**A decision stands on its own.** Include the deciding player, kind,
decision ID, typed options and their operands, ranges, counts and ordering
constraints. Give each offered object enough identity to choose it now.
Distinguish two copies of a card from its public catalog reference.
Scope option IDs to their offer. Encode legal sets as constraints where
enumerating combinations would grow exponentially. Check maximum supported
offers against transport limits using the engine's own constraints. Never
truncate legal answers to meet a token target. Round-trip every supported
`Pending` through the engine, including payments, triggers, combat, draws
and controlled turns. The thin fixture may exercise a subset. Release
gates cover the full supported set.

**Keep the board small.** The receiving seat adapter reconstructs an authorized view
per seat with the existing snapshot and patch reader. Check the base, sequence
and digest there and resync on a gap. The agent gets a whole board on
bootstrap, then changes relative to a named **full** board it still holds.
Include removals and changed zone order. Keep the delivery cursor separate
from the board anchor and decision ID. Follow the existing full-board
triggers for a new turn, an opposing stack object or a large change.
`seat_next` with no anchor or a full-read request returns the current
snapshot and open decision together. Use this after CLI context loss even
when the companion and cursor survived. An expired cursor or anchor gets
the same recovery in one call. A foreign binding cannot read it.
[Game view patches](../../protocol.md#views-as-patches-view-90-protocol-42) · [Delta wakes](../../llm-protocol.md#delta-wakes)

Use compact typed fields for the seat result, omit unchanged/default data
with documented semantics and send card definitions on first authorized
use or lookup. Resend needed definitions on a fresh context. Keep the
agent brief and schemas stable. Keep full deck text, standing instructions
and duplicate prose boards out of routine results. The MCP
compatibility text representation, when supplied, encodes the same result.
Test what each CLI actually delivers to the model. Select one representation
where the host supports it and budget both where it presents both.
[MCP tool results](https://modelcontextprotocol.io/specification/2026-07-28/server/tools#structured-content)

**Recover a lost reply.** At the game authority, apply a decision once,
retire its ID and bind the receipt to the grant generation, request ID and
normalized move including standing orders. Within the receipt window,
retrying the same move returns that receipt and the current authorized
next result. Reusing the key for a different move returns `conflict`.
On `illegal`, return the reason and the still-open offer when available.
On `stale`, return the current decision or waiting status. After receipt
eviction use a typed `outcome_unknown` and resync if application cannot
be established. The agent may only act on an open offer after recovery.
Revocation and expiry end access, including receipt reads. Exercise reply
loss before and after application and during the wait for the next turn.

### Priority and fewer model calls

Use the existing LLM seat's wake filter and plan resolver, or extract their
shared Rust logic. Run them on this seat's authorized view, legal offer and
declared policy. At readiness default to direct delivery and let the agent
opt into the documented LLM rail. Publish its stop rows. In the first
release support typed `until` and `react` on an answer, and a bounded
sequence of the existing plan steps. Validate the order before accepting
the answer. Execute each step against a fresh offer through the same
authority checks as a manual submission. Clear orders on disconnect,
revocation or game end. A new controller always starts with fresh orders.

Preserve the rail's empty-declaration and mana-reach checks. A standing
pass may skip a chosen stop under `until`. It cannot answer a payment,
draw offer, cleanup decision or nonempty declaration. Default a standing
pass to waking on opposing stack objects. An explicit `react` uses only
the visible targets defined by the existing filter. Keep separate orders
for the chair and the player whose turn it controls. Plans are turn- and
player-bound. Stop at an unexpected question, ambiguous or illegal operand,
opposing stack object, refusal or other documented interruption. Return
the actual decision, steps taken, passes and a compact stop reason once.
Test against the existing fetchland one-call fixture, a newly drawn card,
a payment interruption, a draw offer and a controlled turn. Compare the
accepted action sequence with explicit play.
[Wake filter](../../../crates/baylee-seat/src/wake.rs) · [Plan semantics and stop conditions](../../llm-protocol.md#plans)

## Bug reports and prompt injection

Reuse the current report validator, citations, dedupe and the feedback path.
The agent provides the claim. Baylee timestamps and resolves a scoped
decision or recent event reference while the evidence is available. It
adds the authenticated origin, build, phase, offered options, observed
action or refusal, and a short anonymized seat log. Accept a plausible
uncited claim as unverified. A report remains independent of the validity
of the preceding move. The report's provenance is written by Baylee.
[Current LLM reports](../../llm-seat.md#reports-and-lookups) · [Feedback intake](../../feedback.md)

On pairing, give the player an explicit choice to enable report submission
and opt in to forwarding to the configured private feedback destination.
With forwarding off, a submitted report stays as a local draft. Queue
accepted reports off the play path with bounded storage, dedupe, retry and
quotas per seat, match and owner. Recheck forwarding consent before each
send or retry. Preserve distinct evidence when reports
from several chairs are grouped. A full record, which may contain all
players' hidden cards, needs separately authorized internal evidence access.
Forward a seat projection by default. Hosted deployments can attach an
internal reference under their applicable access policy. [Records and privacy](../../privacy.md#game-records-and-reports-315-307-308)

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

## Performance and token budgets

Measure the current API and CLI seat path before freezing the MCP result
shape. A prior study found 91% of state lines unchanged between decisions
within a turn (median). On its whole-board sample, short-key JSON cost 32%
more tokens than the narrator's prose. Of 750 model calls in ten games,
298 were classified as real decisions. The remainder show where to test
shortcuts. These are historical measurements of the old workload. Establish
MCP budgets on the same games and offers as the current implementation.
[Measured formats](../../llm-protocol.md#the-format) · [Recorded calls](../../llm-protocol.md#what-the-recorded-games-say)

Use a Rust fixture driver to replay fixed decks, seeds and a scripted
decision policy through the existing seat and the Seat MCP with direct
delivery and with matching standing orders. Include a
quiet priority cycle, the fetchland sequence, simultaneous mulligans,
a large late board, a controlled turn and a complete four-seat game. Match
accepted actions and outcomes before comparing counts. Exercise cold start,
steady play and forced resync separately. Publish fixture revision, build,
hardware, CLI, model, tokenizer, cache mode and run count with the results.

| Measure | Collect | Proposed V1 gate |
| --- | --- | --- |
| Agent input | Measure serialized bytes and estimated tokens with the same pinned tokenizer on both paths. Track initialization and discovery separately. Count model-visible board, question, definitions, fallback text and any tool metadata the host repeats in context. Record median, p95 and total per seat/game. | With equivalent orders on matched steady-play fixtures, total model-visible input newly added per seat must fit the current seat baseline. Publish direct delivery, cold start, resync and largest legal offer separately. |
| Calls and decisions | Count engine offers, automatically answered offers, decisions delivered to the agent, model invocations when observable, and MCP calls by tool. Split waiting timeouts, retries and lookups out. | Bootstrap once. Each immediately available next decision costs one submit call. With the same opted-in orders the fetchland fixture requires one agent answer, and scripted wakes across the suite may not exceed the current seat's count. |
| Latency | Measure p50/p95 for an already open offer read with zero wait, for a newly issued offer reaching a parked caller, and for submit to authoritative receipt. Start the parked-call timer when the authority issues the offer. Record CLI turn and game duration, deliberate waits, model thinking and cold startup separately. | Initial local target is p95 under 50 ms for each of the three delivery or receipt paths in a release build with three scripted chairs on the named desktop. Check concurrent waits for starvation and verify the renderer keeps accepting input. |
| Actual model usage | For real CLI/API trials collect reported input, output and cache reads/writes where exposed. Honor per-turn versus cumulative accounting on process or thread resume. Track retries and report missing fields as unavailable. | Publish usage and elapsed game time by tested host and model alongside the scripted results. Claim savings in actual tokens or cost only with comparable reported usage and, for cost, a known price. |

These are proposed release budgets. Calibrate the numeric payload and
latency targets in milestone 1 with the measured baseline and record any
change and rationale before freezing fixtures. Keep them as regression
checks in the affected crate. Decision completeness, isolation, replay
parity and the one-call steady loop are required at every budget.
[Usage accounting](../../llm-seat.md#the-spend-book)

## English documentation to ship

Publish `docs/client-mcp.md` alongside the first usable seat, link it from
the client guide and keep the guide, agent brief and schema fixtures in the
same changes as the tools. Give each audience a short working path.

- **Game host.** Show how to enable Seat MCP and configure the companion
  for Codex, Claude Code and `agy` with tested, secret-free examples. Pair
  one instance per chair, assign decks and allow reports. Walk through a
  human plus three agents, readiness, visible
  badges, lost connections, revocation and closing the game. Explain what
  the private IPC and keyring protect, the paired instance's access and
  which seat evidence may leave the machine with consent. Provide a separate
  Dev fixture example with its feature flag and cleanup.
- **Agent author.** Supply a short stable English brief and canonical JSON
  request/result fixtures from a real engine table. Show ready, first full
  read, submit returning the next decision, a delta with a removal, an
  opted-in order that stops at an opposing spell, and the terminal result.
  Show a wait across a human turn, automatic continuation on priority,
  timeout renewal, lost submit reply and CLI resume with a missing anchor.
  Include the scoped bug report and its local receipt. Link these fixtures
  from the guide and run them through the real stdio companion in a Rust
  integration test.
- **Reference.** Publish generated input/output schemas, status and error
  codes with the caller's recovery action, scope and lifetime of every ID,
  limits, deadlines, default wake policy, data omissions and redaction.
  Document version negotiation, breaking-change policy and a tested matrix
  of CLI version, platform, result rendering, reconnect and cancellation.
  Record the required text fallback for each tested host. Keep full setup
  and troubleshooting out of routine tool results.

## Implementation milestones

| Milestone | Work | Acceptance |
| --- | --- | --- |
| 1. Contract, compatibility and baseline | Draft DTOs, the ready/submit loop and a paired `stdio` transport. Benchmark existing seats and compare a typed MCP result and its CLI rendering on identical offers. Evaluate a pinned Rust SDK. | Codex, Claude Code and `agy` discover and call the same tools with a scripted fixture. Record negotiated versions, cold and steady sizes, cancellation, lost-reply recovery and the budget decision. |
| 2. Dev MCP | Add the feature-gated adapter over the existing local harness and its controlled fixtures. | An agent can read controls, actuate one and get a screenshot. The current E2E driver still works. The shipped feature gate and a release smoke confirm the Dev server and its tools are absent from the shipped graph. |
| 3. Local multiplayer seats | Extend the offline lobby, worker and IPC. Add scoped pairing, authoritative receipts, board anchors, wake policy and localized badges. Ship the first guide with a one-chair fixture, then exercise simultaneous chairs. | A real client launches one human and three agents. Verify simultaneous mulligans, legal play, stop conditions, duplicate requests, stale decisions, context loss, replacement, revocation and cleanup. Ordinary solo and house games pass their existing tests. |
| 4. Reports | Wire `report_bug` to existing validation and feedback storage. Add the user consent and receipt flow, safe review and evidence handling. | Three chairs can submit a useful rule report during play. Wrong-seat evidence fails, retries deduplicate, forwarding is opt-in, a feedback outage leaves play responsive, and malicious instructions stay data even with an incorrect inspection result. |
| 5. Release and handoff | Complete decision coverage, the English guide and compatibility matrix. Run matched benchmarks, representative full games and real desktop smoke on Windows, macOS and Linux. | The published examples pass against the shipped Seat companion. Report all four performance measurements. Meet the agreed budgets, verify projection isolation, CLI recovery, process cleanup and replay metadata, and pass the normal and feature gates. |

After the deterministic single-seat fixture passes, the Dev adapter and
multi-seat worker paths can be developed independently. Release activation
depends on the report boundary, full choice coverage and the release build
checks. Use `cargo dev e2e`, the affected crate tests, `cargo dev gate`,
`cargo dev gate features` and `cargo dev gate shipped-features` as
appropriate to the milestone. Test protocol and authorization with
synthetic tables, owned loopback services and disposable profiles. For
projection tests, vary an opponent's hidden hand, deck and account labels
while holding the receiving seat's authorized observations fixed. Compare
MCP results, errors, chosen wakes and report context for that seat. Apply
byte, concurrency and request budgets per instance and table. Exercise a
slow reader during the other chairs' waits and verify bounded memory,
resync and uninterrupted play. Check that the local
seat credential cannot open the Dev endpoint and that closing the client
invalidates live grants. Verify the exact worker and client processes have
exited on success and failure.
[Local commands and gates](../../dev/commands.md) · [Desktop E2E](../../dev/e2e.md)

For Codex, Claude Code and `agy`, record the exact running mode and tool
deadline used for an unattended seat. Have a human wait through one timeout,
then pass. Verify the agent renews its wait and answers the resulting
priority without a new user message. Repeat with a nonpriority question
and with an exited CLI resumed while the offer is open. In a scripted race
fixture, issue the offer before wait registration, during it and at timeout.
Each still-open decision must be recoverable immediately under the same ID.
Assert that an unrelated chair stays asleep and that game end and revocation
complete their affected waits distinctly.

## Gateway and Central handoff

The [hosted implementation plan](hosted-mcp.md) follows this handoff with
the operation scopes, rollout order and live acceptance checks.

| Integration | What it reuses | What it owns |
| --- | --- | --- |
| Gateway player MCP | The same tool names, compact full/delta seat result, decision IDs, submit-and-next receipts, standing orders and report schema. Run the same compatibility and recovery fixtures against the hosted authority. | Agent pool readiness, host assignment, per-game seat grants, hosted behavior on reconnect or timeout, and the engine-server action guard. Remote hosted agents can use Streamable HTTP over HTTPS with a grant limited to that seat. Gateway administration has a separate auth audience and tooling. |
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
[Hosted seats](../../llm-seat.md#a-hosted-seat) · [Ranked protocol](../../protocol.md#gateway-hosted-ranked-duels) · [Central AI player policy](https://github.com/AceVik/baylee-central/blob/334047dc1ec5044f7193affdc7552b1175062705/docs/ai-players.md)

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
