# Tower play and hosting

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** Tower player and host interfaces.
**For** client, authority and gateway developers.

**In short.** The player talks to the Tower authority. A host runs
a game under a separate grant. [Operator
commands](../play/tower-operations.md) stay offline.

## Separate Tower v2 player API

Offline content/operator administration is deliberately absent from the HTTP API.
The executable's stdin-only `--admin` / `--check-admin` commands accept a closed
operation set under schema-owner SQL authority; neither a player credential nor
any application operator role can open an administrative route. The exact input,
idempotency and revocation rules are in [Tower
operations](../play/tower-operations.md).

The global Baylee Tower authority exposes `POST /v2/player` independently of a
gateway. Its reusable contract is `baylee-tower-api`, version `8` in the required
`Baylee-Tower-Version` header. Requests require exactly one canonical opaque
`Authorization: Bearer …` issued by Central for this Tower origin, and exactly
`Content-Type: application/json`. Origin, Cookie, Content-Encoding, query strings,
duplicate credentials/version headers and unknown JSON fields are refused.
No browser CORS route or caller-supplied identity/destination exists.
`ranking {cohort, lane}` returns the global top 25 and the caller's

personal best in that cohort and lane. All-player echoes and house
assistance have separate lanes. `listing {revision, listed}` changes
publication of the account's personal bests across cohorts. Use the
last confirmed privacy revision. Echo consent is independent.

The tagged `operation` is `ranking`, `listing`, `cohorts`, `cohort`,
`runs`, `run`, `locate`, `hosts`, `start`,
`command`, `reserve` or `withdraw_echoes`. `start`, `command` and `reserve` carry a UUIDv7 request ID;
the exact request must be retained after a lost answer. Commands carry the last
observed run revision. The authority alone samples start/opponent/shuffle/policy
randomness; stored request receipts return the original committed answer on an
exact repeat. Account ownership comes from fresh Central introspection, never
from a JSON field. Neither a result nor a replacement state can be submitted.

`cohorts` and `runs` accept an exclusive optional UUID cursor `before`, return at
most three publications or eight runs ordered by descending ID, and continue below
the last returned ID. Cohorts expose their exact registry/rules contract, reviewed
card prices, frozen starter pool and owner-specific canonical `offered` indices.
Generation five publishes fifty to sixty-four Commander decks and offers exactly
three; retained generations offer their original three or five-to-eight choices.
Draft reads create only a bounded technical seed, never echo consent or a run.
Concurrent reads use the owner lock and the same saved seed. Start independently
rejects unoffered choices; unpaid abandonment/reload reuses the sample. Only
verified settlement advances the seed. Runs expose only the owner's shop, cards, inventory, phase,
revision and verified outcome/turn/potion history. Execution leases, package
commitments, record heads, opponent builds and seeds are unrepresentable in the
player projection. Ordinary run reads exclude expired rows and foreign owners.

`cohort` reads one immutable public catalog by its published UUID, including after
enrollment closes. This lets an existing run retain its exact card prices and
starter interpretation independently of the current enrollment page. It reveals
no private opponent, package or record and cannot reopen enrollment. The SDK
requires the response to name the requested cohort.

`locate` takes an owned `run` UUID and reads its current revision, phase and
execution destination independently of immutable command retry receipts. Only
Reserved/Playing runs with an enabled host and an explicitly approved destination
return a host UUID, label and canonical gateway origin. Playing additionally
returns the current claim's transport game UUID. No fence, private package or
credential is exposed; quarantine, missing approval and disabled hosts return no
destination. Approval is an offline administrator operation, immutable for that
host identity. A remote host cannot choose an origin through this API.
The native SDK checks the requested run, UUIDs, phase/game relationship and
production HTTPS versus numeric-loopback development origins. The client must
obtain a separate gateway admission from Central for that origin; it must never
forward its Tower bearer. A destination is a fresh routing hint, not a seat grant
or capacity guarantee.

`hosts` takes an owned run and an exclusive optional `before` host UUID. It returns
at most eight approved, enabled gateway destinations with fresh available capacity
for that run's exact frozen executor, descending by host UUID. It does not expose
another player's activity or private builds. The SDK binds the returned run and
validates every origin, ID, ordering and page bound. Installed-but-busy artifacts
remain compatible for existing runs but are absent from this availability list.
An expired heartbeat disappears from reads without waiting for a cleanup job.

