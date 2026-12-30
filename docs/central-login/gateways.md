## Who a gateway lets in

Each gateway's operator chooses (owner's decision of 30.10.2026): its auth
mode is `guests` (guests only), `central` (Baylee Central's accounts only)
or `mixed` (both). With nobody's choice it follows the link: `central` on a
gateway linked to Central, the official one included, and `guests` on one
that is not, where nobody else could come in. Linking or unlinking changes
that at once, without a restart. A chosen mode holds whether or not the
gateway is connected to Central: the connection (a token pasted into the console, §"Linking a
gateway with a token", or the operator's `BAYLEE_CENTRAL_CONFIG_FILE`) is
how a Central sign-in reaches the gateway today, and how it is listed, and
says nothing about guests.

- **Where it is chosen.** An admin chooses it in the console (*Who comes
  in*, `PUT /admin/auth-mode`), without a file or a restart; the gateway
  keeps the choice in its database (migration 000027, one row, with who set
  it and when), and the feedback service writes an audit row for it.
  `BAYLEE_AUTH_MODE` takes precedence where the operator sets it: the
  console then shows the mode as set by the environment and changes
  nothing (`409`). A value of it that names no mode stops the gateway at
  startup.
- **At the door, not after it.** A change applies to the sign-ins from then
  on. `POST /auth/guest` answers `403` `this gateway takes no guests` where
  the mode takes none, and `POST /auth/central/login` a bare `403` where it
  takes no Central account, before it asks Central anything. A session
  already made goes on until it ends, as it did under `BAYLEE_GUESTS=off`,
  which the mode replaces (the gateway warns at startup when that variable
  is still set, and reads it no more). The console's own Central sign-in
  (`/auth/central/admin`) is no player's door and follows no mode.
- **What a client is told.** `GET /auth/config` says `auth_mode`,
  `guests_enabled` (the mode takes guests) and `central` (connected, and the
  mode takes Central's accounts); `GET /info` says `auth_mode` and
  `guests`; the console's overview says `auth_mode` and where it comes from
  (`auth_mode_source`). A client offers what these say: signed out, a
  `mixed` gateway's form is Central's sign-in with the gateway's own *Play as
  guest* beside it, which turns Central's form off again and opens the
  gateway's guest face, the gateway still chosen (`lobby/central.rs`
  `guest_instead`). A failed admission never makes a player signed in at
  Central a guest and never accepts terms for them: the refusal is shown on
  the account's list, and it is the player who chooses what follows. A gateway
  that said it takes guests and no Central sign-in, which no admission will
  ever enter, then offers its guest door beside that refusal (`guest_here`):
  the gateway's own guest face and terms sheet, with Central still signed in.
  One that takes Central's accounts offers none there, because a refusal from
  it may be a ban. Any other guest door for a player signed in at Central
  comes with the device list (a later release).
- **A gateway nobody can enter.** Until a Central sign-in reaches a gateway
  without a connection (the short-lived identity proof, a later release),
  `central` on an unconnected gateway takes nobody. The gateway says so in
  its log at startup, and the console's overview and *Who comes in* page
  say so with the two ways out: paste a Central token (the console's Baylee
  Central page) or allow guests.

## When Central cannot answer

Tower v2's separate shop/run API uses a different, five-minute identity capability:
`Account::tower` asks Central for its sole configured Tower origin and receives
no gateway credential. The Tower introspects that capability for each owner API
operation, so Central unavailability stops new shop/progression operations. This
does not change the gateway-session policy below and adds no Central calls to
engine frames. The native Tower transport verifies TLS, refuses redirects and
bounds requests/responses; ambiguous mutations retain their original request UUID.

`Account::play_tower` takes an owned run UUID and reuses the account's existing
Tower connection, checking its account and Central endpoint binding first. A
game start therefore does not rotate the shop credential. It reads the current approved
gateway from the Tower, obtains a separate Central gateway-audience ticket and
gateway-local admission, then requests the human seat. A second fresh Tower read
must confirm the returned execution game and the same host identity/origin before
the SDK returns a handover. A reassignment, quarantine or stale seat refuses
without guessing another destination. Neither the Central session nor the Tower
bearer crosses this gateway boundary. The seat token is zeroized on drop and the
handover is deliberately not printable. Its optional Tower recovery context must
match the requested run; unrelated fields and Daily/Weekly context are refused.
The native Echoes lobby uses this path for both entry and resumption.

A page has no bearer to show and no way to the Tower but its socket
(`Account::tower_socket`, `docs/protocol.md` §"Native live Tower transport"). There the
game asks the Tower itself where the run is, before and after the account has done the
gateway's part (`Account::tower_seat`), and the same comparison decides
(`TowerPlay::confirmed`).

A session of a Central account never asks Central anything once it is open: not
on a request, not on a socket, not before a frame (§"Sessions"). Nobody's load
reaches Central, so nobody's load can cost another account its session.

- **A revocation closes at once, and nothing else does.** Only a message signed
  by Central ends a session. A `401` to the gateway's own credential, a `429`, a
  `5xx`, a timeout, the wrong content type and a body that does not decode say
  nothing about any session, and no socket closes for them. Sign-ins and bearer
  renewals go on: a gateway token is checked here, against keys it holds.
- **What that costs.** A revocation that can be neither pushed nor fetched does
  not land until Central can be heard again. Until then the session runs on, to
  the end of its last gateway token at the latest, about an hour: the next one
  has to come from Central.
- **A gateway that has not caught up signs nobody in.** After a start it holds
  neither keys nor numbers, so it cannot know whom Central revoked, and a sign-in
  is answered `503` until it has both. Sessions do not survive a restart: clients
  present a fresh token, which needs Central.
- **The bridge blocks no thread.** The native exchange runs on the runtime
  (`central/transport.rs`) with `CentralHttp`'s settings: WebPKI roots, no proxy,
  no redirect, `https` only on the live endpoint, the same waits. A report's
  upload stays on `CentralHttp`.
- **The queue is bounded.** 16 exchanges are on their way at once and 256 may
  wait, two seconds at most. Only the gateway's own rounds, a key it does not
  hold, a browser's session that is carried on or ended and an administrator's
  ban (whether its account administers here, ten orders a minute) use it, so
  nobody fills it from outside. A replay list's question about ranked games takes two
  of the 16 at most, and without an answer it falls back to the list without
  ranked games (`ranked/played.rs`). The one question a stranger can cause, whether a
  browser's code is good, has its own way (§"Signing in from a browser").

## Sessions

*The owner's design of 06.11.2026 (`docs/proposals/central-session-tokens.md`).*
A gateway checks a session itself, in memory, with no network and no SQL before a
frame. A revocation still reaches it at once where Central can reach it, and
within seconds where it cannot.

| Token | Issued by | Seen by | Lives | Form |
| --- | --- | --- | --- | --- |
| Central token | Central | Central alone | the session's 12 hours | JWT |
| Gateway token | Central | one gateway (`aud`) | about 1 hour | JWT |
| Session token | a gateway | that gateway | 64 to 128 s, drawn | random |

- **Central token.** Never reaches a gateway. It is an opaque string to the client.
- **Gateway token.** The client asks Central for one for a chosen gateway
  (`GatewayToken`), and Central records the session as a `sid`, random per Central
  session, gateway and purpose, so two gateways cannot correlate a session (`sub`,
  `name` and `tag` are the same at every gateway, so they can correlate an account). It says
  who the account is, the name and tag, and the newest terms of this gateway the
  account accepted; Central's own terms are a condition of issue. What an
  administrator does to one game takes a token for that act and that game, which
  lives a minute at most and opens no session (`GatewayActToken`,
  `docs/protocol.md` §"Administration from the client"). It is good at no
  other gateway and never at Central.
- **Session token.** What the client presents from then on. It is known only to this
  gateway, by its digest, and renews without Central (`POST /auth/session/renew`).
  The lifetime is drawn so that sessions begun together do not renew together. Only
  the current one renews; one replaced serves requests in flight for ten seconds.
  A client whose renewal was lost presents a later gateway token
  (`POST /auth/central/refresh`), and signs in again where the gateway no longer
  holds the session, as after its restart; only a signed `401` after that ends the
  session on the client. A `401` on any other request goes the same way. The client renews at a table as well: `poll` stands still
there, so `bearer_news_at_a_table` reads the answers, and the clock is the real one,
so a client that slept or stalled renews on its first frame. The client also
refreshes every ten minutes, which carries
  the session past the token's hour. An `admin` session's token lasts as long as its
  gateway token instead, because it works on the loopback admin listener alone and
  nothing there renews it.

**Checking a JWT.** `central_crypto::jwt`, one implementation for Central and
gateways: EdDSA only, compared to fixed header bytes, so nothing in a token selects
an algorithm; `iss`, `aud`, `exp` and `nbf` always, with 30 s for the clock. Keys come
only from the configured Central URL (`/.well-known/jwks.json`) over verified TLS,
with no redirects, every five minutes and for an unknown `kid`, at most once a minute.
Central lists a key before it signs and for at least 1 h 30 s after it stops.

**Revocation.** Central sends a signed `baylee-revocation+jwt`, naming only `sid`s
this gateway knows, to `POST /auth/central/invalidate` on its approved origin. The
gateway verifies it through the keys, so there is no shared secret, and refuses one it
took before. Each revocation has a number per gateway. The heartbeat's answer carries
the last one, and a gateway behind asks for what it missed (`GatewayRevocations`, every
30 seconds where it cannot beat), so a gateway Central cannot reach learns within
seconds. A gap still applies its sessions and holds the number back. If the gateway
missed numbers Central no longer holds, it ends every Central session it holds, and
clients present fresh tokens, which Central gives only to live sessions. With no
catch-up at all, a session ends when its token does: an hour at most.

**Which origins a token may name.** A registered gateway's is the `origin` it was
told; the official gateway's are its compiled origins and any `origin` its bridge file
names. In development, where the port is known only once bound, a gateway also takes
a token for its own loopback address (`central::Link::bound`). A live gateway never
does.

**After a start** the gateway holds nothing: no keys, no revoked `sid`, no sessions. It
takes no Central sign-in until it has keys and one finished catch-up, and answers `503`
until then, so a restart cannot forget a revocation of a token still valid. Central
keeps every number for two hours by age alone, which covers every such token. While
Central is unreachable after a start, Central's accounts wait; guests and local accounts
do not.

**In the gateway** (`sessions.rs`). A session is one state in memory with a stable key:
`central:` and its `sid`, or a local session's digest. Every socket of the session
watches it. A chair and a socket ticket remember the key, never a bearer. The check
before a frame reaches an engine or a view reaches a client reads that state, the clock
and the chair, and waits on nothing, so no stale action reaches an engine. A ban, a
sign-out, a deletion or a revocation ends the state once, and every socket closes at
once in both directions, saying why (`docs/protocol.md` §"Refusals"). The client says
it in its own words, in the lobby and at a table, and a seat closed this way is not
dialled again (`refusal::ends_the_session`). The chair then
follows the rules for a seat left empty. The engine holds no tokens: it dials out, and
the gateway stamps the seat.

**Signing out here** (`POST /auth/logout`) ends the session the bearer reaches, at once,
and tells Central nothing: the Central session goes on, and the same `sid` may sign in
here again. A gateway token copied before it stays good here until it ends.

**Who can push.** `POST /auth/central/invalidate` is open to anyone, so its budget is per
address, as a sign-in's is: 600 a minute. A stranger spends its own and never Central's.
Behind a proxy that needs `BAYLEE_TRUSTED_PROXIES`, or every sender shares one budget.

**What an admission waits for.** Only the sign-in that fixes a legacy account's link takes
the migration barrier, which drains that account's requests. A new projection has no
requests to drain, and a refused one fixes nothing, so neither stalls a route.

**Guests and local accounts** use the same state. Their lifetime stays in the database,
so a background check, away from any frame, keeps a guest's sliding lifetime moving
while it plays and ends what lapsed; a database error there ends nothing. A seat with no
session stands on an account's own state, which a ban or a deletion ends.

**What changed for a player.** Terms Central puts in force bind at the next token, an
hour at most after they do, and not at the next request as before. Removing a gateway
link signs out everyone it signed in, at once.

## The official gateway's aliases

The official gateway moved from `https://baylee.acevik.de` to
`https://gateway.baylee.app` on 30.10.2026 (owner's decision). Every client
installed before then has the old address compiled in, so the old host serves
the same gateway as an alias until those clients are gone. Then the old host
only redirects, the aliases are removed, and the account document takes the
new spelling ([#402](https://github.com/AceVik/baylee/issues/402)).

A gateway token carries the origin the client
asked for (its audience): `https://baylee.acevik.de` from an installed client,
`https://gateway.baylee.app` from one that pins the new address. The client
pins it only once Central takes it (the flip in #402); until then every
client asks for the old origin. So does a gateway's terms
acceptance (`TermsSubject::Gateway`). Central holds the official gateway's
origin together with its aliases, and it must take a token request and a
terms acceptance under any of them as the official gateway's. That is
baylee-central's part (`OFFICIAL_ORIGIN` with its compiled `OFFICIAL_ALIASES`,
pinned since #51), and it ships before a client with the new address: a new
client asks for tokens for an origin an older Central does not know. The
gateway takes a token for either of its origins, and Central checks what a
client asks for against the official origins; live, its bridge file's `origin`
may name either of them (`Endpoint::official_origins`). Order: Central, then the gateway's half of
this move (its host and bridge file), then the client release.

The client has one mapping, `gateway_list::moved` (client-core): the old
address reads as the new one. Every caller asks it, or `same` and `keyed`,
which are built on it; nothing compares two addresses itself. Its callers do
one of two things with an old address:

- **Read it under the new address.** These are this device's own files, which
  one client version reads at a time: the saved list, the uses, the guest
  tokens and the accepted terms in `client-settings.json` (rewritten on load),
  `resume.json` and the crash report from the client an update replaced, the
  configured and the page's gateway, and the account's gateway list as the
  client shows it.
- **Keep it under the old address** (`gateway_list::keyed`, `KEYED`). The
  vault's scope is both its folder name and its AEAD associated data, so moving
  it would mean unlocking and resealing real keys. The account's chat records
  are matched with `==` by installed clients on the account's other devices: if
  they were rewritten, those clients would find no record and generate a second
  chat identity. The chat folder and the keychain slot follow the vault. The
  account document's gateway list keeps the old spelling too (`filed`), so an
  installed client shows its own pinned row and no second one, and the website
  may keep sealing `["https://baylee.acevik.de"]`.

Do not "repair" the old spelling in these. `KEYED` never changes, not even
after #402, and `legacy.gateway` keeps the old address, because installed
clients refuse a document whose `legacy.gateway` differs. The legacy login and
its migration move into Central, so `/auth/central/migrate` gets no alias.
Browser storage belongs to the page's origin: `/play/` on the new host starts
with an empty `localStorage`, and a browser guest kept on the old host stays
there. That was accepted rather than carrying a token across origins. Tests
use the old spelling: `gateway_list`, `settings`, `vault::password`,
`restore`, `resume`, `vault_access`, `lobby::central` and `crash` in the
client, and `central::tests` and the e2e `central/aliases.rs` (an alias
ticket admits, another origin's is refused) in the gateway (`docs/client.md`
§"The live gateway's address, and its move (30.10.2026)").

## Linking a gateway with a token

*30.10.2026.* A self-hosted gateway links to Baylee Central without an
operator file: its owner registers the gateway's origin on baylee.app
(`/account/gateways`) and makes a **gateway token** there; an administrator
of Central approves the gateway for the public list only (a token signs
players in while the gateway awaits that, and not once it is disabled) (baylee-central `docs/gateway-registry.md`
§"Gateway tokens"): named, scoped (`sso` signs players in, `listing` keeps the
directory entry, `ranked` authorizes ranked host operations), expiring within a year, revocable, shown once, stored at
Central as its digest. An admin pastes it into the gateway's console
(`/admin/central`, through the feedback service's UI:
`docs/protocol.md` §"Linking the gateway to Baylee Central").

- The gateway asks Central what the token is (`GatewayStatus`: the
  gateway's id, origin and metadata, its approval, the token's scopes and
  expiry) before it keeps it; an unknown, revoked or expired token is
  refused (`422`).
- It keeps the token in its database (`central_link`, migration 000025),
  because it presents the token to Central and so cannot keep a digest, and
  uses it at once: the bridge is replaced while the gateway runs
  (`central::Link`), every request asks for the bridge in use, and a request
  in flight finishes with the one it started with. The token never reaches a
  log or an answer; the console sees its last four characters.
- **Backups hold the token.** A dump, snapshot or backup of the gateway's
  database holds the token as the database does, in plain text. An operator
  who loses one, or cannot say where one went, revokes the token on the
  website (`/account/gateways`) and pastes a new one; the console's
  **Remove the token** forgets the old one at the gateway.
- One token serves both its players' sign-ins (`GatewayRevocations`,
  `RegisterInvalidate`, `PublishGatewayTerms`) and the heartbeat, for what its
  scopes allow; the
  heartbeat names the gateway by `BAYLEE_GATEWAY_NAME` (Central's registered
  name when unset or refused) and its own version, on its origin.
- `BAYLEE_CENTRAL_ENDPOINT` (`live` unless a numeric-loopback development
  origin) names where a pasted token talks to.
- A ranked game host needs `sso` for its two players and `ranked` for host
  admission and result delivery. A Central administrator explicitly verifies the
  gateway for ranked play. Central checks that verification on every ranked
  host operation. The competitive loop engine and a populated legality catalog
  must be available before the gateway advertises game capacity.
- `BAYLEE_CENTRAL_CONFIG_FILE` takes precedence: the console shows a link
  from it and cannot change it (`409`). The official gateway keeps its
  bridge file.
- `BAYLEE_CENTRAL_TOKEN_FILE` names a file with the token instead, for a
  gateway that is set up without its console. Only its owner may read the
  file (mode `0600`). It is looked at every ten seconds, so no restart is
  needed, and what the console did later than the file was written stands: a
  link removed there stays removed over a restart (`central_unlinked`,
  migration 000047) until the file is written anew. A gateway that starts its programs itself also looks for `central-token` in
  its state directory.
- Removing the token unlinks at once: nobody signs in through Central
  there, those who did are signed out at their next check, and the entry
  goes offline. The token stays valid at Central until it is revoked on the
  website.
- The link also files players' reports where the operator sends them to
  Central (`BAYLEE_REPORTS_TO=central`, `docs/feedback.md` §"To Baylee
  Central instead"), with the same credential, the bridge's or the pair's
  as well as a pasted token's. Central takes reports only from an approved
  gateway, and from a token only with the `sso` scope; until then every
  report is `502`.

## Account-bound game recovery

A replacement login invalidates the old Central session but preserves the
gateway's game and account-bound chair. The fresh client discovers its own
resumable seats through authenticated `/lobby/seats`, even if public lobby
pagination hides the game. Claiming that chair rotates its capability; socket
generations prevent delayed traffic or shutdown from an older connection from
affecting its replacement. Ordinary window close, crash and updater restart
disconnect without an explicit table departure.

The active-game hold belongs to one gateway. Leaving a multiplayer table keeps
the participation while other humans still play; confirmed concession releases
it immediately. Explicit departure against only AI ends the game. The engine
provides authoritative participation endings, and admission rechecks them under
the same lock as starting another game. See the protocol's seat-discovery and
leaving sections for wire details and bounds.

The complete pre-recovery baseline at `b31289052` passed 20,158 nextest tests
(23 skipped), the remaining feature gates and the isolated Windows UI smoke.
At the owner's request, final recovery changes are verified only through the
affected client, engine, protocol, gateway and real Central integration tests;
the full workspace matrix is not repeated locally.
