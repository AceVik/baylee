## The service: `baylee-feedback` (#308)

One binary with a Postgres database of its own. It binds to loopback by
default and is meant to sit behind a TLS reverse proxy.

| variable | meaning |
| --- | --- |
| `FEEDBACK_DATABASE_URL` | required; its own database. Its tables are `feedback_report`, `feedback_contact`, `feedback_admin`, `feedback_session`, `feedback_audit` and `feedback_migrations`, so it can share a database with a gateway, but should not |
| `FEEDBACK_GATEWAY_TOKENS` | `name=token,name=token`: one intake token per gateway. A name is letters, digits, `.`, `-`, `_`, at most 64 |
| `FEEDBACK_READ_TOKEN` | reads reports |
| `FEEDBACK_ADMIN_TOKEN` | reads, changes a report's status, deletes reports |
| `FEEDBACK_BIND` | `127.0.0.1:28780` |
| `FEEDBACK_POOL` | database connections, 4 |
| `FEEDBACK_WEB_DIR` | the built web UI (`web/feedback/dist`); unset = no page, `/` is `404` |
| `FEEDBACK_TRUSTED_PROXIES` | comma-separated addresses whose `X-Forwarded-For` the sign-in limiter, the token routes' limiter (§"Intake: POST /intake/reports") and the direct route's allowance believe, read as the gateway reads it (from the right, several lines as one list); an entry that is not an address refuses startup |
| `FEEDBACK_INTAKE_PER_HOUR` | reports one gateway's intake token may file an hour, 2000 (§"Intake: POST /intake/reports"); a whole number of at least 1, anything else refuses startup |
| `FEEDBACK_INTAKE_MIB_PER_HOUR` | MiB of intake bodies one gateway's intake token may send an hour, 1024 (§"Intake: POST /intake/reports"); a whole number of at least 1, anything else refuses startup |
| `FEEDBACK_DIRECT_KEY` | turns on `POST /client/reports` and keys its reporter pseudonyms; at least 16 characters and none of the tokens. Unset, the route answers `503`. Never change it if a device's reports should stay linkable |
| `FEEDBACK_CONTACT_ORIGINS` | turns on `POST /site/contact` for the pages served at these origins, comma-separated: each `https://host[:port]`, or `http://` for `localhost`, `127.0.0.1` or `[::1]` only (a page tried on this machine); a path, a trailing slash, credentials or plain `http://` to anywhere else refuses startup. Unset, the route answers `503` |

