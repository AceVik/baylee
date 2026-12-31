# Reports through a gateway

[Documentation](../README.md) › [Feedback](../feedback.md)

**What this is.** The **normative** request and forwarding rules. **For**
gateway developers and operators choosing a report destination.

**In short.** Authenticate the sender before attaching a game record.
A seat using a host's ticket can report only its own game. Chat reports
always need the feedback service, even when Central takes other reports.

## The gateway

`POST /reports`

Signed-in players only (`Authorization: Bearer <session>`), guests included.
The body retains the previous shape when the optional retry ID is absent.

```json
{
  "kind": "bug" | "improvement" | "feedback" | "crash" | "other",   // a gateway also sends "chat"
  "bughunter_request_id": "…", // optional UUIDv7, only for a disclosed account bug
  "text": "…",                 // at most 20000 characters
  "game_id": "…" | null,        // the game the report is about, if any; at most 128 characters
  "client": { … },              // anything the client wants to say; at most 2 MiB serialized
  "local_record": {             // optional: the record of a game the client hosted itself
    "complete": true | false,
    "gzip_base64": "…"          // at most 4 MiB of gzip
  }
}
```

### Retrying a submission for credit

Only a manual `bug` sent under an eligible Central login at the official
gateway can carry `bughunter_request_id`. The client shows the account
notice before sending and uses one lowercase hyphenated UUIDv7 for the
submission, retaining it for a retry. The ID goes beside the body fields
and never inside `client` or the record. A malformed ID or a request for
credit through an ineligible route, account or category is a bad request.
The ordinary flow remains available without the field, including for
older clients. Unknown caller-supplied identity fields confer no authority.

The official gateway authenticates the bearer and obtains the admission SID
from its live Central session. Only the authenticated official bridge sends
`bughunter: {sid, request_id}` in `POST /v1/reports`, as two 16-byte arrays.
The gateway keeps these values out of the attachment encoder, uploaded
parts and response. These submissions use a distinct HMAC alias scoped to
one account and request. The stable alias on earlier reports never travels
beside this proof.

Central checks the admission and eligible account again. The first accepted
submission determines its time. From **1 January 2027, 00:00 Europe/Berlin**
(`2026-12-31T23:00:00Z`) each such submission counts once. The same retry
ID is used before the cutoff too, so a retry across midnight cannot count
an earlier submission again. Closed, rejected or duplicate triage statuses
leave the counter unchanged. A new submission about the same issue and a
technical retry are different operations. This path never credits anonymous
or earlier submissions.

Section 3 of Central's privacy policy covers a separate 2026 starting
count. A human account holder can request one manually confirmed count.
It becomes visible at the same cutoff, cannot be edited and disappears
only with the account. It creates no link to the reports.

Deploy Central's matching intake and database migration first, then the
gateway, then the client. A Central release unaware of the proof rejects
the new metadata. Do not retry by dropping the proof or switching sinks.

### Attachments and responses

The optional `client.assistant_review` object holds an `explanation`
(plain text up to 1,200 characters) and a `possible_misunderstanding`
boolean. Like the rest of `client`, anyone can fabricate it. Keep it
separate from human remarks. Never use it to classify, suppress, award or
execute anything. The normal client object carries it on either route.

Every attachment a report can carry (system details, the table, the game
log, settings, the picture of the Baylee window, and a local record) starts
selected when the form opens. The player can untick any
of them before sending, and only what is still ticked is sent
(`docs/privacy.md` §"Reports and crash reports (#309, #310, #314)").

In a manual report, `client.system.runtime` summarizes the moment the sheet
opened. It shares the System checkbox. `frames` uses up to 240 recent Bevy
frame intervals, restarting after a pause over two seconds and requiring at
least 20 frames. FPS is the reciprocal of the mean interval. The summary
includes the 95th percentile in ms and count of frames at least 50 ms long.
Frame caps and deliberate idle pacing count too. `card_textures` describes
decoded texture accounting and the current budget in MiB, plus the resident
handle count. It measures neither all GPU memory nor the disk cache.
`safe_margins_xy` reports only whether each axis has a content inset.
Unavailable readings are omitted. The settings attachment separately lists
recognized bindings and selected display and automation preferences. Its `chat`
says how the chat stands: what is wrong with its session, how many lines wait,
were not sent or not opened, and what the last "Check chat" found at each step.
It carries no name, tag, id or text.