Requests are bounded to 16 KiB, responses to 1 MiB; body reading lasts at most
three seconds and online identity lookup five seconds. Admission is limited to
16 concurrent operations and 64 requests/second globally, of which one address gets
four and 32, followed by 120/minute per authenticated account. The address is the
last one in `X-Forwarded-For`, which the proxy on the same machine writes (nobody else
reaches the listener); an IPv6 address counts by its /64, and the /48 around it gets
half as much again as one address. A caller without the header is a program of this
machine. The account budget table is bounded to 4096
entries, the addresses' to the requests of one second; credential refresh cannot reset
either. HTTP statuses are 400 malformed, 401 missing/invalid scope, 403 current
terms, 404 missing/foreign run, 409 conflict/domain refusal, 413 body limit,
426 incompatible wire version, 429 capacity and 503 authority/storage failure.
Failures contain no remote diagnostics. Every handled player response carries
`Cache-Control: no-store`; success additionally carries JSON and version headers.

### Native live Tower transport

`GET /v2/player/ws/8` upgrades the native client to a WebSocket; the path binds the
wire version before authentication. It requires the same single Tower bearer and
rejects Origin, Cookie, Content-Encoding and queries. The initial `ready` event
confirms version 8. Each client frame contains a UUIDv7 transport `serial` and an
ordinary `request`; `reply` echoes the serial and carries the ordinary response or
a closed, value-free refusal. The serial is not the mutation's durable request ID.
An uncertain mutation must keep its original request and revision on retry.

`GET /v2/player/page/ws/8` is the same socket for Baylee's own page, which can send no
header with one. It takes the `Origin` `https://play.baylee.app` and no other, no
query and no Authorization; the cookies a browser adds are not read. The first
message is a text of 64 digits, a one-use ticket of Central's
(`page::PageSocket::Tower`), within two seconds. The service exchanges it for a
Tower token of its own, which the page never sees, and goes on as above, `ready`
first. Until then the socket is one of 64 unproven ones, at most eight of one address,
and takes no installed client's place. The HTTP routes take no page: the page asks for a game's place by
this socket, before and after its gateway has given the seat.

The connection retains up to four selected reads (run, ranking, hosts and cohorts).
`changed` carries a freshly authorized snapshot. Migration 015 emits transactional
PostgreSQL invalidation hints, consumed by one listener per authority process;
coalesced/missed hints and reconnects resynchronize those bounded subscriptions.
Hints carry no inventory and cannot authorize a read. SHA-256 snapshot digests
suppress unchanged frames without retaining four serialized snapshots per socket.
Migration 016 adds owner-bound draft invalidation after a verified settlement
changes the saved enrollment seed. Initial draft creation is silent; other
accounts cannot observe or invalidate that selection. Immutable publications are
bounded to 256 KiB independently of the 128-KiB mutable run state limit.
The native client ignores stale run revisions and never treats a pushed snapshot
as acknowledgment of an uncertain command.

A socket is read at 16 KiB a second at most, after 272 KiB at once, in whatever
pieces a message comes, and what comes in one read counts for 256 bytes at
least; more is read later and closes nothing, unless some 4,000 reads in a row
above the pace bring less than that.
There are at most 256 sockets and two per account; ordinary operation admission
and account budgets still apply. Identity is rechecked on every request/push and
every 15-second heartbeat. Unresponsive peers expire after 45 seconds; sends have
a five-second bound. Envelope limits are the ordinary payload bounds plus 128
bytes, bounded write buffering and no transparent replay. Host capacity is
refreshed on heartbeat because a lease can expire without a database write.
Native Tower browsing and commands use this transport without periodic HTTP
polling. Fresh gateway handover continues to use the scoped location/admission
flow below; no Tower credential is forwarded to a gateway.

`Account::tower` obtains its trusted origin from Central, then `TowerHttp::exchange`
sends only that scoped credential. It performs no automatic mutation retry and
follows no redirects. The player router, standalone launcher and native SDK are
implemented. `Account::play_tower` combines fresh owned location, separate Central
gateway admission and the strict empty-body gateway play operation. Its returned
human seat must have a canonical UUIDv7 and lowercase 64-hex capability, and a
second location read must confirm that game and the selected host/origin. No
caller-supplied address receives an account credential. Gateway attachment is
described below; complete native client
acceptance remains a separate milestone, not implied by this protocol surface.

