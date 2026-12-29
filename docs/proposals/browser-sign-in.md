# Signing in to a gateway from the browser client

> This is about the page a gateway serves at `/play/`. Baylee's own page,
> `https://play.baylee.app`, came later (0.5.5) and signs in to Central itself:
> `docs/client.md` §"Baylee's own page", `central:docs/page-sign-in.md`.

Design, 19.12.2026, agreed the same day: approved gateways only, the gateway's
own collection for a start, `https://baylee.app/authorize`. Baylee's part is
built (`docs/central-login.md` §"Signing in from a browser"); Central's is not.
Before it the browser client at
`https://gateway.baylee.app/play/` had no way in: Baylee Central's native
listener refuses every browser request (`central-http/src/boundary.rs`: any
`Origin` or `Sec-Fetch-Site`), its browser listener takes only
`https://baylee.app`, and the official gateway takes no guests.

**The design in one paragraph.** The player signs in and consents on baylee.app,
where the password belongs. The website sends the browser back to the gateway's
`/play/` with a one-time code in the fragment. The page gives the code and a
secret it made beforehand to its own gateway, and the gateway redeems both at
Central over the link it already has. Central answers the gateway with an
ordinary gateway token, so the gateway's sign-in, session, refresh and
revocation stay as they are (`docs/central-login.md` §"Sessions"). The page gets
a session of that gateway and nothing else: no password, no Central token, no
gateway token and no master key ever reaches it.

## What the player can do

With this design, signed in at the gateway under the account's name and tag:

- casual tables against people, the house AI and hosted AI players, to the end;
  watching; the replays the gateway keeps; table chat;
- building, saving and importing decks by pasting text. They are saved **in the
  gateway's own collection** for the account, and the house decks are there.

**Account decks are not there, and cannot be.** The account's collection at
Central is encrypted under the master key, and a page without that key cannot
read it. The two collections meet in one direction already: the desktop client
copies the gateway's collection into the account's ("Import saved decks",
`GET /decks/private-export`). Two ways to bring account decks into the browser
keep the rule; neither is part of this step:

1. A desktop action that copies a chosen deck into the gateway's collection
   ("Make available in the browser"). It needs Baylee only. The gateway can then
   read that deck, as it can any deck played there. **Recommended next.**
2. The website opens the collection in its Worker during the approval and hands
   over copies sealed to the page. That needs new browser routes at Central.

**Not in a browser, and the client says so where the feature would stand:**

| Feature | Why |
| --- | --- |
| Ranked | The queue, the seat and the frozen deck belong to the Central session, and the deck comes from the encrypted collection. Doing it through the gateway would let a game host speak for a player in a rated game. |
| Friends, private chat and its history, presence | They live at Central, under the Central token and keys from the master key. |
| The chat vault, synced settings | Master key. |
| Tower, Daily and Weekly, Advent, Adventure, invites, the profile's cosmetics | They need the Central token. |

## The flow

`G` is the gateway's registered origin. Every value is 32 random bytes, written
as 64 lowercase hex digits; `challenge` is the SHA-256 of the verifier's 32
bytes, as in pairing.

1. **The page starts.** On the player's press it makes `verifier` and `state`,
   keeps both with the time in `sessionStorage` (this tab, this origin) and goes
   in the same tab to
   `https://baylee.app/authorize#gateway=<G>&challenge=<…>&state=<…>`, by a link
   that names its origin (`referrerpolicy="origin"`), as no other request of the
   page does.
2. **The website reads and clears the fragment**, signs the player in if needed
   and asks Central about `G` (`WebPlayTarget`). It shows the gateway's name and
   origin as Central has them, the account's `name#tag`, and what the gateway
   learns: name, tag and which of its terms were accepted. Terms that are still
   open (Central's, the gateway's) are accepted here first.
3. **The player presses Continue**, always, also for the official gateway.
   `WebPlayApprove` binds a code to the account, `G`, the challenge and this
   website session. The website goes to `return_to` with
   `#code=<…>&state=<…>` added. `return_to` is Central's answer, the registered
   origin with the fixed path `/play/`; no address from the request is used.
4. **The page returns.** `boot.js` reads the fragment and removes it with
   `history.replaceState` before it loads anything else. The state must equal
   the stored one and be younger than ten minutes; the stored pair is deleted
   either way. Anything else signs nobody in, and the player is told to start
   again.
5. **The gateway redeems.** The page posts `{code, verifier}` to its own origin
   (`POST /auth/browser/login`). The gateway sends `WebPlayRedeem` under its own
   credential and takes the gateway token through the sign-in it has
   (`central/routes.rs` `sign_in`, purpose `admit`).
