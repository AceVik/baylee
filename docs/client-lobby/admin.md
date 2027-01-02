# Administration from the lobby

[Documentation](../README.md) › [Lobby](../client-lobby.md)

**What this is.** What an administrator can inspect and what the player sees. **Normative.** **For** administrators and client developers.

**In short.** Use the selected service and the authority it grants. Following a table and reading a public profile give different views. Keep each view within its permissions.

## Administration

The gateway pill in the header is the same for everybody. For somebody who
administers this gateway a press opens a page over the lobby instead of the
popover (`lobby/manage/`). Whether they do is Central's
answer: once per sign-in and gateway the account's worker asks for an `admin`
gateway token (`Account::administers`), and only then is there a page. What it
asks and what the gateway allows is `docs/protocol/orders.md` §"Administration
from the client"; the page hides and shows, the gateway decides.

One of Baylee Central's administrators who does not administer this gateway keeps
the popover, and a button in it, "Baylee Central", opens the same page with
Central's sections alone (`LobbyState::administers_central`). So Central's part is
at hand at every gateway. The client asks Central itself and the gateway in
between sees none of it. Whether the account is one is asked with the right at
the gateway, only where that was refused.

- **The head** says which gateway it is about, as what one looks (as an
  administrator of Baylee Central, or of this gateway) and how old the oldest
  answer on the page is.
- **The list at the side** holds the sections, first the gateway's, then Baylee
  Central's, and of both only what the account may see. A gateway older than a
  section (`404`) has no such section; where only a part of one is missing, that
  part stays away. Nothing is ever a zero that was not counted.
- **The gateway's**: overview, tables, finished games, players, cards (blocks
  and how complete the sets are), cards in play, wanted cards, statistics, balance, play
  times, connections, AI, notices, server, services and updates, database and
  backups, log and errors, limits and switches, audit log.
  **Central's** sections start with [Today](#today-at-central) and include
  statistics, the ladder, matches, seasons, accounts, registrations, AI players,
  bug reports, Daily, Weekly and Tower, chat, gateways, service, announcements,
  account transfers and history.
- **Six groups lie over the sections**, the same six places for a gateway and for
  Central (`section::Group`): today, play, people, cards (Central: AI players),
  the server (Central: network) and history. The list draws three small headings of
  them on either side (`Group::heading`): play with the cards, people, and the
  server with what was ordered there; the page one comes to first stands over them.
  In a window lower than 500 points the list is its icons alone, with a line where
  a heading would be and the name in a tooltip, and the page says its own name.
- **One period for the page**: 7, 30 or 90 days, or a year; for what the machine
  measures the last hour, six or twenty-four, and 7 or 90 days at a gateway that
  says it keeps them. It stays when the section changes.
- **The front page** answers three questions before it shows a number: whether the
  gateway is well (one light, one sentence), what wants somebody (each with since
  when and the one press that leads there), and what happened since the reader was
  last here. Then the day in six figures, each against the same hour yesterday,
  and two charts. When they were here last is this device's own note
  (`ClientSettings::manage_visits`); whoever looks again within the hour is on the
  same visit. A gateway from before `GET /manage/today` has the page of 0.5.4.
- **The log's page** has two parts: what went wrong, added up by its kind, and the
  log itself, which the gateway searches. A kind of error leads to its lines. New
  lines come by themselves every ten seconds, except while somebody reads further
  back or looks at one line.
- **The server's page** begins with the machine right now (cores, and what is full
  against its limit), then what the gateway carries, then the charts, each with
  the day and the week before as thin lines, then the engines with their games. A
  gateway from before `GET /manage/machine` has the page of 0.5.4.

## Reading the numbers and giving an order

What the page says is `baylee_client_core::manage::desk`, without a pixel: each
section is a `Sheet` of tiles, charts, tables, facts and notes in words, and,
for how a server is, a status, what wants somebody, a timeline, gauges with their
limit and the cores of a machine; a press is an `Act`. A chart may hold the
period before (`Plot::before`) and a limit (`Plot::limit`). The client draws the sheet and knows none of the sections.

- **Tiles** have one height and one grid. Each says the change against the
  period before; with nothing to compare there is no arrow, and a tile that
  only grew is not green: only what is better or worse has a colour, beside its
  arrow.
- **Charts** are one component (`lobby/manage/plot.rs`) for lines and bars. A
  chart has one measure and one axis; its series keep their colour when others
  go; a pointer or the arrow keys show the time and every value there; labels
  that would touch are left out by whole steps, and a day of several places is
  named once. The time before stands behind as thinner and fainter lines of the
  same colours, and what a notice comes from as a broken line, where that lies
  within what is measured. Every chart is also a table.