Permanent v2 accomplishments use a separate native Central `TowerAward` RPC,
never a player/host route. The background courier sends only event UUID, account
UUID and the verified schema/run/cohort/stage/outcome/wins/defeats fact. It uses a
dedicated operator-provisioned issuer credential; the ordinary bridge and Tower
identity token grant no award authority. An exact event/account/run/stage receipt
is required before acknowledging the durable outbox. Central's `recorded` and
`account_gone` are terminal; all unavailable/invalid replies retain the event.
Local claim fences expire after two minutes; deferred facts back off from five
seconds to one hour and later ordinals cannot overtake an earlier undelivered
fact. HTTP responses are bounded to 4 KiB and five seconds, with no redirect.
`Account::tower_award_progress` and `Account::tower_award_export` instead use the
owner's original Central session. They work independently of Tower availability
and export at most 128 account-owned receipts per exclusive UUIDv7 cursor page.

### Private Tower host API

The same authority has separate `POST /v2/host` and `POST /v2/host/record`
endpoints. Their bearer must resolve in the Tower operator table with exactly the
Host role; a Central session, player capability, gateway credential, verifier or
supervisor is insufficient. Every store operation rechecks the enabled role and
current assignment/lease inside its transaction. Neither route accepts a rules
outcome, currency, player replacement state or an executable path.

`/v2/host` accepts bounded JSON operations `advertise`, `claim`, `renew`, `read`
and `seal`. Claims retain their execution-instance UUID across retries and carry
the human Central UUID from the gateway's verified session. The service checks
immutable ownership before changing the reservation; the SDK also checks that the
claim reply names that same account. Knowledge of another run ID cannot consume
its initial claim through a gateway. The public start route must never accept a
caller-selected account field. Only the
assigned host receives the immutable package, catalog, acknowledged prefix,
lease and **Central owner UUID**; the gateway must bind its human seat to that
owner. The authority chooses a 60-second renewable worker lease, unrelated to
how long the player or duel takes. `read` returns one retained private chunk,
and `seal` moves the exact durable prefix to independent verification without
awarding anything. Private JSON responses are bounded to two MiB, including
worst-case JSON expansion of one 256-KiB record chunk.

`advertise` carries two bounded deduplicated sets: `engines` is the installed
inventory, including busy agents; `available` is its currently free subset. Both
may be empty after disconnection. Capability replacement and indexed availability
commit together under the operator lock. The authority fixes availability at
60 seconds; no remote expiry or destination is accepted. Gateways refresh every
20 seconds and on explicit discovery/start, suppress available capacity while
admission is held, and cancel their owned periodic task when it is dropped.

`/v2/host/record` requires `application/octet-stream`: a four-byte big-endian
metadata length, strict JSON `{lease, expected, chunks}`, then exactly that many
four-byte big-endian chunk lengths and raw chunks. Metadata is at most 4096 bytes;
there are 1–64 nonempty chunks of at most 256 KiB, totaling at most eight MiB.
The final byte must complete a record line. Trailing bytes, truncated lengths or
payloads, extra metadata fields and changed retry boundaries are refused. The
whole batch receives one final ACK only after its atomic database commit. No
per-chunk append route exists. The parser checks all bounds before allocating
each chunk; the total HTTP frame bound includes every length prefix.

Host admission is capped at 16 concurrent operations, with an additional four
record-body slots. Authentication precedes reading large bodies; reading is
bounded to ten seconds. Native headers, no-store responses and closed error
statuses follow the player transport policy. A private response has no printable
diagnostic implementation. These routes are exercised over real HTTP/PostgreSQL.
`advertise` returns the authenticated host UUID, which a gateway can report to its
player for reservation without accepting a caller-selected host identity.
The standalone launcher combines
both routers with exact cohort verification queues; its configuration and graceful
shutdown contract are in `docs/dev/environment.md`.

The gateway-side async adapter is `baylee_account::TowerHost`, enabled explicitly
by `tower-host` without pulling in the native password/session SDK. It takes an
operator-configured canonical origin and dedicated token, verifies TLS, follows
no redirects and has a 15-second whole-exchange bound. Control replies must match
their operation/claim/index or exact seal binding. Batch replies must match the
fence and complete resulting byte/chunk counts; the native table still checks the
content commitment before releasing its barrier. There is no automatic retry;
the caller retains the exact claim ID/batch across ambiguous failures.

### Private Tower engine frames (protocol 49)