Every token is at least 16 characters and no token may be given twice; the
service refuses to start otherwise. Tokens are kept as SHA-256 and compared in
constant time. A wrong token on a token route (the intake, reading,
changing and deleting) counts against the address it came from (§"Intake: POST
/intake/reports"). `RUST_LOG=info` logs each report taken and deleted, by id.

### Intake: `POST /intake/reports`

A gateway's intake token. The body is what the gateway sends (above).
`201 {"report_id": "<uuid v7>"}`, `400` for a malformed report (as the
gateway's, plus a `reporter` that is not 1–128 letters and digits, or a
control character in a name, URL, version or game id), `401` for anything
but a gateway's token, `413` past the gateway's limits or a record over
64 MiB. The report is filed under the name its token was configured with,
whatever the gateway calls itself.

**Public, and guarded (owner, 25.11.2026).** The official gateway reaches the
intake over loopback, under the token name `sanctuary`. The route is also
public at `https://feedback.baylee.app/intake/reports`, so a gateway on
another machine can file reports too: the trainer's private collector
gateway, under the token name `collector`, sends the reports of its
language-model seats (`docs/llm-seat.md`). It was reachable before
31.10.2026 already, through the site's catch-all
(`scripts/server/feedback.caddy`); since then it has a route of its own in
`scripts/server/feedback-direct.caddy`. It was opened as a temporary gap to
be closed again (#408); the owner decided on 25.11.2026 that it stays open,
because it is needed, and is guarded instead (`guard.rs`). Every bound is
in the service's memory only: a restart forgets the counts, and no address
is written down or logged.

- **The token first.** The service checks a gateway's token before it reads
  the body, so a request without one costs only its headers (`401`).
- **Wrong credentials shut their address.** A wrong token on any token
  route (this one, the reads and the admin token's changes) counts against
  the address it came from, an IPv6 address by its /64. An address that
  sent 20 in the last 15 minutes is answered `429` before its credential is
  looked at, a right one too, until the oldest is 15 minutes old
  (`guard::FAILURES_PER_ADDRESS`, `FAILURE_WINDOW`). A process on this
  machine that comes without the proxy's `X-Forwarded-For` (the official
  gateway over loopback) is neither counted nor refused, so nobody on the
  internet can shut it out with wrong tokens; the proxy always sets the
  header, so a request from outside never passes for one. The service
  must believe the proxy (`FEEDBACK_TRUSTED_PROXIES=127.0.0.1`), or every
  outside request counts under the proxy's address and one guesser shuts
  out every remote gateway.
- **A budget per gateway.** Each gateway's token files at most
  `FEEDBACK_INTAKE_PER_HOUR` reports (2000) and `FEEDBACK_INTAKE_MIB_PER_HOUR`
  MiB of bodies (1024) in any hour; past either, `429` until the hour
  frees one, logged as a warning that names the gateway. A token that leaks
  can fill no more than that, and the operator sees it. The language-model
  collector files at most 25 reports a game, so 2000 is room for 80 of its
  games an hour; a gateway that needs more gets a higher number. Every
  request the token let in counts, one refused for what it says too; one
  past the body's bound counts as `MAX_INTAKE_BYTES`. The bytes are added
  once a body is read, so a gateway at its edge goes over by at most the
  bodies it has in its slots.
- **Slots.** At most 4 intake bodies are read and stored at once, 2 of one
  gateway (`guard::SLOTS`, `SLOTS_PER_GATEWAY`): each may hold about three
  times its size in memory while it is decoded and stored (the body, the
  decoded record, the statement's parameter), about 250 MiB at the bound.
  A report waits at most 5 seconds for one (a gateway gives the whole
  request 20) and is then answered `503`; the gateway answers its player
  `502`; the report still counts against the budget.
- **A time to arrive in.** Once it has its slot, a body has 120 seconds to
  arrive (`guard::INTAKE_READ_TIME`), else `408`: a token cannot hold its
  slots with a body it never finishes. A gateway on this machine sends one
  within its 20 seconds; the rest is room for a large record over a slow
  line from a remote one.
- **Bounds.** With a token, the service's own bound (`MAX_INTAKE_BYTES`,
  about 88 MiB) is the one that acts; the proxy's 512 MiB (the owner's
  figure) is a ceiling above it.

`record_origin` (`"gateway"` when absent) says who wrote the record. A
client's (`"client"`) is held to a client's bounds and checked for the
shape of a record before it is kept: at most 4 MiB of gzip that unpacks to
at most 32 MiB of JSON Lines (read only that far), a header of
`RECORD_VERSION` 1 first and nothing after it but input, chair and end
lines. That is all the service can check without the engine, which it does
not link; replaying it is the reader's (`zcat`, then
`baylee_gamehost::record::replay`). A shape it refuses is `400` (`413`
past the bounds), so the gateway answers its player `502`.

### Straight from a client: `POST /client/reports`

A client signed in to no gateway reports here itself. A shipped client
holds no secret, so the route asks for none and stands on its limits
instead. Off until `FEEDBACK_DIRECT_KEY` is set. The body, every field
named and no other taken:

```json
{
  "kind": "bug" | "improvement" | "feedback" | "crash" | "other",
  "text": "…",                       // 1–20000 characters
  "build": {"version": "…", "commit": "…" | null},
  "device": "<32 lowercase hex>",    // a random id the client made for reports
  "client": { … },                   // at most 1 MiB serialized: half a gateway's
  "record": {"complete": …, "gzip_base64": "…"}   // optional, as a gateway's local_record
}
```