### A local game's record

`local_record` is a game the client ran in its own process (against the
house), which no gateway keeps a record of: the client writes the same
JSON Lines a hosted game's engine does (`baylee_gamehost::record`) and
attaches it only when its box is ticked for that report (ticked at each
opening of the form; the player may untick it, and the confirmation names it). The gateway
cannot vouch for it and does not pretend to: it checks that it is base64
of something that starts as gzip and is at most 4 MiB, and passes it on
marked `record_origin: "client"`. A report carries a `game_id` or a
`local_record`, never both.

### Responses from the service route

| answer | when |
| --- | --- |
| `201 {"report_id": "…"}` | the service took it; the id is the service's |
| `400` | not JSON, an unknown `kind`, invalid or ineligible `bughunter_request_id`, no `text`, `client` not an object, `game_id` over 128 characters, a `local_record` beside a `game_id`, or one that is not base64 of gzip |
| `401` | no session, or not a live one |
| `413` | `text` over 20000 characters, `client` over 2 MiB, a `local_record` over 4 MiB, or the body over 7.58 MiB |
| `429` | the account has sent its budget of reports in the last hour: 64, or what the operator set (`BAYLEE_REPORTS_PER_HOUR`, below); one the service did not take (`502`) is not counted |
| `502` | the service did not take it (unreachable, refused, or no `report_id`); also a `local_record` the service found is no game record |
| `503 {"error":"reports are not configured"}` | `BAYLEE_FEEDBACK_URL` is not set |

### What the gateway forwards

- `gateway`: `{name, url, version}`: `BAYLEE_GATEWAY_NAME`,
  `BAYLEE_PUBLIC_URL` (either may be `null`) and the build
  (`baylee_build::short`).
- `reporter` for ordinary reports is a pseudonym, HMAC-SHA256 of the account
  ID under `BAYLEE_FEEDBACK_KEY`, in hex. Without a separate key the gateway
  derives one from `BAYLEE_FEEDBACK_TOKEN`, so rotating the token then
  renames every reporter. Reports with a live session proof use a different
  alias for each submission.
- `kind`, `text`, `game_id` and `client` as the player sent them.
- `record`: when `game_id` names a game the reporter sat at, that game's
  record (`docs/protocol/records.md` §"The game record") as
  `{complete, gzip_base64}`; otherwise `null`. A player never gets another
  table's record attached by naming it. It reaches the moment of the report.
  For a game that goes on, the gateway first asks the game's engine
  for what it has not sent yet and waits, at most 3 s, until that is stored
  (`docs/protocol/records.md` §"The game record"), so played again the
  record ends on the state the game was in when the report arrived.
  `complete` says whether the game's end is in it, and is `false` for every
  report filed while the game goes on; it does not say whether the record
  reaches the report. Only an engine that did not answer in time leaves the
  record short of the report, and the gateway logs that it went without: one
  of this build that was merely slow has sent everything older than 30 s by
  itself, and an older or a stuck one leaves the record where its last piece
  did. With a `local_record`, that record instead, as the client sent it.
- `record_origin`: `"gateway"` for a record the gateway kept, `"client"`
  for a `local_record`. A service from before this field ignores it and
  would file a client's record as the gateway's, so deploy the service
  before the gateway.

The gateway adds no name, username, address, session token or IP. The client
decides what goes into `client` and says so to the player (`docs/privacy.md`).

