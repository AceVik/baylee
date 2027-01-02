# Administrative orders from the client

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** client administration API, including
its limits and audit trail. **For** operators and client developers.

**In short.** Check the administrator's authority for each request.
Read access does not confer the right to change a gateway.

## Administration from the client

The gateway defines what an administrator sees and does from the game
client (`crates/baylee-gateway/src/manage.rs`, the client's page is
`docs/client-lobby.md` §"Administration"). It is a door of its own on the public
port, and a smaller one than the console's: the console stays on its loopback
listener as strict as it was, and `/admin/…` on the public port still names
nothing. **This is deliberate**: what is reachable from the internet is only the
lists below, here and in §"More of the administration from the client".
The link to Central, credentials, model keys and terms stay with the operator.
No order returns a hand, a chat line, a deck, an e-mail or an address.

**Who.** On the official gateway Baylee Central's administrators; on any other
the accounts its owner lists as administrators at Central. Central says so in an
`admin` gateway token, which `POST /auth/central/admin` trades for a session of
its own (`docs/central-login.md`). A player's session is never one, and
`BAYLEE_ADMIN_TOKEN` opens nothing here.

**Checks, in order.** Each on every request, by the gateway; the client only
shows or hides.

1. `Origin` or any `Sec-Fetch-*` present: `403`. No page drives this door, and
   no answer carries a CORS header. So the client in a browser has no
   administration, on Baylee's own page either: it says so where the page would stand.
2. A bearer this gateway does not know: `401`, and after ten of them from one
   address in five minutes `429`. Nothing else counts there, and a bearer it
   knows is looked at whatever else came from that address, so junk behind a
   shared address locks no administrator out.
3. 240 requests a minute for a session: `429`.
4. The bearer is a live `admin` session, and Central vouched for it within the
   last 15 minutes: `401` otherwise. The client renews the session with a new
   token every few minutes while its page is open
   (`POST /auth/central/refresh`), so a stolen bearer is worth minutes. A member
   removed at Central, a disabled account and a sign-out everywhere revoke it at
   once.

Ending a game and following one ask for more: a `token` in the body, which
Central signed for this very session, **for this act and this game**
(`Request::GatewayActToken`, purpose `admin_act`), **within the last 30
seconds**, and which was not used before, else `403`. **One token, one act, one
game**: one signed for following ends nothing, one for another game does nothing
here, the `admin` token of a sign-in does neither, and a token for an act opens
and renews no session. Central looks at the account, its session and its right
as it signs, so an administrator whose account was disabled or who was signed
out everywhere gets no such token from that moment on, and one signed just before
is worth nothing half a minute later, even where the revocation has not reached
this gateway. Ten such acts a minute (`429`). Bodies are at most
4 KiB, unknown fields are `400`, and every answer is `Cache-Control: no-store`.

| route | answer |
| --- | --- |
| `GET /manage/overview` | `{"role", "orders", "stats"}`: as what the caller looks (`central` or `gateway`), what may be ordered here (`all`, `play` or `off`, below, "What an operator lets be ordered"; absent before 0.6.0: `play`) and the numbers of `GET /admin/stats` |
| `GET /manage/live` | `GET /admin/live` for at most 1000 people and 500 tables (waiting rooms and the newest games first), `more_players` and `more_tables` with how many it leaves out, and `acts`: `[{"id", "watch", "close"}]`, for each table why the caller may not follow or end it, `null` where they may: `switched_off`, `not_playing`, `starting`, `before_update`, `seated`, `two_hosts`, `own_rules` |
| `GET /manage/metrics?since=&game=` | `GET /admin/metrics`, without the games' columns unless one is named; `now` lists the newest 500 games and `more_games` counts the others |
| `POST /manage/games/{id}/close` | `{"reason", "token"}`: ends it as `administration.md` §"Acting on a game" says, or closes it as `administration.md` §"Closing a waiting table" does; `202`; `404`, `409` as there, and `409` for a table the caller has a chair in, an Adventure encounter and a Tower run |
| `POST /manage/games/{id}/watch` | `{"token"}`: `{"ticket", "expires_in", "everything", "withheld"}` for `watching.md` §"Watching as an administrator"; `everything` says whether the socket can carry `watching.md` §"What the administrator sees", and `withheld` why it cannot |

One reading of the lobby or of the measurements answers everybody who asks
within the next second; what the caller may do at a table (`acts`) is looked up
for each answer. So however many pages are open, the lobby's lock is taken for a
list once a second.

**What may be ended**, by what it does to the players:

| kind | from the client | what becomes of it |
| --- | --- | --- |
| a waiting room, a rematch room, a draft | yes | it is gone, and whoever sat there reads why |
| any other table that waits | no (`not_playing`) | what made it still counts on it |
| a room, a table of the lab | yes | nobody wins or loses |
| a ranked match | yes, where one host runs it | it has no result, and Central voids it within two minutes; nobody's rating moves |
| a Daily or Weekly challenge | yes | the engine reports it `VOID`, not `ABANDONED`, and Central counts a void attempt as none |
| an Adventure encounter, a Tower run | no (`own_rules`) | the player would lose what they carry through it |

The console may end those two as well: it is the operator's means for a game that
hangs.

**A ranked match of one's own.** The chairs of a ranked match hold pseudonyms, so
a gateway cannot see that an administrator plays there. Central can: it knows the
match by the game's id, signs neither act for one of its two players
(`Conflict`), and names the match in every token it does sign for it
(`ranked_match`). The gateway takes a token for a ranked game only with that
match's name, and one that names a match only for a ranked game (`403`).

