# Account and guest access

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** gateway contract for identity, terms
and deletion. **For** operators and client developers.

**In short.** Check which sign-ins this gateway offers. A Central
account and a guest both need a session here.

## Accounts are Baylee Central's

[Central](../central-login.md) handles registration and passwords.
Nobody registers, signs in with a password, changes or resets a
password, or confirms an address at a gateway. `POST /auth/register`, `POST
/auth/login`, `POST /auth/password`, `GET /auth/confirm`, `POST
/auth/confirm/resend` and the console's `POST /admin/accounts/{id}/password`
are gone (`404`), and so is the mailer. Whom a gateway lets in is its
operator's choice (`BAYLEE_AUTH_MODE`: `guests`, `central` or `mixed`; unset,
`central` where the gateway is linked to Central, else `guests`; `docs/central-login.md` §"Who a gateway lets in"): a guest through
`POST /auth/guest`, a Central account through `POST /auth/central/login` where
the gateway is connected (`BAYLEE_CENTRAL_CONFIG_FILE`). `GET /auth/config`
says which: `auth_mode`, `central`, `guests_enabled` and
`registration_enabled`, always `false`, kept for clients from before, which
draw a sign-up form only where it is true. The
accounts from before Central keep their game data here: Central signs them in
from its legacy store until [30 June 2027](../central-login/migration.md), and the gateway links each one at its
first admission, ending its old sessions. The gateway keeps no password hash:
the column is gone (`docs/central-login.md` §"Cutover"). An account's
username and address stay as data; nothing mails it, and nothing signs in by
them here.

**A new key here is safe in one direction only.** A client's config struct
deserializes the keys it names and ignores the rest, so a key it has never
heard of — `clocks`, below — reaches an old client as nothing at all. That is
a property of that struct and not a promise this route makes: a field a
client is *required* to read breaks every client that predates it while the
same sentence stays true, and is a version bump rather than a new key.

## Usernames

Online play must not require an e-mail address (the Fan Content Policy
forbids "email registration" as the price of fan content; `docs/legal.md`
§2), so an account has a **username**. Since the cutover it is Baylee
Central's, and a gateway signs nobody in by it (§"Accounts are Baylee
Central's"); an account from before keeps the one it had here,
and moved it to Central with the account. The username is **private**: its
owner is shown it (`/me`) and nobody else ever is. The name other players
see stays the display name and its tag, below.

**The rule** is one function both ends link, `baylee_protocol::names::username`:
a control character or one that is invisible or turns the text's direction
is refused before anything else (normalisation keeps them, and they are what
a look-alike is made of); then the name is folded to NFKC (full-width
`Ａｌｉｃｅ` is `Alice`) and must be ASCII letters, digits and `_ - .`, three
to twenty-four of them, beginning and ending on a letter or a digit, with no
two separators side by side. Its **key**, the lower case, is what is unique,
so `Alice` and `alice` are one name. Central keeps the same key rule.

## Playing as a guest

A display name is enough to reach a table. `POST /auth/guest`
`{display_name?, lang?}` hands out an account with **no username, no
address and no password**, and its session, in one answer:
`{token, expires_at, guest: true, handle}`. The name is under the
display-name rule below, and `Guest` when none (or an empty one) was given,
so a guest is `Guest#1a2b` to the other players.