6. **The answer** is the ordinary session bearer in the body (64 to 128 seconds,
   renewed as today) and a cookie that can only get a new bearer.

## The session

- **In the page:** the bearer, in memory only. It is never in `localStorage`,
  `sessionStorage` or an address.
- **The cookie:** `__Host-baylee-play=<id, 64 hex><secret, 64 hex>; Path=/;
  Secure; HttpOnly; SameSite=Strict`, expiring with the session. The secret is
  replaced at every `resume`. The one before it is taken too, as often as it
  comes, because an answer can be lost twice. Within ten seconds, and only until the
  bearer of the first answer is used, which the page does at once, it brings the
  same next value again, because two answers can overtake each other. Whoever comes with an older one is told that
  the sign-in went on elsewhere and signs in again, while the session goes on for
  the other holder. So of two who hold one cookie one is out at the latest when
  both have asked once more, which the page does every ten minutes, and a browser
  that crashed and came back with its last minute missing costs nobody else the
  table. Exactly two routes read it:
  `POST /auth/browser/resume` and `POST /auth/browser/logout`. Both demand
  `Origin` equal to the gateway's own origin, `Sec-Fetch-Site: same-origin`, and
  `Content-Type: application/json`. No other route looks at cookies, so the
  wildcard CORS answer stays defensible, and `Access-Control-Allow-Credentials`
  is still never sent. (A development gateway on loopback http drops `__Host-`
  and `Secure`, which Safari refuses there.)
- **Reload:** the page calls `resume` at start and is signed in again.
- **Refresh:** the page calls `resume` every ten minutes, as the native client
  refreshes today. The gateway then asks Central for a later token of the same
  `sid` (`WebPlayRefresh`), at most once a minute for one session, and never
  without a request from the page.
- **Length:** the native rules. It lapses after 30 minutes without a refresh and
  ends 12 hours after the password was typed on the website.
- **After a gateway restart** sessions are gone from memory. The gateway keeps a
  row per browser session (digest of the cookie, `sid`, account, end), so
  `resume` can fetch a fresh token and the player keeps a running game.
- **One tab plays** (a Web Lock). A second one says so and can take over; a
  page that comes back to a spent code shows the door with a sentence.
- **One per account and gateway.** A new approval replaces the last one. It
  neither ends nor is ended by a desktop client's session.

## Signing out and revocation

- *Sign out* in the page ends the gateway session, deletes the row and the
  cookie, and ends the session at Central (`WebPlayEnd`). The cookie's id alone
  is enough for it, so it also ends a session that a copy of the cookie carried
  on. The page adds that the player may still be signed in at baylee.app, and
  says so when the gateway did not answer and the session stands.
- Signing out at baylee.app ends the play sessions started from that website
  session. The website session merely running out does not: nobody renews it
  while the player is at the table.
- The account page lists play sessions with their gateway and can end each.
- A password change, reset, deletion, ban or disabled gateway ends them like
  every session. All of these reach the gateway as the revocation of a `sid`,
  which closes its sockets at once, with no new code.

## The interface between Central and Baylee

Additions to `central_api::wire`, each a new variant, so that older peers refuse
them and behave as today. Failures use the existing statuses: 401 `Rejected`,
403 `TermsRequired`, 409 `Conflict`, 429 `Busy`, 503 `Unavailable`.

**Browser listener**, with the website's cookie session (Central's website only):

| Request | Answer |
| --- | --- |
| `WebPlayTarget { gateway: String }` | `WebPlayTarget { origin, name, official: bool, terms: Option<open terms of this gateway> }`. `Rejected` for an origin that is not registered, approved and enabled, and able to sign players in. An alias of the official gateway resolves to the spelling asked for. |
| `WebPlayApprove { gateway: String, challenge: Vec<u8> }` | `WebPlayApproved { code: Token, return_to: String, expires_at: i64 }`. `TermsRequired` while terms are open. |

**Native listener**, with the gateway's credential (the bridge, or a token with
the `sso` scope) and never with a player's:

| Request | Answer |
| --- | --- |
| `WebPlayRedeem { code: Token, verifier: Vec<u8> }` | `WebPlaySession { token: SignedToken, expires_at: i64, ends_at: i64 }` |
| `WebPlayRefresh { sid: String }` | `WebPlaySession { … }`, the same `sid` |
| `WebPlayEnd { sid: String }` | `Done`, also when it had ended |