| answer | when |
| --- | --- |
| `201 {"report_id": "…"}` | taken |
| `400` | not JSON, an unknown field, an unknown `kind`, no `text`, `client` not an object, a `device` that is not 32 lowercase hex digits, a `build` that is empty or over 128 characters, or a `record` that is not base64 or not a record's shape (as the intake checks a client's) |
| `413` | `text` over 20000 characters, `client` over 1 MiB, a `record` over 4 MiB (32 MiB unpacked), or the body over 6.46 MiB |
| `429` | 10 direct reports from one address in the last hour, or 600 from everyone together |
| `503` | `FEEDBACK_DIRECT_KEY` is not set |

The allowances count every request, a refused one too, so probing costs as
much as sending; they are memory only, forgotten on restart, and the
address they count under (`X-Forwarded-For` from a trusted proxy, else the
peer) is never written down or logged. The reporter is
`HMAC-SHA256(key, "device\0" + device)` under a key derived from
`FEEDBACK_DIRECT_KEY`: one device's reports line up, and neither the device
id nor anything about an account or an address is kept. Such a report is
stored apart: `channel = 'direct'`, gateway `(direct)` (a name no intake
token can be configured under), `game_id` empty, and its record, if any,
`record_origin = 'client'`. The route answers a browser's preflight and
names any origin (`Access-Control-Allow-Origin: *`, never with
credentials), because a browser build of the client is served from its own
origin; no other route of the service does.

The client confirms first: a direct report, and any report carrying a
record, goes only after a page listing where it goes and every part it
carries (`client-core::bugreport::ReportForm::parts`).

### Offline now: `POST /client/alive`

How many people are playing offline right now, anonymously. While a game a
client hosts itself (`LocalHost`) runs, and its player has left "Send
anonymous usage count" on (Settings › Privacy & Data, default on), the
client sends once a minute (`client-core::usage::BEAT_SECS`):

```json
{ "game": "<32 lowercase hex digits>" }
```

and nothing else: the value is random, made for that one game, held in the
client's memory only and forgotten when the game ends. It is not the
direct reports' device id, not an account, nothing about the game; it is
there only so a game is counted once, not once per beat. The body is
`deny_unknown_fields` and at most 256 bytes; anything else is `400` and
not counted. The answer is `204`.

The service keeps each value with the time it was last heard, in memory
(`alive::Presence`, at most 20 000), and drops it 150 s after its last beat
(`alive::TTL`: two beats and a margin). Nothing is written to the database
or logged per beat; a restart forgets it all. The route stands on the
direct reports' switch (`FEEDBACK_DIRECT_KEY`, `503` without), answers any
origin as they do, and has an allowance of its own, in memory: 300 beats
per address and 120 000 in all per hour. With the setting off, or with no
feedback service known (`feedback_url` `""`, no `BAYLEE_FEEDBACK_PUBLIC_URL`),
the client sends nothing.

The admin overview shows the count ("Offline now"), from
`GET /ui/api/admin/offline` (`{"offline_now": n, "window_secs": 150}`), for a
signed-in admin; it needs no gateway console.

### The landing page's contact form: `POST /site/contact`

The landing page (`web/site`, `#contact`) has a form for a message to the
people behind Baylee. The page is served from the gateway's host, the
service from its own, so the form posts across origins with `fetch`; the
page's CSP names the service in `connect-src` (`scripts/server/site.caddy`).
Off until `FEEDBACK_CONTACT_ORIGINS` is set. The body, every field named
and no other taken:

```json
{
  "name": "…" | null,      // optional, at most 100 characters, no control character
  "email": "…" | null,     // optional, at most 254, one @ and a dot after it, no whitespace
  "message": "…",          // 1–5000 characters after trimming; line breaks and tabs only
  "language": "en" | "de", // the page's language when it was sent
  "website": ""            // the honeypot: the page hides it from people
}
```

| answer | when |
| --- | --- |
| `201 {"ok": true}` | taken; also when `website` is filled, and then nothing is stored |
| `400` | not JSON, an unknown field, an empty message, a malformed name or address, another language |
| `403` | the request's `Origin` is missing or not one of `FEEDBACK_CONTACT_ORIGINS` |
| `413` | a field over its bound, or the body over 32 KiB |
| `429` | 5 messages from one address in the last hour, or 100 from everyone together |
| `503` | `FEEDBACK_CONTACT_ORIGINS` is not set |