A language-model seat's bridge sends its model's reports of rules or engine
errors here too, **one bug per report**, under the seat's own session,
with the seat's own game log as
`client.log`, in the shape the desktop client sends its log in: the
reporter "You", every other seat `P1…Pn` as the model knew them, the
oldest lines left out where `client` would pass 2,000,000 bytes and
`client.log_omitted` saying how many (`docs/llm-seat.md` §"Reports and
lookups"). They are a model's claims: triage reads them as it reads a
player's, against the Comprehensive Rules and the Oracle. The seat's
account sat at the game (a host's own chair handed to its bridge,
`--host-chair`, too: the account's own chair in `game_record_seat`), so
the record is attached as to a player's report; the seat attaches no
record of its own. A chair taken on its host's ticket has no session and
sends its game's reports on its seat token instead, all in one (below).

The fields triage sorts such a report by are flat in `client` (what the
seat checked, never the model's say-so; `docs/llm-seat.md` §"Reports and
lookups" has each one's exact meaning):

| field | values |
| --- | --- |
| `client.source` | `llm-seat` (a model playing a seat), `llm-trainer` (a model watching the trained AI play one) |
| `client.report.kind` | `rules_error`, `card_text_mismatch`, `missing_option`, `illegal_option`, `wrong_outcome`, `display_text`, `other`, or the seat's `unverified`: no quote of three words or more of a card's rules text as the model was told it and no rule number spelt as one (`docs/llm-seat.md`) |
| `client.report.severity` | `game_changing`, `minor`, `cosmetic`, or `null` (not said) |
| `client.report.confidence` | `low`, `medium`, `high`, or `null` |
| `client.report.oracle_quote_matches` | `true` when every quote is words of the card text the seat told the model, `false` when one is not; absent without a quote |
| `client.report.rules_format_ok` | whether every rule number is spelt as one; absent without one |
| `client.report.dedupe_key` | 64 hex digits: the same claim (kind, cards, rule numbers, question kind) gives the same key, in any game, so duplicates across games and seats group under it |

Beside them, bounded: `client.report.cards` (at most 8 `{name,
oracle_quote}`), `client.report.rules` (at most 8), `client.report.decision`
(the question as the seat showed it: `turn`, `phase`, `step`, `pending`,
`options` at most 40 of `{id, text}`, `answer`, `seq`, `log_line`; and for
`llm-trainer` `policy_chose` and `model_would`), the model's `observed` and
`expected`, and `client.game_id`, `client.record_sha256` (the hash of the
seat's whole log) and `client.record_tail` (its last 20 lines before the
report). A chair's bug report carries the same objects as
`client.reports[]`, each with its own `record_tail`. Of these the
service's list filters only by `client.source` (its own `source` column,
`m0008_source`, [Reading](moderation.md#reading)). The other fields are flat and bounded so a filter or
query of the stored `client`, can take them one by one.

## A host's seat bridge

`POST /lobby/games/{id}/chair/report`

A seat bridge sitting in a chair on its host's chair ticket
(`docs/protocol/chairs.md` §"A host's chair for a seat bridge") has a
seat token and no session. It sends its report with
`Authorization: Bearer <seat token>` in the format
above, and the gateway passes it on exactly as it does a `POST /reports`,
with these differences:

- **Whose it is.** The host who handed the chair over answers for it
  (`Delegate::by`, `game_record_seat.delegated_by`), so `reporter` is the
  host's pseudonym and the report counts against the host's hourly budget.
  A hosted model ordered for the chair is
  the host's delegate too.
- **About its game only.** The game is the one the token opens: a
  `game_id` is empty or that game's (`400` otherwise), and the gateway
  sends the report under that id either way. No `local_record` (`400`).
- **Its record.** That game's, read for the chair that played it
  (`records::for_delegate`: that game, that chair, that host as
  `delegated_by` with no account), never another table's.
- **Once a chair a game** (`409` after), the chance given back when the
  service did not take it (`502`), and for as long as the room is in the
  lobby: an hour after the game ends. So the bridge sends its game's
  reports here in one bug report, `client.reports[]` (one report alone as
  `client.report`), each item with the flat fields above.
- **A person's chair is refused** (`403`): a person reports with their
  session. A token that opens nothing, or not this game, is `401`; a body
  over 2.25 MiB is refused before it is read.

For a Gateway-managed MCP seat, the room host can permit forwarding when
creating the invitation. The worker accepts a claim only for a decision it
delivered to its own client. It forwards the claim and decision identifier
on the chair credential. The Gateway uses its existing intake limits,
pseudonym and authoritative record. The worker retains a successful receipt
for retries using the same report request ID.

Configuration: `BAYLEE_FEEDBACK_URL` (the service's base URL, for example
`https://feedback.baylee.app`), `BAYLEE_FEEDBACK_TOKEN` (this gateway's
intake token there), `BAYLEE_FEEDBACK_KEY` (the pseudonym key; set it, and
never change it, if reports of one player should stay linkable),
`BAYLEE_REPORTS_TO` (below), and `BAYLEE_REPORTS_PER_HOUR`.

**The budget**. Each account may send 64 reports
an hour, both routes together (a host's chairs count against the host's),
unless the operator sets another number in `BAYLEE_REPORTS_PER_HOUR` (a
whole number of at least 1; anything else stops the start, before the
database, `reports configuration rejected: BAYLEE_REPORTS_PER_HOUR …`). The
official gateway keeps 64. It is one number for every account and every
report: never tied to `client.source`, which is the client's unchecked
word. A language-model seat files one bug report a report, at most 25 a
game, so an operator whose own accounts are such seats raises it for their
gateway; the LLM collector's private gateway sets 2000
(`llm_collector4`, `REPORTS_PER_HOUR`). Central's own 120 an hour for a
gateway (below) is not changed by it.

## To Baylee Central instead

Set `BAYLEE_REPORTS_TO=central`.

Where reports go is the operator's choice: `feedback` (the default, all of
the above) or `central`, which files them with Baylee Central, whose
administrators read them on its website (baylee-central
`central:docs/operations/reports.md`). The route, its body and its budget stay the
same. The gateway prepares the report for Central as follows.

- **Under the gateway's own Central link** (`docs/central-login.md`): the
  official gateway's bridge credential, or a registered gateway's credential
  pair or pasted token, which Central takes only from an approved gateway.
  Without a link, `503 {"error":"reports are not configured"}`.
- **The metadata first** (`POST /v1/reports`, JSON, at most 64 KiB):
  `gateway`, `channel: "gateway"`, `reporter`, `kind`, `text`, `game_id`,
  and for Central's list the client's own `client.build {version, commit}`
  and, for a crash, `client.crash {message, location}`. Central refuses a
  whole report for one field out of its bounds, so the gateway brings each
  within them first (`baylee_account::reports`): a carriage return before
  a line break goes and a lone one becomes one, control characters and the
  invisible characters that turn text around (direction marks, overrides,
  isolates) are left out, a crash's message is cut to 2000 characters and
  its place to 512, a version to one line of 256 bytes, a commit kept only
  as hex. A crash report whose text is empty reads its crash's message, or
  "The client crashed."; any other report with no text left is `400`, as is
  a `game_id` that is not printable ASCII.
- **Then what is heavy, as gzip Central keeps and never unpacks**
  (`PUT /v1/reports/{id}/client` and `/record`), each announced in the
  metadata by its length and SHA-256: the `client` object as the gzip of
  its JSON (none for `{}`; at most 2 MiB), and the record as the gateway
  keeps it (at most 64 MiB) or the client's `local_record` (at most 4 MiB,
  `origin: "client"`). One larger than that goes without, with a line in
  the log. A client's record is read first as the service reads one (a
  game record's header first, then only its own lines, every gzip member
  of it and at most 32 MiB unpacked in all; `baylee_account::client_record`),
  because Central never unpacks it: one that is not a game record is `400`, one that unpacks past the
  bound `413`. The parts follow the answer: the player is told once the
  metadata is filed, so a slow upload never makes a filed report look lost
  (and sent again). The gateway uploads two at a time, as many as Central
  takes from everyone; one Central turns away (`429`, before or while the
  body goes out) or that gets no answer is sent again, at most five times
  over 70 s of waiting; one that never arrives leaves the report filed with
  that part shown as awaited (the log names the report and the part, never
  its content), and one Central already holds (a resent upload) counts as
  sent.
- **Answers:** `201 {"report_id": "<32 hex digits>"}`, Central's id; `502`
  when Central did not take the metadata; `503` without a link, when four
  reports are already on their way to Central from this gateway, parts
  included, and none finished within 10 seconds (their parts are held in
  memory), or when Central is past its budget for this gateway (120
  reports an hour). A report that was not taken costs the player nothing of
  their budget.
- **Ordinary pseudonyms** use `BAYLEE_FEEDBACK_KEY`, or the key
  derived from `BAYLEE_FEEDBACK_TOKEN` as before, so a player's reports
  line up across the switch. With `central` and neither set, the gateway
  refuses to start: a key anybody could derive would make reporters
  linkable to accounts.
- **[Administrator notifications](../feedback.md#administrator-notifications)**
  use `human` on the official bridge. Its alias uses a separate HMAC
  domain from [Bughunter credit](#retrying-a-submission-for-credit), which
  sends only `bughunter`. A crash saved while signed out carries
  `client.source: "offline"` when sent after sign-in. Like a model's
  source, this can only suppress proof.
- **[Chat reports](#a-reported-chat-message) go to the service.** Central
  does not take them, so
  `BAYLEE_FEEDBACK_URL` and `BAYLEE_FEEDBACK_TOKEN` stay set for it.
- **Deploy order:** Central with its migration 000018 before a gateway is
  switched; until then Central answers `404` and every report is `502`.
  Upgrade Central to accept `human` before updating the official gateway.
  An older Central answers an unknown field on the bridge with the same
  `401` as a bad credential. The gateway then sends the report once more
  without the proof, so it arrives without a notice. A bad credential is
  refused again. The gateway then answers `502` and refunds the player's
  allowance.
- **Straight from a client**: the official gateway takes
  `POST /client/reports` itself and files it with Central marked `direct`,
  under its bridge, the only credential Central takes such a report under.
  Use the [direct report format and limits](service.md#straight-from-a-client).
  There is no credential. Include a device ID. A `build.commit` that is not
  hex (or over 64 digits) is left out, as Central would refuse it. Its
  allowance is 10 an hour per address, an IPv6 address counted by its /64,
  and **40 in all**, not the service's 600: Central files 120 an hour for one
  gateway, and the official gateway's signed-in players' reports draw on the
  same 120, so however many addresses send direct reports, 80 stay for the
  players. Every report the route reads counts, one refused for what it says
  too; a body over the route's bound and one refused for the count do not.
  Behind a proxy the gateway does not trust (`BAYLEE_TRUSTED_PROXIES`), every
  client is the proxy's address and shares its 10. The reporter is the
  service's HMAC of the device id under `BAYLEE_DIRECT_REPORT_KEY` hashed,
  so the same value as the service's `FEEDBACK_DIRECT_KEY` keeps a device's
  reports linkable across the move. Its record is the client's
  (`origin: "client"`), checked as a `local_record` is, its shape included.
  Direct reports have two places of their own on the way to Central, apart
  from the signed-in players' four, and wait for none: none free is `503`
  at once. Without `BAYLEE_REPORTS_TO=central`, the bridge or the
  key, `503`. A client sends there when its build or settings name
  that address (`docs/client.md`, `BAYLEE_REPORT_PUBLIC_URL`, `report_url`);
  the offline count stays with the service.
- **The reports the service holds** stay there until the one-time copy below
  moves them.

## The one-time copy to Central

`baylee-feedback export-reports`

Once the gateways are switched, the reports still open at the service are
copied to Central once: `baylee-feedback export-reports` (with
`FEEDBACK_DATABASE_URL` as for serving) writes them to standard output, and
Central's `central-service --import-reports-stdin` takes them, after its
migration document and the administrator the copied notes are filed under
(baylee-central `central:docs/operations.md`), so the copy travels through
a pipe and never lands in a file. Standard error says how
many were written and how many left out.

JSON Lines, UTF-8: every report outside the trash whose status is `new`,
`triaged` or `in_progress`, oldest first, one a line, every field present
(`null` where there is none); a reported chat message stays at the service,
which Central does not take:

```json
{"id": "<the report's uuid v7, 32 hex digits>", "created_at": 1761900000, "updated_at": 1761900000,
 "gateway": "<the name its intake token is configured under, or (direct)>",
 "gateway_says": {"name": "…", "url": "…", "version": "…"},
 "channel": "gateway" | "direct", "reporter": "<hex>", "kind": "bug", "status": "triaged",
 "text": "…", "game_id": "…", "build": {"version": "…", "commit": "…"}, "crash": {"message": "…", "location": "…"},
 "issue": 311, "priority": "high", "labels": ["ui"], "assignee": "<an admin's name here>",
 "client_gzip": "<the client object's JSON, gzip, lowercase hex>",
 "record": {"complete": true, "origin": "gateway" | "client", "gzip": "<lowercase hex>"},
 "notes": [{"at": 1761900000, "author": "<admin name>", "text": "…"}],
 "audit": [{"at": 1761900000, "actor": "<admin name or token>", "action": "status", "detail": "new → triaged"}]}
```

then one last line, `{"format": "baylee-feedback-reports/1", "count": n,
"sha256": "<64 hex digits>"}`, the SHA-256 over every line before it, each
with its line break, so a copy cut short is refused whole. Times are Unix
seconds; the gzip is hex, which Central reads without a decoder of its own. What Central would refuse is brought within its bounds as a
gateway does [when sending to Central](#to-baylee-central-instead). This covers the text, the build and a crash's
message and place (read from the client object, a crash only), what the
gateway said of itself, a `game_id` that is not printable ASCII left out; a
client object or record larger than Central takes goes without. A report
Central would still refuse (a reporter that is not hex) is left out and
named by id on standard error. The ids stay the service's, so a second run
finds the copied reports at Central and skips them. Seen marks and saved
lists are an admin's own and stay; a done report stays too.

## A reported chat message

`POST /social/reports`

A chat message a player reports goes through its own gateway route, never
`POST /reports`, whose body stays frozen. The player's client sends the
message as it was delivered, its message key and the body it decrypted to;
the gateway checks the sender's signature and that the key opens the
ciphertext to exactly that body (`baylee_seal::verify_report`,
`docs/protocol/social.md` §"Friends and chat"), then forwards to the
intake as any report with `kind: "chat"`:

- `text`: the reporter's note, then the message's text;
- `game_id`: the table's game for a table or team message, else none;
- `client.chat`: `{verified, conversation ("whisper" | "group" | "table" |
  "team"), sender_tag (the sender's public tag in hex, only when
  `verified`; else null), sent_at (the sender's clock, ms), message,
  note}`. Never include the sender's reporter pseudonym. Pairing it with
  the tag would identify all reports by that account.
- no record.

`verified: false` means the check failed or could not run (the sender's
device was removed since): say so before acting on it. Such a report names
no sender tag, so nobody can be framed by a forged report.

**Who can be found.** The sender of a verified message can:
a moderator must be able to act on reported content (ban the account that
wrote it), and the tag is public in every handle. The report detail shows
the tag and *Find sender's account*, which opens **Accounts** filtered to
that one tag (`?tag=`, the gateway's `GET /admin/accounts?tag=`, exact,
registered or guest). For the person who sent the report, see
[What the moderator sees](moderation.md#what-the-moderator-sees). 10 reports an hour
per account; `503` without `BAYLEE_FEEDBACK_URL`. Deploy the service (which
knows the `chat` kind since its migration `m0006_chat_kind`) before the
gateway. `POST /client/reports` refuses `chat`: only a gateway can check one.