`token` is today's `baylee-gateway+jwt` with `purpose: admit` and no new claim;
`aud` is the origin the code was made for. `ends_at` is the 12-hour end.

**Central's rules for a code:** 60 seconds; stored as a digest; deleted by the
first redeem that names it, whatever that redeem finds; good only for the gateway
whose credential presents it, and only with the verifier; at most three open per
account and a thousand in all; gone with the website session. `WebPlayRefresh`
and `WebPlayEnd` act only on a `sid` given to the asking gateway for a play
session. Central never hands out a bearer for a play session, to anyone.

**The link from the client** is fixed: `https://baylee.app/authorize` with the
three fragment fields above. A field that is unknown, missing or repeated is
refused with a plain page that has no way on to the named address.

**What the page asks before it offers the door:** `GET /auth/config` gains
`web_sign_in: bool`, true while the gateway is linked, its mode takes Central's
accounts and its build has these routes. Without it the client shows the notice
that browsers cannot sign in here yet, with the desktop download.

## Who builds what

**Central** (baylee-central, by the Central agent): the five requests; the code
and play-session tables with their grants, sweep and revocation trigger; budgets;
the `/authorize` page in every language; play sessions on the account page; the
sign-out rule; the threat model's new row.

**Baylee** (this branch): `POST /auth/browser/{login,resume,logout}` and the
stored row (a migration); `web_sign_in`; the page's start and return in `boot.js`
and the lobby; the notices for what a browser cannot do; the protocol and privacy
documents; end-to-end tests against a real Central in `cargo dev central
integration`.

Order: any. Until Central serves the requests, `web_sign_in` stays off and
nothing changes. The gateway finds out by itself: it sends `WebPlayEnd` with a
random `sid`, which a Central that serves them answers with `Done` and any other
refuses.

## Threats

| Threat | Answer |
| --- | --- |
| Login CSRF: a victim is signed in as the attacker | The page takes a code only with the `state` and the verifier its own tab stored. `/auth/browser/login` also demands the gateway's own origin. |
| A stolen or injected code | Useless without the verifier, which never left the tab, and without the gateway's credential. A code for one gateway is refused from another. |
| Replay | One redeem, 60 seconds, deleted also on failure. |
| Open redirect | The website only goes to Central's `return_to`: a registered, approved origin with the fixed path. |
| Leaks through referrer, history or logs | Fragments reach no server, proxy log or referrer, and both pages send `no-referrer`. `replaceState` takes the code out of the address before the client loads; one left in a history is spent. |
| Clickjacking the consent | `frame-ancestors 'none'` as today, `Cross-Origin-Opener-Policy: same-origin` on `/authorize`, and the button ignores presses in the first 600 ms after the page becomes visible or gains focus. |
| A hostile page starts the flow | The consent names the real gateway from Central's registry, and the code goes to that gateway only. The attacker's page gets nothing. |
| gateway.baylee.app and baylee.app are the same *site* | `SameSite` does not separate them, so neither side relies on it: both check the exact `Origin`. `__Host-` cookies cannot be planted from the other name. |
| Script injected on the gateway's origin | It can play as the player at this gateway while the page is open. It cannot read the cookie, and it reaches no password, key or Central token. Every answer of the gateway gets `nosniff` and a policy that runs nothing, so no uploaded image or text becomes a page there. |
| A stolen gateway credential | It redeems codes only together with a verifier, and refreshes only sessions of that gateway. Disabling the gateway ends all of them. |
| Guessing and floods | 256-bit values. `WebPlayApprove` 10 a minute per address; `WebPlayRedeem` and `WebPlayRefresh` in a window per gateway; the gateway's routes count per address like a sign-in. |

**A self-hosted gateway** may offer this once Central's administrators have
approved it; being registered is not enough, because the website sends people
there. Its operator serves the page and can therefore do at that gateway
whatever the player could. It gains nothing elsewhere: the token is good at that
origin alone, and the player never types a password there. That last point is the
risk that remains: a fake page can still *ask* for one. The consent page and the
client both say that the password belongs on baylee.app only, and the browser
client shows no password field at all.

## Tests

Unit: the fragment and state rules, the three routes' origin checks, the cookie's
attributes, no cookie read anywhere else. End to end with a real Central: sign-in,
reload, refresh past an hour (a shortened clock), gateway restart during a game,
sign-out on each side, revocation closing the socket, and refusals for a second
redeem, a wrong verifier, another gateway's credential, an expired code, a wrong
state, an unapproved gateway and open terms. In a browser: the whole way from the
press to a finished game against the house AI.