Every answer says `Vary: Origin` and names the asking origin in
`Access-Control-Allow-Origin` only when it is a configured one, never with
credentials; the preflight (`OPTIONS`) answers `204` to those and `403` to
any other. A browser always sends an `Origin` with such a `fetch`, so a
request without one is refused too. The allowance counts every request
past the origin check, a refused one too, in memory only, under the address
the direct reports use (`X-Forwarded-For` from a trusted proxy, else the
peer), never written down or logged. There is no CAPTCHA and no third
party: the honeypot, the allowances and the bounds are the defence.

What is stored (`feedback_contact`): the message, the name and the address
if given (blanks are none), the language, when it came, whether an admin
has dealt with it (`new` or `done`, and since when). Nothing about the
request. A message is deleted 90 days after it was marked done and a year
after it came in any case (`contact::sweep`, run before a message is taken
and before the list is read), or earlier by an admin. The log says that a
message was taken, by id only.

The admins read them in the web UI's *Contact* page (`/contact`, every
admin, no gateway console needed):

| route | what |
| --- | --- |
| `GET /ui/api/contact?status=new\|done` | `{"open", "total", "messages": […]}`: the newest 500 the filter matches, and how many are open |
| `GET /ui/api/contact/{id}` | one message with its `audit` |
| `PATCH /ui/api/contact/{id}` | `{"status": "new" \| "done"}`; answers the message |
| `DELETE /ui/api/contact/{id}` | `204` |

A change and a deletion are audit rows (`feedback_audit.contact_id`, the
admin, the time, `status` with the new status or `delete`), never with the
text or the address; they outlive the message. The console's audit list
leaves them out. An answer goes by the admin's own mail (the page's
*Reply by e-mail* is a `mailto:` link); the service sends no mail.

### The Impressum: `/site/impressum`

The landing page's Impressum (`web/site/impressum.html`) names the operator,
a private person; the details are in no file of the repository and in
nothing a crawler reads as text (`web/site/README.md` §"The Impressum",
`docs/legal.md` §4). The service hands them out for a solved proof of work
(`crates/baylee-feedback/src/impressum.rs`). The site's Caddy passes
`/site/impressum` and everything under it on to the service
(`scripts/server/site.caddy`), so the page asks its own origin. Off (`503`)
until `FEEDBACK_IMPRESSUM_KEY` (at least 32 characters, none of the
service's tokens) and `FEEDBACK_IMPRESSUM_BLOB` (the file
`crates/baylee-tools/src/site/impressum.rs` wrote, on the server only, read on each
request) are set, both or neither; a file that is not such a blob refuses
startup.

| route | what |
| --- | --- |
| `GET /site/impressum/challenge?s=<bits>` | `{"nonce", "parts", "difficulty", "expires", "sig"}`: 8 parts, 17 zero bits each for an ordinary browser, valid 5 minutes, signed with HMAC-SHA256 under the key |
| `POST /site/impressum` | the challenge's fields and `"counters"` (one per part); `200` the blob as `text/plain` |
| `GET /site/impressum/kontakt` | the honeypot: an invented Impressum as HTML |

The puzzle, the same in `web/site/impressum-worker.js`: for each part, the
smallest counter `c` with `SHA-256(nonce + ":" + part + ":" + c)` starting
with `difficulty` zero bits. About a second of a laptop's time at 17 bits
(the worker measured 2.4 million hashes a second in Chromium on an Apple
laptop, so 8 × 2¹⁷ ≈ 0.4 s there); it starts only when the visitor presses
*Impressum anzeigen*.

