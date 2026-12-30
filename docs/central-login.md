# Central native login integration

The native client signs in at `https://central.baylee.app` for a gateway that
takes Central sign-ins: `central: true` in its `GET /auth/config`, which a
gateway with `BAYLEE_CENTRAL_CONFIG_FILE` and a mode that takes Central's
accounts answers (§"Who a gateway lets in"). Choosing one turns the
account form into Central's; the sign-in restores the account's gateways and
admits the player to the one chosen. Since the cutover (§"Cutover") nobody
registers or signs in with a password at any gateway.

A native launch starts at Central's sign-in (`LobbyState::new`), and signing
out comes back to it; the account's gateways load once signed in. A player
with no account registers at baylee.app, plays offline or presses *Continue
without an account* (`central::without_account`), the door under that form:
it turns Central off and opens the device's own gateways, so nobody stands
before a closed door, least of all while Central is down. Nothing typed for
Central stays behind it, and it stands still while a sign-in is out. Only then
are the device's addresses asked about themselves: Central's form keeps them
to itself. A gateway chosen from that list lets in whom its mode lets in (§"Who
a gateway lets in"), a guest through the gateway's own guest face and terms
sheet, never by anything the door accepted. The door is the player's own press:
`‹` and Esc do nothing on this form.

A gateway that does not take Central's accounts (no `central`) has no sign-in and
no sign-up to offer, so its face shows neither (`Lobby::guests_only`): the guest
door where it takes guests, offline and the way back are the face. That rests on
nothing else a gateway says, because a form there would be a hostile gateway asking
for a password, and the client refuses every route that would carry one: a password
goes to Central or nowhere.

The same list is where a session that ends without signing out lands: Later on
Central's terms, a failed move, or Central ending the session. Wherever it
stands with Central off, *Sign in with an account*
(`central::back_to_sign_in`) goes back to the form a launch opens. `‹` on
Central's form goes back to the device's list only on a form opened for a chosen
gateway or a link, which has no door because it needs no second way off.

The official gateway is bound to Central through its bridge since
beta.8a (22.10.2026): new accounts register at baylee.app, and an account from
before moves to Central at its first sign-in in the client (§"Legacy
migration"). `baylee-account` wraps the pinned Central SDK using a
transport that always verifies TLS, rejects redirects, bounds responses and
discards remote diagnostics. Passwords and central sessions are never forwarded
to arbitrary saved gateways. OPAQUE and authenticated client encryption are in
the reusable Central libraries, not a client-defined password hash scheme.

What the game asks of the account is data. A job of the client's
(`central::Handle::submit`) holds a `baylee_account::clerk::Clerk` and never the
`Account`: each of its `async` methods hands over one `Ask` and gives back one
`Said`, and neither holds a closure, a lock or a channel, so the account may
live in another program than the game. On the desktop the `central-account`
thread owns the clerk and runs one job at a time to its end, every question in
it answered at once. A new question is one entry in the list in
`crates/baylee-account/src/clerk.rs`.

### The account in another program

`clerk::far` lets the account live elsewhere, which the browser needs: there it
is to run in a worker of its own. The game holds a `Far`, whose clerk puts the
same questions, and the account's program holds a `Served`, which answers them,
renews the session and asks every ten seconds whether it still lives. Between
them pass bytes; how those travel is the caller's.

- **One job at a time.** `Far::work` runs a job to its end. Whoever drives it
  takes the next job only then, as the desktop's thread does.
- **An account that is gone stays gone.** Signed out, revoked, or a message that
  does not read: the job under way is dropped, and no later one starts.
- **What may cross is named type by type** (`clerk::wire`). An answer that holds
  a credential gets no public `Serialize` by it. What holds a connection crosses
  without it, and the other side makes a new one.
- **The network and the clock are one module** (`baylee_account::machine`), with
  one half for a desktop or a phone and one for a page. In a page each request is
  one blocking `XMLHttpRequest`, which only a worker may make. A redirect cannot
  be refused there before the browser has followed it, only afterwards.
- **Nine questions stay in the account's own program** and are refused from
  elsewhere: the eight of the administration page, which no gateway opens to a
  browser, and `finish_migration`, which only a sign-in with a password needs.
- **What crosses to the game, for now.** The master key and the Central session
  never do. The chat identity (`chat_identity`, the keys in `chat_devices`), the
  keys of the local vaults (`local_vault_key`) and the tokens of gateways, Ranked
  hosts and the Tower do, because the game uses them itself. So whoever reads the
  game's memory has the chats for good, and can ask for everything else the
  account answers for as long as it runs. They cannot take the key or the session
  away with them.

### The account's worker in a page

`baylee-account-worker` is that program for a browser, `baylee-account-page` the
game's end of it. They are two modules with memories of their own:

- **The game's module links nothing that holds the key.** `baylee-account` is
  split by feature: `asks` is what the game puts and is answered with, `http` the
  transport, `client` the account itself. A game in a page may have `asks` alone, which
  brings neither `central-client` nor `central-crypto` nor the transport; the worker
  has `client`. `baylee-tools`' `page_tests` holds both to it.
- **Start.** Baylee's own page, `https://play.baylee.app`, starts the worker, and no
  other page does: one that a gateway serves signs its players in at that gateway
  (`websign`). The origin is a constant of `web/boot.js`, which takes whatever the
  address brought out of it, starts the worker and hands it that, all before the game
  is loaded: a code is good for a minute, and a first visit loads for longer. The
  worker's own script is `web/start.js`. It loads the module and calls `serve`, which
  asks the live Central. No address comes from the page. A build for a developer
  (`BAYLEE_ACCOUNT_LOCAL=1`) takes one, and says so in its program: a release is
  refused with it.
- **In the build.** `cargo dev web-staging` builds the worker with every page and lays
  it beside the game as three files named by their content. `index.html` pins the
  page's own two scripts and the worker's by their SHA-384 digests, and the worker's
  script pins its module and its program, so all code follows from that one file. A
  release whose page pins less, names no worker or has one that is too large is
  refused (`baylee_ops::webclient`).
- **Sign-in** (`Knock::{Who, Begin}`; `central:docs/page-sign-in.md`). The
  player signs in on the website. The page only says that it wants to, and gets an
  address to go to. What the browser brings back stands in the address's fragment;
  the page's start script takes it out before anything else runs and hands it to the
  worker, which alone compares it with what it had asked. Only a fragment with a
  `code` is an answer; any other changes nothing. An answer to a sign-in that was not
  begun here signs nobody in: its code is spent at Central at once, with a verifier
  that does not fit, and the player reads that the sign-in was not theirs
  (`Opened::NotYours`). A question counts once, whatever comes of it. The way to the
  website is the page's one request that names where it comes from
  (`baylee_account_page::leave`); the website asks its question only then.
- **Across a reload.** The session and the master key, and a sign-in while the browser
  is on the website, are one record each in IndexedDB (`store.rs`), sealed under a
  Web Crypto key nobody can export and bound to the Central they are for. A record
  that does not open is deleted. The sealed bytes alone are worth nothing. In the
  session's record the master key is sealed once more, under a half that Central
  gives to the living session only (`central:docs/page-sign-in.md`): once the
  session has ended, a copy of the whole browser profile opens nothing. Code running
  in this origin, or whoever reads the profile while the session lives, still gets
  everything. The record goes at a sign-out, once Central says that the session has
  ended, and once the end is past that Central named at the last renewal; a Central
  that cannot be asked costs nobody the session.
- **Only while somebody is there.** The game tells the worker once a minute that it is
  used (`Far::used`): a key, the pointer, a finger, a running game, a search for a
  Ranked opponent, a chair at a table that waits for others. The session is renewed
  every ten minutes only if that was said since the last time. A page left open ends
  its session half an hour after its last renewal, and the player signs in again. The
  worker's last word tells such an end from one that came from elsewhere
  (`Far::went_unused`), and the form says which it was.
- **End.** The worker ends, and its memory with it, when the account is gone or
  either side fails. A sign-out and a message it cannot read also end the session at
  Central.
- **Errands** (`clerk::errand`). What the game reads without its account, public pages
  of Central and what a gateway shows, a second worker of the same module reads. It
  is told no address, so it signs nobody in and holds no key: what strangers wrote is
  not read beside it, and the account's answers do not wait for it.
- **What Central has to allow** the page's origin: `POST`, and the headers
  `authorization`, `content-type`, `baylee-central-protocol` and
  `baylee-mat-framing`. It has to expose `Date` to it.
- **What the page's content policy has to allow:** `script-src 'self'
  'wasm-unsafe-eval'`, `worker-src 'self'` and Central under `connect-src`.

`cargo dev account-page` runs it in a real browser: the page must get the same
answers by the same requests as a desktop, and its memory must not hold the session.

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

## Bigint advisory scope

On 30.12.2026 Baylee pins Central `557e577e6e27f4c4bce127d7f08d2a6a1e9384a9` (its
main branch, #221) for the question the zone dialog asks the assistant
(`central:docs/assistant.md`): `Ask::ZoneHelp`, its answer, and `Declined::TooLarge`.
Nothing changed in central-crypto.

On 29.12.2026 Baylee pinned Central `c5a99a1f69105a3c5a1e4c0250a781c0fce1ed1d` (its
main branch, #220) for ranked matches that go on when one of their two hosts is gone
(`central:docs/ranked.md` §"When one host stays away"). Nothing changed in the crates
Baylee links: only the server its tests start is another, with migration 000086.

On 29.12.2026 Baylee pinned Central `9f42822d5efaab134ac2240f68112eb3f75ddf5c` (its
main branch, with #217 to #219) for the orders about a gateway itself: their words
in `central_api::gateway_order`, the same words in the claim
`central_crypto::jwt::OrderClaim`, and `ProveAgain` for the client; and for what an
administrator of Central's orders from the client (`Change::SignOut`, `BarRanked`,
`LiftRankedBar`, `SetAiDailyGames`, `StopRankedHosting`), the seasons they read
(`Ask::Seasons`) and the player's own question why a search was refused
(`ranked::Request::Barred`). In central-crypto `jwt` changed in what a claim may
say; its arithmetic and its signatures are those of the pin below, and its tree was
`4f8778ea44a766e49ba8fb40f5cd5a0788162ac5`. #218 raised its `thiserror` and
Central's `tokio`, which Baylee's lock file follows. OPAQUE, VOPRF, `elliptic-curve`
and `crypto-bigint` stay at the reviewed versions, and curve25519-dalek 4.1.4 under
them was in Baylee's lock file already. Migration 000085 goes with it.

On 29.12.2026 Baylee pinned Central `2840d69bd6d35a34e8af539acfe09d09f0a781f0`
(its main branch, #216) for the sign-in of Baylee's own page
(`central:docs/page-sign-in.md`). central-crypto gained a wrapper of the
master key under Central's half, for the page's reload, and nothing of its
arithmetic changed; its tree was `b2b9f42f3b57f86c1f61338596cb0bb049926f9c`.
Migrations 000083 and 000084 go with it. From the same line comes what its
own administrators are told of a ranked game once its operator allows it
(`admin_ranked_players`): who sits in it (`Ask::Seated`) and what the two
players wear. Its `SeatedGame` is read by the
client alone. The other versions Central locks are those of the pin below; what
#211 adds are Central's own release tools, which nothing here uses.

On 28.12.2026 Baylee pinned Central `e9c9ad83bc5d28af776754f0bf156205ed9cdda0`
(its main branch, with #207, #208 and #209) for hosts that come back on another
build and keep their running ranked matches (`docs/protocol.md` §"An update and
the ranked matches that run"). The crates the client and the gateway use are
unchanged from the pin below, the central-crypto tree and the migrations among
them; only the server the tests start is another. Central's own lock file moved
with #209, its Ristretto packages did not.

On 26.12.2026 Baylee pinned Central `b25eb082cfbcd3bdb7ce518da926c3d39ef0041b`
(Central's branch `claude/admin-suite` on top of #205) for the order tokens of a
gateway's administrators (`GatewayOrderToken`), for whether an account is one of
them (`GatewayAdministrator`) and for what Central's own administrators ask from
the game client (`AdminClient`), its sums among them.
Central's locked dependencies are unchanged from the pin below, and its
migrations 000081 (#205) and 000082 (two new tables) go with it; the central-crypto tree is `821a07372372882f00d14aa0583c3e2df05fdb87`.

On 24.12.2026 Baylee pinned Central `fdd334a83c29294fe1f3999668a1c4908d5d77c6`
(Central #200, #201, #203 and #204) for the finished ranked games a player shows
in public (`OwnGames`, `PlayerGames`), which the profile book reads. The
central-crypto tree remains `58e1a6378dc0e5bc015882e9bf3111a671b2a1d6`; Central's
locked dependencies, its migrations and its database grants are unchanged from
the pin below.

Earlier on 24.12.2026 Baylee pinned Central
`7085a88148baafccdae4d0742050605ba201a444` (Central #197, #198 and #199) for a person's own ranked games in the replay list
(`docs/protocol.md` §"A person's own ranked games"), for the AIs of the upper
leagues (what an AI's runner asks of its setup, reports and says of the ways to
its model) and for the awards (`own_awards`, `player_awards`). The central-crypto
tree remains `58e1a6378dc0e5bc015882e9bf3111a671b2a1d6`, and Central's locked
dependencies are unchanged from the pin below. Central's migration 000080 and its
database grants go with it.

On 23.12.2026 Baylee pinned Central `c69deb6593bd709f9daf3f8d5fc738fbd8d93aae`
(Central #194, #195 and #196) for the room's assistant and the administrator's
acts at a gateway. The central-crypto tree is now
`58e1a6378dc0e5bc015882e9bf3111a671b2a1d6`: what changed in it is the claims of a
gateway token, which name one act on one game and last 60 seconds then, and
their tests. The password exchange and everything that reaches the bigint
crates is as reviewed. The manifests, the locked dependencies, the migrations
and the database grants are unchanged from the pin below.

Earlier on 23.12.2026 Baylee pinned Central `1b0d09b7aa4140cd026ec76d83fe956b215c546b`
(Central #191, #193 and #192). The client's account page needs #191: its
picture, display name, sessions and public page. The others change Central's
own ranked rules and its administration; on the wire they add four optional
fields to the ranked export. The central-crypto tree remains
`09c4427e0baa415cb689a9e5da58f80222d23d7d`. The manifests of the crates
Baylee builds are unchanged from the pin below, and so are the locked
dependencies and the reviewed crypto consumers.

On 21.12.2026 Baylee pins Central `2a5c64f248a6ab9f669fe0a1625aba8ceff647fb`.
The SDK adds the personal gift label and negotiates inherited placement
progress in ranked table summaries. The central-crypto tree remains
`09c4427e0baa415cb689a9e5da58f80222d23d7d`. Manifests, locked dependencies
and the reviewed crypto consumers are unchanged from the pin below.
The pinned service fixture includes migration 000074. Edited deck versions
retain placement through 75% replacement. The client negotiates this
separately from wins, losses and draws. Older Central services are probed
without a title before falling back to the original table request.

On 20.12.2026 Baylee pins Central `64ac0ea48bdd39fc8d3a772b0d6e7c62c291e61e`
for the browser's sign-in at a gateway (Central #183). The central-crypto tree
remains `09c4427e0baa415cb689a9e5da58f80222d23d7d`; Central's manifests and
lockfile are unchanged since the pin below. The local service fixture requires
migration 000072 and its database grants.

On 19.12.2026 Baylee pins Central `226ccd040ce01e4a921bd190433df811aeed8f6e`
for the optional `TableDecks` seat operation. The central-crypto tree remains
`09c4427e0baa415cb689a9e5da58f80222d23d7d`. The client and API changes
add the match-specific display data and validate the response. The manifests
and dependency versions in Central are unchanged. The local service fixture
requires migration 000071 and the matching database grants.

On 18.12.2026 Baylee pins Central main `463ac7d6582e82b5035b0f643822a725c2d52537`,
after #180 replaced the log-review branch. The central-crypto tree is still
`09c4427e0baa415cb689a9e5da58f80222d23d7d`, the same as at the structured
log SDK pin below, and Central's lockfile resolves the same crypto
versions. The locked all-feature reverse tree for crypto-bigint 0.5.5
still runs only through elliptic-curve 0.13.8 in the voprf and opaque-ke
chain (`crypto-bigint-scope`).

The structured log SDK pins `5ad177d112367f8d9cdbe0d01764f33c17b49793`.
Compared with the previous log pin, central-crypto changes only its hpke
manifest requirement from 0.15.2 to 0.15.3. The crate tree is
`09c4427e0baa415cb689a9e5da58f80222d23d7d`. The locked all-feature reverse
tree for crypto-bigint 0.5.5 still runs through elliptic-curve 0.13.8
in the voprf and opaque-ke chain.

The game log SDK pin `b317ad69c7e69af10d767a33759b72c6d1a8e136` adds
only the two assistant tasks in central-api/src/assistant.rs over the artwork
pin below. The central-crypto tree is still
`247d20fd65e4bd0ee252b10e6ea5ab42bfd48e79`. The locked all-feature
reverse tree and the manifests are unchanged.

On 17.12.2026 the single-representation artwork transport pins Central at
`a7e98dbd84fe6f281da12f4376e16c6f5592c680`. Against the pin below the
changes are limited to artwork authorization, variants, the related
migrations, grants and tests. The crypto tree remains
`247d20fd65e4bd0ee252b10e6ea5ab42bfd48e79`. No Central manifest or
lockfile changed. The all-feature reverse tree still reaches
`crypto-bigint` 0.5.5 only through `elliptic-curve` 0.13.8.

On 13.12.2026 we checked the table-presentation branch's Central pin
`d8afa04951df3ff6f4b2e480f98cbf365c1a3d28` against `06a65f3f`. The diff
is confined to the assistant's loop policies, their tests and documentation.
Both revisions have the same `crates/central-crypto` Git tree
(`247d20fd65e4bd0ee252b10e6ea5ab42bfd48e79`), manifests and lockfile.
`cargo tree --locked --workspace --all-features -i crypto-bigint` shows
the same versions and reverse paths as the review below.

The waiting-room branch (12.12.2026) pins Central at
`06a65f3f8871bd29080fe78cf36f1afda733182e` for the optional
`room` assistant task. Against the 10.12 pin, the SDK diff comprises
the assistant API and transport tests. The crypto tree is unchanged.
Central instances without the task still support local starting positions.

Since 10.12.2026 (0.3.4-beta.o2) Baylee pins Central at
`8d67725ee0e51b64e4078c6f5de130c65224ca7d`. Against the pin below, the
three SDK crates changed only their licence (`MIT OR Apache-2.0`, with
`LICENSE-MIT` and `LICENSE-APACHE` beside each manifest) and not one line
of code (`git diff eff93a60 8d67725e -- crates/central-{api,client,crypto}`),
so the RUSTSEC-2026-0387 review stands; the `central-crypto` tree is now
`247d20fd65e4bd0ee252b10e6ea5ab42bfd48e79`. Central's source-available
crates name `LicenseRef-Baylee-Central-Source-Available-1.2` (`deny.toml`).

Since 09.12.2026 Baylee pins Central's `main` at
`eff93a60f68ebee0363be73c2787230d18105e25`: on top of the serde pin below,
the site's touch targets (#154), guides (#156), `resvg` 0.51 for profile
pictures (#157, which Baylee does not link) and the dependency upgrade of
9 December (#155, Central's `docs/dependency-proposal/upgrade-2026-12-09.md`:
`sha2` 0.11.3, `hpke` 0.15.2, `getrandom` 0.4.4, `rustls` 0.23.48). No
migration; `ops/grants.sql` is unchanged. The `central-crypto` Git tree is now
`a59d6f652acaebdff7faee0da71e4dc53bceb0f0`: its manifest's three pins move,
with Central's source fingerprint renewed on the owner's go; the OPAQUE
suite, its versions and the reverse graph down to `crypto-bigint` are
unchanged. `rustls` 0.23.48 deprecates the *ring* provider; Baylee keeps
*ring* for 0.3.4, and its four uses (the client table's socket TLS and its
security test, the process default of the seat and of its ranked runner)
say so in an `expect(deprecated)`. In Baylee's lock file the `central-*`
entries, `getrandom`, `hpke`, `r-efi`, `rustls` and `sha2` move.

The serde pin of 09.12.2026 moves Central to its `main` at
`7121dc2c114f3285ef1586a55b15fe80cb1cd09b`: pull requests 149 to 153 on top
of the MCP pin below, of which only #150 reaches what Baylee links
(`serde` 1.0.230 in place of the yanked 1.0.229; the others change the
website, its guides and the changelog). No migration comes with it;
`ops/grants.sql` is unchanged. The `central-crypto` Git tree is now
`bc1a7b8ebe10233b109eeb508a88d2536539a64c`: its manifest's optional `serde`
pin moves, with Central's source fingerprint renewed in the same pull
request; the OPAQUE suite, its versions and the reverse graph down to
`crypto-bigint` are unchanged. In Baylee's lock file the `central-*` entries
and `serde` move; Central protocol 3 and the game protocol are unchanged.

The MCP pin of 08.12.2026 moves Central to its `main` at
`7f4834c81420e4c2172de99401f1c480c816df43`: Central's MCP pull requests 144
to 146 (public reads and operator telemetry, the model runner's seat handoff,
consented account reads) and #148. Its `central-crypto` directory has the same
Git tree as the weekly dependency pin below. The shipping gate verifies the exact OPAQUE suite's reverse graph.

The dependency pin of 07.12.2026 moves Central to its `main` at
`707253e17355cd6d39d7d885eece588b9e285f42`: pull requests 139 to 142, the
`serde_json` 1.0.157 security update (RUSTSEC-2026-0649 and -0650) and the
weekly dependency upgrade of 7 December (#147, Central's
`docs/dependency-proposal/upgrade-2026-12-07.md`: `hyper` 1.13.1, `rustls`
0.23.47, Leptos 0.9.0-rc2). No migration comes with it; `ops/grants.sql` is
unchanged. The `central-crypto` Git tree is now
`308272a6b589a91725c3153295b507de7df5a81c`: its manifest's optional
`serde_json` pin moves to 1.0.157, with Central's source fingerprint renewed in
the same commit; the OPAQUE suite, its versions and the reverse graph down to
`crypto-bigint` are unchanged, and Central's `cargo xtask crypto-scope` passes
at this tree. In Baylee's lock file the `central-*` entries, `hyper`,
`rustls` and `serde_json` move; Central protocol 3 and the game protocol are
unchanged.

The administration pin of 04.12.2026 (0.3.3-beta.o1) moves Central to its
`main` at `f698b52ba51f0bc42b9a68d3547e2da4af6b41b1`: pull requests 132 to 138
on top of the ranked clock pin below (the strip's people and AIs online,
local model servers and Anthropic's Messages API for the assistant, PGO for
`central-service`, the start page, crawlers, and the administration area
without reloads). Migrations 000060, 000062 and 000063 come with it (the
assistant's local servers, its Anthropic kind and wider CHECK ranges);
`ops/grants.sql` is unchanged. The `central-crypto` Git tree is still
`777bf43ba1223ed4b783a65557a6cd96e010b037`, byte for byte the reviewed one,
so the OPAQUE suite, its versions and the reverse graph down to
`crypto-bigint` are unchanged; only the `central-*` entries of Baylee's lock
file moved, and Central protocol 3 and the game protocol are unchanged.

The ranked clock pin of 03.12.2026 moved Central to its `main` at
`8cbd58a1b073a761c180a55a56d015b7f37c605d`: pull requests 122 to 126 and 129
on top of the Advent completion pin below (Ko-fi tips, the privacy notice of
02.12.2026, the website strip, the assistant served by Central, five minutes a
ranked question and the host's `HostRequest::AiSeats`, which
`baylee-gateway/src/ranked/mod.rs` asks at launch). Migration 000059 (the
assistant's settings) and its grant come with it, the integration fixture's
copy of `ops/grants.sql` following. The `central-crypto` Git tree is now
`777bf43ba1223ed4b783a65557a6cd96e010b037`: pull request 125 adds
`sealed.rs` (XChaCha20-Poly1305 under an HKDF-SHA512 key derived from the
service's OPAQUE setup, for the assistant's provider key) with no manifest
change, so the OPAQUE suite, its versions and the reverse graph down to
`crypto-bigint` are unchanged, and Central's `cargo xtask crypto-scope` passes
at this tree. Only the `central-*` entries of Baylee's lock file moved; Central
protocol 3 and the game protocol are unchanged; the native shipping gate
checks the all-feature reverse dependency graph at this pin.

The Advent completion pin of 02.12.2026 moved Central to its `main` at
`13e192c78dce92376018affcfc5582494a0e9fe3`: pull request 121 alone on top of
the dependency run below, Central's `POST /v1/advent/complete`, where the
official gateway attests an Advent door its replay verified
(`baylee-gateway/src/routes/advent.rs`). It brings no migration, no grant, no
manifest or lock file change; the `central-crypto` Git tree and this review
stand, and only the `central-*` entries of Baylee's lock file moved.

The dependency run of 30.11.2026 moved Central to its `main` at
`96ed52115dc9bc857464058a1c18a9443d8dbaba`: pull requests 105 to 120 on top of
the AI players' pin below (season-finish awards, the ranked leaderboards on
the website, leagues by Elo alone, the AI players' carousel and seat budget,
the browser-to-client pairing handoff, the restored `sha2` 0.11.1 and the
weekly dependency update). Its migrations 000056 to 000058 and their grants
come with it, the integration fixture's copy of `ops/grants.sql` following.
Upstream yanked `sha2` 0.11.2, so Central went back to 0.11.1: the
`central-crypto` Git tree is now `12800587ce7e65d6c5c86e45a4ffeff490db0256`,
which differs from the AI players' pin (`fecfee3b…`) only in that manifest
line, and Central's source check pins the crate's earlier reviewed fingerprint
again (`82d4fdc9…`, Central's `docs/crypto-proposal/bigint-advisory.md`). The
OPAQUE suite, its `opaque-sha2` 0.10.9 and `rand` 0.8.8 and every production
source are unchanged. Baylee's lock file follows to `sha2` 0.11.1; Central
protocol 3 and game protocol 70 are unchanged; the native shipping gate checks
the all-feature reverse dependency graph at this pin.

The AI players' pin of 27.11.2026 moves Central to its `main` at
`d93c46daff0a0b13581be076b3f3a9e3dc88d81c`: pull request 98 (AI players in
Ranked), squashed on top of 104 (the privacy policy of 27.11.2026, Tower
Echoes), on top of the open-beta pin below. Its migration 000055 and grants
come with it, the integration fixture's copy of `ops/grants.sql` following. The
`central-crypto` Git tree is unchanged
(`fecfee3b4b4433a4bfd5a57ae9b1fb4154c141f8`), and so is Central's own lock
file, so this review stands; only the `central-*` entries of Baylee's lock
file moved.

The open-beta release of 27.11.2026 pinned Central to
`8d6ac023040b2e3c31189df4c3fa4903b2333056`: Central's pull requests 92 to 103
on top of the pin below, without 95 and 98 (minimum age 13, the `bgt_` token
prefix, feedback report tokens, erasure after a restore, Rust 1.100, the ranked
privacy texts and terms, ranked data in the account download, pruned queue
tickets and the friend-invite link). Its `central-crypto` Git tree is still
`fecfee3b4b4433a4bfd5a57ae9b1fb4154c141f8` and Central's lock file is
unchanged, so the advisory scope below holds as it is. Baylee's lock file
moves only the Central crates' source revision, and the gateway's copy of
Central's runtime grants follows its `ops/grants.sql` (report tokens).

The dependency upgrade of 25.11.2026 pinned Central to
`e96792ffd170a62fe038444fb7fe1a14a85f6e35` (Central's pull request 91 on top
of its test pull request 90). Against the ranked-seat pin below, the
`central-crypto` Git tree (now `fecfee3b4b4433a4bfd5a57ae9b1fb4154c141f8`)
differs in three files: two test-only additions (`src/context.rs`'s
`#[cfg(test)]` module and `src/jwt/tests.rs`) and one manifest line, `sha2`
0.11.1 → 0.11.2, the hash its vaults and chat use. The OPAQUE suite, its
`opaque-sha2` 0.10.9 and `rand` 0.8.8 and every production source are
unchanged, and Central's own source check pins the crate's new fingerprint
(Central's `docs/crypto-proposal/bigint-advisory.md`). Baylee's lock file
follows to `hyper` 1.13.0 and `sha2` 0.11.2; the native shipping gate checks
the all-feature reverse dependency graph at this pin.

## Central's protocol

Every native request to Central names the protocol it speaks in the
`Baylee-Central-Protocol` header (`central_api::PROTOCOL_HEADER`), and the
client, the gateway, the Tower service and the ranked runner all send
`central_api::PROTOCOL_VERSION`, so the pin decides it. Since the AI players' pin
Baylee speaks Central protocol **3**: it reads AI players' badges (the
`ai` and `opponent_ai` fields), a search says which AI opponents it accepts
(`SeatRequest::Join.ai`, `AiOpponents::None` until the search card asks),
and a board says whom it lists (`Request::Board.players`). Central serves 2
and 3 (`central_api::PROTOCOL_VERSIONS`) and leaves out of a caller of 2's
replies what 3 added, so a client of 2 is never seated against an AI
(baylee-central `docs/ai-players.md` §6). This is not the game protocol:
Central's relay names that one itself (`GAME_PROTOCOL` in central-http's
`ranked_socket/upstream.rs`, 70, the same as `baylee_protocol::PROTOCOL_VERSION`),
and a step of either needs the other repository in the same move.

The SDK that opens ranked seats with game protocol 70 pinned Central to
`10f565b3ac80c5a5ddd06ab8afa2e0a7f05a45e4`. From the Advent and division
cosmetics pin `fa3c1475cce4db0002af42ed93eefc00d8f9a332` it differs in the
relay's version constant, that constant's test and one sentence of Central's
operations manual. Both have the same complete `central-crypto` Git tree
(`651a67f5f17c9ed57caa2b63922cef9e01362a90`), crate manifest and
workspace lockfile as the reviewed replicated ranked revision below. The native
shipping gate checks the all-feature reverse dependency graph at this pin.

The replicated ranked SDK pins Central to
`41ea44171665507ab23eb81232132d77ee08ae21`. Compared with
`52f8bd30`, four files in `central-crypto` change. Gateway JWT validation
checks the new seat purpose, alias, generation and absence of identifying
fields. The existing token lifetime constant moves to the crate root and its
former module re-exports it. The crate manifest, OPAQUE suite and Ed25519
signing and verification routines are byte-identical across the two pins.
Baylee checks the exact Git revision and the all-feature reverse dependency
graph. Central's source check binds the whole reviewed crypto crate to SHA-256
`fa10ed2a3713c2f3625bce90f1cda9bbd037d2b714e9b9ba495d1f272e66449a`.
[Central's review at the pinned revision](https://github.com/AceVik/baylee-central/blob/41ea44171665507ab23eb81232132d77ee08ae21/docs/crypto-proposal/bigint-advisory.md#ranked-seat-credentials-and-scoped-proof-23-november-2026)

The ranked SDK revision `52f8bd3049b7bf804516d4e9dc6277b152834634`
adds an exact match identifier to ranked admission
and an optional source digest to legacy migration. Within `central-crypto`
the changes are confined to the JWT claims and their tests. We reviewed the
changes from the earlier November 22 pin and verified the same reverse
dependency paths to bigint. Central checks the reviewed source fingerprint
`f626b2a4fa0ede961db84fafe99112bfed8e943fb30b20b2d10ae1948cf70e17`.

[RUSTSEC-2026-0387](https://github.com/RustSec/advisory-db/blob/main/crates/crypto-bigint/RUSTSEC-2026-0387.md)
reports variable-time arithmetic in `crypto-bigint`, fixed in 0.7.6. The
current dependency chain contains 0.5.5 through `elliptic-curve` 0.13.8,
`voprf` 0.5.0 and `opaque-ke` 4.0.1. The elliptic-curve dependency requires
bigint 0.5, so changing the lockfile to 0.7.6 is not a compatible upgrade.

For `0.1.0-beta.9c`, the Central dependency migration was reviewed again:
`Suite` still fixes both the OPRF and TripleDH group to Ristretto255, using
the explicit SHA-512 0.10 compatibility type required by OPAQUE 4. The fixed
Argon2 KSF moves to 0.6 with unchanged salt, parameters and wiped work memory;
its output is compared against OPAQUE's previous Argon2 0.5 implementation.
The current SHA/HKDF/HMAC APIs used by vaults and chat do not add a bigint
consumer. Central pins the reviewed crypto source fingerprint to
`399770971518b98546ad6380b7579245b933489e12efd2cc1075b8b7fdb19946`.
Baylee's shipping guard still requires the exact Central Git revision and
the same OPAQUE/VOPRF/elliptic-curve/bigint versions and reverse graph. This
is a renewed scope review, not a claim that bigint 0.5 has been patched.

The Daily/Weekly SDK pin was reviewed again on 13 November 2026, from
`2f2bf720672cc6b26be3f93274fed7f0be5da4c8` to
`072312d4fa23fa8a9b9ab29c45a0cc505835d803`. The crypto source diff adds only
`proof.rs` and its module declaration: registration's owner-approved Argon2id
proof of work over public nonce/counter inputs. The crate manifest and OPAQUE
sources are unchanged; the production path uses existing Argon2 APIs and no
group or bigint operation. Relevant dependency versions, checksums and callers
are unchanged, although Central's full lockfile gained unrelated web/image crates.
Central's source fingerprint at the new pin is
`823835c3ae4a69df21a07a4c2975e57ee7c4bd51473d1fa28ea5437f9ffc1e10`.
An independent agent's read-only source review found no expansion of the exception.
The shipping guard still checks the exact Git pin and complete all-feature reverse
graph, including inactive optional consumers; no check or advisory is waived.

The Tower SDK pin was reviewed on 14 November 2026, from
`072312d4fa23fa8a9b9ab29c45a0cc505835d803` to
`88612dc0d31a9bb94a9d08d6460db72fbdce39bb`. The entire `central-crypto`
tree (manifest included), Central's lockfile and its bigint advisory scope
document are byte-for-byte unchanged between these commits. The fingerprint
above and the same Ristretto-only source argument therefore remain applicable.
The shipping guard advances only its exact Git identity; all package versions,
source checks and the all-feature reverse-consumer graph remain mandatory.

The separate Tower identity capability advances that pin to
`913a3bed81b6187b30529d4114cd8334d15e30ce` on 14 November 2026. The three
SDK manifests and the entire `central-crypto` tree are unchanged from the
previous pin. The added SDK operations delegate the existing opaque token
type to a distinct operator-configured Tower origin with online session
introspection. They add no cryptographic primitives or dependency features.
The same exact-source and reverse-consumer checks remain in force.

The Tower accomplishments SDK pin advances to
`4b14dcf05c770639deb49443e34d23e3536e8c74` on 15 November 2026. All three SDK
manifests, Central's root manifest and lockfile, and the entire
`central-crypto` tree remain byte-for-byte unchanged from
`913a3bed81b6187b30529d4114cd8334d15e30ce`; the diff adds only `tower_awards`
JSON wire types in `central-api` and HTTP transport methods in
`central-client`. The same exact-source and reverse-consumer checks remain in
force.

The contact status pin advances to
`7c2a801c862e836cad0a292344bb62d5d5add301` on 19 November 2026, and this one
is not byte-for-byte: it was read again. Each of the three SDK manifests
changes one line, the `zeroize` pin from 1.9.1 to 1.9.2, and that line is the
whole diff of the `central-crypto` tree; no source file, feature or other
dependency of the crate changed, and Central renewed its source fingerprint
for it to `90a16779381ae9646d5c460fd42db79c060e91b3fd40738f58a9359990aa865c`.
`central-api` gains the status's own types (`presence.rs`), the funding and
released-export wire types and further JSON wire types; `central-client`
gains the three status requests (`presence.rs`). None of it is cryptography
and none adds a dependency. Central's lockfile did change, for its dependency
upgrade of 18 November 2026, but `crypto-bigint` 0.5.5, `elliptic-curve`
0.13.8, `voprf` 0.5.0 and `opaque-ke` 4.0.1 stand in it as before, and its
own advisory document says who reaches them. In Baylee's lockfile the pin
moves `zeroize` to 1.9.2 and `ureq` to 3.5.2 and adds `central-funding` with
`roxmltree` under `central-identity`, gives `central-http` the `sha1` 0.11.0
and `base64` 0.22.1 already in the lock (the push socket's handshake) and
lets `central-migration` depend on `sea-orm` instead of `sea-orm-migration`;
these are crates the gateway and the local provisioning build and the client
does not. No edge to the affected arithmetic is added. The same exact-source
and reverse-consumer checks remain in force.

The shared-table pin advances to
`5e14290b74afdebb7dc704cf37ded110044cc50a` on 19 November 2026 (Central #76: a friend's
table through presence, `docs/client.md` §"The contact status"). The three
SDK manifests, Central's root manifest and lockfile, its `ops/grants.sql` and
the entire `central-crypto` tree are byte-for-byte unchanged from
`7c2a801c862e836cad0a292344bb62d5d5add301`. `central-api` gains the shared
table (`presence::Table` with its bounds, `table_frame`) and
`ReportPresence`'s optional `table`; `central-client` gives
`report_presence` the table as a fourth argument and adds `read_table`. None
of it is cryptography and none adds a dependency; in Baylee's lockfile only
the Central Git sources move (the eight pinned crates and `central-funding`,
`central-mail` and `central-picture` under them), and no registry package.
The same exact-source and reverse-consumer checks remain in force.

The profile-pictures pin advances to
`7e6c6a65a3aefa3d37645a0e31fc92058b29259e` on 19 November 2026 (native
`SocialRequest::Pictures` keys, M6, and the SVT-AV1 animated-picture encoder
fallback). The three SDK manifests, Central's root manifest and lockfile, its
`ops/grants.sql`, `central-api` and the entire `central-crypto` tree are
byte-for-byte unchanged from `5e14290b74afdebb7dc704cf37ded110044cc50a`.
`central-identity` permits `SocialRequest::Pictures` on the native listener
while still refusing picture reports, `central-picture-codec` falls back to
`libsvtav1` for opaque animations where ffmpeg lacks `libaom-av1`, and
`central-client` updates its picture doc comments. None of it is cryptography
and none adds a dependency; in Baylee's lockfile only the Central Git sources
move (the eight pinned crates and `central-funding`, `central-mail` and
`central-picture` under them), and no registry package. The same exact-source
and reverse-consumer checks remain in force.

The 22 November 2026 pin `92832704d56f6c915c669305c9fbfa2ccde598aa`
updates `url` to 2.5.9 for RUSTSEC-2026-0592 and `form_urlencoded` to 1.2.3.
Central updates its lockfile, the manifests of `central-api`,
`central-postgres` and `central-funding`, the approved dependency versions
and the generated browser WASM and its checksum. The reviewed `central-crypto`
tree is identical to the 19 November revision. The shipped-features check
verifies its exact Git source and the Ristretto dependency graph.

The former Central revision
`0a941953f8c0d5573e82e0979e7faf1fb9e40299` contains the `central-crypto`
source tree reviewed independently by two models on 24.10.2026, with two
additions. The 31.10.2026 pin (Central #54, and #52's version) adds the
pairing of the website with this client: `central-crypto::pairing` seals the
master key with RFC 9180 HPKE (hpke 0.15.1 over x25519-dalek 3.0.0 and
curve25519-dalek 5.0.0, which Baylee's graph already held; the owner's
approval of 30.10.2026), and `vault::derived` derives the key check and a
local vault's key with HKDF-SHA-512. Neither touches the OPAQUE suite, and
none of those crates depends on `elliptic-curve` or `crypto-bigint`; a second
model reviewed the pairing, and Central's guard pins the fingerprint again.
The 30.10.2026 pin added the legacy store's sign-in, whose
`central-crypto::legacy` (behind `server`, which the client does not enable)
derives the official gateway's Argon2id with argon2 0.5.3, the version
opaque-ke already uses, and touches no suite, group, OPRF or key-exchange
type. An independent agent reviewed that change for this scope without a
finding. The same day argon2's `zeroize` feature came on (owner's approval),
named by `central-crypto` directly: argon2 wipes its own blocks for that
check and the OPAQUE stretch alike, and the lockfile gains only the edges
`argon2 → zeroize` and `central-crypto → argon2`. Central's own guard pins
the crate's new fingerprint (baylee-central
`docs/crypto-proposal/bigint-advisory.md`). The 28.10.2026 pin had added the
memorial website and that fail-closed source/graph guard for Central's
matching advisory exception. The 30.10.2026 pins also bring gateway tokens,
the account area and the administration (Central #48, #49), the website's
follow-ups (#50) and the official gateway's move to gateway.baylee.app with
sign-in by token before approval (#51), over password change, roles, reset,
deletion and export (#42 to #47); `git diff 3ae5035 0f8005d --
crates/central-crypto` is empty, so the crypto crate changes only by the
two additions above. Argon High
reviewed the reached Ristretto/hash-expansion sources again without a
confirmed finding. Its private, fixed `central-crypto::opaque::Suite`
selects Ristretto255 for OPRF and Triple-DH, with SHA-512. Both upstream
Ristretto implementations use `curve25519-dalek` points and scalars for the
secret arithmetic, including reduction and inversion. The reached
`elliptic-curve::hash2curve::ExpandMsgXmd` helper and its domain handling use
hashes, byte arrays, XOR and public lengths; they perform no bigint arithmetic.
Its `U256` is a typenum length, not `crypto_bigint::U256`. The affected
arithmetic is therefore unreachable through this reviewed fixed suite; this
is not a general safety claim for bigint 0.5.5.

The crypto source at `24bf90dae9ae0175c6bcd4701bdebd87dd3e19d1` was re-reviewed
by the implementing agent on 2026-11-02; this is not an independent audit. The
fixed suite and all OPAQUE operations are unchanged. Its only OPAQUE source changes
make the existing Argon2 work-buffer guard crate-visible for legacy verification.
The added HPKE pairing uses X25519/HKDF/ChaCha, and chat uses Ed25519/X25519 and
XChaCha20-Poly1305. Neither added path calls the affected arithmetic. The actual
all-feature graph retains exactly the reverse edges below. Central's own
`cargo xtask crypto-scope` additionally pins the complete crypto source fingerprint
`399770971518b98546ad6380b7579245b933489e12efd2cc1075b8b7fdb19946`
and exact curve/signature features; its review is in
`docs/crypto-proposal/bigint-advisory.md` at that immutable revision. The native
guard now pins the merged Central main revision
`df00faf8d9f434cfa2bf030b99e11edd04b08e25` (Central PR #61), which includes
the finished PWA used by the deployment hook, migration/logout fixes and the
reviewed beta.9c dependency migration described above. The previous PWA-inclusive
pin `2b54a3944150a1aecbc20b94854966d787d31cd5` had identical crypto sources
and dependencies to `f66568b985656eb1677c33c6f6515e107b126c93`; beta.9c
requires the renewed source review and fingerprint. No scanner ignore or
allowed reverse edge was broadened.

Baylee's session tokens (§"Sessions") pin Central's working branch
`c42/session-tokens` at `2f2bf720672cc6b26be3f93274fed7f0be5da4c8`, until it is
merged and the pin moves to Central's `main`. That revision adds
`central_crypto::jwt` behind a feature of its own, Ed25519 by the
`ed25519-dalek` the crate already used, and pins the source fingerprint again in
Central's guard, to
`aea8b222bd01ea3e0faa2682007a2050ef89c34613e07b45b582d1462c7f4904`. No OPAQUE, OPRF
or key-exchange code changed.

`deny.toml` and the audit job exclude this advisory only under that reviewed
scope. The required `shipped-features` job and local feature gate run
`crypto-bigint-scope`: Cargo metadata resolves all features, including inactive
optional consumers, without compiling them. It must name the exact registry versions
above and the exact Central source revision. Reverse dependencies must remain
`crypto-bigint ← elliptic-curve ← opaque-ke/voprf ← central-crypto`, with no
additional consumers. Changed sources, versions or consumers fail the gate
and require re-review or removal of the exception. The guard checks the
resolved dependency graph without building the client or changing crypto.

Sources reviewed: Central's pinned `crates/central-crypto/src/opaque.rs`;
`opaque-ke`'s `key_exchange/group/ristretto255.rs`; `voprf`'s
`group/ristretto.rs`; and `elliptic-curve`'s hash-to-field message-expansion
and domain implementations. The lasting upgrade path is a compatible
upstream SDK migration to a fixed bigint dependency, with protocol and
stored-credential compatibility checked before changing the suite.

## Legacy migration

*Baylee Central took the old accounts' sign-in and their move over from the
official gateway at the cutover (owner's decision of 30.10.2026, §"Cutover").*
The official gateway has no password route since: Central signs in every
account from before it that has not moved yet, from its legacy store, and
moves it. At the cutover the operator copied every such account into that
store: its id here, its username, display name and tag, its Argon2id salt and
output, the version of this gateway's terms it accepted, a forced password
change and a ban in force, and its source snapshot. Nothing else: no address,
no session, no chat key (baylee-central `docs/native-login.md` §"Legacy
login"). The store lasts until the owner's deadline, the end of 30.06.2027 in
Europe/Berlin; then Central deletes what is left of it, and an account that
has not moved by then has no way to Central from its old password.

Only an explicit Central discovery response (`Legacy`) permits the legacy
sign-in, and the password goes to Central alone: `LegacyLogin` with the name
and the password, over the verified-TLS transport of every Central request
(in development, to the explicit loopback Central the client was given). It
is sent exactly once. Network failures, wrong passwords and refusals never
permit another destination, and no client sends a password to a gateway.
Central checks the password against the stored hash, a ban and a forced
change, and reserves the account's immutable Central identity under its name
and tag; the answer carries the enrollment ticket and the stored snapshot.
Enrollment and the OPAQUE sign-in that follows derive from the password on the
device, and it is dropped when the sign-in returns: it only ever unwraps the
master key.

The snapshot contains preferences, owned decks and deck version history. The
client encrypts and enrolls it, logs in through OPAQUE, downloads/decrypts it
and validates the schema before confirming restore. `LegacyLink`, with the
source digest the restored document holds, then closes the move at Central
and deletes the account's row from the legacy store; a digest that is not the
stored one fetches the stored snapshot again (`LegacyExport`) and restores it
first. Interrupted enrollment resumes at the next sign-in; already-committed
enrollment cannot be overwritten by another legacy sign-in, and a closed move
is never reopened. Once Central confirms the move closed, future sign-ins have
nothing to resume.

Export and link wait for Central's terms in force, as the gateway tickets
before them did. A sign-in that finds them unaccepted therefore succeeds with
the move held, and holds no password for it; the client shows those terms,
and their acceptance finishes the move before any gateway admission
(`docs/protocol.md` §"Terms of use (WG-1)"). A move that fails then ends the
Central sign-in, as at sign-in; the next one resumes it.

The gateway keeps the account: its id, game data, replays, statistics and
friends. Central names the legacy account to the official gateway's bridge,
with an admission, only once its move is closed; the first such admission
fixes the link (`central_account_link`), makes the account Central-only and
ends its old sessions in one transaction (`baylee_db::central::adopt`), and
lobby and chat sockets are asked to reconnect. A link is immutable, and a
Central identity is linked to one account; the same admission again changes
nothing. An oversized staged move includes Central's signed digest of the
verified original. The official gateway compares that digest to the complete
source it holds under its mutation barrier before fixing a new link. The
gateway holds no password hash: the column is gone (§"Cutover"),
and the migrations do not step back past its drop while an account that is
neither a guest nor Central's is left, since the older schema holds such an
account to a password it no longer has.
This cannot erase old backups, which still need the operator's documented
retention policy. Original gameplay data and identifiers remain at the
gateway; this integration does not relocate replay blobs or uploaded images.
Native chat keys and complete retained private history are backed up in the
client-encrypted Central account archive and restored without the source
device. The sole active account session resumes the account-derived personal chat
identity. The official gateway's two addresses share an archive. Other
gateways remain separate. Sign-in drops the password without scanning local
vaults. Chat restores only the authenticated account archive and its encrypted
local cache (see [password vault](password-vault.md)).
Synchronization is asynchronous; delivery acknowledgements wait for a
confirmed backup, so a new installation can replay outstanding messages. See
[encrypted chat synchronization](central-chat-sync.md) for the manifest
protocol, recovery checks and remaining limits.

The first snapshot format permits 192 KiB and 2,048 source rows. A complete
operator-staged legacy deck export above 192 KiB and up to 8 MiB uses a small
enrollment manifest. After native sign-in, restore and terms acceptance the
client reads consecutive 64 KiB pages, verifies their original digest against
the manifest, and transfers the full authored history to the encrypted
operational library. Central verifies the published object inventory and root
revision before closing the move. A changed gateway source causes the
admission to fail before the link is written. Previously linked accounts
import their retained gateway decks through their existing authenticated
account. The historical export procedure and credential availability limits
are described below.

### Cutover

The cutover is done. The owner decided it on 30.10.2026: in one maintenance
window the official gateway's password accounts were copied into Central's
legacy store, and the gateway's password routes, its mailer and every
password session ended with that release (`docs/protocol.md` §"Accounts are
Baylee Central's (the cutover)"). On 19.11.2026 the rest left the gateway:
the export tool (`baylee-gateway legacy export`) and the column
`account.password_hash`, which migration
`m20261119_000032_drop_account_password` drops. The procedure and the export
document are kept as history in `docs/history/legacy-cutover-2026-11-19.md`.

What is left, until the end of 30.06.2027 (Europe/Berlin):

- Central signs in every account from before it that has not moved yet,
  from its legacy store, and moves it (§"Legacy migration"). The only copy
  of such an account's password hash is in that store.
- The gateway keeps the account's row and game data, takes no password and
  holds none, and links the account to its Central identity at its first
  admission. An account an admin had reset before the cutover
  (`must_change_password`) or banned is refused at admission as before.

A gateway cannot export password accounts any more. One whose password
accounts never went to Central's store must run the export from a build up to
commit `5658da1f0` before it takes a build with migration 32, which destroys
the hashes; the history note says how.

## Settings and synchronization

The restored preference document replaces device defaults only after validation.
It is then written encrypted to Central, with compare-and-swap revisions and a
three-way merge for independent preference edits. Conflicting edits to the same
value are refused. Failed preference writes retain a separate
`preferences-unsynced.json` recovery copy in the settings directory. Gateway
session attachment does not reload the old gateway's preferences over Central's
copy. Guest tokens, monitor placement and other device-only configuration are
excluded from the central document.
The merge base tracks values submitted by the open settings form separately
from the latest remote document, so a later unrelated edit cannot revert an
earlier remote merge.

Central credentials and master keys live on a bounded serial worker. Account
sign-out drops the handles and asks the worker to revoke its central session.
The user may also leave a gateway while retaining central sign-in: Switch
gateway, in the header or in Settings, ends the gateway's session as signing
out does (`clicks::end_the_session`, the one way out of a session), a guest
being asked first because that is its end, and returns to the account's list.
There is one active Central session per account. A successful replacement login
atomically revokes the previous Central session, and Central tells the gateway
that held it; a failed login does not sign out the current device. How a gateway
checks a session, and how an end reaches it, is §"Sessions". A seat capability is
bound to the session that minted it and cannot inherit the new device's
authorization when that device reclaims the seat.

Registered gateways use distinct redemption and heartbeat credentials. Operator
approval of the claimed origin is a separate database privilege; an ordinary
service or gateway owner cannot approve itself. The gateway publishes its
compiled version and configured website every 30 seconds. Directory metadata
is display data and never a destination for passwords. Foreign Central users
receive a gateway-local projection identified only by their immutable Central
UUID. A matching local username/e-mail never links accounts. At each sign-in
the projection takes the display name and tag the account has at Central
(`GatewayProfile`), so a player is the same `name#tag` here as on the website;
a name this gateway's rule refuses, or a tag another local account holds, keeps
the local value. New gameplay
projections follow `BAYLEE_REGISTRATION`; existing users and explicitly named
gateway admins remain subject to local bans and forced-reset policy.

Gateway admin SSO exchanges a purpose-bound Admin ticket at
`/auth/central/admin` for a separate local bearer. That bearer works on the
loopback admin listener, whose browser/header restrictions still apply, and on
the smaller set of `/manage/…` routes the game client asks
(`docs/protocol.md` §"Administration from the client"). On the official gateway
Central's own administrators get such a token, and it opens `/manage/…` only:
the official gateway's console takes none. Every admin request checks both the active Central session and current gateway
admin membership. Removing a member invalidates existing admin bearers. The
audit actor is the Central UUID, not an asserted header. The operator bootstrap
token remains a separate administrative route; neither mode receives a Central
account session token. The gateway-owning account must also be explicitly listed
as an admin if it needs SSO administration.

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

### Deploying this

Central, gateways and clients change together; old ones are not supported (owner,
06.11.2026, while nobody uses baylee.app yet). `PROTOCOL_VERSION` moved to 38.

1. **The client release.** Publish it first, so the updater finds it. Installed clients
   go on working until step 2. A client already updated cannot sign in until step 2: the
   old Central does not know its request. Keep this gap short.
2. **Central and the gateway, together.** The deploy hook builds the Central revision
   the gateway links, so one deploy does both (baylee-central `docs/operations.md`
   §"Deploying with the gateway"). **`token_keys` must be in `central.json` first:** the
   hook refuses the deploy without it, before it stops anything (baylee-central
   `docs/operations.md` §"The session tokens release"). Set `official_address` there as
   well: nothing enforces it, but without it Central reaches the official gateway by its
   public name, or not at all where that does not lead back to the machine, and
   revocations then arrive by catch-up, within seconds rather than at once. The
   migration ends every native session, so every client signs in again.
3. **Clients update themselves.** The updater goes to GitHub Releases and needs no
   sign-in, and it installs on exit.

**A client from before this release** cannot be made to show "Update required": no
answer from a server changes its fixed text. Central answers it `426` at its first
request, and it shows its own failed sign-in sentence ("Sign-in or restore failed…").
Its updater is unaffected, so the launch that finds the update still runs the old client
and the next is fixed. A client started between steps 1 and 2 never sees this. From this
release on, a client too old says so in its own words (`docs/protocol.md` §"Refusals").

## Signing in from the website

*The owner, 10.11.2026: the website's pairing page is built now, and the
client learns the pairing link at the same time.* The contract is
`docs/proposals/deep-links.md` §"Protocol specification"; Central's half is
baylee-central `docs/web-accounts.md` §"Pairing" and `docs/crypto-protocol.md`
§"Pairing", its SDK `central-client::pairing` at the pinned revision; the
client's link and panel are `docs/client.md` §"Signing in from the website".

**The key check, after every password sign-in.** `Account::login` calls the
SDK's `ensure_key_check` right after the OPAQUE sign-in and before the
restore: `KeyCheckStatus`, and `SetKeyCheck` with the check derived from the
master key when Central has none. Central takes it only within two minutes
of a password proof and never over one that is set, so a stolen session
cannot plant its own. An account needs it before the website can approve a
pairing; a new account gains it at the sign-in after its registration. A
Central that cannot store it then costs the sign-in nothing: the next one
tries again.

**The client's half** (`crates/baylee-account/src/account/pairing.rs`):

- `Account::claim_pairing(endpoint, handle, secret)` claims the pairing a
  link names, at the Central the client is built for (never one a link
  names), with the SDK's key pair, verifier and claim MAC. It is sent once:
  a second claim of one link is another client's to Central, `Conflict`.
- `PairingClaim::comparison_code` is the page's `XXX-XXX`;
  `PairingClaim::approved` asks `PairPoll`; `PairingClaim::redeem` sends the
  verifier once and opens the seal under the link's secret (the SDK ends a
  session whose seal does not open).
- `PairedSession::who` names the account for the client's question;
  `accept` restores it exactly as after a password sign-in (the same
  `Account::restore`: document read and checked, restore confirmed,
  Central's terms, a waiting move); `decline`, and dropping it, sign the
  session out.
- `PairedSession::profile_handle` is the header's `Name#tag` from the
  redeem's answer. `Account::profile_handle` reads it from Central's export,
  which wants a password proof of the last 30 minutes; a paired session's
  proof is the website's sign-in, which may be hours old.

Paired and password sessions restore the same account chat identity
without opening standalone password vaults. The session's 12 hours count
from the website's password proof, never from the pairing.

**Tested** in `baylee-gateway`'s `e2e_central::pairing` (`cargo dev central
integration`, a real Central and PostgreSQL, the page's half through the
identity service's browser entry): the key check stored by `Account::login`,
the page's link read by `deeplink::read`, the claim, a second claim refused,
the page's MAC check and the one code, the approval, the redeem replacing
the password's session, the restored document, an admission at the bridged
gateway, a pairing the page cancels, a no that leaves no native session, and
a redeemed link that claims nothing. The worker's endings and the lobby are
unit tests (`lobby::central::pairing::tests`, `lobby::links`).

## Signing in from a browser

*The owner, 19.12.2026; the design and its threats are
`docs/proposals/browser-sign-in.md`, whose interface section is the contract
with Central.* The browser client is a page on its gateway's own origin. Central's
native API refuses browsers by design, and a password belongs on baylee.app, so
the page never speaks to Central:

1. The page goes to `https://baylee.app/authorize` with a challenge and a state
   (`baylee_client_core::webpage`, `lobby::websign`).
2. The player signs in and agrees there, and comes back with a code in the
   fragment.
3. `web/boot.js` trades code and verifier at `POST /auth/browser/login`. The
   gateway redeems them at Central under its own credential and gets an
   ordinary gateway token, which goes through the sign-in every Central account
   goes through (`central::routes::admitted`).
4. The page gets a cookie, and from `POST /auth/browser/resume` a bearer as any
   Central session has (§"Sessions"). `resume` replaces the cookie each time.

**In the gateway** (`central/webplay.rs`). The three routes are the only ones
that read a cookie, and each first holds the request to the gateway's own page:
one `Origin`, one of the link's own, `Sec-Fetch-Site: same-origin`, and a JSON
body. `resume` asks Central for a later token when the last is a minute old or
the gateway does not hold the session, as after a restart; a session that Central
says is over ends with its cookie, and while Central cannot answer one held here
goes on to the end of its token.

**The cookie's secret is good once.** The one before it is taken as well, as
often as it comes, since answers get lost. A holder of an older one (a copy, or a
browser that crashed and lost its last minute) signs in again, and the session
goes on for the other. That one may be the copy and the player the one outside,
whose cookie is gone and who can sign nobody out any more. So the answer says
which case it is (`continued_elsewhere`), and the page tells its player at once,
at a table too: the sign-in went on somewhere else, and signing in again, or the
account page on baylee.app, ends it. An account has one browser session at a
gateway, and Central revokes the one a new sign-in replaces. Signing out with a
cookie asks for its id alone, so it ends a session that a copy carried on.

Two who bring the same secret within ten seconds are one browser (a page that
was left while it asked, and the next one), whose answers may arrive in either
order: both carry the same next secret, made from the last one and a key the
gateway draws when it starts (`browser_sessions::turn`). That holds until
somebody uses the bearer the first answer brought (`sessions::Book::heard`),
which the page does as soon as it has it (`websign::use_at_once`). A copy that
follows right behind the player gets another secret, and one of the two is out
at the next turn.

**A stranger's codes** (`central/webplay/door.rs`, after the two reviews of
20.12.2026). Only Central can tell a code from 64 made-up digits, and it answers a
gateway sixteen such questions a second. So:

- A question travels on one of four places of its own, is asked once, and holds
  nothing while anybody waits. The sixteen places above are never taken.
- The gateway asks at most twelve in a second. Eight are for whoever comes. Four
  are kept for callers in good standing: no more than one code that Central did
  not know in ten minutes, and no more than eight calls in the last minute (for an
  IPv6 `/48`, fifteen and sixty-four).
- **Nobody is shut out.** An address is a household, a school or a carrier's whole
  city. A bad code costs its precedence, and that counts only while a second is
  full; "full" itself is held against nobody. With `BAYLEE_TRUSTED_PROXIES` unset
  behind a proxy nobody has an address, and all share the twelve alike.
- Who comes at a full moment is told `429`. The code was not used, and
  `web/boot.js` brings it again for half a minute.
- While Central does not offer this, no code is carried to it at all (`503`).

Who gets a place in a full second is drawn by lot. First come, first served gave
every place to one machine that came ten times a second, and the players behind
its address none.

Measured with `a_crowd_at_the_door` (ignored, `e2e_browser_sign_in`), twenty
players each time. Before the reviews 384 addresses with one code a second each
left no player a sign-in and a missed revocation unfetched after 45 seconds. Now
all twenty come in beside 24, 192 or 384 such addresses, and beside a neighbour
behind their own address with ten codes a second; with sixty a second it is
eighteen. The revocation takes under a tenth of a second in every case. What
remains is a crowd that fills the eight while one of it sits behind the player's
own address, or one that brings new networks faster than they lose their standing:
it stops browser sign-ins there while it lasts, and nothing else.

**Offered only where it works.** The gateway asks Central whether it serves this
by ending a session nobody has (`web_play_end`), five minutes apart, up to an hour
while nothing answers, in a task of its own that no sign-in waits for.
`web_sign_in` in `GET /auth/config` is the answer. A Central without these
requests, with its switch off, or that has not approved the gateway refuses, and
the page then leads to the desktop client.

**Signing out** is said to be done when the gateway says so. Without its answer
the cookie stands, so the page says that this browser is still signed in and how
to try again.

Tested in `e2e_browser_sign_in` against a stub Central, and the page's half by
`cargo tools web smoke`, the codes it must drop included: one no tab asked for,
one with another state, one that comes after ten minutes.

## Baylee's own page

`https://play.baylee.app` is the browser client with an account: the files of the
signed release, served by a site block that serves nothing else
(`scripts/server/play-app.caddy`). How the account runs there is said above
(§"The account's worker in a page"), how the player gets in stands in
`central:docs/page-sign-in.md`. This section says what the page protects,
against whom, and what it does not.

**What is kept from whom**

- **The master key, the session and a sign-in's secret** stay in the worker's memory
  and in its sealed record. The game has no question whose answer holds one of them,
  its module does not link the code that could, and the worker takes nothing from the
  game but those questions. A fault in the game (a card's text, a picture, a file or a
  message a stranger sent, read wrongly) can therefore put every question the player's
  own client puts, for as long as the page is open, and no more. It cannot carry the
  account away.
- **Keys the game does get:** the chat identity and its archive's keys, the sealing
  keys of deck drafts and of the local journals. Both are derived or random keys of
  their own, and the master key does not follow from them. Moving them into the worker
  comes later; until then a fault in the game may read chat.
- **The sealed record is no protection against this origin's own code.** The browser
  never hands out the Web Crypto key, but whatever runs at `https://play.baylee.app`
  may use it, and so may a program that reads the browser's profile on the player's
  machine while the session lives. Afterwards the record opens for nobody, because
  Central has deleted its half. The owner decided on 29.12.2026 that this is worth
  the reload.
- **On disk in a page:** the sealed record; deck drafts and journals, sealed; settings
  and guest decks, as they always were. The chat's archive is held in memory only and
  is fetched from Central again. Private artwork of other players is never written.

| Threat | Answer |
| --- | --- |
| Script of somebody else in this origin | `script-src 'self' 'wasm-unsafe-eval'`, no inline script, `default-src 'none'`, `nosniff`, and no string becomes a script (`require-trusted-types-for`; the two exceptions are the workers' own addresses). Nothing uploaded and nothing a gateway or Central answers is served at this origin. The page builds no HTML from anything it is sent: names, chat and card texts are drawn on the canvas, and the page's own notices are set as text. |
| **Whoever controls the static files of `play.baylee.app`** (our server, its deploy, the release's signing key) | **Gets the account of everybody who plays there meanwhile, the master key included.** Nothing in the page can stop it: the page is what they send. The digests in `index.html` tie the page's code to that one file, which catches a broken or mixed upload and not an attacker, who changes `index.html` as well. What stands against it lies outside the page: the files come from the signed release only, nothing else is served at this origin, and few may deploy it. An installed client is checked against the release's key and stays the safer place for an account. |
| Script that runs here all the same | It can get the master key of whoever plays there, and with it every deck, chat and setting of that account, also those of later: the key stays the same until the account gets a new vault. Neither the worker nor the seal nor the session's end stands against that, since such code can do all the page can do, and ask what the page asks. The policy does not bound it either: it names where a script may connect to, not where it may send the browser, and Central and every approved gateway are places somebody else can read from. It is there against mistakes, not against such code. A password is not among what it learns, because none is ever typed here. |
| A page on another origin | It cannot frame the page (`frame-ancestors 'none'`), hold on to its window (`Cross-Origin-Opener-Policy: same-origin`) or read its files (`Cross-Origin-Resource-Policy: same-origin`), and this page takes in nothing that does not allow it (`Cross-Origin-Embedder-Policy: require-corp`); storage and worker belong to this origin. It may open the page with something behind the `#`: see the next two rows. |
| A forged way back from the website: a player is to be signed in as somebody else | The start script takes the fragment out before anything else runs. The worker takes a code only with the `state` it stored itself, once, within ten minutes, and Central gives the session only for the verifier that never left the worker. A code that came with another `state` is spent at once, so that it is no use to anybody, and the player reads that the sign-in was not theirs. Whoever was signed in stays signed in. |
| The question on the website put by somebody else's link | The consent page asks only after a navigation from this page's origin. That one link names it (`referrerpolicy="origin"`); every link the game opens for a player goes out with `noopener,noreferrer`, so a link in a chat never carries it. |
| A link that opens the page (`#baylee://…`) | Read as strictly as on the desktop (`deeplink::read`), and it never acts by itself: an invite, a gateway and a challenge are each shown first. A pairing link does nothing here. The link stays in the tab's `sessionStorage` until it was followed, because the sign-in may come between. |
| A redirect of Central or a gateway | The transport follows none on the desktop. A browser tells only afterwards that it did; the answer is then thrown away, and the policy has already kept the request within the listed addresses. |
| Two tabs, two devices | One tab holds the table and the account (`navigator.locks`). A desktop client and a page may both be signed in; whoever queues for Ranked first holds the seat. |
| A stolen session of the page | It is good for the closed list of questions Central has for a page, for 30 minutes from its last renewal and 12 hours in all. Administration, linking old accounts and changing the password are not on that list, and the player ends it from the account page. |
| A page left open | Its session ends half an hour after the last renewal, and what was kept of it with it. |

**The gateways answer any page.** Every public route of a gateway sends
`Access-Control-Allow-Origin: *`, and has for long: a gateway's own page and a
development page need it. It stays so in 0.5.5, and this is what follows:

- Any page a player visits can talk to any gateway that browser can reach, one on the
  visitor's own network included, exactly as any program on that machine could. It
  gets what a stranger gets: the gateway's public answers and, where guests are let
  in, a guest's seat. Limits count by address, so such a page uses up its visitor's.
- A page may send a bearer, a JSON body and the word that it knows a playmat's border
  (`authorization`, `content-type`, `baylee-mat-framing`), and no other header. The
  last one gives no right. A gateway from before 0.5.5 does not allow it, so the
  browser refuses the question, and the worker asks that gateway again without it.
- It gets nothing of the visitor. These routes know a bearer and nothing else: they
  never send `Access-Control-Allow-Credentials` and never read a cookie, so a browser
  adds nothing by itself. The three routes that do know a cookie (a sign-in on an
  operator's page) answer their own origin alone
  (`crates/baylee-gateway/tests/e2e_cors.rs`).
- No bearer, ticket or key of ours ever reaches a foreign page: they are in this
  page's memory and its worker's, and are sent in a header or in a socket's first
  message, never in an address.
- The console and administration refuse every request a browser marks as a page's.

**The Tower answers one page.** Its socket for a page takes this page's `Origin` and
nobody else's, and only with a ticket Central gave the page's session, good once. The
service exchanges the ticket for a token of its own and does not show it to the page.
That hides nothing from whoever gets hold of a ticket: they can exchange it with Central
themselves, before the page does, and have a bearer for the Tower for five minutes. It
opens the Tower and nothing else. Another page that asks gets no socket at all.

**What the server needs**, in this order (each step is described where it is named):

1. Central with `page` in its configuration (`central:docs/operations.md`). Its listener
   for the page is 127.0.0.1:28797 on a server; 28796 is the Tower's
   (`scripts/server/tower.caddy`).
2. The gateways the page may reach, from Central's registry, written by
   `cargo tools web gateways` to `/etc/caddy/baylee-page-gateways`.
3. The site block `scripts/server/play-app.caddy`, copied unchanged. Its files are those
   of `play.caddy`, from the signed release.
4. `cargo tools web site --gateways FILE`, which holds the page as it is served to the
   block in this checkout.

From then on the deployer does both by itself. A deploy hook writes the line anew
(`docs/deploy-hooks.md` §"The gateways Baylee's own page may reach"). And where
`/etc/caddy/sites/play-app.caddy` is installed, the deploy timer asks for the page over
HTTP/2, in its first run after a deploy and then once an hour, and holds it to the block
of the deployed release and to the line in the file. A page without its policy, or with
another one, stands in the deploy's log and fails that run of `baylee-deploy.service`,
again each hour until it is mended. No game and no deploy waits for it. `cargo tools web
site` asks at once.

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

## Development and rollout

A `dev-control` native build accepts `BAYLEE_CENTRAL_DEV_ENDPOINT`, restricted to
an explicit numeric-loopback HTTP origin. Invalid values fail closed. A legacy
sign-in there goes to that same development Central, when it has a legacy
store. Use synthetic accounts.
Without the explicit development override the compiled destination is live.
Browser authentication is still the existing separate flow; these SDK changes
target Windows, Linux and macOS.

The gateway bridge is opt-in through `BAYLEE_CENTRAL_CONFIG_FILE`. Its bounded
JSON has `endpoint` (`"live"` or a numeric-loopback development origin) and
`bridge` (a random 32-byte JSON array, shared with the Central operator). Store
it outside the repository, readable only by the service identity. Never put
the value in arguments, logs or client configuration. Unknown settings fail
startup. Without this file the gateway takes no Central sign-in; whether it
takes guests is its mode's (§"Who a gateway lets in").
The official gateway admits a moved account as the legacy account it moved
from, linking the two at its first admission (§"Legacy migration"), and an
account registered at Central (no legacy account) as a new local projection,
as a registered gateway does; only `BAYLEE_REGISTRATION=off` refuses it, as
it refuses every account new at a gateway but an admin's (`docs/protocol.md`
§"Who may come in new").
A moved account keeps its display name and tag at Central: the cutover's
export carried both, the name only when it kept `auth::valid_display_name`
(a name from before that rule, or from `gateway-store.json`, stayed behind,
and the account chooses one on the website), and the tag always; Central's
reservation keeps them (baylee-central `docs/native-login.md` §"Legacy
login"). At every Central sign-in here the gateway takes the name and tag the
account has at Central (`GatewayProfile`), as every gateway does, so a name
changed on the website arrives with the next one.
The official gateway is listed in Central's directory (`baylee.app/gateways`,
marked "Official") once Central's operator has listed it (baylee-central
`docs/operations.md` §"The official gateway"). Its bridge file then gains
`metadata` (`name`, `version`, `website`) beside `bridge`, for example
`"metadata": {"name": "Baylee", "version": "0", "website":
"https://gateway.baylee.app/"}`: the gateway sends `GatewayHeartbeat` with the
bridge credential every 30 seconds, Central updates the official entry and no
other, and the entry shows online. The website must lie on the bridge's
origin: its `origin` where the file names one, which live is one of the
official gateway's (`https://gateway.baylee.app`, or `https://baylee.acevik.de`
from before the move), and live without one on either of those, as Central
checks it. In development that is `origin`, which a bridge file with
`metadata` must then name. `version` is replaced with
the running binary's version. Without `metadata` the bridge sends no heartbeat
and the entry stays listed and offline.
Registered gateways instead use `endpoint`, canonical `origin`, `credential`,
`heartbeat` and `metadata` (`name`, `version`, `website`). Both credentials are
independent random 32-byte JSON arrays returned once by registration. Their
purpose is enforced centrally; `version` is replaced with the running binary's
version. Never combine `credential` or `heartbeat` with `bridge`: the official
legacy bridge alone may reserve/export/close old account migrations. The reusable Central SDK
offers registration, directory paging and versioned admin-list management; no
registration or admin-management UI is implied by these server APIs.
Local gateway fixtures listen on `127.0.0.1`, the gateway's default since
11.11.2026 (`BAYLEE_BIND`, `docs/dev/environment.md`); the fixtures still
name it. All test services must bind only loopback.

Deploy in order: Central with persistent OPAQUE setup and PostgreSQL 18+; the
official gateway bridge and schema; synthetic end-to-end validation; the native
client. Do not release a mandatory Central login while its live endpoint is
unavailable; a gateway turns Central sign-in on for itself by its
configuration, so the official one turns it on only once the rest is ready. Production TLS/provisioning, account recovery/reset and the large
object migration gates remain required; the development listener is not a
production launch procedure.

Tests: `cargo test -p baylee-account --all-features` covers actual loopback
transport boundaries, account schema and preference conflicts.
`cargo dev central db` owns an isolated PostgreSQL 18.7 container and
runs the entire database schema suite, including source isolation, snapshot races,
immutable linking, revocation, verifier retirement/backfill and source retention.
Its optional `-GatewayTests @('e2e_account', 'e2e_admin', 'e2e_social_messages')`
adds only named, allowlisted gateway regression targets after the schema suite.
Each target runs serially and must report executed tests; this mode reserves a
bounded 1 GiB PostgreSQL filesystem for repeated schema/WAL work and checkpoints
between targets. In every fixture container the WAL is held to a quarter of its
filesystem (`max_wal_size`, `min_wal_size` 32 MB), since PostgreSQL's 1 GB
default outgrew the tmpfs and stopped the server mid-scenario; a run that
fails anyway prints the server's own resource errors (`No space left on
device`, out of memory, a crash) beside the test's symptom. No production
database URL is inherited by either mode.
It kills only its owned process tree/container and verifies cleanup,
including with `--exercise-failure`. Client UI tests must follow the dev-control
skill, use the extra left monitor, and close the exact owned client afterward.
`cargo dev central integration` additionally runs a real gateway and
Central against that isolated database: the state the cutover left (the
fixture writes its legacy accounts into Central's legacy store itself, since
the gateway's export tool is gone, and ends their password sessions), the
legacy sign-in at Central, the link fixed at the first
admission, the move held for Central's terms, session renewal, game-seat
revocation, fresh-device restore, preference reconciliation,
registered-gateway admission and the official gateway's heartbeat in bridge
mode; it provisions Central's `central_legacy` role beside the others. Its optional
`BAYLEE_CENTRAL_UI_READY` path exposes only synthetic fixture addresses for at
most 180 seconds, until the sibling `.stop` file is written. Never use it with
production configuration.

`cargo dev central integration --challenges-only` restricts the same owned
fixture to a fresh synthetic account and the Daily/Weekly generation, publication,
play, recovery and evaluation pipeline. The runner sets the test-process-only
`BAYLEE_CENTRAL_CHALLENGES_ONLY=1`; neither production server reads it. The default
integration mode still runs every existing scenario.

`cargo dev central integration --ranked-only` runs five scenarios of synthetic
Standard duels against separate PostgreSQL databases. One has a single verified
host. In another the single host goes away in the middle of the match and comes
back, and the match goes on at the same decision. In the third, two AI accounts
play each other on a single verified host, each through a ranked runner with a
house mind (`docs/llm-seat.md` §"The ranked runner"), and in the fourth such an
account fills a person's search; `--ai-players-only` runs these two alone. The
fifth uses independently operated gateways running actual `baylee-agent` and
`baylee-engine-server` processes. Run this check on a clean Git commit with
build stamping enabled so the agents advertise the same identifiable rules build.

Each player approves the named recipients and their published terms. The
replicated scenario commits a mulligan, restarts first one gateway and then the
other while the match goes on, kills its primary gateway, waits for the real
lease to expire and compares both players' recovered hands. A third verified
operator receives private replay data after both participants approve
it. On Linux the clients use two distinct loopback addresses so the test can
check which addresses Central and the serving gateway see on real sockets.
The first scenario and this one verify the original lobby sessions, player and
deck results, and public standings. The default integration run includes all
five.

`--next <folder>` updates those hosts instead of only restarting them: they come
back as the `baylee-gateway`, `baylee-agent` and `baylee-engine-server` in the
folder, a clean build of another commit, whose agent still has this build's
engine (the runner names the folder to the test process in
`BAYLEE_E2E_NEXT`). The hosts then offer the new build to Central while their matches go on
on the old one. It needs a Central that keeps a running match when its host's
build changes. To make the folder, build the three programs in a clone of this
repository with one more commit; two builds in one target folder overwrite each
other, so copy the first build's programs out before the second.

For an explicitly requested interactive demo, set `BAYLEE_CENTRAL_DEMO=1`
with `--challenges-only`, an owned `BAYLEE_CENTRAL_UI_READY` path and
`BAYLEE_CENTRAL_UI_HOLD_SECS` (maximum 7200). This adds a real browser listener
sharing the same identity service/database, a previous-day practice task and
three synthetic accounts: `demo_player` (untouched), `fresh_player` (the fixture's
verified Daily/Weekly wins) and `demo_resume` (a reserved Weekly to continue).
They use the existing public fixture password and only the owned loopback gate.
The readiness file contains addresses/account names, never credentials. The
sibling `.stop` file stops the hold and triggers the fixture's usual cleanup.
`BAYLEE_CENTRAL_DEMO_WEB_ORIGIN` selects a numeric loopback browser origin;
`BAYLEE_CENTRAL_DEMO_NATIVE_PORT` optionally reserves a stable loopback port.
Neither setting is consumed by production binaries.

Run the native client with an isolated XDG profile and the returned Central/gate
endpoints, following the dev-control skill. A local website must proxy `/api/`
to the returned browser listener and serve a **separate demo-only** crypto module
built for that exact native development issuer. The committed browser module is
bound to production and deliberately cannot sign into a different issuer. Never
replace production assets, disable issuer verification or weaken cookie checks
for a demo. Own and stop the client, website and proxy together with the fixture;
leave them running only when the owner requested an interactive demonstration.

For coordinated local development of the sibling repositories, both database
scripts accept `--cargo-config target/central-patch.toml`, pointing to a Cargo
patch configuration for the sibling Central crates. This explicit mode permits
lockfile resolution of local paths; the default still uses `--locked` with the
pinned Git revision. Keep the patch file local and restore final dependency pins
before commit. For Clippy, pass the option after the subcommand:
`cargo clippy --config target/central-patch.toml ...`; Cargo's external Clippy
subcommand does not preserve this global option in the same way as built-in
`check`/`test`. Both test scripts own their temporary PostgreSQL fixture and
verify cleanup on success, failure and cancellation.

If the sibling changes exact dependency requirements, first resolve the local
graph with `cargo update --config target/central-patch.toml`. Also pass that
configuration to the outer Cargo alias, which builds `baylee-dev` before the
fixture starts: `cargo --config target/central-patch.toml dev central integration
--cargo-config target/central-patch.toml`. Alternatively, an already built
`target/tools/baylee-dev` can run the same fixture command directly. Restore the
committed lockfile after a temporary sibling test; final gates use the immutable
Git pins and no local patch configuration.

`cargo dev central client` exercises the actual native client against
that fixture. Its client reads `client-settings.json`: English, no feedback
address, no usage count, and one gateway only the device knows, which Central's
form keeps to itself. Until 7 November 2026 the scenario wrote `settings.json`,
which nothing reads, so none of that applied. The run on 7 November 2026
(macOS) passed: no saved gateways before login, exactly the restored list
afterward (the chat's first notice answered), Central sign-out through the
account menu clears access, repeat login restores it again, and a one-use
ticket obtains a gateway session. A run with `"lang":"de"` drew the form in
German, so the file is read. That MacBook had only its built-in display, index
0, which `--monitor` refuses; the check was relaxed for that run only.
Admission is asserted from application state, not from a transitional frame.
The harness reports front-panel motion so the script waits until controls
accept input. Exact owned client PIDs, HTTP listeners and backend containers
are closed and verified.

Sessions renew (since beta.8b): the account worker renews its Central session
every ten minutes (`Account::renew`; a failure is retried a minute later and
ends nothing), so it lasts while the client runs, up to 12 hours after the
password sign-in (baylee-central `docs/operations.md` §"Sessions"). A gateway
session lasts as long through a later gateway token (§"Sessions").

Current operational limits: after the 12 hours, sign in again. New account
registration and password changes/recovery are not exposed by this native UI.
Gateway registration/admin APIs are available in the reusable Central SDK, with
operator approval still required. Never substitute the old gateway
password form for these missing Central operations.

### Deployment handoff to the owner's MacBook

The owner chose on 19 October 2026 to continue production provisioning from the
MacBook, where the SSH identity for `<user>@<server>` is configured. This Windows
review performs no production deployment or live-user migration. Central's
reviewed integration is on public `main` at
`21d7e120120c1e5f5e4bdd2b487519384fabaac6` (registration with beta keys and the
browser listener, 21.10.2026); Baylee pins that exact revision.

Before publishing a client release, implement and review the production account
launcher and database connector. Central currently exposes the isolated
`--dev-accounts-stdin` launcher; putting that development process behind a public
reverse proxy is not a production setup. Preserve live issuer/audience checks,
verified database TLS, least-privilege runtime grants, persisted OPAQUE/bridge
secrets, backup/restore evidence and bounded login/discovery abuse controls.
Provision `https://central.baylee.app`, then deploy the compatible gateway bridge
and perform staging migration/restore checks before any real-account cutover.
See Central's `docs/status.md`, `docs/native-login.md`, `docs/postgresql.md` and
`docs/gateway-registry.md` for the existing boundaries and exact grants.

The native client now reads and writes its private deck library through encrypted
Central objects. A fresh login restores deck heads, card rows and saved versions.
Compatible gateway rows can be imported with their original source identities.
Durable Central replay archives remain planned. The implementation, source
migration boundaries and replay design are recorded in
[the private library plan](proposals/central-private-library-plan.md).

## Follow-up review, 19 October 2026

The full Windows client suite exposed a local vault permission-check bug:
inherited private ACEs may be returned without the `AI` propagation flag. The
check now accepts both Windows representations and either order of the same two
allow entries, while rejecting other SIDs, extra/duplicate entries, changed
rights and missing entries. Owner and reparse-point checks remain mandatory.
The actual create/reopen/password-change flows and corruption refusal now pass.
References: [Security Descriptor String Format](https://learn.microsoft.com/en-us/windows/win32/secauthz/security-descriptor-string-format),
[ACE Strings](https://learn.microsoft.com/en-us/windows/win32/secauthz/ace-strings).

Rust 1.99's alignment lint also flags existing SSE2 `loadu`/`storeu` pointer
casts, whose documented contract explicitly permits unaligned addresses. The
exception is scoped to those branches; no new unsafe or assembly was added.
Other portability fixes keep Unix-only test helpers and intentional non-Unix
error stubs correctly scoped. No cryptographic parameter was weakened.

The shared gateway test helper now binds loopback, removes inherited live bridge
and mailer configuration, and owns the process before readiness polling so a
startup failure also tears it down. Central end-to-end cleanup requires an actual
connection-refused result for both listeners; a timeout does not count. Its
five-second probe allows Windows' observed roughly two-second refusal delay.

The Linux keyring chain initially blocked the dependency check because
`zbus_names`, `zvariant` and `zvariant_derive` were unmaintained
(RUSTSEC-2026-0371/0370/0372). The shared `baylee-keyring` adapter now removes that
chain and uses the system libsecret provider through safe Rust APIs. Its isolated
Linux fixture verifies compatibility with old entries, round trips and refusal
of ambiguous matches; see [native credential storage](native-credential-store.md).
The final graph passes the advisory check with the existing, separately recorded
`ruzstd` and `ttf-parser` exceptions in `deny.toml`; no new advisory suppression
was added. Central's separate graph is checked independently.

The broader workspace run completed in package groups after its first temporary
PostgreSQL filesystem filled. Fourteen failures in three test targets were
reproduced and fixed: Windows drive/verbatim prefixes in the private-output
fence, platform-neutral generated-card paths, Node worker loading, isolated CLI
temporary directories, and a seat socket dropping TCP before its closing
handshake. The socket now drains only during a one-second deadline, with byte
and message limits, without forwarding any further input to the engine. This
follows the closing sequence in [RFC 6455, section 7.1.2](https://www.rfc-editor.org/rfc/rfc6455#section-7.1.2).
The regression also withholds the peer's closing reply and verifies that the
server still terminates the connection.

Targeted reruns passed all 258 developer-tool tests, 34 CLI tests and both real
gateway frame/rate tests; their temporary PostgreSQL container/listener was
removed. The web admin's shadowed translation name was corrected, and all 276
web tests, type checks, strict lint and production build passed. A Unix-only
vault migration test now imports its filesystem trait explicitly; its Linux
verification belongs to CI. These results do not claim a production rollout or
an independent security audit.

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
