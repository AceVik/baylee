# Reading and triaging reports

[Documentation](../README.md) › [Feedback](../feedback.md)

**What this is.** The **normative** report API and moderator interface.
**For** administrators and developers of the [web UI](../../web/feedback/README.md).

**In short.** A read token can list reports and download records.
Changes need an administrator. Keep the reporter anonymous when
investigating a complaint or opening a public issue.

## References in the text

`text` stays plain printable text and reads on its own: a card the player
named is written `[Lightning Bolt]` (the brackets the game log uses), a
player `[@steady 1]`, the name as the player saw it. What the text cannot
say rides in the free-form `client` object, so neither body changes and the
service checks nothing new:

```json
"refs": {
  "cards":   [{"text": "Lightning Bolt", "at": [5, 21], "card": 1234,
               "print": {"scryfall_id": "…", "lang": "en", "finish": "normal"},
               "face": 0, "object": 17, "zone": "stack", "owner": 1}],
  "players": [{"text": "steady 1", "at": [25, 36], "seat": 1}]
}
```

`at` is `[start, end)` in characters of `text`, brackets included; `card`
the registry index (the append-only ledger's, stable across builds);
`print` the printing; `object`, `zone` and `owner` only for a report
written at a table, `owner` and `seat` seat numbers as the view counts
them, never an account. A bracket naming nothing the client offered is not
a reference and has no entry; a report whose text names nothing has no
`refs` key, and its body is the bytes it was before references existed.
The client builds it (`client-core::bugreport::refs::refs_for`) from the
candidates the form offered: at a table only the seat's own view
(`refs::candidates`, never a library, another hand or a face-down card),
elsewhere the compiled pool. The admin UI draws each resolved reference as
a chip in its place in the text (a card linking to its Scryfall page, with
its picture on hover; a player as a seat), lists them under the text, and
leaves a bracket the client resolved to nothing, or whose range does not
say what the text says there, as the text the player wrote. A card's
picture is loaded by the admin's browser straight from Scryfall's image
host, never through this service (`docs/legal/images.md` §3; §"Headers"
below).

`scripts/server/feedback-direct.caddy` is the proxy's part: the service's
public routes (this one, the contact form and for now the intake), each body
bounded before the service reads it, no access log. The official site
(`scripts/server/feedback.caddy`) imports it and passes everything else to
the service, whose other routes each need a token.

## Reading

`GET /reports`, `GET /reports/{id}`, `GET /reports/{id}/record`

The read token or the admin token.

`GET /reports?…` lists newest first (`limit` 50, at most 200) under the
filters of §"Triage" (`crate::triage::Filter`): `status`, `kind` and
`priority` take several values, comma-separated; `q` finds the words of the
text or of a crash's message, a piece of the text (`%` and `_` literal) or
a piece of a report's id; `from` and `to` are days, `YYYY-MM-DD` in UTC,
both inclusive; `has_record` is `true` or `false`; `channel` is `gateway`
or `direct`; `source` is a source, `none` for reports without one, or
either after `!` for all the others (`source=!llm-seat` hides the
language-model seats' reports, those without a source included), 1–64
characters without a control character. A report in the trash is listed
only under `trash=true`. A malformed filter is `400`.

`channel` says how a report came (`gateway`, or `direct`: unauthenticated,
[direct reports](service.md#straight-from-a-client)); `record_origin` who wrote
its record (`gateway`, or `client`: unverified), `null` without one;
`source` what sent it, as the client's `source` says (`llm-seat` for a
language-model seat once its reports land, `docs/llm-seat.md`), its first 64
characters, `null` without one. Only a non-empty string is a source: a
number, an object or `""` reads as none. It is kept in a column of its own
beside `client` (`m0008_source`), so the list and its facets never unpack
`client`. The filter matches it exactly, case and spaces included; a source
a client named `none` or with a leading `!` is shown but cannot be picked by
name, since those are the filter's own words. The client's word, unchecked:
a filter to sort by, never a proof of where a report came from. The web UI
says all three beside the report, and the facets count the sources
(`sources`, `null` for none).

```json
{
  "total": 12,
  "reports": [{
    "id": "…", "created_at": "…", "updated_at": "…",
    "gateway": "eu", "gateway_name": "Baylee EU", "gateway_url": "…",
    "gateway_version": "0.1.0-beta.1+build.42 (3f9a1c7e21)",
    "reporter": "5bdc…", "kind": "bug", "status": "new",
    "text": "…", "game_id": "…",
    "has_record": true, "record_complete": true, "record_bytes": 21606,
    "channel": "gateway", "record_origin": "gateway", "source": null,
    "issue_number": 311,
    "issue_url": "https://github.com/AceVik/baylee/issues/311",
    "assignee": "vesper", "priority": "high", "labels": ["lands", "ui"],
    "duplicate_of": null, "signature": null, "revision": 4,
    "done_at": null, "deleted_at": null, "seen": false, "notes": 1
  }]
}
```

The triage fields are §"Triage"'s; over the token routes `seen` is always
`false`, and no note is shown.

`issue_url` is made from `issue_number` (an issue of `AceVik/baylee`), never
stored as typed. Both are `null` for a report linked to no issue.

`GET /reports/{id}` is one report with its `client` object as well.
`GET /reports/{id}/record` is the game record as stored: `application/gzip`,
JSON Lines inside (`zcat` reads it), its writer in `X-Record-Origin`
(`gateway` or `client`); `404` when the report has none. It
replays with `baylee_gamehost::record::replay` on the build its header names.

### Changing and deleting: `PATCH /reports/{id}`, `DELETE /reports/{id}`

The admin token. `PATCH` takes `{"status": "new" | "triaged" |
"in_progress" | "resolved" | "wont_fix" | "duplicate"}` and answers the
report; `DELETE` answers `204`, and `404` for a report that is not there.
The token's `DELETE` is final, wherever the report is: the UI's moves it
into the trash (§"Triage"). Each change and each deletion is written to the
audit (`feedback_audit`) under the actor `token`.

## Triage

What an admin decides about a report, beside its status
(`crates/baylee-feedback/src/triage.rs`, migration `m0007_triage`):

- **Assignee:** the admin who looks after it, by name, or nobody.
- **Priority:** `critical`, `high`, `normal`, `low`, or none.
- **Labels:** at most 16, each lowercase letters, digits and dashes, 1–32
  characters; kept sorted, once each.
- **Duplicate of:** the report it duplicates. Marking one sets the status
  `duplicate` and unmarking it `triaged` (unless the change names
  another); leaving that status clears it. The original is never a duplicate itself: one level only, and
  a report that becomes a duplicate hands its own duplicates on to its
  original, so no chain or cycle forms.
- **Revision:** every change moves it on. A change may name the revision
  it was made against (`expected_revision`); another one is `409`, so two
  admins never overwrite each other unseen. A change that changes nothing
  writes nothing: no revision, no audit line.
- **Done:** `done_at` is set when a report enters `resolved`, `wont_fix` or
  `duplicate` and cleared when it leaves them.
- **Signature:** a crash's message with its numbers taken out and its file
  without line numbers, hashed (MD5, a grouping key, nothing secret), so the
  same crash is one group (`GET /ui/api/crashes`).
- **The trash:** deleting in the UI sets `deleted_at`; the report leaves
  every list but the trash, can be restored, and is purged from there by an
  admin or by itself after **30 days** (`triage::TRASH_DAYS`, swept before
  the list is read; the audit names the actor `sweep`).
- **Notes:** internal, admins only, 1–4000 characters, each with its author
  and time; only its author removes one. They are rows of their own, not
  audit lines, and go with the report when it is purged.
- **Opened:** which reports each admin has opened (`feedback_seen`), for the
  unread marker and `unseen=true`.
- **Saved views:** an admin's named lists (at most 50), a name and the list's
  query string, checked as the list would read it.

Additional [list filters](#reading) include `assignee` (a name or `none`), `label`,
`signature`, `duplicate_of`, `trash`, `unseen` (the UI only), `sort`
(`received`, `changed`, `priority`, `status`, `kind`, `reporter`,
`gateway`) and `dir` (`desc`, `asc`).

## The web UI

`https://feedback.baylee.app/` is a page for admins to triage reports
on: a filtered, paged list, one report with everything it carries, and
§"Triage": status, priority, assignee, labels, duplicates, notes, its
GitHub issue, and the trash. The page is built from `web/feedback`
(React, TypeScript; `web/feedback/README.md`) into static files the service
serves itself from `FEEDBACK_WEB_DIR`. Unset, the service serves no page and
`/` stays `404`; a directory without an `index.html` refuses to start.

What the list does (the README and the `?` key have the keys): views
(inbox, open, mine, unassigned, done, all, trash) with their counts;
search, several statuses, kinds and priorities, assignee, label and the
other filters in the URL, each counted under the rest and shown as a pill;
sortable columns, page numbers and sizes; saved views kept on the service;
crash groups; a drawer that opens a report beside the list; a selection
changed in one request (`POST /ui/api/reports/bulk`: all of it or none of
it, an audit row per report and part); the trash with an undo; a quiet
refresh every 30 seconds that announces new reports instead of moving the
rows; an export of the selection made in the browser, or of all that
matches (at most 5000) by the service; and an unread marker per admin,
kept by the service. One report's page steps to the previous and next of
the list it was opened from (`j`, `k`).

### What the moderator sees

**Keep the reporter anonymous.** The gateway sends an HMAC. The console
offers no lookup from that value to an account. Identifying the sender
of [a reported chat message](gateway.md#a-reported-chat-message) is a
separate moderation action. See [privacy](../privacy.md).

The browser derives two words, a hue and a four-character prefix from
the [pseudonym](../../web/feedback/src/reports/alias.ts). The same
pseudonym gives the same alias. [Credit submissions](gateway.md#retrying-a-submission-for-credit)
use a fresh pseudonym for each request.

**Its words** are Project Fluent files, one per language,
`web/feedback/locales/<lang>/feedback.ftl` (English and German today). The
page speaks the browser's language when it has a file for it, else English;
the sign-in form is English only. English decides which messages exist and
which arguments each takes, and the UI's tests refuse a language that lacks
a message or reads other arguments; `docs/client/translations.md` has the
rules and the German glossary, `web/feedback/README.md` §"Its words" how the
UI reads the files.

### Admins: `baylee-feedback admin …`

Admins are kept in the service's database and are made only on the server,
by the binary:

```sh
baylee-feedback admin add <name>      # the password is one line of stdin;
                                      # on a terminal it is asked twice, unechoed;
                                      # prints the admin's TOTP secret once
baylee-feedback admin totp <name>     # a new TOTP secret, every session ended
baylee-feedback admin remove <name>   # and every session they hold
baylee-feedback admin list            # name, since when, sessions
```

with `FEEDBACK_DATABASE_URL` set (on the server: `sudo -u … env $(cat
/etc/baylee/feedback.env) /opt/baylee/bin/baylee-feedback admin add vesper`).
A name is 1–64 letters, digits, `.`, `-`, `_`; a password at least 12
characters. Passwords are kept as Argon2id. No route makes, lists or
removes an admin.

**A second factor for every admin.** `admin add`
prints an `otpauth://` address and the base32 secret once, on the server's
terminal, for an authenticator app (`crates/baylee-feedback/src/totp.rs`:
RFC 6238, HMAC-SHA-1, 30-second steps, six digits). An admin without a
secret cannot sign in: after the migration that brought it (`m0009_totp`),
each existing admin is given one with `admin totp <name>` before they can
sign in again. `admin list` says who has one.

### Signing in and sessions

`POST /ui/api/login` `{"name", "password", "code"}` answers `200 {"name"}`
and sets the session cookie; a wrong password, a wrong or reused code, an
admin without a second factor and an unknown name get the same
`401 {"error":"wrong name, password or code"}` after the same Argon2 run. A
code is taken for the current 30-second step and one either side, and only
for a step later than the one the admin's last code was used for, so no
code works twice.

- **The session** is a random 256-bit token in the cookie
  `__Host-baylee-feedback` (`HttpOnly; Secure; SameSite=Strict; Path=/`),
  kept in `feedback_session` only as its SHA-256. It ends after **2 hours**
  unused or **12 hours** after sign-in, whichever comes first; each request
  moves the first clock. `POST /ui/api/logout` deletes it in the database,
  and removing the admin deletes all of theirs. Lapsed sessions are deleted
  when they are next shown and at every sign-in. This cookie is the
  service's own UI talking to its own origin; the gateway's no-cookie rule
  is the gateway's.
- **Limits:** 10 failed sign-ins per address and 5 per name in 15 minutes;
  past either, `429` with `Retry-After`, the right password included. The
  counts are in memory only and a restart forgets them. Behind a proxy set
  `FEEDBACK_TRUSTED_PROXIES` to its address(es), or every sign-in counts
  under the proxy's: the limiter then reads `X-Forwarded-For` from the
  right, as the gateway does.
- **CSRF:** every changing `/ui/api` request (sign-in and sign-out included)
  must carry `X-Baylee-CSRF: 1` and an `Origin` whose host is the request's
  `Host`, and must not be marked `Sec-Fetch-Site` other than `same-origin`;
  otherwise `403`. A form on another site can send neither header, and a
  cross-site `fetch` that tries is preflighted and never allowed (there is
  no CORS).

### The UI's routes: `/ui/api/…`

A live session, and nothing else: the read and admin tokens open none of
these, and a session opens none of the token routes. Without one, every
route below is `401`.

| route | what |
| --- | --- |
| `GET /ui/api/me` | `{"name", "gateway_admin"}`: the second says whether the admin console is configured (below) |
| `GET /ui/api/reports?…` | the list, with the filters above |
| `GET /ui/api/reports.csv?…` | the list as CSV, at most 5000 rows, the `client` part left out but its build; a cell that would start a formula is prefixed with `'` |
| `GET /ui/api/reports/{id}` | one report with `client` and `note_list` |
| `GET /ui/api/reports/{id}/record` | the record, as a download |
| `GET /ui/api/reports/{id}/audit` | `[{"at", "actor", "action", "detail"}]`, oldest first; kept after the report is purged |
| `GET /ui/api/reports/{id}/neighbours?…` | `{"previous", "next", "position", "total"}` of the report in the list the filter makes; `position` `null` when it is not in it |
| `PATCH /ui/api/reports/{id}` | `{"status"?, "issue"?, "assignee"?, "priority"?, "labels"?, "duplicate_of"?, "expected_revision"?}`: a part left out stays, `null` clears it, `labels` is the whole set; `409` on another revision; answers the report |
| `DELETE /ui/api/reports/{id}` | into the trash, `204` |
| `POST /ui/api/reports/{id}/restore`, `…/purge` | out of the trash, or deleted for good from it; `404` where it is not |
| `POST /ui/api/reports/{id}/notes` `{"text"}`, `DELETE …/notes/{note}` | a note added, or removed by its author; both answer the notes |
| `POST /ui/api/reports/bulk` | `{"ids": [≤ 200], "change": {…}}` (as `PATCH`, with `labels_add` and `labels_remove` for `labels`, no revision) or `{"ids", "action": "trash" \| "restore" \| "purge"}`; one transaction; `{"changed"}` |
| `POST /ui/api/seen` | `{"ids": [≤ 500], "seen"}`: opened by this admin, or not; `204` |
| `GET /ui/api/facets?…` | `{statuses, kinds, gateways, reporters, assignees, priorities, labels, channels, total}`, each `[{"value","count"}]` under the filter but its own dimension (`value` `null` for nobody assigned or no priority); the 50 busiest reporters |
| `GET /ui/api/crashes?…` | the crashes the filter matches by signature: `[{"signature", "count", "open", "first", "last", "latest", "message", "location"}]`, at most 100 |
| `GET /ui/api/views`, `POST` `{"name", "query"}`, `DELETE /ui/api/views/{id}` | this admin's saved views; a name saved again replaces its query |
| `GET /ui/api/admins` | every admin's name, for assigning |
| `GET /ui/api/stats` | `{"days": 30, "rows": [{"day", "kind", "count"}]}`: reports per UTC day and kind over the last 30 days, by day then kind, for the overview's chart of bugs and crashes; counts only |
| `POST /ui/api/login`, `POST /ui/api/logout` | above |
| `/ui/api/admin/…` | the admin console, below |
| `/ui/api/contact…` | the landing page's contact messages, above |

The UI links an issue by number and opens GitHub's own "new issue" page;
the admin submits it there. The service holds no GitHub token and never
calls GitHub. **What goes into that public issue** is
only a neutral technical summary the admin writes themselves, in a field
that is empty until they do and says "no personal data, no quotes from the
report", a neutral category (bug, crash, improvement, feedback, other; the
report's kind until changed) and the build. Never the player's text, their
pseudonym, the client's details, the gateway, the arrival time, the report's
id or a link back to it: the service's address and a report id (a UUIDv7,
which carries when the report came) tell a stranger nothing they need, and
the way back runs inside the service, where the report keeps the issue's
number. Until a summary is written there is no link to open
(`web/feedback/src/github.ts`; `e2e/triage.spec.ts` holds the issue URL to
no report text).

## The admin console

`/ui/api/admin/…`

The UI's admin area shows one gateway: its **Overview** (`/admin`:
headline numbers, a month of days as charts, the reports' bugs and crashes
among them, the open tables, every count, whether the gateway and this
service answer, with their builds, and the latest changes made through the
console, `GET /ui/api/admin/audit`, read with each refresh; until the open
beta that list stood on the Beta keys page), **Live** (`/admin/live`: who is online
and where, every waiting and running table with its chairs, the agents,
and the server's last hour: CPU, memory, disk, network, requests, sockets,
uptime and each engine process on that machine, as `GET /admin/metrics`
samples it, `docs/protocol/administration.md` §"The admin console"; every 5
seconds), **Sets** (`/admin/sets`: how far the pool is through each set in
release order, from the gateway's ledger and compiled pool;
`/admin/sets/{code}`: one set's cards, each a chip to its Scryfall page with
its picture on hover from Scryfall's host, as a report's card chips are,
`docs/legal/images.md` §3), **Accounts** (`/admin/accounts`: searched,
filtered and sorted in the query string; `/admin/accounts/{id}`: one
account, its decks and latest games), **Blocked cards** (`/admin/cards`: a
card of the gateway's pool found by name and blocked without an end or until
a moment, with a reason the players are told; the blocks in force, each
lifted; the earlier ones; `docs/protocol/orders.md` §"Blocked cards") and
**Baylee Central** (`/admin/central`: the gateway's link to Central, a token
made on baylee.app pasted and removed, `docs/central-login.md` §"Linking a
gateway with a token"), so the owner needs a shell for none of it.
A sidebar on a wide screen, a tab bar at the bottom of a phone. The
service passes each request on to the gateway's admin console
(`docs/protocol/administration.md` §"The admin console") with the gateway's
token, which the browser never sees:

| route | what |
| --- | --- |
| `GET /ui/api/admin/stats` | the gateway's `GET /admin/stats`, as it answers |
| `GET /ui/api/admin/central` | the gateway's `GET /admin/central`: its link to Baylee Central, never more of a token than its last four characters |
| `PUT /ui/api/admin/central/token` | `{"token"}`, read into that field and written out again: the gateway checks the token with Central, keeps it and uses it; an audit row without the token |
| `DELETE /ui/api/admin/central/token` | the gateway forgets its pasted token and is unlinked |
| `GET /ui/api/admin/live` | the gateway's `GET /admin/live` |
| `GET /ui/api/admin/metrics` | the gateway's `GET /admin/metrics`: the last hour of server samples (`docs/protocol/administration.md` §"The admin console") |
| `GET /ui/api/admin/sets` | the gateway's `GET /admin/sets`: how far the pool is through each set |
| `GET /ui/api/admin/sets/{code}` | the gateway's `GET /admin/sets/{code}`, the code lower-cased; `400` unless it is one to eight letters and digits |
| `GET /ui/api/admin/accounts` | the gateway's `GET /admin/accounts`; the query is read into `q`, `tag`, `kind`, `sort`, `online`, `offset`, `limit` and written out again (anything else `400`); `tag` is one exact tag, a chat report's sender |
| `GET /ui/api/admin/accounts/{id}` | the gateway's `GET /admin/accounts/{id}`; `400` for an id that is not a UUID |
| `DELETE /ui/api/admin/accounts/{id}` | the gateway's `DELETE /admin/accounts/{id}`: the account deleted as its player's own deletion does (beta.8) |
| `PUT /ui/api/admin/accounts/{id}/ban` | `{"reason", "until"?}`, read into those two fields and written out again; `DELETE` the same path lifts the ban (beta.8) |
| `POST /ui/api/admin/games/{id}/close` | `{"reason"}`: the gateway ends the running game through its engine, or closes the waiting room or draft; `202` (beta.8) |
| `GET /ui/api/admin/cards/search?q=` | the gateway's `GET /admin/cards/search`; `q` is read and written out again (anything else `400`) |
| `GET /ui/api/admin/cards/blocks` | every card block, newest first, as the gateway lists them |
| `POST /ui/api/admin/cards/blocks` | `{"index", "reason", "until"?}` (`until` RFC 3339; absent for no end); `201` with the block; `409` when the card is blocked already |
| `DELETE /ui/api/admin/cards/blocks/{id}` | lifts one: `204`, or `404` for no block still in force |
| `GET /ui/api/admin/audit` | the 50 latest changes made here, `[{"at", "actor", "action", "detail"}]`, newest first |
| `GET /ui/api/admin/auth-mode` | the gateway's `GET /admin/auth-mode`: who it lets in, where that comes from, whether it is connected to Baylee Central |
| `PUT /ui/api/admin/auth-mode` | `{"mode"}`, one of `guests`, `central`, `mixed`, read and written out again (anything else `400`); the gateway's answer as it is, `409` while its `BAYLEE_AUTH_MODE` sets the mode; audited as `gateway.auth_mode.set` with the mode |

- **Who.** A live session on every route (`401` without), and on those
  that change something the CSRF rule above too (`403`). The read and admin
  tokens open none of them.
- **Configured by** `FEEDBACK_GATEWAY_ADMIN_URL` (`http://127.0.0.1:28767`)
  and `FEEDBACK_GATEWAY_ADMIN_TOKEN` (the gateway's `BAYLEE_ADMIN_TOKEN`),
  both or neither, else the service refuses to start; the token has 32
  characters at least and is none of the service's own tokens or its direct
  key. Unset, the routes answer `404` and the Overview tab is not drawn.
- **What reaches the gateway.** The service builds every request itself: a
  body is read into the fields the gateway takes and written out again
  (anything else is `400` here), an id must be a UUID, and only `Authorization` (the
  service's token) and `X-Baylee-Admin` (the signed-in admin's name) are
  sent, never the cookie or `Origin`. Proxy settings in the environment and
  redirects are ignored, so the token goes to that address and nowhere else.
- **What comes back.** The gateway's answer and status as they are, with
  three exceptions: a gateway refusing the token (`401`, `403`) is `502`
  here, never a `401` that the UI would read as "signed out"; its limit
  (`429`) is `503`; a gateway that does not answer is `502`.
- **Audit.** Every change that succeeded is a row in `feedback_audit`
  without a report (action `gateway.card.block` with the card's name and
  index, the end and the block's id, or `gateway.card.unblock` with the
  id; never the reason) and an `info` line in the log; the gateway logs its
  own line too. A block's reason may name a person, so it is kept only at
  the gateway. Rows from the closed beta (`gateway.invite.create`,
  `gateway.invite.revoke`: ids, uses and expiry, never a key or a note)
  stay and are listed as any other. The acts on an account or a game
  (beta.8, `crates/baylee-feedback/src/moderation.rs`) are rows too:
  `gateway.account.password.reset`, `gateway.account.ban` (with the ban's
  end), `gateway.account.unban`, `gateway.account.delete` and
  `gateway.game.close`, each with the account's or game's id; never the
  password, nor a ban's or game's reason, which may name a person and is
  kept only on the account row (the ban's) or nowhere (the game's).
- **The page.** Mobile first (one column on a phone, 44 px targets, safe-area
  insets, a sticky bar that lifts off the page as it scrolls), light and dark
  as the system says, English or German as the browser asks, WCAG 2.1 AA
  (its design tokens and how they are held to it: `web/feedback/README.md`
  §"Its look"). The numbers are
  asked again every 15 seconds while the page is visible and not while it
  is hidden. New keys are shown once with Copy, Copy all and, where the
  browser has it, Share; there is no invite link, because the client takes
  a key only typed into its sign-up form. Revoking asks once more, and so
  do blocking and unblocking a card.
- **Acting on an account or a game** (beta.8, `src/admin/Moderation.tsx`).
  An account's page has *Act on this account*: **Reset password**
  (registered accounts only; asks first, then shows the new password once
  in a dialog with Copy and says it is not shown again), **Ban** (a reason,
  shown to the player, and an end: a moment in the browser's time zone,
  sent in UTC, or permanently; asks in its form) or **Lift ban** while one
  holds (asks first), and **Delete account** (its handle typed out before
  the button wakes; then back to the list). The page shows a ban in force
  with its end, its admin and its reason, and a reset still to be finished.
  A running table on Live has **End game** (a reason, prefilled, shown to
  the players; asks in its dialog), a waiting room and a draft **Close
  table**, and any other table that waits says why it has neither. Every dialog is the browser's own
  `<dialog>`: focus held inside, Escape cancels.

### Hosted models

`/ui/api/admin/llm/…`

The **Models** pages: which seat agents are connected, which profiles each
runs, their state, games, spend against caps, key kept or not; and the
changes, passed on to the gateway's `/admin/llm/…`
(`docs/protocol/seats.md` §"Hosted language-model seats"), each as the
gateway answers it:

| route | gateway route |
| --- | --- |
| `GET /ui/api/admin/llm/seathosts` | `GET /admin/llm/seathosts` |
| `GET /ui/api/admin/llm/profiles` | `GET /admin/llm/profiles` |
| `PUT /ui/api/admin/llm/seathosts/{host}/profiles/{id}` | `PUT /admin/llm/seathosts/{host}/profiles/{id}`; the body is read into a definition (`label`, `vendor`, `enabled`, `max_games`, `caps`, `canary`, `fallback`, `profile`) and written out again; a `fallback` that is not 1–64 of `A-Za-z0-9._-` is `400` here, every other refusal is the seat agent's sentence, passed back |
| `DELETE /ui/api/admin/llm/seathosts/{host}/profiles/{id}` | `DELETE …` |
| `POST /ui/api/admin/llm/seathosts/{host}/profiles/{id}/enabled` | `{"enabled"}` |
| `POST /ui/api/admin/llm/seathosts/{host}/profiles/{id}/probe` | — |
| `POST /ui/api/admin/llm/seathosts/{host}/profiles/{id}/key` | `{"key": "…" \| null}`; write-only |

`{host}` and `{id}` must be 1–64 of `A-Za-z0-9._-` (`400` otherwise). The
key is held in this service's memory for the request only: it is in no
row, no log line, and an error naming it is never passed back; the page
shows only `key: kept/absent` from the listing. Every change that
succeeded is a `feedback_audit` row, action `gateway.llm.profile.write`,
`.delete`, `.enable`, `.disable`, `.probe`, `gateway.llm.key.set` or
`.delete`, detail `<host>/<id>` and nothing else.

The page (`/admin/models`) asks again every 5 seconds while visible: the
seat agents (connected, local, load against capacity), each profile once
with a row per seat agent holding it (state with "until", games, spend
against caps, key, last error, the fallback it names and, while new games
start there, "new games on …"), its actions (switch, probe, edit, key,
delete), an assignment grid (ticking copies a definition to a seat agent
with `PUT`, never a key; unticking deletes there), and the `gateway.llm.*`
audit rows. Deleting, unassigning and forgetting a key ask once more. The
key field is a password field, cleared as it is sent.

The editor (add or edit a profile) has a box with a one-line hint for
every value an admin sets, in four sections: the profile (label, vendor,
enabled, canary); games and fallback (`max_games`, from which new games
start on the fallback, and the fallback profile: none, or an API profile
of the same seat agent and vendor; `docs/protocol/seats.md` §"A fallback profile"); the budget per game
(`game_usd`, `game_tokens`, `game_calls`, the price in and out, which are
fields of the profile and are written into it); and the four caps of the
profile's spend book. The rest of the profile (provider, model, address,
answer mode, effort, …) stays a JSON box in the settings file's format,
shown without the fields the boxes own. Save asks once more ("games already
running keep what they started with"), and a refusal of the seat agent
(`definition_fault`, `definitions_fault`) stands in the editor in its own
words. Keys stay write-only, through *Key…*.

**Who may seat each model** (`docs/protocol/seats.md` §"Who
may seat which model"). Per profile id a policy, `registered`, `listed` or
`nobody`, the default mark, and the list of accounts a `listed` profile
admits:

| route | gateway route |
| --- | --- |
| `GET /ui/api/admin/llm/access` | `GET /admin/llm/access` |
| `GET /ui/api/admin/llm/access/{id}` | `GET /admin/llm/access/{id}` |
| `PUT /ui/api/admin/llm/access/{id}` | `{"policy", "default_for_registered"?}`, read into those two fields and written out again |
| `POST /ui/api/admin/llm/access/{id}/allow` | `{"accounts": [<uuid>…]}`, 1–200 UUIDs, read and written out again |
| `POST /ui/api/admin/llm/access/{id}/disallow` | the same |
| `GET /ui/api/admin/accounts/lookup?q=` | `GET /admin/accounts/lookup?q=`: the list editor's type-ahead |

Each change wants the session and the CSRF proof, as every change here
does. A change that succeeded is a `feedback_audit` row,
`gateway.llm.access.policy` with the detail `<id>: <policy>` (and whether
it became or stopped being the default), or `gateway.llm.access.allow` /
`.disallow` with `<id>: <account ids>`; never a username, display name or
handle. The page's panel lists every profile a seat agent reports or a
policy names, with its policy (`not set: nobody` for a profile no admin has
opened), how many accounts are on its list, the default mark, and whether a
seat agent reports it now. *Manage access* opens a dialog: the policy as
three choices, the default mark (which selects `registered`), and the
list: a type-ahead (two characters at least, asked 250 ms after the last
key, ↑/↓ and Enter, at most ten registered accounts, those already on the
list shown and not pickable), the accounts about to be added and taken off
as chips, the list itself filtered, ordered by name or by when they were
added, and taken off one by one or all selected at once. *Save…* shows
what will change and asks before anything is sent; a change stops no
game and no chair already ordered.

Several gateways are not configured yet: the routes would take a
`?gateway=<name>` and the two settings a list of `name=url` pairs, as
`FEEDBACK_GATEWAY_TOKENS` does.

## Headers

Every answer of the service, page, file or JSON, carries
`Content-Security-Policy: default-src 'self'; script-src 'self'; style-src
'self'; img-src 'self' data: https://cards.scryfall.io; font-src 'self';
connect-src 'self'; object-src 'none'; base-uri 'none'; form-action
'self'; frame-ancestors 'none'` (`data:` images for a report's screenshot,
which is a PNG in the report; `cards.scryfall.io` for the picture of a card
a report names or a set lists, which the admin's browser fetches from
Scryfall itself and this service never touches, `docs/legal/images.md` §3 —
an image source only, as `connect-src` stays `'self'`), `X-Frame-Options:
DENY`, `Referrer-Policy: no-referrer` (so Scryfall sees a card id and
nothing of a report),
`X-Content-Type-Options: nosniff`, and same-origin opener and resource
policies. JSON is `Cache-Control: no-store`. Files under `assets/` (named by
their hash) are `public, max-age=31536000, immutable`, the rest `no-cache`.
A path with no extension that names no file is the UI's own route and gets
`index.html`; `/ui/api`, `/reports`, `/intake` and `/health` never do. A
path with `..`, `.`, a backslash or a NUL, raw or percent-encoded, is
refused, and a file reached through a link out of the directory is not
served.