- **The session is the guest.** Nothing signs in as one, by name, handle or
  an empty password, so the token is the only way in. It lives **thirty
  days** and slides, renewed at most once a day (`auth::Lifetime::GUEST`;
  an account's lives twelve hours and is renewed at its half-life), so a
  guest lasts 29 to 30 days past the last call made with its token (any
  call, not only a game). The client keeps a guest's token per gateway,
  which is how a guest comes back.
- **A guest no session leads to is deleted**, with its decks, their history
  and its preferences (`baylee_db::guests::purge`): by the gateway's sweep
  once its session has lapsed, and **at once when it signs out**, since
  nothing could reach it again. The client warns before that sign-out.
  Another player's copy of one of its decks stays.
- **A guest plays as anybody does**: opens and hosts tables, joins them,
  plays the house AI, builds and keeps decks, keeps preferences. It **cannot
  upload a sleeve or a mat** (`403` `guests cannot upload images`): a
  picture from an account anybody gets by asking is one only the gateway
  would answer for. `GET /me` says `"guest": true`.
- **A guest is told apart from an account**: a guest with
  a name of its own reads `Bob#1a2b` as an account does, and other players
  should see that it cannot be added. `guest` stands on a chair and
  `host_guest` on a table in the lobby listing, on `Person`, `Sender` and
  `PlayerLookup`, and on `SeatIdentity` in a `GameStatic` roster (the gateway
  tells the engine in `GameSetup.seat_guests`). It is shown and decides nothing:
  what refuses a guest stays the routes below. A guest has no friends list and
  so no whispers. It writes in a table's chat, blocks and reports; the lobby's
  public chat it reads and does not write in: `Up::Global`
  from a guest is `refused` with `not_member`.
- **Bounded twice.** Per address by the gateway's limiter (ten in
  five minutes), and in all by `BAYLEE_GUEST_CAP` (1000 unless set, `0` for
  no bound, anything else not a count refuses to start the gateway): past
  it `503` `no guest seats free, sign up or try later`. The count is read
  before the write, so a burst at the edge may pass it by as many requests
  as are in flight.