The gateway exposes authenticated `GET /tower` discovery and
`POST /tower/{run}/play` with the strict empty JSON body `{}`. Discovery reports
the authority origin, authenticated Host UUID and available exact Tower engine
identities. Both require a current non-admin Central player session. Play derives
the owner UUID from that session, checks participation/admission, retains its
claim ID across ambiguous failures and launches only an agent advertising the
complete reserved identity. Pending starts are serialized and capped at 32 total,
with at most two per authenticated Central account. Retry identities expire ten
minutes after first creation and are pruned at the next admission; repeated
attempts cannot extend that retention. An invalid/truncated authority reply is
ambiguous and retains the same claim, just like a transport outage. Definite
conflict/terms/version refusals clear it; a successfully attached game releases
its pending slot. Local expiry never grants execution: a fresh claim still goes
through the authority's live lease, ownership and fenced-recovery checks.
The cache key includes both authenticated account and run: a foreign attempt can
neither occupy nor clear the owner's retry identity, even after an ambiguous reply.
An attached owner's repeat reclaims the same human seat. Spectators and ordinary
rematches are disabled: the latter must not copy the private opponent build.

The gateway retains no authority to award a result. It renews its 60-second lease
every 20 seconds while attached, stopping renewal before sealing to prevent a
late renewal conflict from racing final views. Technical interruption closes the
local table and retains the authority's durable prefix. Each execution uses its
claim UUID as the transport game ID; a recovered execution therefore cannot be
closed by a delayed stop/status/socket callback for its predecessor. The authority
reservation, opponent and committed rules prefix remain unchanged.

Configured cohort queues also supervise expired unsealed executions. Migration 9
adds a small expiry index maintained in the same transaction as every run write,
and backfills existing playing states. Bounded discovery never grants recovery:
the supervisor locks owner/run/reservation and rechecks the exact generation,
deadline, phase and current authority time. A renewal or competing recovery wins
over an older queue hint. Revocation and restoration preserve every committed
byte, original allocation, frozen build and seed. Only a still-enabled compatible
assigned host may resume automatically. Three such retries per reservation are
allowed; further expiry or a disabled/incompatible host retains quarantine for
explicit supervision (the `supervise` admin operation), without a rules result
or economic compensation. The owner may instead retire a quarantined run, or one
whose reservation no host ever claimed, with the ordinary `abandon` command; it
ends the run with no outcome. A playing or verifying duel refuses `abandon`.
Cross-gateway reconnect discovery/reassignment remains separate work.

`Envelope.tower_frame` is reserved for the authenticated gateway/engine plane.
It contains at most 256 KiB of strict typed JSON control and one raw chunk of at
most 256 KiB. The existing socket frame limit is unchanged. Player/spectator
routes never forward this message. `baylee_tower_api::engine` defines the closed
Start/Read/Recovery/Append/Acknowledged/Seal/Sealed/Finished controls; role and ordering are
also checked by each endpoint's state machine. No operator credential, external
URL, executable path, arbitrary rules mutation or claimed win belongs in this
contract. Start freezes the game ID, package/catalog, names, exact durable prefix,
generation, original reservation byte budget and bounded replay resources.

Append splits a complete operation into ordered parts carrying the same previous
head, generation and total count. The gateway's bounded assembler produces one
authority HTTP batch only after the last part; only the complete content-matching
authority ACK unlocks another operation or sealing. Invalid ordering, interleaving,
partial ACKs, changed counts, exceeded bounds and incomplete final lines poison
the assembly. Reconnection must use fresh authenticated authority state. Recovery
pulls committed chunks by exact index instead of allocating the entire recording.
The claim response now includes the original byte budget, so reconnecting cannot
silently enlarge an old reservation's allocation.

The compiled Tower attachment now implements this native endpoint without an
ordinary-preset fallback. Startup must name the exact authenticated game. Human
frames arriving during a pending ACK/reconstruction are bounded to 64 envelopes
and four MiB; they are not yet accepted game inputs. A blocking reconstruction
reader pulls only its next chunk across a one-slot response channel, verifies the
complete retained commitment and rejoins the async loop. No full-record buffer or
private spool file is used. Failed transport closes that reader before joining it.
The process owner's existing watchdog still encloses nonreturning rules calls.

Terminal views wait for the complete record ACK and seal ACK. Finished then closes
the game link, including a recovered already-terminal game that writes no new
record. A technical refusal/disconnect emits no synthetic rules result. Ordinary
artifacts retain their previous loop; the Tower artifact uses its frozen Expert
policy and one-step pump rather than operator foresight/pump environment settings.
The public gateway lifecycle/seat-start path and visible client flow remain pending.