- **Tables** sort by a press on the head, search, turn pages and are copied as
  text, tab separated (`manage::sums::tab_separated`). A narrow page drops the
  columns that say least and shows them in the row's own page. A list longer
  than the gateway sends says how many there are in all. A code a server sends
  is said in words; pointing at them shows the code.
- **Orders**: everything that ends or changes something asks once, in a
  question that names what it does and to whom; what is typed there (a reason,
  a notice, a line to the table) goes to players and says so. The answer stands
  at the foot of the page. An order whose answer never came is not sent again:
  the page says that it does not know and reads the list anew. *Watch unseen*
  follows a game; where the gateway's operator switched that off
  (`BAYLEE_ADMIN_WATCH=off`) no row offers it and the page says so. A game that
  cannot be followed or ended says why.
- **Limits and switches** (`pages/settings.rs`) shows what is set at the gateway,
  the usual value beside it, who set it and when, and changes one thing at a time:
  a number is typed and is taken only within its bounds. What the operator's
  variable decides says so and cannot be pressed. A maintenance is planned here:
  its question says how many games go on or are ended before it is ordered, and
  games going on is what is chosen until somebody chooses the other. The questions
  of all orders about the gateway itself are in `desk/own.rs`. A dated
  maintenance offers the next mornings, noons and evenings on the reader's
  clock. For any other moment, write its UTC minute before the announcement,
  for example `2027-03-16 18:30 Storage upgrade`. The same page sets who can sign in.
- **Players** offers a private notice, sign-out and deletion at this gateway.
  The last two must wait until play ends. The notice carries the administration
  shield and tells the reader where to write. A running table can also be
  stopped without giving a reason. The confirmation says which game will end.
- **Services and updates** (`pages/services.rs`) shows the version that runs, what
  becomes of a newer one (and which one it passes over, where one is held back), the
  version before, the gateway's parts, the card table and the builds of the engines.
  A part that is missing says in plain words what that means, then the setting that
  mends it, where one is right for everybody, with a button that copies it (`set` in
  `GET /manage/server`). A version is looked for,
  installed, held back or left for the one before, and the gateway or its agent is
  restarted; only what is possible as things are has a button, and what waits for
  games is said and can be called off where it is a way back. Before anybody goes
  back the question says from which version to which, that the database stays, that
  updates pass over the newer one until an administrator installs it or a newer
  one is out, and how many games it waits for. A version that is held back is a
  notice on the front page for as long as it is (`update_held`). Why the last such
  order was refused stands on the page for a day, in the reader's language. Where
  nobody takes these orders (`hands` in `GET /manage/server`) the buttons are not
  there and one sentence says why. A backup is started on the page of the database,
  which also says that one is being made, how one is set up where there is none, and
  that nothing is known yet while the server's helper has not looked. How long the
  database usually takes and how long at worst are two charts, each on its own scale.
- **What Central's administrators order there** (`desk/central_orders.rs`,
  0.6.0) stands where its subject does: an account's page signs it out everywhere,
  excludes it from ranked matches for 1 day to a year with a reason its player
  reads, and lets it in again; an AI player's page sets its games a day; the list
  of gateways takes ranked matches away from one and says beforehand how many run
  there and how many of them end without a rating. A Central from before them does not say whether an
  account is excluded, nor how many games it would allow: the buttons stay and say
  that this Baylee Central cannot do it yet, and the seasons leave the list.
- **The audit log of a gateway** (`pages/audit.rs`) lists what was ordered there,
  from the client and at the console, in words; a word a newer gateway sends is
  shown as it came. An order about a player leads to their page.
- **What the operator leaves out** (`BAYLEE_ADMIN_ORDERS`) stands there and cannot
  be pressed, and says why; one place does that for every page
  (`pages::keep_within`). An order about the gateway itself is Central's own word
  for it (`Order::Own`) with its value, and nothing goes beside its token. For one
  that changes which programs run there, a limit or a switch, or that ends games,
  Central may want the password first: the question then says so and stays. So it
  may for signing out or keeping out of ranked another administrator.
- **States**: loading, empty, refused and old are drawn. Without a new answer
  the page keeps what it had and says what went wrong and how old that is: the
  gateway did not answer, it could not count, or it still counts and the page
  asks again by itself. Only
  a refused session (`401`) is a right that ended: then everything read under
  it is gone from the page.