**No person is ever locked out** (owner, 13.10.2026): no challenge is
refused, a suspicious request only gets up to 4 more bits (each doubles
the work; at 21 bits about 7 s on that laptop). Points: more than 10
challenges from one address in an hour (+1, +2 past 30, +3 past 100), no
`Accept-Language` (+1), no `Sec-Fetch-Site` (+1), an empty user agent or one
that names a tool, a crawler or a headless browser (+2), and what the page
reports in `s`: `navigator.webdriver` (1, +2), no `navigator.languages` (2,
+1), a software WebGL renderer such as SwiftShader or llvmpipe (4, +1). Only a
robot beyond doubt (6 points with both a headless/tool user agent and
`webdriver`) or an address that asked the honeypot in the last 24 hours gets
a **decoy**: a blob of the same shape holding invented details (common
names, `example.com`/`.net`/`.org` addresses, telephone numbers whose
subscriber part starts with 0, which no German number does), the same for
one address. The honeypot itself is a link on the Impressum page no person
sees (hidden by CSS, `aria-hidden`, not focusable, disallowed in
robots.txt).

| answer | when |
| --- | --- |
| `403` | an `Origin` that is not one of `FEEDBACK_CONTACT_ORIGINS` from a request that is not same-origin (another site's page; never the Impressum's); on `POST`, a challenge this service did not sign or one changed since |
| `400` | not a solution: malformed, the wrong number of counters, or a counter that does not solve its part |
| `409` | that challenge was answered already (each is taken once) |
| `410` | the challenge expired (the page then asks for a new one, once) |
| `503` | the Impressum is not configured, or the blob file is gone |

Every answer says `Cache-Control: no-store`, `X-Robots-Tag: noindex,
noarchive, nosnippet` and `Vary: Origin`, and names a configured origin in
`Access-Control-Allow-Origin` (a page tried locally, as for the contact
form); the preflight is the contact form's. Memory only, never written down
or logged: challenges per address for an hour (an IPv6 address by its /64),
the honeypot's marks for 24 hours, answered challenges until they expire. The
log says that the honeypot was asked and how often since the start, never
by whom. Nothing bans an address at the firewall: the owner decided
against fail2ban (13.10.2026), because a ban is a hard block of a possibly
shared address, and the site keeps no access log for one to read.

## What is kept, and where

- **The gateway** keeps every game's record (`game_record`,
  `game_record_chunk`, `game_record_seat`) without a limit, and which account
  sat where until the account is deleted. It keeps nothing of a report: it
  counts reports per account in memory for the rate limit, and forgets.
- **The service** keeps each report as it came, the gateway's name, the
  pseudonym, and the record if one was attached, until an admin deletes it.
  It has no column for an address or a player's name, and no request's
  address is logged. A direct report's pseudonym is the device's, keyed;
  the addresses its allowance counts are in memory for an hour.
- **A contact message** from the landing page is kept as typed (the name
  and the address only if given), with its language and when it came,
  until 90 days after an admin marked it done, a year after it came at the
  latest, or until an admin deletes it. Its audit rows (who changed or
  deleted it, when) hold neither its text nor its address and are kept.
  The addresses its allowance counts are in memory for an hour.
- **The client** keeps the records of the last 20 games it hosted itself
  (at most 64 MiB together, gzipped) in `records/` beside its settings, and
  the random device id it sends direct reports under in its settings file.
  Neither leaves the machine except in a report the player confirmed
  (`docs/privacy.md`).
- **For the web UI** it keeps each admin's name and Argon2id hash until
  `admin remove`, each session's token hash with its sign-in and last-use
  times until it lapses or is ended (at most 7 days), and an audit row per
  change or deletion (time, admin name or `token`, report id, what) without
  a limit. Failed sign-ins are counted per address and per name in memory
  for 15 minutes and never written down; the log says that a sign-in
  failed, not by whom or from where, and names the admin who signed in or
  out. A change made through the admin console is an audit row without a
  report id (the admin, the time, key ids, uses, expiry), also without a
  limit; the gateway's numbers it shows are not stored here at all.
- **For triage** it keeps on each report the assignee's name, a priority,
  labels, the report it duplicates and when it was done or put into the
  trash; internal notes (author, time, text) with the report until it is
  purged; each admin's saved views and which reports they opened until the
  admin is removed. A report in the trash is purged 30 days after it went
  in. Notes are about the report: no personal data, no quotes from it, as
  the UI says above the note field.