- **`BAYLEE_AUTH_MODE`** decides whether the door is there: `guests` and
  `mixed` open it, `central`, the default, keeps it shut (`403` `this gateway
  takes no guests`); `GET /auth/config` says `guests_enabled`, so a client
  offers what the gateway takes. It replaces `BAYLEE_GUESTS`, which is read
  no more. `BAYLEE_REGISTRATION` is a switch of its own (§"Who may come in new
  (BAYLEE_REGISTRATION)").
- **`central`** in `GET /auth/config` says whether the gateway takes Baylee
  Central sign-ins (`POST /auth/central/login`): it is connected
  (`BAYLEE_CENTRAL_CONFIG_FILE`) and its mode is `central` or `mixed`
  (`docs/central-login.md`). A native client turns its account form into
  Central's only where it is `true`, with the guest door beside it where
  `guests_enabled` is too; elsewhere it offers the guest door, where there
  is one. A gateway older than the field sends none, which reads
  as `false`.
- A guest has no username, address or password (migration
  `m20260925_000007_guests`). There is no conversion that keeps the
  guest's decks on a new account.

## Who may come in new (`BAYLEE_REGISTRATION`)

`BAYLEE_REGISTRATION` says whether anybody new comes in: `open` (unset, and
any value but the three below) or `off` (`off`, `0` or `false`). `off` shuts
the door to a Baylee Central account new at this gateway unless an admin's
session brings it (`docs/central-login.md` §"Who a gateway lets in"); the
guest door is the auth mode's alone (`BAYLEE_AUTH_MODE`). `GET /info` and
`GET /auth/config` carry `"registration": "open" | "off"`. The open beta
runs `open`.

**Compatibility with invite-only gateways.** A closed beta required
a guest key. These rules cover clients and operators from that period.

- `BAYLEE_REGISTRATION=invite` stops the gateway's start, before the
  database, and names `open` and `off`. Neither is guessed for the operator:
  read as `open` it would let in the strangers the key kept out, read as
  `off` it would keep out the players the open beta is for.
- `POST /auth/guest` reads no `invite_key`. A client from the closed beta
  that still sends one is let in as any guest is: the field is unknown there,
  and unknown fields are ignored.
- A gateway from the closed beta may still say `"registration": "invite"`.
  A client reads it as any word it does not know (by the older
  `registration_enabled`), sends no key, and shows that gateway's refusal as
  it is.
- `baylee-gateway invite …` and `baylee-invite …` say the keys are gone and
  exit `2`, starting nothing. `baylee-deploy stage` still installs
  `baylee-invite`, for one release: the deploy already on a server stages it
  by name, and this way it replaces the old wrapper instead of failing.
- The admin console's `/admin/invites` routes are `404`, as any unknown path
  is, and its numbers count no key.
- Migration `m20261110_000030_drop_invites` drops the table `invite` (the
  keys' hashes and notes) and `account.invite_id` (which key let an account
  in); the accounts and the rest of their rows stay. A gateway built before
  it refuses to start on a database migrated past it: its migrator finds a
  row in `seaql_migrations` it has no file for, as with any newer migration.
  Restore the backup from before the deploy to run the older build.
- The guest limits per address (ten in five minutes, thirty a day) and
  `BAYLEE_GUEST_CAP` still apply. The old invite-key limit of eight
  attempts per address in five minutes ended with the keys.

## Terms of use

A gateway asks its players to accept terms of use. Where they come from,
first answer wins (`terms.rs`):

1. **a version an admin published** in the console (`POST /admin/terms`,
   below), kept in the gateway's database; the newest one is in force;
2. **`BAYLEE_TERMS_PATH`**, naming either
   - **a file**: a UTF-8 Markdown file of at most 64 KiB, shown to every
     player in whatever language their client speaks (Central knows it as
     English); or
   - **a directory** of `terms.<lang>.md` files, one per language, `<lang>` a
     lowercase BCP-47 primary language tag (`terms.de.md`, `terms.en.md`). It
     must hold `terms.en.md`, because English is what a player whose language
     is not there is shown. Every file is held to what a single file is, and
     **every file names the same version** on its first line (below): the
     version is what an account accepts, and accepting the terms in one
     language accepts them in all. A file not named `terms.*.md` is not read;
     `terms.de-AT.md` or `terms.DE.md` is a mistake and refuses startup;
3. otherwise **the default terms every gateway ships**
   (`docs/gateway-legal/gateway-terms.{de,en}.md`, German binding). They name
   the operator only through the gateway's legal notice, so they fit any
   gateway as they are.

`BAYLEE_TERMS_PATH=off` is a gateway without terms, and then **nothing below
appears**: no `terms_stale`, `"terms": null` in `/info`, `404` on `/terms`.
A path that is unreadable, oversize, not UTF-8 or empty, a directory without
`terms.en.md`, a directory whose files name different versions or that holds
more than four languages, a control character other than newline and tab
(`\r\n` is read as `\n`), a version that is not printable ASCII, or the
version `draft`: the gateway refuses to start, saying which. A published
version whose stored texts no longer hash to its stored digest refuses
startup too. The files are read once, at start.

**Version and digest.** `version` is the first 16 hex digits of the file's
SHA-256, so any edit asks every player again — unless the file's **first
line** is `<!-- version: 2026-10 -->`, which names it (at most 64 printable
ASCII characters, no whitespace). Two languages never hash alike, so the
files of a directory name theirs. `updated` is the date an
`<!-- updated: 2026-10-06 -->` line among the leading comment lines names,
per language. The leading comment lines are not part of `markdown`. What an
acceptance names is the version **and the digest** of every language's text
(`central_api::terms::digest`): a text changed under an unchanged version is
a new text nobody has accepted.

- `GET /terms?lang=de` (public) → `{"version", "digest", "updated"?,
  "markdown", "lang"?}`, `digest` as 64 lowercase hex digits. `lang` is read
  by its primary tag (`de-AT` is `de`); the text is the one in that language,
  else the English one, else (a file) the one file. `lang` in the answer, and
  a `Content-Language` header, say which language the text is in; a gateway
  with one file names none. Only `?lang=` decides, never `Accept-Language`;
  without it the answer is English.
- `/info` carries `"terms": "<version>"`.

### Where acceptance is kept

Central keeps its accounts' acceptance (see [Central sign-in](../central-login.md)).
The gateway publishes the
terms in force to Central (`PublishGatewayTerms`, under its credential, or
the bridge's for the official origin) at start, every minute until Central
confirms them, and at once after an admin published a version. Only a
version Central confirmed is enforced, since players can accept only what
Central holds; until then the terms are shown and nothing is refused. Central
gives out a gateway token only to an account that accepted Central's own terms,
and the token names the newest terms of this gateway the account accepted, which
the gateway compares with exactly the confirmed version and digest of its own
(`docs/central-login.md` §"Sessions"). A session that has not is answered **`403`
with `"terms_required": "gateway"`** on every route but these: `GET /terms`, `POST /auth/logout`, `DELETE /account`
(one's data on this gateway; a Central-bound session names no password,
having just been checked at Central) and `POST /account/terms` (which
answers a Central-bound session `409`: it accepts at Central). The lobby,
watch and social sockets refuse it when they open, as their tickets do; a
socket already open, a seat socket above all, is ended only by its session's
end, so a running game finishes. `POST /auth/central/login` answers
`"terms_stale"` from the token. The client accepts at Central (`AcceptTerms {
subject: Gateway { origin }, version, digest }`) and then signs in here again with a
fresh gateway token, which carries the acceptance. Terms Central puts in force of
its own bind at the next token, an hour at most later.

**Local sessions.** For a guest, sign-in answers
`"terms_stale"` from the account's own record, and `POST /account/terms
{"version"}` (signed in) → `{"version"}` records the version and the time on
the account; a version that is not the current one is `409`, a gateway
without terms `404`. Enforcement stops there for them: no route refuses a
local session that has not accepted.

**The console** (behind its guard, `termsadmin.rs`): `GET /admin/terms` →
`{"terms": {"version", "digest", "source": "published"|"file"|"default",
"at_central", "texts": [{"lang", "updated", "markdown"}]}}` (`null` without
terms); `POST /admin/terms {"version", "texts": [{"lang", "updated"?,
"markdown"}]}` publishes a new version and puts it in force (`201` with the
same answer; `400` with a sentence for texts out of bounds, `409` for a
version published before or the version in force from the file or the
default: a published version never changes, and Central holds the one in
force already, so a changed text needs a new version); `GET /admin/terms/versions` → every published
version, newest first, with when and by whom. Each publish writes an audit
line naming the admin and the version, never the text.

The repository's `docs/terms-placeholder.md` (a file) and
`docs/terms-placeholder/` (a directory, `de` and `en`) are placeholders for
testing the sheet and are not legal text; no deploy reads them.

The client (WP1, `baylee-client-core::terms`, `lobby::front::terms`): a
sign-in's `terms_stale` is read off the answer before its event; `true`
raises the sheet and `GET /terms?lang=` in the interface's language
(`terms::url`); `false` with `/info.terms` named keeps that version as the
device's copy (`ClientSettings.terms`, by gateway address). A kept guest,
which signs in to nothing, is asked when `/info.terms` differs from that
copy. Central gives no gateway ticket and keeps no write while its own
terms in force wait for the account (`TermsRequired`), so the native client
asks before any gateway: a Central sign-in that finds them unaccepted
(`TermsStatus`) shows Baylee Central's own terms with no gateway session
yet, and admits only after they are accepted; Later ends the Central
sign-in. A gateway account's migration waits for them the same way
(`Account::migration_held`; `Account::finish_migration` after the
acceptance). A Central sign-in's `"central_terms_stale": true` shows Baylee
Central's own terms first (fetched and accepted through the account worker,
`Account::central_terms`, `accept_terms`), then admits again, which brings
the gateway's own answer. When Central requires a new acceptance during
admission or renewal, its sheet opens even while the previous gateway token
is still valid. The sheet renders the Markdown subset (`#`/`##`,
paragraphs, `**bold**`, `*italic*`, `-`/`1.` lists, `---`, a link as its
text and address; anything else is text, no HTML is interpreted); under a
gateway's terms, inside the text that must be read to its end, it adds the
client's own words on chat (end-to-end encrypted, what the gateway sees,
what a report sends), true of every gateway since the client does the
encrypting. Accept works only once the end has been in view. A local
account posts the version it showed; a Central-bound session accepts at
Central the version **and digest** it showed (`AcceptTerms`), and is then
admitted again with the lobby feed redialled. `409`/`Conflict` fetches and
shows the new text. **Later** (an account's; a guest has none, since a
guest that signs out loses its decks) signs out, nothing accepted.
**Decline** offers [deletion of the data on this gateway](#deleting-an-account).
Esc keeps the session and returns focus to the reading text, or
Retry after a failed fetch. A failed fetch says "Couldn't load the terms ·
Retry", accepts nothing and keeps the session. Switching the interface's
language while the sheet is up asks for the text again in the new one
(`Terms::relang`): the text on the sheet stays until the new one comes, an
answer to the language left behind is dropped, and the new text must be
read to its end before Accept works again. The version is the same in
every language.

## Deleting an account

[`DELETE /account`](../../crates/baylee-gateway/src/account.rs) takes
the session bearer and a JSON object `{}`. The caller can delete their
account here even with terms outstanding. Success is `204`. A ban gives
`403` with `ban`. Deletion on a gateway leaves the Central account intact.

- **What goes, in one statement** (`baylee_db::accounts::delete`): the
  account, its sessions, confirmation links, decks with their history,
  preferences, and its claims on uploaded pictures. A picture no other
  account claims is removed, file and all, and a deck that still named it
  names none. One another player uploaded too stays theirs. Another
  player's copy of one of its decks stays, pointing at nothing.
- **What goes from memory:** its chair at every lobby table. A waiting
  room it hosted passes to the player who joined next, or closes with
  nobody left. Its lobby sockets close.
- **At a running table** its seat socket closes and its seat token opens
  nothing any more. The engine hears the seat has gone (`SeatDetached`),
  and once the reconnect window has run out, the house plays the chair to
  the end of the game. The engine keeps the handle it was given at the
  start in memory until the game ends and writes nothing. A rematch of the
  table has that chair empty.
- A guest that goes, signed out or lapsed, leaves its chairs and sockets
  the same way.

## Display names and handles

A display name is **not** unique. Two players may both register as Alice, and
what tells them apart is `account.tag` — an identity column, so the database
hands it out and nothing in the gateway picks one.

A tag is drawn as **lowercase hex, padded to four digits and allowed to grow
past them**: `#0001`, `#af03`, `#10000` for the account after the sixty-five
thousand five hundred and thirty-sixth. That last case is the whole reason
the width is not fixed. Discord's four digits worked because the pair
`(name, discriminator)` was the identity — two people could both be `#0001`
under different names — and a tag that is unique on its own is a user number
instead, which runs out.

A handle is `name` + `#` + that, which is why
`auth::valid_display_name` refuses `#` inside a name, along with `@` (a name
on a screen that also shows addresses) and spaces. A name is three to sixteen
ASCII letters and digits with `_` and `-` between them, beginning and ending
on a letter or a digit.

Where a handle appears: every `player` and `host` in the lobby listing, every
`SeatIdentity.display_name` in a `GameStatic` roster, and `/me`. Nothing
*below* the gateway knows a tag exists — the view still carries one string,
and `store::display_names` is the single place the two halves are joined.

`GET /players/{handle}` is how one player finds another: `Alice%23af03`, or
`%23af03` when all that was pasted was the tag. A bare `Alice` is a `400`,
because `af03` is itself a legal display name and a lookup that guessed
between the two would answer differently depending on who had registered
first. It answers `{id, display_name, tag, handle}` — never an address — and
needs a session, because the tags are sequential.

That sequence is a registration counter and the design accepts it: it is the
same thing a BattleTag leaks, and the price of a tag a person can read out
over voice chat rather than a second UUID.