## Wanted cards

This section lists the cards that lie in decks and that no game takes yet, the
one most accounts wait for first, with its picture. Three figures over the list
say how many cards are still to come, in how many decks and of how many accounts.
Decks at Baylee Central are encrypted, so they count by account and not by deck:
the accounts of the list include them, the decks and the formats are those
stored at the gateway. Choose between what can still be written, what plays in part
and what stays out, pick one format, or search. Nobody is named.

**Copy as text** gives the whole list with each card's Oracle id, tab separated.
Save it as a file, and `cargo run -p xtask -- wanted <file>` prints the cards to
write next, without those that play by now and with what holds the others back.

## Today at Central

Today opens first for an administrator of Central alone. Open the unread inbox,
check pending and silent gateways, see how long the Daily and Weekly tasks
will last or check failed mail deliveries. Each line opens its page even if
another reading is unavailable. Retry asks for missing readings again.

## People at Central

Search by name or tag. Open the filters to sort the whole list and narrow it
by country, language, source, registration method, activity, role or Ranked
restriction. An older Central still offers the name search.

Open an account for its own answers, sessions, devices, accepted terms and
gateways. History shows Ranked games and audit entries. The picture panel
shows reports and lets you decide a case. An AI account links to its settings.

Every order is one question with all its lines: see what it does, fill it in
and give it once. A suspension without an end lasts until lifted. Changing administrator rights or erasing an
account requires typing the sign-in name. Copy a reset code before leaving.
The client shows it once. A bug report cannot capture this screen.

## Registrations

Choose a period to see how many people registered on the website, signed
in, played Ranked and came back. The lines follow each week's new accounts
one, seven and thirty days later. Shares use all observed registrations.
Central hides small counts and their shares. Countries also lists the
monthly totals for registrations and sign-ins.

## Seasons and tasks

The calendar shows Daily, Weekly and Tower dates. Less than a week in hand
is amber. A gap today is red. Open a published Daily or Weekly task to
withdraw it. Type its name to confirm.

End the running season by typing its name. When no season is running or
scheduled, enter a name to begin one immediately. Both questions warn that
Ranked stays closed between seasons.

## Ladder and results

The ladder compares ratings and games over the chosen period. Ranked results
link to individual games. Central controls whether it names the players.

## AI players

The list links to a player's limits, ratings, guidance, decks and history.
Use Create to inspect the available profiles and templates. The league tab
sets the models, limits and seats. An assistant proposal starts no change.
Review each one separately.

## Central service

This page shows registrations, database use, mail delivery, connected clients
and recent events. Open or close registration here. Other service values are
readings from Central.

## Assistant

Change several settings in one question. When replacing the key, check the
address of the provider first. The key is never shown, not even in its field.

## Telegram

Link a chat or a channel, select its language and notification switches, or
unlink it. Copy a new linking code before leaving the page.

## Central announcements

Give the start and end in your own time, choose the languages and the
importance, and write the message. Open a row to read it in full or withdraw it.

## Account transfers

The remaining accounts show import progress, lockouts, failures, password
requirements and snapshot sizes. Central keeps the snapshots.

## Gateways

Open a gateway to see its registration, owner, tokens and last day of
heartbeats. The list also shows approval and how many ranked games depend
on the gateway. The other tabs issue or revoke report and AI runner tokens.
Copy a new token before leaving its page. Only its description can be read again.
Copy sends it directly to the system clipboard. Closing the page clears the
client's copy. The system clipboard keeps what you copied.

## Bug reports

Filter the inbox by a count, search the text or reopen a saved search.
Select several rows to change them together. Up and Down move between reports.
Enter opens one, J and K move through the search, S selects the state control
and N starts a note. Purging from the trash needs the report identifier.
The statistics include groups of crashes and the list of administrators.

## Filling in a question

Choices are buttons. Times offer the usual ones to press. A line that does not
fit turns red with what it takes, and the caret goes there. Text fields have a
caret, a selection and undo, and long ones several lines. Enter in a one-line
field goes to the answer, and a second Enter gives it. Ctrl+Enter (Cmd on a
Mac) gives it from any line. A click beside the question does not close it
while it has lines. On a phone the fields open the keyboard.

## Reading a report or a log line

The report author's own words stay literal. Notes and the text of an opened announcement
can have headings, emphasis, lists, quotes, tables and code. The name of
the author or their role and the warning on a model's report stand
outside those words. A card in the lobby still shows the announcement as
plain text.