**Audit.** Ending a game is a line on `baylee_gateway::audit` with
`action=game.close` (`table.close` for a waiting room, `draft.close` for a
draft), the game and `admin=<the account's id at Central>`, never the reason,
and a line of the store's `audit` (below, "What the audit keeps"). Reading is not
logged, and neither is following a game.

See also [Inspecting a gateway](inspection.md) for the read-only routes.

### More of the administration from the client

The rest of what the console knows of games, players and cards, a longer view of
the machine, and words to the players (
`crates/baylee-gateway/src/manage/`, a module for each row's subject; the client
reads it with `baylee_client_core::manage`, whose made-up answers the gateway's
tests hold the real ones against). It is behind the same door: the four checks
above, the same bounds, the same headers.

| route | answer |
| --- | --- |
| `GET /manage/statistics?days=7\|30\|90\|365` | the games begun in the period: a day by kind and by format, the players a day, lengths and turns (median, nine of ten), how they ended, against whom people played, the commanders and colours they played most; `before` has the same of as many days before |
| `GET /manage/statistics/cards?days=&list=&coverage=&offset=` | what became of the cards of people's decks: in how many decks, how many of those won, how often a card was cast and used, its stopped and reported games; for each coverage together and for the cards of one `list` (`played`, `won`, `lost`, `cast`, `faults`, `never`), 50 a page |
| `GET /manage/statistics/balance?days=&people_only=` | shares of wins: of whoever began (and by format), by colours, commander and deck size; and the turns games ended on |
| `GET /manage/statistics/people?days=` | the hours of the week people play at; how many accounts played, were made and came back; how many are away for 14 and 30 days |
| `GET /manage/statistics/connections?days=` | lost connections, clocks that ran out, and how fast the games answered by the hour (median, 95 of 100) |
| `GET /manage/statistics/ai?days=` | each level of the house AI and each language model against people and against AIs: games, wins, lengths, answers the house gave for it |
| `GET /manage/statistics/modes?days=` | each kind of game a person sat in: begun, won, lost, given up, left |
| `GET /manage/games?kind=&format=&player=&name=&day=&before=` | the finished games, the newest first, 25 a page; `next` is the next page's `before`. A chair says who sat there: a handle, or which level of the house AI or which model (`mind`), and with which `colours` and `commander`. `player` is an account's id, `name` a part of a display name, `#tag` or both |
| `GET /manage/games/{id}/decks` | every chair's commanders, deck and sideboard, a line for each name (`4 Forest`), out of the game's record: `404` where that is gone. `409` while the game is played: its decks are hidden cards, which only a followed table shows (`watching.md` §"What the administrator sees"); read from a record that is whole, `404` for one that is not. Without `BAYLEE_ADMIN_WATCH_EVERYTHING=on` it is `{"switched_off": true, "decks": []}`. While the asker sits at a table, on any of its chairs, or in a draft with somebody who played it, it is `{"seated": true, "decks": []}` |
| `GET /manage/games/{id}/looks` | what the seats of a game the caller may follow wear, by seat: the answer of `GET /games/{id}/cosmetics`. `404` for any other game (`watching.md` §"Watching as an administrator") |
| `POST /manage/games/{id}/look-art` | a picture one of them wears: the question and the answers of `POST /games/{id}/event-art`. Its pages have a budget of their own, 900 a minute for a session, and the last place for a picture is left to the players: `429` then |
| `GET /manage/players?q=&offset=` | the accounts, guests among them, 50 a page: `Name#Tag`, since when, the UTC day they were here last, games, the ban in force. Searched by a part of the display name, `#tag` or both; a sign-in name is neither shown nor searched |
| `GET /manage/players/{id}` | one of them: beside that how many decks, the latest ten games and the latest twenty bans |
| `GET /manage/players/{id}/decks` | the decks it keeps at this gateway, those saved last first, at most 200, in the same lines. Decks an account keeps at Central are encrypted there and are read by nobody but their player. `switched_off` and `seated` as above; their own are always the asker's to read |
| `GET /manage/cards?q=` | the cards with the text in their English name, how far this build plays each, and the block in force |
| `GET /manage/cards/wanted?offset=` | the cards the decks stored here wait for ([below](#wanted-cards)), 500 a page |
| `GET /manage/cards/blocks?offset=` | the blocks and their history, those in force first |
| `GET /manage/sets`, `GET /manage/sets/{code}` | how complete each set is, and one set card by card |
| `GET /manage/announcements` | the newest fifty announcements |
| `GET /manage/tables` | for each table of `GET /manage/live`: which seat the game waits for and since when, who is away and when the house plays on for them, whether the caller can say a line there (`say`) and take a person out (`remove`) |
| `GET /manage/server?hours=1\|6\|24\|168\|2160` | the machine, its database, sockets, people and games in steps of 1, 5 or 15 minutes, or for 7 and 90 days of 1 and 6 hours (`history`); the same hours of the day and the week before (`before`); since when that is kept (`kept_since`, 90 days at most: a client asks for more than a day only where it stands); the requests that failed, the engines by build, the disk, the last backup where the gateway is told of it, `card_table`: how many cards the table decks are checked against has, how old it is, whether the gateway keeps it by itself, and what went wrong last; `parts`: each part of the gateway (`agent`, `card-table`, `ranked`, `central`, `address`, `who-comes-in`, and `updates` with what came of the last one) with its `state` (`starting`, `running`, `missing`, `off`, `yours`), its `source` and one sentence of remedy; and, on a gateway that starts its programs itself, `updates`: `mode`, whether `BAYLEE_UPDATES` has it `locked`, `installed`, `available`, `stage`, when somebody last looked and what came of it, `installs_at`: the latest moment while `stage` is `ready`, `closed`: no table is opened any more that would hold it up, `back`: the release before, where one can go back to it, `held`: the release an administrator holds back and since when, and `waiting`: an order that starts programs anew and waits for games (`order`, `what`, and `until` where it does not wait for ever); `hands`: what can be ordered of whoever starts the programs (below) |
| `GET /manage/machine` | the machine right now: each core, load, memory with cache and swap, what a container may use, sensors, whether the machine waits for a restart, the disks with the places on them (`system`, `state`, `packages`, `pictures`, `art`; never a path) and what lies in each, counted once an hour, the certificate, and the engine of every game with its build, processor time and memory. What cannot be read there is `null` or empty. Sensors, disks, places and certificate are each read for themselves, and each says when (`sensors_at`, `disks_at`, `counted_at`, `certificate.at`): a disk that hangs lets its own figures grow old and no others, and the page then says of when they are |
| `GET /manage/database` | the database's size, version and connections, the gateway's own and how long a free one was waited for, the ten largest tables with their dead rows and last cleaning, how long the gateway's statements took, and the last backup. A statement is named by one of four words (`read`, `add`, `change`, `delete`) and the gateway's tables it touches, never by its text or a value. What the database says of itself is read once a minute, given up after two seconds, and then what it said last is answered with the time of that (`told_at`) |
| `GET /manage/today?since=` | whether this gateway is well and what happened: `notices` (below), a few figures now and in the same hour of the day before, the last backup, and since `since` (Unix seconds; a day where it is left out, 90 days at most) its starts, how many orders other administrators gave, the kinds of error nobody saw before and when most people were here. What of it is out of the store is read once a minute for whoever asks the same |
| `GET /manage/log?level=info\|warn\|error&find=&before=` | the gateway's own log, the newest line first, 100 a page; `find` (100 characters) is looked for in what a line says and in the part that said it, `next` is the next page's `before`. `whole_since` is since when every line is there: of what is older, warnings and errors alone |
| `GET /manage/errors?days=1\|7\|30` | what went wrong, by its kind, the most frequent first: how often, when first and last, in which builds, and how often in each hour, six hours or day |
| `GET /manage/settings` | what is set here: `maintenance` (the one that is planned or under way, how many games one would end now and how many it leaves), `limits` (each with its value, the usual one, what it may be, whether the operator has it `locked`, who set it and when, and for `tables` and `guests` how many there are now), `switches`, `upkeep` (each task, when it last ended, how long it took and how), `log` (which of its parts can say more, and which does until when), `models` (the profiles of the seat agents), and `operators`: which of seven variables only the operator sets are set, and never what to |
| `GET /manage/orders?before=` | what was ordered here in the last year, from the client and at the console, the newest first, 50 a page; `next` is the next page's `before`. Who gave each (`by`, where this gateway can name them), its `action`, what it is about, the value, and how it ended (`done`, `null` where nobody knows) |

| order | body beside `token` | what it does |
| --- | --- | --- |
| `POST /manage/players/{id}/ban` | `reason` (500 characters), `until` or `null` | as `PUT /admin/accounts/{id}/ban`; not one's own account, nor another administrator's of this gateway or its owner's (`409`): the gateway keeps no list of them and asks Central (`GatewayAdministrator`), and refuses (`503`) when it does not answer |
| `POST /manage/players/{id}/unban` | | as `DELETE /admin/accounts/{id}/ban` |
| `POST /manage/cards/blocks` | `card`, `reason` (200), `until` or `null` | as `POST /admin/cards/blocks` |
| `POST /manage/cards/blocks/{id}/lift` | | as `DELETE /admin/cards/blocks/{id}` |
| `POST /manage/announcements` | `text` (300), `weight`, `starts_at` for a maintenance, `until` (14 days at most) | tells everybody here; ten hold at most (`409`) |
| `POST /manage/announcements/{id}/end` | | takes it back |
| `POST /manage/games/{id}/say` | `text` (200) | says a line to one table; not to a ranked match, nor to a table the caller sits at or hosts (`409`) |
| `POST /manage/games/{id}/remove` | `account` | takes a person out of a waiting room of the lobby, its host too; not out of a running game (`409`) |

**What an administrator writes for players** (a reason, an announcement, a line)
is one plain line: a control character, a line or paragraph separator (U+2028,
U+2029), a sign that turns the text's direction or one of the unseen U+200B to
U+200F is `400`. The zero-width joiner (U+200D) is taken inside an emoji alone.
The console's routes hold to the same.

**An order's token** is not the token of an act. Central signs it for this
session and **this very order on this very thing** (`Request::GatewayOrderToken`,
purpose `admin_order`, claim `order`): the account of a ban, the card of a block,
the block or announcement to end, the table and the person. It names no reason
and no text for those separate routes. An order sent to `/manage/orders` is signed
in full, including a private line or maintenance announcement. The rest is as above: 30 seconds, once, checked against the
account, its session and its right as it is signed. Orders, acts and refused
ones share the ten a minute of a session (`429`). An order that cannot be read
is refused (`400`) before its token is looked at, and leaves it unused. The
answer is `204` with nothing in it; the page asks again for what it shows. A
Central from before orders answers the question for a token with `Rejected`, and
a gateway from before these routes answers `404`: the page then says that this
server cannot do it yet, and everything else works.

### Wanted cards

`GET /manage/cards/wanted` counts every card that lies in a deck and that
no game takes yet (`docs/play/deck-format.md` §"Cards nobody can play yet"): in
how many decks, of how many accounts, and the same for each format; the cards
most accounts wait for first. `stored` and `waiting` are all decks here and those
with such a card. `central` is how many accounts have one in a deck at Baylee
Central. `never` says why a card stays out, and `coverage` is `partial`
where it plays in part.

- A card in two zones of a deck, or in two printings, is one deck.
- The answer is sums. No account, no deck and no title is in it, and none leaves
  the store (`baylee_db::manage::wanted`).
- One deck is enough for a card to be listed, unlike the cards in play: nobody has
  played with it, so it tells nothing of how somebody plays, and the list is there
  to show what is missing.
- Decks at Baylee Central are encrypted, so they count by account and not by
  deck. `accounts`, of a card and of `waiting`, holds each account once, whether
  it has the card in a deck here, at Central or in both. `decks` and `formats`
  are the decks stored here alone.
- It is made at most once every ten minutes, as every sum over a long period.

The client shows it with pictures and copies it as text; `cargo run -p xtask --
wanted` puts such copies into the order the cards are to be written.

`PUT /cards/wanted` with `{"cards": [CardIndex, …]}` is how the account's own
client says which cards its decks at Central wait for, all decks together
(`204`). It says no deck, no title and no number of copies.

- It is for a session of Baylee Central's: `403` for a guest and for an account
  of the gateway's own, whose decks are stored here anyway.
- The body is at most 4 KiB (`413`) and holds at most 200 cards (`400`); an
  account sends at most 30 lists an hour (`429`). Of the list only cards are kept
  that exist and that no game takes, each once; the rest is left out without a
  word.
- One row per account holds the list and the day it was said (`wanted_cards`). The
  next list replaces it, an empty one deletes it, and it goes with the account
  or 90 days after it was last said (`docs/privacy.md` §"Cards the decks at
  Baylee Central wait for").
- The desktop client sends it once in a session, as soon as it has read every
  deck, and again when the set has changed, three minutes apart at least. It
  doesn't look at the answer: a gateway from before 0.6.1 answers `404`.

### Gateway orders

**The orders about the gateway itself** (0.6.0) all go through one address,
`POST /manage/orders` with `{"token", "order"}`, where `order` is word for word
the token's own claim: `{"order": "set_limit", "limit": "guests", "to": 40}`. So
there is nothing in the body Central did not sign, a token for 40 sets no 400,
and an order nobody wrote does not exist: the words are the closed list
`central_crypto::jwt::OrderClaim`. What an order names (a limit, a switch and
its state, a threshold, a part, a task, a host, a profile, a version) is 1 to 64
of `A-Z a-z 0-9 . - _`, the first a letter or a digit. The gateway looks it up in
a closed list of its own and answers `404` for any other; it executes none of it.
`400` for a word that is none, for a field too many and for an order that has an
address of its own; `409` where it is not possible as things are. Carried out, or
on its way, is `204`.

| `order` | names | what it does |
| --- | --- | --- |
| `sign_out_player` | `account` | ends the player's sessions and browser access here. Their Central session stays open |
| `tell_player` | `account`, `text` | posts a private administration notice for two minutes |
| `delete_player` ★ | `account` | deletes the account here with its data as the console does. Central keeps its account |
| `stop_game` ★ | `game` | ends one running game without a custom reason. The restrictions on closing a game, including the signed ranked match, apply |
| `plan_maintenance` | `begins_at` (future Unix seconds), `minutes` (1 to 240), `ends_games` (★ if true), `text` | schedules the maintenance and its countdown together |
| `drop_plan` | `plan` | withdraws only the plan with this announcement id from `maintenance.planned.plan` in the settings. A stale id is `409` |
| `set_sign_in` ★ | `mode` | `central`, `guests` or `mixed` for new player sessions. The administrator's door stays open. Settings give `sign_in` and `sign_in_locked`. A mode set by the operator is locked |
| `begin_maintenance` | `starts_in` (minutes, a day at most), `minutes` (1 to 240), `end_games` (★ where it is `true`) | plans a maintenance (below). `409` while there is one, and where ten announcements hold already |
| `end_maintenance` | | ends it, or calls the planned one off. `409` where there is none |
| `set_limit` ★ | `limit`, `to` | sets one of the limits below. `400` outside what it may be, `409` where the operator's variable decides |
| `set_switch` ★ | `switch`, `to` | `chat`, `card_table` or `ban_lists`, `on` or `off` (below; `409` where the operator's variable decides). `updates`: what becomes of a newer release, `install` (by itself), `tell` (only named) or `off`. Heeded within seconds. `404` where the operator looks after the programs, `409` where `BAYLEE_UPDATES` decides |
| `set_threshold` | `threshold`, `to` | not yet: `404` |
| `raise_log` | `part`, `minutes` (1 to 60) | has one part of the log say its `debug` lines too: `gateway` (all of it), `play`, `chat`, `central` or `models`. It falls back when the time is up and with a restart, and one raised part takes the place of another. Only modules of this gateway whose lines name nobody can be raised, never a transport or the database's layer (`src/logdetail.rs`) |
| `upkeep` | `task` | starts `analyse` (`ANALYZE`), `vacuum` (`VACUUM (ANALYZE)`, never `FULL`) or `tallies` (every finished game is counted anew from its record), of this gateway's own tables only, and answers at once. `409` while another runs, and for `tallies` where a record it was counted from is gone |
| `set_profile` | `host`, `profile`, `enabled` | tells the seat agent `host` that its profile may be seated, or not, as the console does. A game it plays is played to the end. `404` where no connected agent has it, `504` where it does not answer |
| `look_for_update` | | has the supervisor look for a newer release now, six times an hour at most |
| `install_update` ★ | `version` | installs the release that is out, whatever the switch `updates` says, and lifts a hold on it; it waits for the games as any does |
| `agree_to_update` ★ | `version` | the yes to the one version that changes the database for good and waits for it (`updates.stage` `asks`), `409` for any other |
| `hold_update` ★ | `version` | does not install that release, now or later, until `install_update` names it or a newer one comes; it calls a `go_back` to it off as well |
| `go_back` ★ | `version` | goes back to the release that ran before (`updates.back`) and holds the one that runs. The database stays as it is |
| `restart_part` ★ | `part` | starts `gateway` anew, or `agent`: the engines with it, and the gateway around them, so that the games are stored before their engines go |
| `start_backup` ★ | | starts the backup the server's own service makes |

The account and plan ids are arrays of 16 bytes, as in the claim. Signing out
and deletion refuse the caller, administrators, the owner and anyone playing
or drafting (`409`). Both require an answer from Central about the role of a
linked account. The two signed texts take at most 240 UTF-8 bytes each and
must be one plain line. An unknown order word gives `400` with
`refusal.code` set to `unknown_order`.

★ changes which programs run on the machine, starts them anew or makes a backup,
or changes how the gateway stands from then on, or ends games: Central signs it
only for a session whose password was entered within the last half hour, and
answers `ProveAgain {}` otherwise. The page then asks for the password. Which
orders these are is said in one place, `GatewayOrder::fresh` at Central.

**What the gateway has done by others.** It starts no program, so the last six
are written down for whoever does (`src/manage/machine/orders.rs`): the
supervisor of a gateway that brings its own parts, for all but the backup, or on
a server the helper `baylee-orders`, for `restart_part` and `start_backup`
(`docs/releasing.md` §"Orders from the game client"). That one looks at everything
again and counts by the hour; the gateway waits 20 seconds for its answer, and an
order nobody took by then is taken back (`503`). `404` where nobody does it, `409`
where it is not possible as things are, `429` where it was ordered too often.
`hands` in `GET /manage/server` says what can be ordered, how many games are
running and how many of them a restart waits for, whether it `waits` for them
(the supervisor does; the helper refuses while there are any), whether the server
has a service that makes backups (`backup_unit`, `null` where no helper says),
whether a helper is to say it and has not yet (`backup_awaited`, for the first
minute after the server started; `GET /manage/today` has it too), since when one
is being made (`backup_since`), and why the last of these orders was `refused`: `unknown`, `busy`, `operator`, `off`, `built`,
`barred`, `failed`, `withdrawn`, `gone`, `unreachable`, `games`, `often`, `disk` or
`silent`.

**A maintenance** is a stretch of time in which no new game starts
(`src/maintenance.rs`). It is told to everybody as an announcement with a
countdown when it is planned, begins and ends by itself, and is kept in the store,
so a restart neither forgets nor prolongs it. While it is under way every start of
a game answers `503` with `{"refusal": {"code": "maintenance"}}`: a room's, a
game against the house, a draft's, a challenge, a duel of the Adventure, and
nobody is offered a ranked game from two minutes before on. Rooms may be opened
and wait. With `end_games` the games in rooms and against the AI are ended when it
begins, without a winner, and so are the lab's. A game that counts for somebody
is never ended and never void by it, whatever is ordered: ranked games,
challenges, the Tower, a draft's games and the Adventure go on.
`GET /manage/settings` says beforehand how many of each there are. It is a hold of
its own: `admission` in `GET /health` goes on saying what a deploy did, and
`maintenance` beside it is `null` or `{"begins", "ends"}`.

### Limits, switches and audit

**The limits**, each kept in the store over a restart and each in force from the
next guest, table or report on, so that nobody who is here is sent away:

| Limit and scope | Range, default and operator variable |
| --- | --- |
| `tables` · rooms and games somebody opens, all together; `503` over it. A game that was promised (ranked, a draft's, the Tower's) is never refused for it | 1 to 10000, default 10000  |
| `tables_a_player` · rooms one player has waiting; `429` over it | 1 to 50, default 8  |
| `ai_seats_a_player` · AI players at the tables one player hosts; `429` over it | 1 to 400, default 64  |
| `guests` · guest accounts at once; `503` over it | 1 to 100000, default 1000  `BAYLEE_GUEST_CAP` |
| `reports_an_hour` · reports one player may send in an hour | 1 to 2000, default 64  `BAYLEE_REPORTS_PER_HOUR` |
| `reconnect_secs` · how long a lost player is waited for in a room opened from then on | 10 to 3600, default 180  `BAYLEE_RECONNECT_SECS` |
| `room_grace_secs` · how long a room keeps the chair of a player it lost | 10 to 600, default 60  `BAYLEE_ROOM_GRACE_SECS` |

**The switches**: `chat` (friends and chat; off, their sockets are closed with
`4004` and their routes answer as with `BAYLEE_SOCIAL=off`; what is stored is
kept and still goes when its time is up), `card_table` (the gateway fills and
renews its card table by itself, `BAYLEE_CATALOG_UPDATES`) and `ban_lists` (it
reads the Highlander council's list by itself, `BAYLEE_BANLIST_UPDATES`). A
variable the operator set decides; the page shows it as locked, and an order for
it is `409`. Nothing about who comes in, what an administrator may see
(`BAYLEE_ADMIN_WATCH…`) or order, or how long anything about people is kept is a
limit or a switch.

**What an operator lets be ordered** is `BAYLEE_ADMIN_ORDERS`: `all`; `play`,
every order that has an address of its own, signing out a player, sending a private notice, stopping a game and
nothing about the gateway itself; `off`, nothing at all. Unset it is `all` where
a supervisor looks after the gateway's programs and `play` elsewhere. An order it
leaves out is `409` before it is counted and before its token is looked at,
`acts` says `switched_off` for ending a game, and `GET /manage/overview` says
which of the three it is, so that the page shows such a button and why it cannot
be pressed. Following a game has a switch of its own (`BAYLEE_ADMIN_WATCH`).

**What the audit keeps.** Every order, ending a game among them, is written into
the store's `audit` before it is carried out, and is not carried out where that
fails (`503`): when, `admin` (the account's id at Central), the action
(`limit.set`), the object (an id or a name) and the value, never what was typed.
Behind it stands how it ended: `done` true or false, and `NULL` for an order that
was interrupted or whose engine had not answered. An order about an account that
is gone, before it began or while it was carried out, keeps no id either way. An order refused at the door,
for its token or its count, is not in it.

What is ordered at the console (`/admin/…`) stands there too, with `door`
`console` instead of `client` and `admin` as the console names its caller. A key,
a token or a definition is never in a line, and a change to a list of accounts
says of how many. The console is what a gateway in trouble is helped with, so an
order from there goes ahead where its line cannot be written, and the log says so.

A line is kept for a year (`baylee_db::manage::audit`). When an account is deleted
here its id leaves the lines about it in the same statement, and they stay without
saying whom they concerned (`object`, or `value` for somebody taken out of a table,
is `NULL`); an administrator stays named as the one who ordered until the year is
over. The same goes to the log on `baylee_gateway::audit` once an order was carried
out.

### Alerts and diagnostics

**What wants an administrator** is a closed list of rules with fixed numbers
(`src/alerts.rs`), looked at every 30 seconds whether somebody asks or not. A
notice says its `rule`, what it is about (`object`), how much (`value`), whether
something fails already (`grave`) and since when. It ends by itself once what it
says is over, and nobody dismisses one. A client that does not know a rule shows
that there is something.

| `rule` | when | `object`, `value` |
| --- | --- | --- |
| `part` | a part of the gateway is `missing`; grave for the agent and for who comes in | the part |
| `disk` | more than 85 % used, grave from 95 % | a place on it, the share |
| `memory` | more than 90 % used for ten minutes, grave from 95 % | the share |
| `backup` | no good one for 26 hours, where the gateway is told of them; grave | its age in seconds |
| `certificate` | it ends within 14 days, or nobody answers at the public address; grave where clients refuse it | how long it still holds |
| `central` | a linked gateway has not reached Central for ten minutes | |
| `update` | the last one could not be fetched or started, or gave its place back, or the choice what becomes of one cannot be read | |
| `update_program` | a newer release of Baylee's needs a newer program from the operator; never for one that nobody known signed, which anybody can publish | its version |
| `update_asks` | one waits for a yes | |
| `update_held` | an administrator holds a release back; it says since when, and ends once they install it or a newer one is out | its version |
| `errors` | more than ten requests failed in an hour, and three times as many as usual | how many |
| `answers` | games took more than 500 ms to answer over the last minutes | the mean |
| `engine` | one uses more than 1 GiB | its game, its bytes |
| `cards` | the card table is a week old | its age in seconds |

**What the log keeps** (`src/logring.rs`): the last 20,000 lines from `info` on,
8 MiB at most, in memory, and warnings and errors for 7 days in the store, so
that a restart leaves its reason behind. They are the lines of this repository's
own programs in the gateway's process, whatever `RUST_LOG` lets through to its
output; never those of `baylee_gateway::audit`, which name accounts. A field that
would name a person, an address or a key is left out; what looks like an address,
an e-mail, a key or a place on a disk inside the words is `[…]`, and marks nobody
sees, those that turn the direction of a text among them, are taken out.

**Nobody can have the log say so much that something else is lost.** Its lines are
of a kind by their level, their part of the program and their words without the
values. Of a kind that comes again and again so many lines are kept as they are
(30 errors, 10 warnings and 100 others, and one more for each minute, for the
others each second, without one); the rest is counted and told as one line,
`… (the same again 412 times in 1 min)`, after a minute, then after two, four and
so on up to an hour while it goes on. A part has 20 kinds at a level, and what
comes beyond them is one more. Each level has a share of its own, in memory 4,000
errors, 4,000 warnings and 12,000 others, in the store 10,000 errors and 10,000
warnings a day; in memory the part with the most lines gives way first, and in the
store a part has 2,000 errors and 1,000 warnings a day, the last of which says that
it is the last. A store that refuses them is asked less and less often, every ten
minutes at last. `whole_since` says since when nothing is missing of a level.

Where a supervisor runs the agent, the agent's and its engines' lines stand among
them by the same rules (`src/logring/heard.rs`), at the level `RUST_LOG` lets them
write. Where it is unset that is every warning and error, and when the agent and
each engine begins and ends (`baylee_agent::life`): the game's id and kind, how
many seconds it took and why it ended. The supervisor sends each, cut at 2,000
bytes, over a socket in the private directory it shares with the gateway
(`baylee_companions::lines`; unix only) and waits for nobody: a gateway that is
away or does not keep up misses some, and the supervisor's output has them all.
It gives each part a random word at its start (`BAYLEE_LOG_MARK`), which the part's
log writes in front of every line (`baylee_worker::log`): what stands behind a line
break in a line, or was printed by anything but the log, does not have it, goes to
the supervisor's output alone and is no line here. Of a panic only its source file
is told. An agent the operator runs keeps its log to itself.

**A kind of error** (`src/faults.rs`) is made of words that stand in the program,
never of what was sent: for a request that was answered with a `5xx` its method,
the route as the router names it, the status and the refusal's fixed text; for a
warning or an error of the log the part and its words, with `…` for each value.
Requests, errors and warnings have 100 kinds a day each, and one part of the
program 20 of them; what comes beyond is counted as one more, so that no number is
lost. The sums are kept for 90 days.

### What the numbers mean

- A game says its kind and its format since migration 44. From before it a
  ranked match, a challenge and an Adventure encounter are known by their
  ledgers, and all else is `unknown`; `kinds_since` says when that was. A
  fight of the Tower is kept by its authority, and counted here once, when it
  ends.
- A game is listed and counted as over once its whole end is in the store. The
  last piece of its record says when it ended, and a second statement who won and
  why; until then it is neither among the finished games nor in a sum, and
  nothing is added up from its record.
- `given_up` is a game whose winners were left because everybody else conceded.
  The engine says so (`GameEnded.reason` `Conceded`) since the same release;
  before it such a game counts as `won`, and the count is `null`.
- A ranked chair has a name only at Central. It is a chair without a person
  here: such a game counts in every sum but `players`, and is on nobody's page.
  The client of an administrator **of Central** asks Central who sits in the
  ranked games it shows (`Ask::Seated`, 50 at once, once each) and puts name,
  tag, rating and rank in the chairs. Until Central's operator switches this on
  (`admin_ranked_players`), the answer is no game and `"switched_off": true`, and
  the page says so. The gateway is not told, and whoever
  administers only the gateway sees the pseudonyms: that a host learns no name of
  a ranked player is Central's promise to them.
- A commander, a colour identity or a card is listed from `listed_from` decks on:
  five, or one where `BAYLEE_ADMIN_WATCH_EVERYTHING=on` lets an administrator
  know who played what. The minimum applies to each UTC day before
  adding days together. Otherwise subtracting two periods could reveal
  the cards of a single deck. A share of wins needs `share_from` decided
  decks either way, because it says nothing of fewer.
- Every sum of `/manage/statistics` is counted at most once a minute for a period
  of up to 30 days and once in ten for a longer one, in one read-only transaction
  whose queries end after a minute. Each has the period before beside it.
- **A sum outlives whoever asked for it** (`src/manage/period.rs`): it is counted
  by a task of its own, once however many ask for it, and is there for the next
  request when the page was closed or the client gave up (after ten seconds).
  Short periods and those longer than 30 days have turns of their own, two sums
  each at a pool of eight connections, so that a year in the making keeps no week
  waiting. After seven seconds the sum before it is answered, whose `at` says of
  when it is; where there is none, `503` with `Retry-After`: it is still being
  counted. `500`: it could not be counted, and the log says why. A client from
  before 0.6.0 takes both for a gateway without an answer and asks again.
- **One sum has a limit in all**: its transaction ends after 90 seconds and the
  task after 100. One that failed is not counted again for ten times as long as it
  took, ten minutes at the most, and answers `500` meanwhile.
- **A search by name** (`q` of the players, `name` of the games) may read a whole
  table. Two run at once and a third waits three seconds for its turn (`429`
  then), each in a read-only transaction whose queries end after three seconds.
- **What the records say is added up in the background** (`src/tallies.rs`,
  `baylee_db::manage::tallies`): one finished game after the other, the newest
  first and the older ones as well, with a rest after each that is longer than
  the reading. `waiting` is how many are still to be read. A game without an end
  is read a day after it began, unless it still runs. What is kept of a game is
  who began, and of each chair what sat there, how many cards its deck had and
  how its connection held; of a card, a day's sums. No deck is kept, and nothing
  says whose a card was. A record over 8 MiB, or one this build cannot read, is
  passed over.
- Who began and what the cards did is in the record's last line since this
  release (`acts`, counted from the game's log); `acts_since` and `began_since`
  say since when. `reported` counts games whose own player reported a `bug` or a
  `crash` (`POST /reports`, a chair's report), each game once.
- A share of wins is told from 20 games on (`share_from`), over games of two
  chairs that one of them won. A drawn, closed or abandoned game decides nothing.
- An answer's time is what `GET /manage/metrics` means by it. It is kept as a
  count on a scale of forty steps, each a third longer than the one before, for
  each hour (`answer_hour`), so a median is the upper end of a step.
- "Back" is an account, no guest, that is here again after more than 14 days;
  counted for each day since this release (`people_day`). An account is away by
  its `last_here`.
- What was there before migrations 44 and 45 is filled in behind the running
  gateway, for some minutes after the first start with them: the kind of older
  games, `last_here`, the bans before. Until then it is unknown, as `unknown`,
  `null`, `away_unknown` or a history without the ban in force; `back_since` is
  the end of it.
- A language model is called what its program called itself, which nobody
  checked. When such a program answers without asking its model, no record says
  so; `stood_in` counts only answers the house gave because the program was gone.
- The list of tables leaves `turn` and `life` empty. A [single game's
  progress](inspection.md#one-game) comes separately from the engine.
- The day of measurements begins with the process and is held in memory. An hour
  nobody measured is a gap (`null`), not a zero.

**Audit.** Each order is a line on `baylee_gateway::audit` with `action`,
`object` (an id), `admin` (the account's id at Central) and `door=client`:
`account.ban`, `account.unban`, `card.block`, `card.unblock`,
`announcement.make`, `announcement.end`, `table.say`, `table.remove`. What was
typed is in none of them. An order about the gateway itself is one too, with its
`value`: `maintenance.begin` (`starts_in=10 minutes=60 end_games=false`),
`maintenance.end`, `limit.set`, `switch.set`, `log.level` (`minutes=15`), `db.upkeep`, `ai.enable`,
`ai.disable`, `update.agree`.

### What the administration tells players

The lobby's listing carries it (`GET /lobby/games`, and pushed at once by `GET
/lobby/ws`), because every client holds that socket, at a table too. Both lists
are absent when there is nothing to say; an older client passes over them, an
older gateway never sends them, and `PROTOCOL_VERSION` does not move.

- `announcements`: `[{"id", "weight", "text", "words", "starts_at", "until"}]`,
  for everybody, until it ends. `weight` is `note`, `warning` or `maintenance`, and
  only the last has `starts_at`, the moment to count down to. It announces and
  does nothing: a maintenance is planned with an order of its own
  (`begin_maintenance`), which makes its announcement itself. `words` names a text
  that is the gateway's own, so that a client says it in its reader's language:
  `maintenance_keeps` (no new game starts, those that run go on) and
  `maintenance_ends` (games in rooms and against the AI are ended); `null` for what
  an administrator typed. A client shows `text` for a word it does not know.
  Kept in the store (`announcement`), so a restart forgets none.
- `lines` holds `[{"id", "game_id", "text", "at"}]` for those who sat at
  that table when the line was said. A private line adds `"private": true`,
  has an empty game id and reaches only the addressed account. Both kinds
  are available for two minutes in memory.

Both are one line of plain text without control or direction characters. A client
draws it as text, never as markup or a link, says each `id` once, and does not
take one that is gone for a sign of anything.

A person taken out of a room reads it the way they do when its host removes them
(`removed`, `lobby.md` §"The host removes a player"), and may sit down again; who should not
is banned.

## Blocked cards

The operator may take a card out of play on one gateway, for good or until
a moment, with a reason the players are told: through
the admin console (`administration.md` §"The admin console",
`/admin/cards/…`), which the feedback service's admin pages drive
(`docs/feedback.md`). Blocks are kept in the gateway's database
(`card_block`, `baylee_db::card_blocks`), one row per block, which stays
after the block ends: the list is also the history.

**What a block does.** A deck holding a blocked card, in its main deck,
sideboard or command zone, does not sit down at a table on this gateway
(`crates/baylee-gateway/src/blocks.rs`). It is refused

- where it is chosen: `POST /lobby/games` (a room or the one-tap game
  against the house), `POST /lobby/games/{id}/join`, `POST
  /lobby/games/{id}/seats/{seat}` with a `deck_id`;
- where its player says ready (`POST /lobby/games/{id}/ready`), for a card
  blocked after the deck was chosen;
- where a game is built from the room (start, rematch), every deck at the
  table asked again, the house deck an AI chair without a deck plays
  included; and an AI chair without a deck is not made while the house deck
  holds a blocked card.

The refusal is `409 {"error": "the deck “<deck>” holds <card>, which is
blocked on this gateway until 2026-10-20 18:00 UTC: <reason>"}` (without
`until …` for a block without an end). A game already running is never
touched: the gateway runs no live games, and a block decides which decks sit
down, not what happens on a table. A block with an end stops counting at
that moment by itself; lifting one frees its decks at once. A local game
(`LocalHost`) asks no gateway and is not affected.

The gateway holds the blocks in force in memory, because the lobby answers
under its lock: read before it serves, after every change the console makes,
and every minute in case another process wrote one.

**What players are told.** Both answers are for a signed-in session:

- `GET /cards/blocked`: `{"blocked": [{"index", "name", "reason",
  "until"}]}`, every card blocked now (`until` RFC 3339 or `null`). The
  deck builder marks these cards.
- `GET /decks` and `GET /decks/shared`: every row carries `"blocked"`, the
  same objects for the cards of that deck blocked now, `[]` for a deck this
  gateway plays. The client marks such a deck on its shelf and in a room's
  deck choices, where it cannot be picked.

`PROTOCOL_VERSION` does not move: these are HTTP routes and an additive
field, and an older client is refused with the sentence above.
