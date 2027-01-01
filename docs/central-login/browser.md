# Signing in from a page

[Documentation](../README.md) › [Central sign-in](../central-login.md)

**What this is.** Website pairing and the two browser sign-in paths.
**For** developers of the account worker, gateway or play page.

**In short.** Pairing opens the installed app. A gateway's own play
page exchanges a code through that gateway. Baylee's separate play
origin runs the account in a worker so the game need not hold the master key.

## The account interface

What the game asks of the account is data. A job of the client's
(`central::Handle::submit`) holds a `baylee_account::clerk::Clerk` and never the
`Account`: each of its `async` methods hands over one `Ask` and gives back one
`Said`, and neither holds a closure, a lock or a channel, so the account may
live in another program than the game. On the desktop the `central-account`
thread owns the clerk and runs one job at a time to its end, every question in
it answered at once. A new question is one entry in the list in
`crates/baylee-account/src/clerk.rs`.

## The account in another program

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

## The account's worker in a page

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
- **Sign-in** (`Knock::{Who, Begin}`; `central:docs/accounts/page-sign-in.md`). The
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
  gives to the living session only (`central:docs/accounts/page-sign-in.md`): once the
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

## Signing in from the website

Pair a device through the website. See `central:docs/accounts/web-accounts.md`
and `central:docs/security/crypto-protocol.md` for Central's side. The client
uses `central-client::pairing` and [the client interface](../client/links.md#signing-in-from-the-website).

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

A play page served by a gateway uses that gateway's origin. The player
enters the password on Central's website. The gateway handles the code
exchange. For Baylee's separate play origin see [the worker](#the-accounts-worker-in-a-page).

1. The page goes to `https://baylee.app/authorize` with a challenge and a state
   (`baylee_client_core::webpage`, `lobby::websign`).
2. The player signs in and agrees there, and comes back with a code in the
   fragment.
3. `web/boot.js` trades code and verifier at `POST /auth/browser/login`. The
   gateway redeems them at Central under its own credential and gets an
   ordinary gateway token, which goes through the sign-in every Central account
   goes through (`central::routes::admitted`).
4. The page gets a cookie, and from `POST /auth/browser/resume` a bearer as any
   Central session has ([sessions](gateways.md#sessions)). `resume` replaces the cookie each time.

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

**Checking codes** (`central/webplay/door.rs`). Central validates codes.
Keep these requests separate so a slow exchange cannot hold up other sign-ins.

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
`cargo tools web smoke`, the way to baylee.app and the codes it must drop
included: one no tab asked for, one with another state, one that comes after ten
minutes.

## Baylee's own page

`https://play.baylee.app` is the browser client with an account: the files of the
signed release, served by a site block that serves nothing else
(`scripts/server/play-app.caddy`). How the account runs there is said above
(§"The account's worker in a page"), how the player gets in stands in
`central:docs/accounts/page-sign-in.md`. This section says what the page protects,
against whom, and what it does not.

Staging's page is `https://play-staging.home.baylee.app`, from the same files. The
start script, the game and the account's worker each read the page's own address and
take that deployment's Central; no setting and no link changes it.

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
  Central has deleted its half. The split lets a player reload the page.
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
development page need it. It stays so in 0.6.0, and this is what follows:

- Any page a player visits can talk to any gateway that browser can reach, one on the
  visitor's own network included, exactly as any program on that machine could. It
  gets what a stranger gets: the gateway's public answers and, where guests are let
  in, a guest's seat. Limits count by address, so such a page uses up its visitor's.
- A page may send a bearer, a JSON body and the word that it knows a playmat's border
  (`authorization`, `content-type`, `baylee-mat-framing`), and no other header. The
  last one gives no right. A gateway from before 0.6.0 does not allow it, so the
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
   of `play.caddy`, from the signed release. On staging it is what
   `cargo tools web block --staging` prints: the same block with staging's addresses.
4. `cargo tools web site --gateways FILE` (with `--staging` there), which holds the page
   as it is served to the block in this checkout.

From then on the deployer does both by itself. A deploy hook writes the line anew
(`docs/release/deploy-hooks.md` §"The gateways Baylee's own page may reach").
And where `/etc/caddy/sites/play-app.caddy` is installed, the deploy timer asks
for the page over HTTP/2, in its first run after a deploy and then once an
hour, and holds it to the block of the deployed release and to the line in the
file. A page without its policy, or with another one, stands in the deploy's
log and fails that run of `baylee-deploy.service`, again each hour until it is
mended. No game and no deploy waits for it. `cargo tools web site` asks at
once.