Only `Block::Prose` reads this subset of Markdown. `Block::Words` remains
literal. No formatting reaches the next block. The reader limits input
to 64 KiB, eight levels and 256 parts, limits links, cells and spans too,
and marks a cut. It replaces control and direction marks, keeps HTML as
text and treats a picture as a link with its description. It never loads
the picture. A link shows its actual host beside its label. Point at it
for the full address. Only HTTP and HTTPS addresses without credentials
can open, after you confirm the address in a separate question.

Open a log line to see the time, the level in letters, the part that wrote
it and the message together. Crash details, the value of an order and any
before and after snapshots or AI instructions supplied in the answer have
the same viewer. A missing value stays absent.

Press a line number to copy that line. *Copy all* includes folded lines.
Use the arrows beside a JSON object or array to fold it. Search looks
inside folds too. Enter goes to the next hit and Shift+Enter to the
previous one. Long lines can wrap or continue to the right.
On a phone they wrap to start with.

Only the rows in the viewer have text on screen. Search and copy stop
at the same limit as the display. The viewer says when the first MiB,
20,000 lines or 4,000 characters on one line cut the text short.

## Looking at a picture

On an account page a portrait appears if the client already has one
for that exact Central name and tag. A cached sleeve must belong to the
active account's collection. Both borrow the texture already checked by
the client. Neither a name in a report nor a URL can request an image.

`Block::Picture` can also take a file already in hand, such as a report
attachment. Opening an attachment asks Central for successive chunks. A worker
unpacks the file in memory and separates an embedded screenshot. The account
photo reader checks PNG, JPEG or WebP on a worker thread. It accepts up
to 25 MiB, 16 to 16,384 pixels per side, 64 million pixels and at most
256 MB of decoded samples. The decoder has a 384 MB allocation budget.
The page drops the job and its image handles when it goes away.

The picture takes at most 320 points of height. A broken file leaves
its description and an explanation in the same space. Press the picture
to see it over the page, use + and − to zoom and drag to look around.
Escape returns to the page.

## Refreshing and following a table

A page names what it wants to know while it is said (`desk/wanted.rs`), so
nothing is asked that nobody looks at. Tables, people and the machine are read
every five seconds, the counts every thirty, sums every five minutes, each a
question of the worker's own threads, never of a frame, and none while the page
is closed. The worker has five queues (`lobby/manage/worker.rs`): orders and
tickets, what is of this moment (tables, people, the machine), what else the
gateway answers at once, sums over a period, and Central. So a sum over a year
holds up neither a table nor an order, and a Central that does not answer holds
up nothing of the gateway's. All of them use one session, which is renewed once,
whoever finds it old. A question that a server from before it does not know is
asked again after ten minutes, whichever way the server says so; the decks of a
game that is still played after one. A part that says the same stays the entity it was: nothing flickers,
the wheel keeps its place and a button keeps its focus. The page is measured in
the lobby's canvas (`hud::scale::desktop_space`), not in the window; on a small
window its words are the largest step, because the canvas is drawn smaller.

`/seed {"manage":40,"manage_tab":"statistics"}` stands the page over made-up
answers (`lobby/manage/seed.rs`): the section's key, and after it `part1` to
`part4`, `open`, `found`, `ask`, `loading`, `refused`, `old`, `older`, `gateway`,
`unwatched` or `ended`. Try `today`, `accounts open portrait`, `accounts open history`,
`seasons ask` to end a season, `seasons gap ask` to begin one or `seasons ask2`
to withdraw a task. Use `gateways part1 receipt` or `gateways part2 receipt`
for a made-up one-time reply. For the readers, set `manage_tab` to `log code`,
`log long-code` (20,000 lines), `reports prose`, `reports picture` or
`reports broken-picture`. The layout tests draw every section, part, detail
and question of it in five sizes and hold them against overlaps and cut words.

Following a game hands the table a ticket the page has bought already, so a
refusal is said on the page; every later dial asks for a new one, and with it
for the right (`manage::followed`). The table joins no table chat and tells
Central no table. Leaving it returns to the page.

**What the followed table shows** is a spectator's table and,
over it, what only an administrator is sent (`docs/protocol/watching.md`
§"What the administrator sees"):

- **Every hand, face up**, in the room under the shelf where a player's own hand
  stands and a spectator's table keeps folded (`hud/administrator.rs`): a place
  for each seat, in one row or two (`administrator::Dock`), from two seats to
  eight. Over each stand the seat's colour and name, how long the game has been
  waiting for it, and a button for its library and its sideboard. On a phone the
  tab on the shelf opens them.
- **A library** opens in the zone dialog in its order from the top, with the
  browser's search and each card's place (`#12`), from that button, from the pile
  on the table and from the browser's tabs. *All* lists no library: it is a
  hundred cards nobody asked for.
- **What lies face down** shows its face in the preview, marked "Face-down". On
  the table it stays the blank everybody sees.
- **The mark** at the top says "Administrator's view", with the switch *As a
  spectator sees it* (`I`). It is this client's own and nobody is told; with it
  thrown, nothing hidden is drawn anywhere.
- **Who plays, and what they wear**, as the players see it:
  names, both ratings with their ranks and frames, portraits and avatars, sleeves
  and playmats, and a ranked match's own backdrop. In a ranked game the two names,
  ratings and decks come from Central, asked once for the followed game
  (`lobby/manage/watched.rs`); at any other table the names are the table's own
  and the ratings those of the public profiles, so a player whose profile is
  private has none there. Sleeves and playmats are read with the administrator's
  session (`advent_table::HomeSeat::followed`), those of a ranked match from
  Central. The switch takes all of it away with the hidden cards
  (`Duel::sees_as_administrator`).
- Where the gateway's operator has not switched the hidden cards on
  (`BAYLEE_ADMIN_WATCH_EVERYTHING`), and for a game that cannot send them (it
  began before the update), none are shown, and a line beside the mark says which
  of the two it is. Names, ranks and looks stand there all the same, and there is
  no switch.

The hidden cards never enter `Duel::view`; what draws one asks
`Duel::hidden_card`. A picture of one is fetched when it is looked at and not
ahead of time. A bug report written while they stand there takes no picture of
the window.

Whoever sat at a table an administrator closed is back in the lobby with a
passing line: which table, and the reason (`Lobby::hear_of_the_closed`,
`docs/protocol/administration.md` §"A table an administrator closed").

The page is not in the browser yet: the gateway refuses anything a web page
sends there. The browser shows the popover.

### Names, decks and what stays out

Everything the page shows carries `Name#Tag`:

- **Ranked chairs** are named by Central. The page asks for the ranked games it
  shows (`desk/seated.rs`, `AtCentral::Seated`), once each, where the account is
  an administrator of Central, and puts the name, the rating and the rank in: on
  the tables, on a table's page with each player's deck, among the players here,
  in the finished games and on a person's page. A Central from before the
  question leaves the pseudonym "Ranked player" and no error. Below the list
  stands why there are no names (`Cx::why_nameless`): to who administers the
  gateway alone, and where Central's operator has not switched them on
  (`switched_off`, Central's `admin_ranked_players`, off by default). Such a
  Central is asked for no other ranked game in the next ten minutes, neither by
  the page (`desk/wanted.rs`) nor by a table that is followed
  (`lobby/manage/watched.rs`), and never for the looks of a match: the client
  knows a match by the id that comes with the names. Each refusal would count
  against the address the administrator plays from.
- **AI chairs** say which level of the house AI or which model sat there, once
  the game's record is added up.
- **A finished game** opens (`Detail::Game`): how it ended, who sat there with
  which colours and commander, and every deck, card by card. A game whose record
  is gone, and a gateway from before 0.6.0, show it without the decks.
- **A player's page** lists the decks they keep at the gateway, and each opens.
  Their ranked games are read at Central by the name and tag, which both have
  the same.
- **Cards only where the operator let them be seen**
  (`BAYLEE_ADMIN_WATCH_EVERYTHING`, as at a followed table): elsewhere both pages
  say so in the place of the decks.
- **Left out** is what people write to each other in the chat, and the page says
  so.

### What the administration says to players

What the gateway's listing carries (`docs/protocol/orders.md` §"What the
administration tells players") is a card in the lane of notices, once per `id`,
in the lobby and at a table (`notices.rs`). A note waits while the player is
asked something; a warning, a maintenance and a line to the player's own table
do not, and they sound. A card whose announcement was taken back goes with it. A
table has room for one card: the others wait their whole time and come up in
turn. The text is drawn as it is: no markup, no link. What the gateway says
itself with a maintenance is drawn in the reader's language
(`Announcement::said`).

A maintenance also has a small plate at the top (`notices/countdown.rs`) that
counts down to its start, says when it has come and goes when the gateway no
longer lists it. It takes no press.

The lobby's socket is therefore held at a table too (`lobby/feed.rs`), with the
shortest listing there is. Nothing but these two lists is read from it there.
`/seed {"maintenance":600}` shows all of it.
