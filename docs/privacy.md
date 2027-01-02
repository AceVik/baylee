# What baylee keeps about people

A data inventory for #270 (item 11, DSGVO): what is stored, why, for how
long, and how it goes. It states what the code does, with the file and the
symbol that does it, and draws no legal conclusion; the owner draws those
from it. Read against the code on 2026-09-25. Symbols, not line numbers, are
the pointers, because line numbers move.

"Kept until deleted by hand" means no code path removes it.

## Desktop API chairs

The person supplying a model chooses its HTTPS endpoint and authorizes
the [API chair](client/client-mcp.md#bring-your-own-api-key). This includes
local rules games. On seating, the desktop asks for a display name. For
agent-built decks it also sends public room rules and template names, and may
send the agent's proposed list and validation result once to correct a
rejected list. The host's private library is excluded. During play the
desktop sends that seat's narrator text (including visible
cards, the seat's own hand and legal choices), model and generation settings
to the endpoint. Provider retention and billing apply. The gateway receives
ordinary seat actions and deck setup. It never needs the API token.

The desktop stores API credentials in its native credential store under
`baylee-api-seat-v1`, indexed by adapter and a digest of the normalized
destination including port and path. They remain until forgotten. There is
no plaintext storage fallback. A worker owns an in-memory copy for the
running seat. Close or revoke the chair to stop further decisions. The
dialog does not call a model to populate its lists.

## Global ranked games and private decks

The signed-in Ranked desk automatically requests a private Elo preview for
the selected deck, initially the first eligible deck in the format. This
sends the format, normalized card-identity digests and copy counts from the
deck and sideboard to Central. Filtering the picker sends no additional
decks. Central compares these counts and identities with
the signed-in player's ranked versions in a read-only transaction. The answer
contains the projected rating and placement progress. The request creates
no match, deck version or public leaderboard entry.

The desktop client looks up the full public handles on visible player portraits
at its configured Central endpoint. It uses the public ranking response to
decorate the portrait and retains up to 512 profiles in memory. A leaderboard
row already carries its own rank. Challenge, weekly Tower and Tower Echoes medal
progress on the owner's profile is read separately over the authenticated
account connection. Changing accounts clears these in-memory collections.

The native client keeps the latest 512 Ranked results observed by this
installation for each account in an encrypted `ranked-journal-*.sealed` file
in its settings directory. The file records match and optional game IDs,
seat, format, reception time, result, rank, Elo and changes for player and
deck. It also stores a private banner choice, a favourite deck ID and up to
three earned badges. The key is derived locally from the account vault.
Changing account clears the in-memory copy. The file remains until the
local copy is removed. The client never uploads these preferences or this
history. Looking up season standings, leaderboard positions and replay
availability uses existing account requests.

The client reads a public book only through public profile answers and
the current gateway's public games. A recording there always uses the
public perspective, even for a participant. Only names the gateway returns
are linked. The visitor cache lasts for the session and holds at most thirty
players. No visitor can open a deck's contents.

**A public profile shows deck covers.** Central's privacy notice of
2026-12-31 names them (`PROFILE_COVERS_LIVE`). The per-deck choice (shown by
default) and last played day live inside encrypted account preferences. The
client and league AI runner replace up to 100 covers at Central. Each
entry carries a deck ID, optional ranked fingerprint, title, format, colours,
commander or cover printing IDs and the last played UTC day if known.
Only Central sees the private ID and fingerprint. Card rows, notes, tags
and folders stay out of these requests. Switching off a deck removes its
cover. Making the profile private or deleting the account removes all its
covers at Central. Signing out leaves the profile and its covers unchanged.
A signed-in client checks Central's cover
revision every five minutes and when the owner opens the book. A change
on another device makes it read the saved choices and deck revisions again.

Competitive Ranked games publish the participating account's public handle, league, division and seasonal results. Deck leaderboard rows use an opaque ID. Central stores the match and seat identities, confirmed result, rating changes, timestamps and card-identity digests with copy counts for version restoration and edit calculation. Those digests can be compared with the known card catalogue. The assigned host receives the selected playable deck. The private deck library uses Central's client-encrypted account objects. Personal chat keys and account vault keys stay on the client. A ranked account's private queue and rating rows are removed by account-deletion foreign-key cascades.

**A deck is checked before it is queued.** The client sends the deck chosen for
ranked play (format and card rows, no name, no account) to the official
gateway of the account's Central, which answers whether it is legal
(`POST /ranked/check`, `docs/protocol/ranked.md` §"Checking a deck before the
queue"). It is asked without a session, the deck is neither stored nor logged,
and the address counts for the minute's limit only. A player whose home gateway
is another one so reaches the official one with their address, as they do for
Central.

**Deck titles at a ranked table.** Whether the two players of a ranked match
see the titles of each other's decks is decided at Central, which has this
switched on or off (`SeatRequest::TableDecks`). The client and the AI seat
runner never send a title to find out. They ask for the match's table decks
without one, and only after Central has answered that question in the current
account session does a title follow. A Central that has it switched off
refuses the question exactly like one that does not know it, so the title
never leaves the machine and the opponent sees none.
Where Central answers, it receives the title the deck was queued with and
keeps it beside that match. The other player can read it once the game has
started and while the match is live, nobody else can. Central takes no title
from an account that has not accepted its terms in force. A title that is empty, has more than 128 bytes,
several lines or direction marks is not sent, nor is one of the runner's that
looks like a path. The answer is kept in memory until the session ends, and
neither program logs a title.

The owner may also request a private deck rating from their own seat
at a casual table. The picker explains that this sends card-identity
digests and quantities from the chosen deck and sideboard to Central.
Looking at the table or browsing the picker sends no preview request.
The client can reuse a result for the same cards and format in memory
until the account session ends. While the player is in the lobby, it repeats
such a request about every 15 minutes, with the same digests and quantities
and only for a deck still in the library. A deck whose rating was never
requested is not sent. The rating and private identifier stay off the
casual gateway's public seat list.

**AI opponents** (`docs/history/2026-12-30-proposals/ai-players.md`,
protocol 3). A ranked search says whom it accepts: people only, the local AIs
(the house levels and Baylee AI) or all AIs (also language models). The client
asks before an account's first search, with nothing preselected, sends the
answer only as the replica join's `ai` field, which Central keeps beside the
ticket, and keeps it on the device per Central account
(`client-settings.json`, `ranked_opponents`, keyed by the account's public
id). Against a house level or Baylee AI the game stays on the operator's
machines. **Only when the person chose "All AIs"** can a language model take
the other seat, and its seat bridge then sends the model's provider what its
own seat sees, as for every language-model seat
([below](#language-model-seats)): the board, the person's moves and the cards
they show, under the pseudonyms `P1…Pn`, never a name, handle, tag, account or
game id. The desk says this in one line beside the choice, and the choice can
be changed at any time, also while searching.

## Tower authority personal bests

Tower Echoes runs in a separate Baylee service/database. Migration 014 adds one
best completed verified score per account/cohort/opponent lane. This compact
projection contains wins and unsuccessful duels, not decks, shuffle seeds,
replays or timing. It persists independently of raw run retention until removed
by hand or by deletion of the Tower player (foreign-key cascade).

Public leaderboard participation is separately opt-in and defaults off. Only a
live Central identity response supplies the public display name and tag. The
player can withdraw publication in the client; the transaction immediately
removes public eligibility and the copied name/tag, while retaining the private
best. A monotonic privacy revision prevents stale publish requests from undoing
withdrawal. Listed names refresh when their owner reads a board; removal of the
public identity at that point withdraws listing. Reads expose at most the top 25
public bests and the authenticated owner's own best, without account/run IDs.

Deleting an account at Central does not delete its Tower data, and no erasure
event reaches Tower. As Central's privacy policy (version 2026-11-27, § 7)
says, the runs, duels, records, echoes and personal bests stay until their
season ends, about six months, because other players' verified results and the
season's leaderboard rest on them (legitimate interest, Art. 6(1)(f) GDPR).
They are pseudonymised: what remains is tied to the account's random
identifier, which after the deletion belongs to no account, and the account's
display name and tag leave the leaderboard by the next day, when the
award courier learns of the deletion from Central's `account_gone`
([Tower operations](play/tower-operations.md) §"Deleted accounts"). Not built
yet, and promised for the season's end: deleting a season's data when it ends.
On an individual request the operator removes one account's Tower data with
`erase_accounts`; the account's random identifier then remains only inside other
players' committed duel packages, as the opponent they met, until the season's
data goes. See [Tower operations](play/tower-operations.md) for versioning and
retention limits.

## At a glance

For Central accounts, personal contacts, blocks and group membership are stored
by Central, as are public chat-device keys and durable encrypted personal deliveries.
Central can see participant tags, membership, timestamps and ciphertext sizes; it
does not receive message plaintext or private chat keys. The current retained limit
is 5000 sent messages per account and 5000 deliveries per device. Reaching a limit
refuses new sends rather than deleting history. Automatic expiry is not enabled.
The encrypted native archive remains in the account's encrypted objects. The browser
keeps message plaintext in memory and only encrypted peer trust in localStorage.
Central also keeps the contact status an account chose (online, AFK or
offline) until it is changed, and holds in memory, while a push socket is
open, whether the client says it is playing, at a table or idle; that is
never stored (Central's `central:docs/website/push-socket.md` §"Status").
Since 19.11.2026 a table's name and gateway pass through Central too: while the
player shares its table (`share_table`, on by default) and the table has
no password, the client tells
Central, with that report, the gateway's address, the game id there, the table's
name, its seats and how many are taken. Central holds it in memory with the
report, passes it only to the friends that are shown the account (never while it
chose offline, never across a block), and forgets it with the socket; it is
never stored or logged (Central's `central:docs/website/push-socket.md`
§"Tables"). A friend's client keeps it in memory while its own socket stands.
For a running game both sharing switches must be on. Friends may watch a
public table that allows spectators or a ranked duel on a single host.
For a ranked duel Central confirms the player's seat and checks friendship
and blocks with both players. Friends see the format. Both players see
the number watching. Turning either switch off leaves only “Playing” and ends the
visits of friends. The table stays open to ordinary spectators while its host
allows them. A friend following the player is identified to that player alone. The gateway sees both accounts. For Central
accounts both switches travel with the account's preferences in Central
until changed or deleted. The client sends them to the game gateway at
sign-in. The gateway asks the player's device about the viewer's public tag at ticket
purchase, at connection and once a minute during the visit. The device reads
its contacts at Central and answers only for this request. A gateway can learn whether that visit
was approved. The viewer's client may read Central's public directory to
check an address without sending the friend's table to it.
The following gateway rows continue to describe legacy accounts and game chat;
old gateway data is preserved during the transition. See
[Central chat synchronization](accounts/central-chat-sync.md) for cutover
limits.

On native devices a Central account can recover a damaged local chat cache
from an authenticated backup. The client preserves the damaged files under
`vault/<scope>/central-<device>.damaged-<uuid>` on that device. They may
include encrypted messages that never reached Central. The client cannot
apply message-level expiry to unreadable data. These folders are excluded
from sync and normal history pruning and remain until removed locally.


| What | Where | Kept | Removed by |
| --- | --- | --- | --- |
| Account | Postgres `account` | until its player deletes it | `DELETE /account` |
| Guest account | Postgres `account` (`guest`) | until its last session lapses, 29–30 days after its last request | the sweep, or signing out |
| Browser sign-in (account, Central's `sid`, SHA-256 digests of the cookie's two halves) | Postgres `browser_session`, one row per account | until signing out or the sign-in's end, 12 h after the password at the latest | signing out, the next sign-in in a browser, the sweep, the account's deletion |
| Sign-in on Baylee's own page (the session and the account's master key), sealed under a key the browser does not hand out | the browser's IndexedDB for `play.baylee.app` | until signing out or the session's end, 12 h after the sign-in at the latest | signing out, the next start after its end, clearing the site's data |
| Session | Postgres `session_token` (hash only) | 12 h (account) / 30 days (guest), sliding | the sweep, use after expiry, signing out |
| Baylee Central session | the gateway's memory only: the account, its `sid` and the digest of its bearer | until it ends, an hour at most without a later token | its end, or a restart |
| A revoked `sid` | the gateway's memory only, with no account beside it | 1 h 30 s from when it was learned | that time, or a restart |
| Admin console numbers, and its lists of accounts and who is online | nowhere: read per request from the rows and memory above | — | — |
| Confirmation link | Postgres `confirmation` (hash only) | 24 h valid | use, the next resend for that account, or the sweep once expired |
| The UTC day an account was here last | Postgres `account` (`last_here`) | until the next such day | the account's deletion |
| First UTC day of recorded play outside ranked games and which of the next 30 days the account played | Postgres `first_play` | as long as the account | the account's deletion |
| Counts, durations and turns by day, game and deck categories, hour, weekday and outcome, with no person or game identifier | Postgres `range_day` | with the game statistics | rebuilt when games are counted anew |
| Bans: reason, start, end, who ordered and who lifted each | Postgres `account_ban` | as long as the account | the account's deletion |
| That a Tower fight ended here: when, its turns, who won, the engine's build, and whose it was | Postgres `tower_game` | indefinitely | the account's deletion cuts the link to it |
| What a finished game adds up to: who began, which game type it was, and of each chair whether a person, the house or which model sat there, how many cards its deck had, how many answers it gave and how its connection held | Postgres `game_tally`, `game_tally_seat` | as long as the game's record | with the record; the account behind a chair is in the record's own rows only |
| Sums that name nobody: for each day and card in how many decks it was and what became of them, for each hour how fast the games answered, for each day how many accounts came back | Postgres `card_day`, `answer_hour`, `people_day` | indefinitely | nothing |
| For each day and deck how often people played it: the SHA-256 fingerprint of its sorted cards and commanders, with no player and no game. Whoever holds the same list can compute the same fingerprint | Postgres `deck_day` | indefinitely | nothing |
| That somebody reported a fault in a game, and when; not who | Postgres `game_reported` | as long as the game's record | with the record |
| What administrators ordered here from the game client or at the console: when, which administrator (their account at Central, or the name given at the console), what, on which account, card, table or setting, with which value, whether it was done, and the state before and after as a word or a number (`was`, `became`: a limit, `banned` or `active`); never a reason or a text | Postgres `audit` | one year; the account it was about until that account's deletion | a line older than a year goes with the next order; the deletion of the account it was about takes the id out and leaves the line, without saying whom it concerned. The administrator who ordered stays named for the year |
| Which administrator set a limit, a switch or a threshold last, and when | Postgres `setting` (`changed_by`) | until it is set again | the deletion of the administrator's own data here takes the id out |
| What the gateway's machine measured, by the quarter of an hour: processor, memory, disk, network, requests, errors, answer times, how many people were here and games ran, and when the gateway started in which version; nobody named | Postgres `machine_quarter` | 90 days | a quarter older than that goes with the next one |
| Warnings and errors of the gateway's own log: when, which part of the program, what it said; no account, no name and no address | Postgres `log_line` | 7 days | an older line goes with the next one |
| What went wrong, added up by its kind, day and build: a failed request's route and status, or a warning's fixed words; nothing of who asked or what was sent | Postgres `fault_day` | 90 days | an older day goes with the next one |
| Announcements to everybody on this gateway, and which administrator made each | Postgres `announcement` | indefinitely | nothing |
| Deck and its history | Postgres `deck`, `deck_version` | indefinitely | `DELETE /decks/{id}`, or the account's deletion |
| Which cards an account's decks at Baylee Central wait for, all decks together, as the numbers of at most 200 cards no game takes yet: no deck, no title, no number of copies | Postgres `wanted_cards`, one row per account, with the day it was last said | until the next list replaces it, and 90 days at most | an empty list, the sweep, or the account's deletion |
| A player's own ban list: its name, format and cards, and whose it is | Postgres `banlists` (`owner`), `banlist_entries` | indefinitely | `DELETE /banlists/{id}`, or the account's deletion |
| Settings | Postgres `client_settings` | indefinitely | the account's deletion |
| Which terms of use an account accepted, and when: a local (legacy) account's | Postgres `account` (`terms_version`, `terms_accepted_at`) | until the next acceptance replaces it | the account's deletion |
| The same for a Baylee Central account: which version and digest of this gateway's terms (and of Central's) it accepted, and when | Baylee Central (`terms_acceptances`), never the gateway; the gateway learns per request only whether it did | Central's privacy policy: as long as the account exists | the account's deletion at Central |
| Terms of use an admin published: version, digest, texts, when and by whom (the console's actor: an admin name or a Central account id) | Postgres `gateway_terms`, `gateway_terms_text`; the texts also at Baylee Central (`gateway_terms`), public | indefinitely: a published version never changes and is what players agreed to | nothing |
| Uploaded sleeve or mat | disk, `BAYLEE_DECK_IMAGE_PATH`; its owners in Postgres `upload` | while an account claims it or a deck shows it | the deletion of the last account that claims it, or the sweep at the gateway's next start |
| Lobby tables | gateway memory | ≤ 2 h waiting, 1 h after a game ends | the lobby sweep, a restart |
| Who has a lobby socket open (account ids, for a count) | gateway memory | while the socket is open | the socket closing, a restart |
| Adventure routing (opt-in development only) | gateway memory, bound to the session and a per-connection UUID | while the socket is open | departure, sign-out, session revocation, realm disconnect or restart |
| Adventure character, guild membership, inventory, equipment, quest and encounter progress | separate realm database, indexed by owner pseudonym | until manually erased or membership ends | [realm operator procedure](#adventure-development-realm) |
| Adventure encounter correlation | gateway `world_encounter` (encounter UUID, game UUID, party size), realm encounter UUID and roster until settlement, then a receipt digest in place of the roster | retained to prevent duplicate launches and rewards | settlement removes the roster, no automatic expiry for the identifiers and receipt |
| Socket ticket (hash only) | gateway memory | ≤ 45 s (`BAYLEE_WS_TICKET_SECS`), or until used | use, the ticket sweep, a restart |
| Chair ticket (hash only), with the room, chair and host account it is for | gateway memory | ≤ 120 s (`BAYLEE_CHAIR_TICKET_SECS`), or until used | use, its host leaving the room or being deleted, the ticket sweep, a restart |
| Participant's agent offer (revision, host and provider accounts, source and target seats, API or MCP, approval). Only the two parties see the offer, without account IDs | gateway memory | at most the room lifetime, visible while waiting | claim, dismissal, seat takeover, host change, provider leaving, room cleanup or restart |
| Rate-limit keys (IP, typed login name) | gateway memory | a window (300 s), then until the next check | the limiter itself |
| Chat devices (public keys, the OS family as a label, when added and last seen) | Postgres `social_device` | until removed | the player (Settings → Chat & privacy), or the account's deletion |
| Blocks (from before Central; Central's blocks do not reach the gateway, so these still keep a blocked player's table chat away) | Postgres `social_block` | until the account's deletion | the account's deletion, or the operator on request (the client sends new blocks to Central) |
| Friends, friend requests, groups (name, members, invites) from before Central | were Postgres `friendship`, `friend_request`, `chat_group`, `group_member`, `group_invite`; the tables stay, empty | deleted by migration 35 (`m20261125_000035_drop_old_friends`, owner 25.11.2026), with the groups' undelivered messages | — (contacts and groups are Central's) |
| Undelivered messages (encrypted; the gateway can't read them) and who they're for | Postgres `chat_message`, `chat_delivery` | until delivered, at most `BAYLEE_SOCIAL_KEEP_DAYS` (14 unless set, 1 to 30; 1 day to a guest) | delivery, the sweep, the sender's or recipient's deletion |
| Whisper, request, table sharing and friend watching settings | Postgres `account` (`whispers_from`, `requests_open`, `share_table`, `friend_watch`) | until changed | the account's deletion |
| Pending visit approval (request id, seated account and the viewer's public tag) | gateway memory | up to six seconds | answer, timeout or restart |
| Presence (status, where, which social sockets are open, since when somebody has been here), table invites, chat rate limits | gateway memory | while connected, 10 minutes for an invite | disconnecting, a restart |
| Chat keys | registered native accounts: password-encrypted `vault/<scope>/password.vault` beside settings; guests/browser tabs: memory only ([design and recovery](accounts/password-vault.md)) | encrypted envelope until the player removes it; device revocation archives it; memory until sign-out/process or tab exit | the player; explicit legacy imports preserve their source key file/OS entry |
| A table's password that came with a friend's invitation | the client's memory | at most 10 minutes | the answer, the end of the ten minutes, closing the client |
| Chat history and state (encrypted) | registered native accounts: `vault/<scope>/chat/` beside settings; guests/browser tabs: memory only; legacy `chat/` sources remain after import | 30 days by default (the player chooses off, 7, 30 or 365), bounded by memory-session lifetime for guests/browser tabs | the client's pruning, or the player; legacy import sources require explicit removal |
| [Private pictures and voice messages](client/chat-media.md) | Central holds sealed files, kind, owner, size, digests and expiry. The client keeps the keys in encrypted history and a session cache in memory up to 200 MB. The contacts whose pictures are always shown are remembered with the chat settings on the device, until the friendship ends or the choice is taken back. Microphone input starts on a press and stays in memory during review. | Central normally keeps files for 30 days. The local cache ends with the session or history. | The sender may withdraw a file. Copies saved or copied by the player and evidence explicitly shared with a report are separate. |
| Who sat at an older table (their handles) and its format, for the list of older tables (encrypted) | registered native accounts: `vault/<scope>/chat/tables.bin` on this device only, never in the account's archive; guests/browser tabs: memory only | as long as something of that table's chat is kept | the client's pruning; the player (Delete this chat, Delete all, "Forget this device") |
| Received messages this device could not open yet (still encrypted by their sender, and encrypted again) with their sender's handle | registered native accounts: `vault/<scope>/chat/unopened.bin` on this device only, never in the account's archive; guests/browser tabs: memory only | until they open, at most 30 days and the newest 64; none with the history off | the client's pruning; the player ("Forget this device") |
| That the player deleted an older table's chat: the game's id and the time (encrypted) | the chat state above, and with it the account's archive at Central, which cannot read it | 366 days, longer than any history | the client's pruning |
| A reported chat message (its text, whether its signature checked and, when it checked, the sender's public tag) | leaves the device for the gateway (`POST /social/reports`), then the feedback service | as other reports | as other reports |
| Game state | engine process memory | the game | the process exits |
| Deck editor observations from completed games, including game and deck IDs, own card counts, turn sums, final hand counts and estimated duel strategy and result. Opponent identities and card lists are excluded. | Client session memory only | Latest 48 eligible games | Oldest first, session reset, new sign-in or process exit |
| A language-model seat's game data (its seat's view: board, its own hand, log lines, card text, seat numbers; no display name, handle, tag, account, game id or deck name) | leaves the machine its bridge runs on (the seat agent's, or the player's own) for the profile's provider | the provider's own terms | — |
| A ranked game against a language-model AI player, only when the person's search accepts "All AIs": the AI seat's view of it (the board, the person's moves and the cards they show, as `P1…Pn`; no name, handle, tag, account or game id) | leaves the operator's seat agent for that model's provider | the provider's own terms | choosing "People only" or "Local AIs" beside the ranked search, at any time |
| Whom an account's ranked searches accept (people only, local AIs, all AIs) | the device's `client-settings.json` (`ranked_opponents`, by Central public id), and Central beside each ticket | until changed; on Central, with the ticket | the player, at the ranked desk |
| A language-model seat's reports file, `reports.jsonl` (31.10.2026): per report the game's id, the seat's number, the question and turn, the model's id and profile name, the model's words (`kind`, `severity`, `confidence`, the cards it names with the words it quotes, the rule numbers it cites, `observed`, `expected`, `references`), the seat's checks of them and its dedupe key, the question as the seat showed it and the answer (`decision`: the options' words, seats as `P1…Pn`), how many lookups it made, when; nothing else (no name, no game log) | the machine the bridge runs on, readable by the account it runs under alone (since 01.11.2026 the file is made `0600` and a directory made for it `0700`, whatever the umask; a file an older build left readable by others is narrowed at the next report): `--reports-dir` or `--transcripts` where given, else `llm-reports/` beside the bridge's settings file (a player's config directory, `~/.config/baylee/llm-reports/` on Linux); a seat agent's bridges in its state directory, `reports/` | until the player or the operator removes it: one line a report as it is filed, at most 25 a game, never read back, sent or cut short by the bridge | the player; the operator |
| A language-model seat's reports of rules or engine errors (the model's words, its id and profile, where in the log each was made, and the seat's own game log: the lines its seat was told, seats as "You" and `P1…Pn`, no name) | the bridge's `reports.jsonl` (the words, not the log; the row above); at the game's end leaves for the gateway (`POST /reports`, the seat's session; a chair on its host's ticket on its seat token, `POST …/chair/report`, filed under the host's pseudonym), then the feedback service, or Central where `BAYLEE_REPORTS_TO=central`, with the game's record ([below](#language-model-seats)) | as other reports | as other reports |
| Hosted profiles' states, games and spend as their seat agents report them | gateway memory | while the seat agent is connected | its leaving, a restart |
| Who may seat each hosted model: per profile id a policy, and the account ids on its list, who added each and when | Postgres `llm_profile_access`, `llm_profile_allow` | until an admin takes the account off the list | an admin; the account's deletion (cascade) |
| A hosted profile's definition, its spend book (per game: time, model, reserved, spent; nothing of the game), its key | the seat agent's machine (`hosted.json`, `spend/<id>.json`, its key directory) | until the operator removes them | the operator |
| Server logs | stdout | the host's choice | the host |
| Legacy import file | disk, `STORE_PATH` + `.imported` | indefinitely | nothing |
| Client settings | the player's device | until the player removes them | the player; a guest's token at sign-out |
| A report the player sends | leaves the device for the gateway (`POST /reports`), or, signed in nowhere, for the feedback service (`POST /client/reports`) | see [Reports](#reports-and-crash-reports-309-310-314) | — |
| Record of a game the client hosted (against the house) | the player's device, `records/` beside the settings; in a browser, the page's private file system, which only pages of the same origin can read | the last 20 games, at most 64 MiB together | the client, oldest first; the player, in a browser also by clearing the site's data |
| Anonymous offline count: one random value per offline game, nothing else (`POST /client/alive`) | leaves the device for the feedback service once a minute while a game it hosts runs; kept in the service's memory | 150 s after the last beat; a restart forgets it | switching "Send anonymous usage count" off (Settings › Privacy & Data; default on); no feedback service known sends nothing |
| A message sent with the landing page's contact form (its text, the name and e-mail address only if given, the page's language, when) | the feedback service's Postgres, `feedback_contact` | 90 days after an admin marked it done, a year after it came at most | `contact::sweep` (before a message is taken and before the list is read); an admin's deletion. See [Contact messages](#contact-messages) |
| Device id for direct reports (random) | the player's device, `client-settings.json` (`report_device`) | until the player removes it | the player |
| Which terms version this device accepted at each gateway (a copy) | the player's device, `client-settings.json` (`terms`, by gateway address) | until the next acceptance there replaces it | the player |
| When this device's administrator looked at a gateway's page last, and before that | the player's device, `client-settings.json` (`manage_visits`, by gateway address); the moment goes to that gateway with the question what happened since, which keeps it nowhere | until the next visit replaces it | the player |
| Game record | Postgres, written by the gateway (#315) | without a time limit | nothing |
| Crash file | the player's device, `crash-report.json` | until the next start sends or discards it | the client |
| Public login and tavern loops, signed media inventory | native client, local `vista/` cache and GitHub's raw content host; in a browser, the page's private file system for what is newer than the page | local copies until removed, in a browser until a newer catalog no longer names them; GitHub's own terms for requests | player can remove the directory while the client is closed, or clear the site's data |
| Update check (#326) | leaves a desktop client for `api.github.com` and GitHub's download hosts | GitHub's own terms | switching "Check for updates automatically" off |
| Update choice and payloads | the player's device: `update.json`; per-user updater state (paths below) | choices until changed; active and previous payload retained; older payloads removed on a safe next launch | the player; the launcher when no runtime is using them |
| Where the player was, across "Restart to update" (no secret) | the player's device, `resume.json` beside the settings (desktop only) | until the next start reads it; ignored after ten minutes | the client, at the next start |

## LAN party

A LAN party is only between the players' own computers
(`docs/play/lan-party.md`). We learn nothing of it, and it needs no account. The
game runs on the host's computer: the host could look at every hand, sees the
network addresses of their guests while the party runs, and keeps the records of
the last 20 games. Everybody in the same network sees the name of the party and
of its host.

## Friends and chat (beta.8)

**What the gateway can't read.** Outside the public lobby, message text,
card links, mentions and attachments are end-to-end encrypted on the
sender's device for the recipients' devices
(`docs/protocol/social.md` §"Friends and chat"). The gateway stores the
ciphertext until each device has it, at most `BAYLEE_SOCIAL_KEEP_DAYS` (14
unless set, 1 to 30; 1 day to a guest), and holds no key that opens it.

**What it does see and keep.** Who is friends with whom, requests and
blocks; the name and members of each group; which devices an account has
(public keys and an OS family); which account sent a message to which
conversation, when, and how large it was, until it is delivered; who is
online, what status they chose and at which table they are, in memory, and
shown only to their friends. None of this is logged: a log line carries
counts, never a tag, handle, conversation or ciphertext.

**What leaves the device on purpose.** A report of a message sends its text
and the key of that one message, so that the gateway can check that the
sender really wrote it. A report never carries other messages or the
history. The feedback service is sent the text and whether the check held; of the
sender never an account id and no pseudonym (it would be the keyed hash
that account's own reports carry, and beside the tag it would resolve
them), and only when the check held the sender's public tag
(`sender_tag`), so that an admin can find the account that wrote it and
act on it (ban it): a moderator must be able to act on reported content,
and the tag is already public in every handle. An unverified report names
no tag, so a forged one frames nobody. The reporter reaches the service
as the keyed pseudonym only, and no route of the service turns it back into
an account. Reports stay tied to their reporter on purpose (owner,
20.10.2026): a ticket system will let players follow their reports and be
contacted about them. Whoever runs the gateway holds the key and can compute
an account's pseudonym, and an admin with the gateway's console can match a
report's game to a table and its seats (`docs/feedback.md`). Who can resolve the sender:
an admin signed in to the feedback UI with the gateway's console
configured, through `GET /admin/accounts?tag=`.

**What is never chat.** The engine, game records (#315), record exports
and the AI's view never contain chat. A bug report carries chat only as the
player sends it: its screenshot of the window (ticked by default, used for
bug fixing only, owner 20.10.2026) shows what the window showed, an open
chat and the names at the table included. AI and language-model
seats receive none: a table's members are the accounts in its chairs, and
those seats have no account.

**Deletion.** Deleting an account deletes its devices, friendships,
requests, blocks, group memberships and every message still waiting for or
from it. Its groups pass to the member who joined first. Signing a guest
out deletes it, and the client deletes its local chat folder and keys.

**Picker history on this device.** For a registered player the client
keeps the last 24 linked card numbers, 16 recently used smileys, skin
tone, 24 recent sticker numbers and up to 128 favourite sticker numbers
in local settings. These lists are separate from message history. They
contain no search text, recipient or message. Guests keep them in memory.
A displayed card can request a printing or thumbnail from the usual card
services. Sticker files come from the public media store by digest.

### Replay links in messages

The sender chooses a finished game they played at an open table.
Anyone signed in with the link can watch the spectator replay. Recipients
can pass it on. The recording shown through a link has no private cards,
seat questions or chat. Human seats have neutral labels. A public lobby
message can carry only a game reference, which gives nobody access.

The gateway keeps the issuer, game, revocation id and a digest. The random
secret travels in the sealed message and, on opening the replay, in the
body of a request to the issuing gateway. It never goes into a URL or
the list of shares. The client keeps the link with the encrypted message
history and withholds report evidence for that message. A sender can
revoke it in the replay picker. Deleting the issuing account or the
record also ends access. Revocation cannot recall copies already watched
or downloaded. See [replay links](protocol/replays.md#replay-links).

## Adventure development realm

The opt-in [Adventure relay](protocol/adventure.md#adventure-relay) links
a native player session to a separately operated realm. The coordinator
receives the public display name, a connection UUID and an owner
pseudonym. The gateway hashes the signed Central UUID or the gateway-local
account UUID in [separate
domains](../crates/baylee-world-protocol/src/owner.rs). This identifier
persists across sessions. Anyone who knows the source UUID and domain can
recompute it. Treat it as personal data.

Other players can see a character ID, character name, appearance,
equipped items and position. The authenticated chat identity remains
separate. Only an owner receives their list of characters.
With social features enabled, a traveller can send a line of text with
their public name and tag to their current zone, party, guild or one online
whisper recipient. The sender receives a copy of a delivered whisper. Adventure chat
does not use the store-and-forward mailbox. The gateway holds pending
messages in memory and requests an audience from the coordinator without
sending it the message body. World workers receive no chat. The desktop
keeps up to 100 chat lines and 100 personal events in memory. It clears
zone messages on travel, party or guild messages on leaving that group, and
chat on disconnect. Leaving Adventure discards both histories.

The realm stores private, one-way friendship links between character IDs
until removed or either character is erased. The list shows names and
current presence. Presence is kept in memory.

The realm stores a guild name and its lowercase lookup key until the last
member leaves. Each membership saves the hero ID, the hero's name on joining
and admission order. Only members receive the roster and online status.
An invitation shows the guild and keeper names to its recipient for up to
one minute. Invitations and online status stay in memory. Erasing an owner
removes the memberships of all their characters.
Only the two participants see a pending trade and its terms. The coordinator
holds the one-use offer in memory for up to 60 seconds. A completed exchange
updates the characters' inventories together.

The Auction House saves up to five listings per character and a separate
balance for uncollected gold. A listing records its UUID, seller character
ID, slot, order, item or card and price. Town visitors see the UUID, goods
and price. They can identify their own listings and see their own balance.
A purchase or cancellation removes the listing. The market keeps no buyer
identity or transaction history. Erasing a character also deletes their
listings and balance.

Simulation workers receive region assignments, character IDs, positions and
movement targets. They receive no account identifiers, display names or
session keys. For each of up to five characters the realm saves a name,
appearance, position, three deck configurations, possessions, progress,
IDs of speakers previously met, a personal story and a revision. It does
not save a transcript of conversations. See [personal stories](play/adventure-stories.md)
for the optional local model, the separately enabled DeepSeek service and
the offline fallback. Remote writing sends the final recipient ID, up to
six fictional NPC profiles and IDs, per-NPC meeting flags, gold and the
number of quests finished to DeepSeek for an epilogue. A greeting uses
the fictional speaker's name, role and authored profile, the current
meeting and quest context, a small variation number and relevant authored
quest titles. The realm keeps speaker rotation counters in memory for
this visit and discards them on departure. Both prompts exclude player and
character names, owner and session identifiers, chat and inventory.
The [development editor](../web/world-editor/README.md#optional-deepseek-drafts)
has a separate review step for author-supplied text and world content.
No remote writing is enabled by default.
Settling an encounter removes the roster
from its reservation. An encounter can remain linked to the gateway's usual
game records through its game ID. The gateway records final Adventurer
life totals in seat order with the game outcome and forwards them to the
coordinator for settlement. Existing game record policies still apply.

**Erasure is separate.** A gateway account deletion, expired guest or guest
sign-out currently leaves the owner's characters in the realm database. Use test
accounts in a controlled development deployment. Before removing the account
mapping, establish which Central UUID or local UUID owns the character.
Revoke access and let any active encounter settle. Run the
[realm erasure command](../crates/baylee-realm-store/README.md) with
`--central` for the signed Central UUID or `--local` for a guest or local
account UUID. Supply the identifier through protected standard input. A
known owner digest can be supplied the same way without a flag. Retry a
reservation conflict after settlement. No automatic cross-store deletion
or expiry job is installed.

## Language-model seats

A room's host may seat a language model the operator runs (`docs/llm-seat.md`
§"A hosted seat"), and a player may sit their own model with `baylee-seat`
on their own device. Either bridge sends the profile's provider, with every
provider, the same: its own seat's view as text
(the board, its own hand, the counts of the others' hands and libraries,
the log lines its seat is told, the question), its deck's cards, and the
Oracle text of cards it sees. No bridge names a player (owner, 13.10.2026;
`baylee_seat::narrator`): every seat is `P1…Pn` and the seat itself "you",
so no display name, handle, tag or account of anyone is sent, nor the
game's id or the deck's own name; there is no setting that names them.
Cards the others play face up are part of the game. The request carries no
other identifier either: no OpenAI `user` or Anthropic `metadata` field, no
header but the content type, the API version, the key and (for a managed
session) the session id the endpoint issued, whose label is a random UUID
and the seat number; no agent CLI is started. The room shows the vendor on the chair before anyone says
ready. A hosted profile may name a fallback profile that plays on when its
model is rate limited, or plays a new game whole while the profile is not available
(`docs/protocol/seats.md` §"A fallback profile"): another model, possibly
another address, but always of the same vendor, which the seat agent
enforces, so the vendor the room showed is still where the game data goes. It
is sent the same seat view, under the same pseudonyms, and the game's record
names the fallback's model from the answer it took over. The gateway keeps
only what the seat agents report about their profiles, in memory; the seat
agent keeps its profiles, one spend book per profile (when, which model, what
was reserved and spent) and its keys on its own machine. A key the console
sets passes through the feedback service and the gateway in memory only, for
that request, and is answered back by nothing.

A model's reports of rules or engine errors (31.10.2026, `docs/llm-seat.md`
§"Reports and lookups") are written to the bridge's `reports.jsonl` as
they are filed (where it keeps transcripts, where `--reports-dir` says, or
else `llm-reports/` beside its settings file; a seat agent's bridges in
its state directory), so a report the gateway never took stays on the
machine that played: the model's words and where it said them, never the
log or a name, readable by the account the bridge runs under alone,
kept until the player or the operator removes the file. At the game's
end they are sent, one bug report a report, under the seat's own
session, which the gateway passes on as it does a player's, to the
feedback service, or Central where `BAYLEE_REPORTS_TO=central` (its record
of the game attached, since the session's account sat at the game, a
host's own chair handed to its bridge included; the seat's account as a
pseudonym): the model's words about the game, in which players are
`P1…Pn`, the model's id and the profile's name, where in the seat's log
each report was made, and the seat's own game log, and nothing else. The
log (since 31.10.2026) is what a person's report carries as "your game
log", written by the same code: the lines the table told that seat, in
English, each with its turn and the host's clock when it was written
(milliseconds since 1970), the seat "You" and every other seat `P1…Pn`, the
same pseudonyms the model was told, and a roster of seat numbers, those
pseudonyms, whether the house AI plays a seat and its team. No display
name, handle, tag or account is in it, and nothing the seat was not
shown: a card another seat drew or holds is "a card", a face-down card
stays face-down; the seat's own draws are named, as the table told them.
The seat's view (its board, hand, the counts of libraries and hands) is
not sent at all. A long log loses its oldest lines to stay within the
report's size, and the report says how many. Like a person's report, it
is not sent if the seat's session or seat token is anywhere in it
(`bugreport::seal`). `--no-send-reports` sends nothing.

**A host's seat bridge reports under the host's pseudonym** (owner,
31.10.2026). A chair taken on its host's ticket (a model the host's own
client started, or a hosted model the host ordered for the chair) has no
session; it sends the same report on its seat token
(`POST /lobby/games/{id}/chair/report`, `docs/feedback.md`), and the
gateway files it as if the host had sent it: the reporter is the
pseudonym of the host who handed the chair over and answers for it, the
report counts against the host's reports an hour, and that one game's
record is attached (the chair played it; the record names the host as
`delegated_by` already). So a model's report, written by the model and
never seen by the host, is linked to the host's other reports at that
gateway by the pseudonym, as the host's own would be; nothing else of the
host is in it, and nothing names the host to the service. Once a chair a
game, and only about that game. A lookup sends a card's name, and only
that: to the gateway's catalog under the seat's session, or, for a
profile that says so, to Scryfall.

### Who may seat each model (owner, 13.10.2026)

The operator decides per hosted profile which players may seat it
(`docs/protocol/seats.md` §"Who may seat which model"): every registered
account, only the accounts on the profile's list, or nobody.

- **Kept:** per profile id its policy, whether it is the default for
  registered players, when it was last changed and by which admin
  (`llm_profile_access`); per listed account the account id, the profile,
  when it was added and by which admin (`llm_profile_allow`). No name, no
  reason, nothing about the player's games. A row goes with its account
  (cascade), and an admin takes it off the list.
- **Why a list of people:** the owner wants access to a model granted per
  player, by username. A list is the smallest thing that says it.
- **Seen by:** the feedback service's signed-in admins, on the Models page,
  through the gateway's loopback console (the list with each account's
  username, display name and handle, and the admin who added it). A player
  is never shown a list: the gateway only leaves out of their own offer the
  profiles not open to them, and no route tells a player who else may seat
  one.
- **Finding a player to add:** the list editor's type-ahead,
  `GET /admin/accounts/lookup?q=` (owner, 13.10.2026: fine-grained access
  per player needs a player picked by name). It answers registered
  accounts only (never a guest), whose username or display name *starts*
  with what was typed, at least two characters, at most ten, and per
  account only its id, username, display name and handle: less than the
  console's account search above already shows, and nothing it does not.
  It is read per request and kept nowhere; reads are not audited, like the
  account search's.
- **Logs and audit:** each change is a line on `baylee_gateway::audit` and
  a `feedback_audit` row (kept indefinitely, §"Reports and crash reports
  (#309, #310, #314)"), naming the admin, the profile id, the policy, and
  the account ids added or taken off; never a username, display name or
  handle.

## The assistant

The client's assistant (`docs/client/assistant.md` §"The assistant") is
Baylee Central's: the client sends what the player asks for to Central
under the player's Central session, and Central asks the language model
the operator configured. What goes out, by place:

- **Game log** sends the question and at most 100 visible events through
  the selected turn. The client formats these without roster names, chat,
  wall times, screenshots or a replay. A player's own question may still
  identify them. The log can include cards that player saw privately.
  With the structured explanation task each event includes its turn,
  phase and any linked Oracle IDs, printing IDs and finishes. Central adds
  English card names and Oracle text. The initial window covers up to
  three turns. Only player confirmation sends an expanded excerpt of up
  to nine turns as another metered request.
- **Bug review** sends the draft on explicit request. Only with the log
  selected does it include the same bounded context from the frozen
  report log. The player can remove the model's
  assessment before sending the report. An assessment submitted with a
  report follows that report's retention policy.
- **The builder's search**: the player's sentence and the box's current
  filter.
- **A new table**: the sentence and the clocks the form lists (and the house
  AI's levels, a list the form sends empty today); never the table's name,
  password or anything else already typed into the form.
- **The table assistant**: the host's words and the room in numbers (who has
  each chair by kind, teams, readiness, starting life, rules). A name of a
  player, deck, model or ban list goes along only where the host's words
  have it. Words in which this device finds a password, or a word for one,
  are not sent.
- **The import dialog** sends the text, up to 60,000 characters, only
  when the player presses "Read with the assistant". An optional preceding
  **Load file** action contacts GitHub directly for a public export. GitHub
  sees the requested repository, file, revision and the device's network
  address. The request carries no account credentials. Neither Central
  nor the AI receives the file URL.

Each carries the client's language and the chosen tier, nothing else. The
client adds no account identifiers (Central's `central:docs/website/assistant-settings.md` §6): no account id,
name, tag or address, no `user` or metadata field. Central keeps a job in
memory until it is read, at most two minutes after it finished, and the
daily counts per account in memory too (a restart forgets them); it logs a
job's task, tier, outcome, duration and token counts, never the words, the
filter, the pasted text or the answer. The client keeps none of them past
the screen: the only thing it stores is the name of the provider whose
privacy sentence it showed (`ClientSettings::assistant_told`), so the
sentence stands again when Central names another. The words never reach the
client's log or dev-control's `/state`.

## Accounts

`crates/baylee-db/src/entity/account.rs`. The gateway writes a guest
(`store::create_guest`, `crates/baylee-gateway/src/store.rs`) and its
projection of a Baylee Central account (`baylee_db::central::projection`);
the accounts from before Central are rows it keeps
(`docs/central-login.md` §"Legacy migration").

- **Stored:**
  - `id`: a UUIDv7.
  - `username` and `username_key`, its lower case: the login. The entity says
    "Private: never shown to another player".
  - `display_name` and `tag`, which others see as `Name#tag`. `tag` is an
    identity column, and the entity notes it is "also a registration counter".
  - No password and no password hash. The column that held the Argon2id
    hashes of the accounts from before Central was dropped on 19.11.2026
    (migration `m20261119_000032_drop_account_password`). The hashes of the
    accounts that have not moved yet are in Baylee Central's legacy store
    until 30.06.2027 (`docs/central-login.md` §"Cutover"); backups of the
    gateway's database from before that migration still hold them.
  - `email`: optional. Registration writes none since #269. Only accounts
    imported from the legacy file carry one.
  - `confirmed_at`, `created_at`, `lang` (the language a mail is sent in),
    `guest`.
  - `terms_version` and `terms_accepted_at`: for a local (legacy) account
    on a gateway with terms of use (WG-1), which version the account last
    accepted and when (`POST /account/terms`); empty until it does, on a
    gateway without terms, and always for a Baylee Central account, whose
    acceptance Central keeps. Only the last acceptance is kept, and not the
    language the terms were read in (the version is one for all of them). It
    goes with the account.
  - `must_change_password`, and `banned_at`, `banned_until`, `ban_reason`,
    `banned_by` (beta.8, below): what an admin set on the account, gone
    with it.
  - `last_here`: the UTC day the account last had a socket open here, for
    whoever administers the gateway; a day and no moment, overwritten by the
    next, gone with the account.
  - No IP address, user agent or time of a sign-in is stored anywhere.
- **Why:** the username signs in. The display name and tag are how other
  players see and find the account (`GET /players/{handle}`). The e-mail
  exists only to reach the player; while #280 is open, sign-in by address
  is also accepted.
- **Seen by others:**
  - `GET /players/{handle}` answers `id`, `display_name`, `tag` and `handle`
    to any signed-in session, guests included.
  - The lobby shows handles, never ids.
  - `GET /me` shows the owner its id, e-mail, username, display name, tag
    and whether it is a guest.
- **Kept:** until its player deletes it.
- **Removed:** `DELETE /account` (`account::delete_account`), on the
  session alone: a guest's, or a Baylee Central account's, which Central
  checked as the request came in. A password that a client from before the
  cutover sends is ignored. In the client it is
  "Delete account" on the settings screen (#292). One statement,
  `baylee_db::accounts::delete`, deletes the row, and the foreign keys
  cascade to its decks and their history, sessions, confirmations, settings
  and picture claims
  (`crates/baylee-db/src/migration/m20260915_000001_account_side.rs`,
  `…m20260916_000002_deck_kinds_and_history.rs`,
  `…m20260925_000008_upload_owners.rs`). Then the gateway
  removes the pictures nobody claims any more (see below) and takes the
  account out of every lobby table and socket (`account::forget_accounts`).

## Guests (#269)

- **Stored:** an `account` row with `guest = true`, a display name ("Guest"
  unless one was given), a tag, `lang`, `created_at`, and one session. A
  `CHECK` keeps a guest without username or e-mail
  (`account_guest_holds_no_credentials`, from `m20260925_000007`). A guest
  may keep decks and settings, and may not
  upload images (`cosmetics::upload`).
- **Kept:** `auth::GUEST_TOKEN_TTL`, 30 days, renewed at most once a day
  (`auth::Lifetime::GUEST`): 29 to 30 days after the guest's last request.
- **Removed:**
  - `store::purge_guests` (`baylee_db::guests::purge`) deletes every guest
    with no live session. It runs every 600 s in `spawn_cleanup`, after the
    session sweep.
  - `POST /auth/logout` deletes the guest at once.
  - `DELETE /account`, with the guest's session.
  - Every way, the cascade takes its decks, history and settings, and the
    gateway lets go of it as of a deleted account (above).
- **Limits:** `BAYLEE_GUEST_CAP` caps live guests (default 1000), and
  `BAYLEE_GUESTS=off` turns guests off.

## Sessions

`crates/baylee-db/src/entity/session_token.rs`, `auth.rs`, `store.rs`.

- The gateway keeps Central's signed public player tag in session memory for friend visits and forgets it with the session.
- **Stored:** `token_hash` (SHA-256), `account_id` and `expires_at`. The token
  itself is never stored: 256 bits from the OS generator, handed to the
  client once (`auth::new_token`). Every sign-in adds a row.
- **Kept:**
  - an account's session: `auth::TOKEN_TTL`, 12 h, renewed at most every
    6 h (`Lifetime::ACCOUNT`);
  - a guest's session: as above.
- **Removed:**
  - `store::sweep_tokens` every 600 s;
  - `store::resolve_token` when an expired one is presented;
  - `store::drop_token` at sign-out.
- **Other secrets, in memory only:** seat and engine tokens as SHA-256 hashes
  (`lobby::LobbySeat`, `lobby::LobbyGame`), and a room password as an
  unsalted SHA-256. They go with the lobby table.

## Closed beta keys (#317), gone

The closed beta ended on 10.11.2026 and its keys went with it. While it
ran, the table `invite` held the SHA-256 of each key, a note naming whom
the operator made it for (at most 100 characters), its uses, expiry and
revocation, and `account.invite_id` said which key let an account in.

The migration `m20261110_000030_drop_invites` drops both: the table with
every note in it, and the column. Nothing else about an account is
touched. No key and no admission is written any more, no route shows one,
and the sign-in limiter counts no key tries. Backups taken before that
migration still hold the table until they age out.

## The admin console's numbers

`GET /admin/stats` (`docs/protocol/administration.md` §"The admin
console"), on a loopback listener of the gateway's own and shown to the
feedback service's signed-in admins on its Overview.

- **What it reveals:** counts and sums only: accounts (all, with an
  address, confirmed, admitted by a key, made today and in the last 7 and
  30 days), guests, live sessions and the accounts they belong to, players
  with a lobby socket open or at a table, games running, waiting, started
  and finished, agents and their capacity, and keys by state. No list of
  users, no name, username, address, account id, game id or IP; the
  gateway's e2e test holds the answer free of the names it registered.
- **What a count can still tell:** on a small gateway a count is close to
  a person. "1 player online" or "1 account made today" says that somebody
  is; the admins who see it are the operator's own, signed in at the
  feedback service.
- **Kept:** nowhere. The numbers are counted from the tables and memory
  above at each request; neither the gateway nor the feedback service
  stores them. The service's audit keeps who made or revoked which key id
  through the console, and when (`docs/feedback/service.md` §"What is
  kept, and where").
- **Logs:** the gateway logs each change made through the console on
  `baylee_gateway::audit`: the admin's name (an operator's, not a
  player's), the action and key ids; never a key, the token, or a key's
  note.

## The admin console's lists of people

`GET /admin/accounts`, `/admin/accounts/{id}` and `/admin/live` (owner,
09.10.2026: the operator wants to see who plays), on the same loopback
listener and shown to the same admins (Accounts and Live in the feedback
service's UI).

- **What they reveal:** per account its id, username, display name and
  tag, whether it is a guest, when it was made, its language, whether it
  has an address and whether that was confirmed (never the address),
  whether a key admitted it and that key's note, the terms version and
  when it was accepted, how many decks, recorded games and live sessions
  it has, its decks' names, formats, sizes and versions (never their
  cards), its latest 25 recorded games with the handles of the others at
  the table, and whether it is in the lobby or at which table now. "Last
  active" is derived from the latest session's expiry, which the store
  already keeps; no sign-in time, IP or device is stored or answered.
- **Kept:** nowhere new. Every answer is read from the rows and memory
  listed above at each request; neither the gateway nor the feedback
  service stores it, logs it, or audits reads.
- **Seen by:** the feedback service's signed-in admins only. The
  gateway's e2e test holds the answers free of password hashes, tokens
  and addresses.

## What an administrator sees from the game client

`/manage/…` on the gateway's public port (owner, 22.12.2026;
`docs/protocol/orders.md` §"Administration from the client"), for the accounts
that administer this gateway: Baylee Central's administrators on the official
one, the owner's list at Central on any other.

- **What it reveals:** the numbers of `/admin/stats`, and who is online: the
  handle, whether it is a guest, since when they have been here, and where (the
  lobby, a table, or which game they watch); the running and waiting tables with
  who sits at them; what the machine, the gateway and each game's process use.
  Not the client's version or platform, which the gateway does not know, and no
  address.
- **Watching a game:** an administrator can follow a running game, also one
  whose host allows no spectators, unless the gateway's operator switched it off
  (`BAYLEE_ADMIN_WATCH=off`). They see the open table and, only where the
  operator switched that on (`BAYLEE_ADMIN_WATCH_EVERYTHING=on`), what it hides:
  every hand, every library in its order, the sideboards, what lies face down,
  and which player is being asked and for how long (owner, 25.12.2026). They see
  the table as its players do: names, ratings and ranks, portraits and avatars,
  sleeves and playmats (owner, 28.12.2026); in a ranked match Baylee Central tells
  these to its own administrators where its operator switched that on
  (`admin_ranked_players`, off until its privacy notice names it), and to nobody
  who administers the gateway alone. No chat.
  Not a game they play in or one of their own draft, nor a match of two gateways,
  a Tower run, an
  Adventure or a challenge. Nobody at the table is shown that they do, and
  nobody else is sent any of it. A game that began before the update shows them
  what a spectator sees.
- **Kept:** nothing, the hidden cards of a followed game neither: they go to
  that administrator's client, which writes them nowhere. That an administrator
  was shown them is in memory while the gateway holds that game or its rematch,
  so that they take no chair there. "Since when" is a moment in memory that goes
  when the person does; the measurements are one hour in memory and name games, not
  people; their means are kept for 90 days as numbers alone.
- **Logs:** ending a game, with the administrator's account at Central and the
  game's id, never the reason. Reading and watching are not logged (owner,
  18.12.2026).

Since 25.12.2026 the page also shows (`docs/protocol/orders.md` §"More
of the administration from the client"):

- **Accounts:** handle, whether a guest, since when, the UTC **day** they were
  here last, how many games and decks, the latest ten games with who else sat
  there, their bans with the reason, and since 0.6.0, where the operator set
  `BAYLEE_ADMIN_WATCH_EVERYTHING=on`, the decks they keep at this gateway, by name
  and card. No sign-in name, address or e-mail, and no search by one. A deck kept
  at Central is encrypted there and never here.
- **Finished games:** kind, format, when, how long, how it ended, and the handles
  at the table; since 0.6.0 also which level or model an AI's chair had, and
  every chair's colours and commander and, with that same setting, its deck
  list, out of the game's record. A ranked chair has no name here: an
  administrator of Central is told it by Central, in their own client, with
  rating and rank, under the same switch of Central's as above, and the gateway
  does not learn it. [Inspecting a game](protocol/inspection.md#one-game)
  also shows the spectator log during play, then an anonymous public tape
  and totals by turn. With both watch switches on, administrators can read
  the finished record, including decks, seed, decisions and their times.
  Ranked games, games with their own viewing rules and the administrator's
  own games are excluded. Hidden Teams records stay private. No chat.
- **Sums** over a period include commanders, colours, cards and identical
  deck lists only for UTC days on which at least five decks contributed
  to that count. A single deck counts where that same setting is on.
- **The gateway's log and errors** (0.6.0): its last 20,000 lines in memory, and
  its warnings and errors for 7 days in the store. They are the lines of our own
  programs without the audit's; a field that would name a person, an address or a
  key is left out, and what looks like one inside the words, or like a file's
  path, is blotted out. An error is counted by the words the program has for it, never by what was sent.
- The gateway counts identical decks by day with a fingerprint of
  their sorted cards and commanders. That count has no player or game
  id. The fingerprint never leaves the store. A comparison gives each
  list a number within that comparison. Weekly return counts use
  dates played under the same account. Guests and registered players
  have no common identifier for measuring conversion.
- Process figures give sizes, traffic and file counts. Individual
  process readings stay in memory for an hour. Only totals and means
  without game identifiers go into the 90-day history.
- Database activity shows counts, lock modes and statement kinds and
  ages. The database sends no query text, parameter, address or user
  name in these figures.
- The opening time of each connection disappears with it. For finished
  games the gateway keeps counts of lost connections and total engine
  response time by seat. It marks timings after a restart as partial
  and withholds totals that include them. Administrators can group play by UTC hour, format,
  colours and commander. A reported game says nothing about who reported it.
- **What happened** since the asking administrator was last here: their own client
  says since when, and the gateway keeps that nowhere. Other administrators'
  orders are a number there. The audit names who gave them and records
  states before and after the operation, such as a limit or whether an
  account was banned. The snapshots contain no account identifier,
  message or reason.
- **What it writes:** a ban as below, a card block, an announcement, and in the
  log the act, the id it was about and the administrator's account at Central,
  never what was typed. A line said to a table or privately to one account
  is available from memory for two minutes. Only that account receives
  its private line. The gateway commits the result of a scheduled maintenance,
  sign-in change, sign-out or local deletion with the database change.

## What an admin may do to an account (beta.8)

From the feedback service's admin pages, through the gateway's loopback
console (`docs/protocol/administration.md` §"Acting on an account"): ban
or lift a ban, delete an account, end a running game. The admins are
the operator's own, signed in at the feedback service; no player can do
any of it to another.

- **Finding the player:** the console's account search above, which
  existed already (owner, 09.10.2026). Nothing new lists people.
- **A password reset** is no longer possible: the route went with the
  cutover, and the gateway keeps no password. An account an admin reset
  before it and that never chose its own still holds
  `must_change_password`; the gateway admits no session of it, and nothing
  at the gateway clears the mark.
- **A ban** keeps on the account row the admin's reason, its start and
  end, and the admin's name (`banned_by`), so the player can be told why
  and until when, and the admins can see it. The reason is shown to that
  player only, once Baylee Central has signed them in and the gateway
  refuses the admission (or to the banned guest's own session), and to the
  admins. The row is overwritten by the next ban and cleared
  by an unban. `account_ban` keeps each ban beside it, with its reason, its
  start and end, who ordered and who lifted it, so an administrator who
  decides about an account knows what went before. Both go with the
  account. Neither audit holds the reason.
- **A deletion** is the player's own deletion, done for them: everything
  under §"Accounts" goes the same way, in the same statement.
- **Ending a game** keeps nothing about anybody: the reason is sent to the
  players at that table and is not stored.
- **Audit:** the gateway's log (`baylee_gateway::audit`) and the feedback
  service's `feedback_audit` name the admin, the act, the account's or
  game's id and a ban's end; never a password or a reason. `feedback_audit`
  is kept indefinitely, like the rest of it (below); the log as §"Logs"
  says.

## Confirmation mail

- **Stored:** `confirmation(token_hash, account_id, expires_at)`, the hash
  only. Valid `CONFIRM_TTL_SECS`, 24 h.
- **Sent:** only to an address on an unconfirmed account, and only when
  `POST /auth/confirm/resend` names it. New accounts have none, so in
  practice only imported accounts get mail. The mail carries the display name
  and the link (`mail::Mailer`). Without `BAYLEE_SMTP_URL` nothing is sent.
- **Removed:**
  - `store::take_confirmation` when the link is used;
  - `store::clear_confirmations` removes all of an account's links when it
    asks for a new one;
  - `baylee_db::confirmations::sweep` removes every expired link, every
    600 s, beside the session sweep (#293);
  - the account's deletion, by cascade.

## Decks

`crates/baylee-db/src/entity/deck.rs`, `deck_version.rs`.

- **Stored:**
  - name, format, `description` (free text), card rows (a row may carry a
    note of up to 500 characters, `baylee_core::deckrow`), sideboard,
    commanders;
  - the ids of the sleeve and mat images, only ones the player uploaded
    (#292);
  - `copied_from`/`copied_version`, version and `updated_at`.
  - Each change to the lists keeps the previous lists in `deck_version`,
    with a `summary`. The migration's words: "History only ever grows, and
    no row is ever rewritten".
- **Seen by others:** the deck's name and format while seated at a lobby
  table. Claimed participants also see format violations during room setup
  as described under [Lobby tables](#lobby-tables-memory). Its
  cards go to the engine as card indices and printings, with no account id,
  deck name or note (`baylee_core::preset`).
- **Kept:** indefinitely.
- **Removed:** `DELETE /decks/{id}` (`store::delete_deck`), and the history
  with it by cascade. The sleeve and mat files stay while an account claims
  them (see below).

An account deck can also select a sleeve and playmat from its owner's event
inventory. The encrypted deck revision holds those selections. For a casual
game the owner authorizes Central to share the selected surfaces at one
registered gateway, for one game and seat. The host keeps the confirmed
invitation and appearance metadata in memory. A participant, including a
guest, can read the equipped image while their chair and the wearer's
permission remain active. An appearance response contains its finish,
dimensions, format, size and content digest. The gateway transfers event
appearances separately from the rules record and replay.

Central retains the invitation digest for up to five minutes before
confirmation, then allows image reads for up to ten minutes. A confirmed
selection can be recovered on a fresh sign-in by the same account at the
same gateway, game and seat for up to 24 hours. The host reports game end
to retire these records. Central's retention sweep removes expired rows.

### Cards the decks at Baylee Central wait for

`crates/baylee-db/src/wanted.rs`, `crates/baylee-gateway/src/routes/wanted.rs`.
Cards that lie in decks are written first, and a deck at Central is encrypted,
so the client of a signed-in Central account tells the gateway which cards of
its decks no game takes yet (`PUT /cards/wanted`).

- **Stored:** the account, the `CardIndex` of each such card, at most 200, and
  the day they were last said. No deck, no title, no number of copies, and no
  card that can be played.
- **Sent:** once in a session and when the set changes. Never offline, as a
  guest or for an account without decks at Central.
- **Seen by others:** administrators see per card how many accounts wait for it
  ([What an administrator sees](#what-an-administrator-sees-from-the-game-client)).
  Nobody is named, and nothing reads the list of one account. On a small gateway
  a count is close to a person.
- **Kept:** until the next list replaces it; 90 days after the last one it is
  deleted. An account that holds no such card any more has no row.

## Ban lists

`crates/baylee-db/src/banlists.rs`, `crates/baylee-gateway/src/banlists.rs`.
An official list is the card feed's and nobody's; what follows is a player's
own.

- **Stored:** the list's name and format, which cards it names and what it says
  about each (`banlists`, `banlist_entries`), a version, when it last changed,
  and `owner`, the account it belongs to. That last column makes a list
  personal data: the name is free text its owner wrote.
- **Seen by others:** nothing, until its owner hosts a table with it. A list
  that is not the caller's answers as if it did not exist, on every route,
  and it can be neither read nor copied. Nothing on any route says whose a
  list is, not even at the table it is used at.
- **At a table** the room holds a copy in memory (§"Lobby tables (memory)"): its name, its
  cards and its version, not its owner. Those at the table read all of it;
  anyone else who can see the table sees that it has a list, whether it is
  official, and nothing more. A deck it turns away reads the cards it was turned
  away for, so a player who tries learns those of the list.
- **Kept:** indefinitely.
- **Removed:** `DELETE /banlists/{id}`, or by cascade with the account. A room
  already holding the list keeps its copy until the room is gone, which is at
  most the times §"Lobby tables (memory)" states, and a running game keeps the
  version it started under for as long as the game.

## Settings

Deck folders, tags, favourite decks and cards, play statistics, saved
variants (including notes) and banner choices are private preferences.
The banner stores an owned item's identifier and framing values. These
preferences are excluded from game submissions. Central accounts save them
with their account document. Gateway accounts use the settings store below.
Offline play uses the device's shelf. While signed in, writes to the local
settings file and its recovery copy retain the offline shelf. Signing out
clears the search and filing drafts and restores the offline shelf.

- **Stored:** `client_settings(account_id, doc, updated_at)`. The gateway
  treats `doc` as opaque JSON of at most 16 KiB (`MAX_SETTINGS_BYTES`). The
  client stores its `Preferences` there: keymap, phase stops, automation,
  standing answers to abilities, and display and sound choices
  (`baylee_client_core::prefs`).
- **Kept:** indefinitely. Each save merges into it per top-level key (a
  key the save names is replaced, `null` removes one, the rest stay), so a
  key is gone only when a client removes it or with the account.
- **Removed:** only with the account.

## Uploaded sleeves and mats

`crates/baylee-gateway/src/cosmetics.rs`.

- **Stored:** a JPEG on disk under `BAYLEE_DECK_IMAGE_PATH` (default
  `deck-images`), named by the SHA-256 of its bytes. It is re-encoded from
  pixels after a crop and resize, so no metadata of the upload is copied.
  Two players uploading the same picture share one file. Who uploaded it is
  recorded, one row per player: `upload(image_id, account_id, kind,
  created_at)` (#292). The pictures uploaded before that were given to every
  account with a deck that showed them. A picture no deck showed had no
  owner, and the sweep below removed it.
- **Who may upload:** a registered session only, since guests are refused.
  Uploads are capped at 8 MiB.
- **Who may read:** anyone who has the id. `GET /images/{id}` asks for no
  session and is cached `public` for a year. A deck's images reach the other
  seats at its table through `GET /games/{id}/cosmetics`.
- **Removed:**
  - when the last account claiming it is deleted
    (`account::forget_pictures`): the file, and any deck's mention of it.
    Deleting a deck leaves the file to the account that uploaded it;
  - as the gateway starts, every picture with no owner that no deck shows
    (`account::sweep_pictures`, #301), under the same lock as an upload and
    a deletion. That takes the ones uploaded before #292 that no deck
    showed, and the files of a deletion the gateway stopped in the middle
    of. It logs how many went, not which.

## Lobby tables (memory)

`crates/baylee-gateway/src/lobby.rs`.

Booster drafts (`GET` and `POST /lobby/draft`) keep account ids, handles,
the room name, unopened packs, picks, registered decks, pairings and game
ids in gateway memory. The waiting list shows handles and room details.
Only the player sees their own open pack, pool and registration. The gateway
discards the supplied cube text after dealing. On leaving or account deletion,
the account and handle leave the draft. The house plays out a vacated chair
with its cards. The last departure removes the draft. Otherwise the cleanup
task removes a waiting draft two hours after creation or a started one after
twelve hours. A restart loses the draft. Each launched duel follows the
ordinary game record and recovery policy below.

- **Held:**
  - per seat: the account id, a hash of the seat token, the deck's name
    and a full copy of the deck, ready and team; for a host's seat bridge
    (`docs/protocol/chairs.md` §"A host's chair for a seat bridge") instead
    of an account id the host's account id and the name the bridge sat
    under, and its deck only here, never as a deck row;
  - per table: the host's account id, the room name, a hash of the room
    password, the game's preset, the format the host named, and a copy of
    the ban list it picked, without its owner (§"Ban lists").
- **Seen by others:** every signed-in session sees an open or running
  table's name, host, seat handles, deck names and whether it is locked;
  for a seat bridge's chair its name and the handle of the host it sits
  for (`delegated_by`).
- **Deck warnings:** only claimed participants of a waiting room see
  format violations, including the offending card identities and relevant
  counts. Host edits cannot reveal new card identities under a different
  format until that player selects a deck or confirms readiness. Until then
  other participants see the categories of violations. A shared card that
  violates team rules produces a single warning once both teammates are
  ready. The warning identifies neither the card nor the count. The names
  of cards with missing verdicts and cards affected only by a private list
  stay out of shared warnings. The gateway caches the check in memory.
  The warning is absent from game records, running game storage and public
  listings for other accounts.
- **Kept:** in `spawn_cleanup`:
  - a waiting table goes 2 h after it opened (`WAITING_TIMEOUT_SECS`);
  - a finished game goes 1 h after it ended (`OVER_GRACE_SECS`), unless a
    rematch room still points at it;
  - a restart loses all of it but the running games below.
- **Running games across a restart** (`crates/baylee-gateway/src/keep/`,
  `docs/history/2026-12-30-proposals/games-survive-restarts.md`): a running
  casual game is also written to gateway Postgres `running_game`, one row a
  game: the table's fields above (host, name, password hash, format, ban
  list copy) and per chair the account id, the seat token's hash, the key
  of the session the chair is bound to, the deck, team and seat bridge. It
  is written from the game's first stored record piece, at most five
  seconds behind memory, and removed when the game ends (with the record's
  last piece, in the same statement), when a restart cannot resume it, and
  with its record. Ranked duels, Tower runs and challenges have no row. A
  restart reads the rows back; a chair of an account deleted meanwhile is
  emptied first. A chair's session key is never a bearer: it is `central:`
  and the `sid` of the Central session that took the chair, and a local
  account's chair has none. The backup never saves the table, as it never
  saves sessions (§"Backups"): after a restore it is there and empty, so no
  game and no chair comes back from a backup.
- **Removed early:** a deleted account's chairs are emptied at every table,
  waiting, running or over (`Lobby::forget_account`), and so are the
  chairs its seat bridges sat in. Its seat and lobby sockets close. A
  running game plays on with the house in the emptied chair. A host who
  leaves a waiting room takes its bridges' chairs with it.
  A deck it supplied to another chair, including a mirror for the house,
  stays as a private room copy for the rematch. It loses its account and
  library ids, description, origin, sleeve and playmat. A restart checks
  the decks' owners even if the room has changed hands.
- **Counted, not shown:** `GET /lobby/stats` (WG-0) answers a signed-in
  session three numbers — players online, tables waiting, games running —
  and no ids. "Online" is the accounts with a lobby socket open (held in
  memory per account while the socket is, `presence.rs`) and those in a
  chair of a running game; it is never stored or logged.

## Rate limits (memory)

- `AppState.limiter` (10 per 300 s) is keyed by the client's IP address,
  for registration, guest sign-in and resend. `X-Forwarded-For` is read only
  from a peer listed in `BAYLEE_TRUSTED_PROXIES` (`rate_limit_ip`).
- `AppState.sign_in_limiter` (8 per 300 s) counts a locked room's wrong
  passwords, keyed `room:{account}:{room}`: nobody signs in with a password
  at a gateway since the cutover, and no key is tried since the open beta.
- The art mirror's limiter is keyed by account id (`art::OUTBOUND_PER_ACCOUNT`).
- `auth::RateLimiter` prunes a key's old hits when the key is used, and drops
  idle keys in a sweep that runs inside the next check made after a window
  has passed.
- No IP address is written to the database or to a log line.
- The feedback service's allowance for the offline count (`POST
  /client/alive`, 300 per address and 120 000 in all per hour) is keyed by
  address in memory as the direct reports' is, and never written down. The
  count itself is a map from each game's random value to when it was last
  heard, in memory, emptied 150 s after a game's last beat
  (`docs/feedback/service.md` §"Offline now").

## Games (agent and engine)

- The **agent** receives a game id, a per-game engine token and the gateway
  URL (`StartEngine`) and the kind of table the game is for, and nothing about
  players. It writes no files.
- The **engine** receives `GameSetup`:
  - the seats' handles (`Name#tag`, or "House AI"), for the whole game,
    also a player's who deletes their account during it;
  - the preset: seed, house rules, printings, and each seat's cards, team and
    controller;
  - then each seat's actions and standing answers.

  It keeps the game's journal in memory and writes nothing to disk except, in
  its development mode only, the port file. The process exits when its game
  ends, and the journal with it.
- The engine token reaches the engine on its command line
  (`baylee-agent/src/lib.rs`), which the agent's comment notes is visible in
  that machine's process list.

## Backups

The production server is backed up by `baylee-backup`, a separate private
program documented in the private `AceVik/baylee-backup` repository. Nothing in this repository writes a backup: `baylee-reboot` and
`baylee-orders` do nothing while one runs (`/run/baylee-backup/run.lock`), and an
administrator can have it started before its time (`docs/releasing.md` §"Orders
from the game client").

- **What:** every hour (`voll`) and every night (`archiv`), a dump of the
  gateway's, Central's, the Tower's (`baylee_tower`, once it runs) and the
  feedback service's databases, the deck images, the challenge and
  seat-agent state directories, and copies of the host's configuration. The
  secrets (the services' settings files and keys, among them all of
  `/etc/baylee-tower/` with the Tower's house seed and operator tokens, the
  database's TLS key and superuser password, the roles' password hashes) go
  into a bundle encrypted separately to the owner's recovery key, which the
  server does not hold.
- **Never saved:** the rows of sessions, confirmation links and running
  games (`session_token`, `confirmation`, `running_game`; Central's
  `sessions`, pairings, pending
  e-mail codes, push subscriptions and the like), the Tower's live host
  offers (`tower.host_availability`), the feedback service's admin
  sessions, the card catalogs, and any log.
- **Encrypted before upload:** restic encrypts everything on the server;
  only ciphertext leaves it, for the owner's Google Drive (Google Ireland
  Limited), which holds no key. The app may touch only files it created
  itself (OAuth scope `drive.file`).
- **How long, on Google Drive itself:** data in the hourly snapshots
  (which also hold short-lived data: undelivered chat messages and their
  deliveries, contact messages) **höchstens 14 Tage** (at most 14 days);
  the nightly archive, which leaves those tables' rows out, **höchstens 12
  Monate** (at most 12 months). The program forgets every hourly snapshot
  older than 13 days and every archive snapshot older than 51 weeks,
  counted from now whether backups run or not, and prunes every night at
  01:30 with nothing left in partly used packs (`--max-unused 0`) and
  without Drive's trash. So a deleted record is gone from Drive within 14
  days at most; in normal running the hourly set's last snapshot holding it
  is dropped about 13 days after the deletion and the next night's prune
  removes its data. The worked example is in that repository's
  `src/set.rs`.
- **Deleted accounts:** each run records the ids (UUIDs only) of gateway
  and Central accounts deleted, and of accounts whose Tower data was erased
  (gone from `tower.players`), since the run before, in a list that is part
  of every snapshot. After a restore of an older snapshot those accounts are
  deleted again: on the gateway through its own deletion
  (`DELETE /admin/accounts/{id}`); on Central through its own operator
  erasure (`central-service --erase-accounts-stdin`) and on the Tower
  through its admin action `erase_accounts`, each where the installed
  service has it, else the program names the step for a person and the ids
  stay in the deletion list on the server until it is done. Tower erasures
  are kept apart in that list, because the Tower uses Central's account
  ids: a Central deletion never erases Tower data, and a Tower erasure never
  deletes a Central account. When a deleted account's Tower data is erased
  at all is in
  §"Tower authority personal bests". Until a restore, a deleted account
  stays in older backups as long as they are kept (above).
- **A replaced database on the server:** a restore of a snapshot older
  than the live database's schema (after a deploy whose migration went
  wrong) keeps the live database it replaces, renamed
  `<name>_before_restore_<time>`, in the same PostgreSQL on the server, so
  that it can be put back. It holds everything the live database held at
  the restore, so an account deleted after the restore stays in it,
  **until the operator discards it**
  (`baylee-backup restore discard-previous`); nothing removes
  it by itself and there is no upper bound, but the program warns every day
  once one is older than 7 days. It is in no backup.

## Logs

- **Where:** every binary logs through `tracing_subscriber::fmt` to stdout (an
  engine to its error output, which is its agent's), at the level `RUST_LOG`
  sets. Unset that is errors alone, and for an agent and its engines also
  warnings and when each engine began and ended: the game's id, the kind of its
  table, how many seconds it ran and why it ended. There is no log file, no access log (no
  `tower-http` trace layer) and no JSON output. How long stdout is kept is up
  to whatever runs the process. The gateway keeps a part of its own beside that
  for its administrators, whatever `RUST_LOG` says: its last 20,000 lines in
  memory, and warnings and errors in `log_line` for 7 days. Where a supervisor
  runs the agent, what the agent and its engines log is among them, without what
  would name a person, an address or a key
  (`docs/protocol/orders.md` §"More of the administration from the client").
- **What is personal in them:** game ids, seat numbers, an agent's operator
  label, counts (for example "idle guests deleted"), and the id of a picture
  whose file could not be removed. No routine log line names a username,
  e-mail, display name, account id, IP address or token. The audit lines on
  `baylee_gateway::audit` do name the account ids an admin acted on (a ban,
  a password reset, model access; above), and a seat socket's lines name a
  game id and a seat number, which the gateway's database joins to who sat
  there.
  - The engine's development harness (`baylee-engine-server` without
    `--attach`) logs a connecting peer's address. It binds loopback by
    default and is not the hosted path.
  - `db_down` and a few sweeps log a database error's text whole (`{e:#}`).
    Whether a Postgres error can carry a stored value there was not checked.
- **Tokens:** no log line prints one. Some types would print one if they
  were ever logged with `{:?}`: `auth::IssuedToken`, `store::NewAccount` and
  `store::Account` (hash and e-mail), `baylee-agent`'s config, the engine's
  `Attach`, and the generated protobuf messages that carry a token. The
  client's `KeptGuest` and `cardtext::SignedIn` print `<token>` instead.
- **Tokens in URLs (#294):** a socket is opened with a ticket
  (`?ticket=`), bought over `POST /ws-ticket` with the session or seat token
  in `Authorization`, and the cosmetics route takes the seat token in
  `Authorization` too. A ticket in a proxy's access log is spent or expired
  within seconds. Until 2026-10-31 (UTC) the gateway still accepts the old
  `?token=` on `/lobby/ws`, `/games/{id}/ws` and `/games/{id}/cosmetics` from
  clients that have not updated (`BAYLEE_WS_LEGACY_TOKENS=off` ends that
  earlier), and logs the route, never the token, each time. What still
  carries a secret in its address: `/auth/confirm?token=` (a mailed link). The
  code a browser brings back from baylee.app is in the fragment, which no
  server sees, and is spent within a minute. The proxy configuration the
  repository ships for the browser client, `scripts/server/play.caddy`
  (`/play/`, #327), writes no access log, and a test keeps it that way.
- **Socket tickets, in memory only:** the gateway keeps each ticket as a
  SHA-256 hash with what bought it (an account id and its session's hash, or a
  game id, seat and the seat token's hash) and when, until it is used or
  `BAYLEE_WS_TICKET_SECS` (45 s by default) have passed; a sweep every minute
  removes expired ones, and a restart all of them.
- **Chair tickets, in memory only** (`chair.rs`): a SHA-256 hash, the room,
  the chair and the host's account id, and when, until redeemed, its host
  leaves the room or is deleted, or `BAYLEE_CHAIR_TICKET_SECS` (120 s by
  default) have passed. The host's client hands the ticket to its bridge on
  the bridge's stdin, never in its arguments or environment, and neither
  side logs it. Tries are counted per host account and per address
  (`AppState.chair_limiter`, 30 a minute each).

## Card data

The card catalog (`crates/baylee-catalog`) and the art cache
(`BAYLEE_ART_PATH`) hold Scryfall's card data and images, including artists'
names, and nothing about players. Requests to Scryfall send the User-Agent
`baylee/<version>` and a card or printing id, and nothing about who asked.
A gateway that keeps itself up to date asks GitHub for the newest version and
fetches it there: GitHub sees the gateway's address, and nothing of a player.

## The legacy import file

On first start against an empty database the gateway imports
`gateway-store.json` (`STORE_PATH`) and renames it `<path>.imported`
(`baylee_db::import::imported_name`); nothing deletes it. It holds the
imported accounts' e-mails, display names, password hashes, token hashes,
decks and settings as JSON. The import stores everything but the password
hashes, which stay in the file only.

## The client

- **Native** (`crates/baylee-client-table/src/settings.rs`): under the config
  directory (`$XDG_CONFIG_HOME/baylee` when set; else `%APPDATA%\Baylee` on
  Windows and `~/.config/baylee` elsewhere, `client-core::userdirs`), the
  client keeps:
  - `client-settings.json`: the language, the last username (for an older
    file, possibly an e-mail), the gateway list and how often each was used,
    per gateway a kept guest's token and handle, what reports may carry
    (#309), and per Central account (its public id, at most 32) whom its
    ranked searches accept (`ranked_opponents`; [above](#global-ranked-games-and-private-decks))
    and its record against AI players from the games played here
    (`ranked_against_ai`: wins, losses and draws by kind, the labels of at
    most 64 AIs it beat with the game id each was first beaten in, and the
    ids of the last 64 games counted; never sent anywhere);
  - `crash-report.json`, after a crash, until the next start deals with it
    (#310);
  - `records/game-<start>-<seed>.jsonl.gz`: the record of each game this
    client hosted itself (against the house): every input from the shuffle
    on, so every seat's cards, hidden ones included, and no name. The last
    20, at most 64 MiB together, oldest deleted first; one brought back
    from the archive counts from that moment (`bugreport::retention`). Written step by step as the game is played,
    and compacted when it ends or is left, so a crash leaves the game up
    to the step it happened in. They
    never leave the machine on their own (below);
  - in `client-settings.json`, `report_device`: a random id (32 hex digits)
    made for the first report sent straight (signed in nowhere), and
    `report_url` and `feedback_url`, the addresses the player set for such
    reports and for the feedback service;
  - in `client-settings.json`, `terms`: per gateway address, the version of
    its terms of use this device last accepted there (WG-1). A copy with one
    job: a guest coming back with its kept session signs in to nothing, so
    the gateway says nothing about its terms; the client holds `/info`'s
    version against this one and asks again only when they differ. The
    account's own record (version and time) is the gateway's, above; the
    terms sheet's note says both;
  - `resume.json`, only between "Restart to update" (a ready update, desktop
    only) and the next start, which reads and deletes it whatever it
    holds; ignored when older than ten minutes or not handed over by that
    restart (`client-core::resume`, `docs/client/restart.md` §"Restarting
    into an update"). It says where the player was: the chosen gateway's
    address, the username (or that it was a guest), the lobby's screen, the
    hub tab, the open settings section, the id of the deck open in the
    builder, a waiting room's game id, a hosted game's id and seat number, or
    a house game's record file name, seat names and engine hash, and how the
    table was being looked at (arrangement, visited seat, drawer, fold, zone
    browser). **No secret**: no session, seat token or password. The
    session crosses the restart only through pipes (relaunch helper,
    launcher, new client's stdin), never a file, an argument, the
    environment or a log, and a hosted chair's new ticket is asked of the
    gateway by that session;
  - `preferences.json`;
  - `offline-decks.json`;
  - `seen-gifts.json`, one SHA-256 digest per personal gift this device
    showed to an account; it names neither the account nor the gift
    (`docs/client-lobby/events.md` §"Personal gifts");
  - a card-text cache per language.

  Each is written `0600` on unix (`write_at`, tested). A registered
  account's session is held in memory only. A kept guest's entry goes at
  sign-out and when the gateway says the guest has ended. The art cache
  (`artreader`) holds only images, with default permissions. A desktop
  client also fills it in the background after the sign-in
  (`docs/client.md`, on by default, off in Settings › Network & Gateway),
  straight from Scryfall's image hosts, never at the front door and never
  offline: each request names a
  printing and nothing about the player, and shows no session. So Scryfall
  sees that device's IP address ask for every card's picture, which a client
  on a gateway's mirror did not show it before. Nothing here is kept about it.
  Enabling device sign-in sends Central the system's device name, which
  may contain a person's name, or the platform if the name is unavailable.
  It appears in the account's device list until the entry is removed.
  A desktop client signed in to Baylee Central also keeps the profile
  pictures it showed (`docs/client.md` §"Profile pictures"): the raw files as
  Central served them, in the cache directory's `pictures/`, named by the
  picture's random key and nothing else, at most 64 MiB, oldest first, with
  default permissions. Which account wears which key is held in memory only
  and forgotten at sign-out. While the client runs, a key Central no longer
  names for anyone it shows has its files removed; one that went while it
  was not running stays until the bound needs its room. The pictures are fetched from
  Central's website without a session or cookie, so Central sees the
  device's address ask for those keys.
  The native client also keeps encrypted copies of event sleeves and
  playmats the signed-in player was allowed to load in the collection or
  at a table. They remain in the cache directory's `cosmetics/` across
  sign-out and client updates, without automatic expiry. The player can
  remove this directory while the client is closed. Files use an
  account-derived key and opaque names. An animated design includes the
  poster and the loop in the same encrypted file. The local decoder receives
  the animation over a pipe. These files contain only encrypted image
  bytes, without account details, session credentials or a record of the
  game. Central and each home gateway have separate cache namespaces. A
  repeat request offers the image digest to the same service for a fresh
  permission check. Guest views and the seasonal calendar illustration
  leave no such files. See [the Advent calendar](client-lobby.md#the-advent-calendar).
- **Browser:** `localStorage` keys `baylee:client-settings` (a kept guest's
  token included) and one per stored document
  (`baylee:preferences.json`, `baylee:offline-decks.json`,
  `baylee:card-text-<lang>.json`), for the origin the page came from, until the player clears the
  site's data. On Baylee's own page (`play.baylee.app`) also the sealed sign-in
  above, deck drafts and match journals, sealed for the account they belong to, and,
  in the tab's `sessionStorage` until it was followed, a `baylee:` link that opened
  the page. The chat's archive stays in memory there and comes from Central again.
  A page that a gateway serves keeps a registered account's session in memory, as
  natively.
  One cookie of the gateway's own, `__Host-baylee-play`, carries a signed-in
  account over a reload: no script can read it, it goes to this host alone, and
  it ends with the sign-in. While a player is on baylee.app to sign in, the tab
  keeps two random values in `sessionStorage`. On a phone or a tablet
  `baylee:drawn` in `localStorage` says that the game was drawn there once, and
  `baylee:playing` in `sessionStorage` that the tab shows it now; neither is
  sent anywhere. No cookie is set for anyone who
  does not sign in, and none tracks anybody.
  The browser's HTTP cache also keeps the client's files and the card images
  it fetched. The hosted page (`https://gateway.baylee.app/play/`, #327) may
  talk only to its own gateway and the three Scryfall hosts below.
- **Printing previews.** For a visible deck or import row with a set and no
  printing ID, the client may ask the active gateway for that registry
  index's printing catalogue. This can reveal individual cards before an
  import is accepted. The lookup sends no deck text, URL or copy counts
  and does not request an AI reading.
- **Third parties:**
  - the client fetches card images from `cards.scryfall.io` and
    `backs.scryfall.io`;
  - it asks `api.scryfall.com` for card text and printings, naming a card
    and a language;
  - Scryfall sees the device's IP address, as any host does; in a browser
    every card image comes from Scryfall and never from the gateway's
    mirror (`docs/protocol/catalog.md` §"Card art (GET /art/…)"), so playing at
    `/play/` shows Scryfall the player's IP address straight from their
    browser; the page sends `Referrer-Policy: no-referrer`, so not which page
    asked;
  - a session is sent to the gateway it belongs to and to no other host
    (`artreader::authorization`, `cardtext::text_request`).
  - **Animated scenery:** before sign-in, a missing or damaged
    loop can trigger a request to `raw.githubusercontent.com` for one
    public rendition of each scene. GitHub sees the IP address, time,
    content revision and filename (scene, size class and codec). The
    request carries no account, cookie or Baylee session. A matching
    SHA-256 in the local `vista/` cache avoids the movie download. The
    stills ship with the client. A client with a media key also requests
    a common signed catalog from the same host at most once per launch
    when scenery or event art is used. That request does not name any
    private design, account or table. The page at `/play/` brings its own
    movies along; where it shows films it requests the catalog once a visit,
    and a movie only when that catalog names a newer one. This runs independently
    of the app updater. The host sees the IP address and time of the request.
  - **Updates (#326, desktop only):** at start, every hour, and up to
    eight times an hour while a new version is expected (for a day at most)
    the client asks `api.github.com` for the list of releases, without an
    account or any identifier of the player: the request carries
    `User-Agent: Baylee/<version>` and the `ETag` of GitHub's previous
    answer, nothing else. When a newer release exists it downloads the
    archive, `.sig` and `.sha256` from GitHub (`github.com`, which redirects
    to its download hosts). GitHub sees the device's IP address, the
    version and when it asks. The switch "Check for updates automatically"
    (`update.json` beside the settings, per device, default on) turns every
    such request off; "Check for updates" then asks once. "Update
    automatically" (default on) decides only whether a download is
    downloaded and installed. Updater state is under
    `$XDG_STATE_HOME/baylee` (or `$HOME/.local/state/baylee`) on Unix and
    `$LOCALAPPDATA/baylee` on Windows, in a directory keyed by a hash of the
    canonical installed launch path. It holds the staged download, complete
    versioned payloads, activation records, and local process-coordination
    files. While a networked game holds an update back it also holds the
    gateway's address and the id of that game, for a day at most. The
    selected payload and its predecessor remain; older payloads
    are removed at a subsequent launch only when no runtime can use them.
    Interrupted recovery keeps its records and required files until it can
    finish. The original package stays untouched. None of this local state
    is uploaded. An Android build makes the same request for the list of
    releases at the same times and downloads nothing; a browser or
    iOS build makes no updater request.
- **No tracking:** the gateway sets only the sign-in cookie described above. No analytics or
  telemetry library is linked, and the CORS policy allows no credentials.

## Game records and reports (#315, #307, #308)

Kept apart from the table above so the two strands' rows merge cleanly.

| What | Where | Kept | Removed by |
| --- | --- | --- | --- |
| Game record (every input, all hands and libraries) | gateway Postgres `game_record`, `game_record_chunk` | indefinitely, for training the house AI and balancing decks (the owner's decision, 13.10.2026: never deleted) | nothing: a player archives it in their list, an account's deletion anonymises it |
| Who sat in which seat of a recorded game | gateway Postgres `game_record_seat` (account id) | until the account is deleted | the account's deletion sets it to `NULL`; the record stays |
| How many of a seat's answers were timed, how long the engine took over them together and whether a restart interrupted timing | gateway Postgres `game_record_seat` (`timed`, `answer_ns`, `timing_partial`) | with the record | the account's deletion cuts the link as above |
| A seat's mana stream (#574): how its player paid for spells and abilities, as the game client wrote it (each payment's suggestion, the sources, the hand, the taps and how each was chosen, the corrections, their times in milliseconds since the stream began, the record lines they became; the client's build and planner; the Elo Central showed the client, when it showed one) | gateway Postgres `mana_stream`, `mana_line` (game, seat, lines; no account id) | with the record, without a limit | the record's removal; nothing else deletes it |
| The player key of a mana stream: HMAC-SHA256 of the account id under `BAYLEE_TRAINING_KEY`, the same for every game of the account, and how many recorded games the account had played before | gateway Postgres `mana_stream.player_key` and its head | until the account is deleted | the account's deletion empties the key wherever a stream holds it (`mana::forget_player`); the stream stays, tied to no other game |
| Mana comparison counts, model, mode, client, format, seat count, disagreement samples and terms version | gateway Postgres `mana_compare` | with the game record, without a time limit | removing the record deletes the batches. Account deletion clears the pseudonymous player key (`mana_compare::forget_player`) |
| A seat's choice to show its hidden cards in that game's replays (`shared`; no row = the default: yes for a game recorded from the beta.7 deploy on, no before) | gateway Postgres `game_record_share` (game, seat, yes/no, when) | with the record, also after the account is deleted (the seat is anonymous then) | nothing; the player changes it (`PUT /replays/{game}/share`) |
| The moment from which an unsaid choice reads yes (the beta.7 deploy) | gateway Postgres `replay_share_cutoff` (one time) | indefinitely | nothing |
| First eligible recording for visitors | gateway Postgres `player_replay_cutoff` (one time) | indefinitely | nothing |
| Public settings at the opening of a ranked duel or open table | gateway Postgres `player_replay` (game id, game type, enabled modes) | with the record | nothing |
| Spectator links issued in chat | gateway Postgres `replay_link` (id, account, game, SHA-256 digest) | until revoked, account deletion or removal of the public record | the issuing player revokes a link |
| A game an account archived in its replay list | gateway Postgres `replay_archived` (account id, game id, when) | while archived, at most until the account is deleted | unarchiving, or the account's deletion |
| Whose seat bridge played a seat of a recorded game | gateway Postgres `game_record_seat.delegated_by` (the host's account id; `account_id` stays `NULL`) | until that account is deleted | the account's deletion sets it to `NULL`; the record stays |
| Report count per account (a host's seat bridge's report counted on the host's) | gateway memory | an hour | the limiter itself; a report the service did not take is not counted |
| Whether a host's seat bridge sent its game's report (`Delegate::reported`, one a chair a game) | gateway memory, with the room | while the room is in the lobby (an hour after the game) | the room's end, a restart |
| Direct reports per address and in all | the feedback service's memory | an hour, a restart forgets them | the allowance itself; never written down |
| Direct report (kind, text, build, the `client` object, a client's record), `channel = 'direct'`, gateway `(direct)` | the feedback service's `feedback_report` | until an admin deletes it; deleted in the UI it goes into the trash and is purged 30 days later | `DELETE /reports/{id}` on the service (final), or the UI's trash and its purge |
| Direct reports per address (an IPv6 address per /64) and in all, at the official gateway | the gateway's memory | an hour, a restart forgets them | the allowance itself; never written down or logged |
| Direct report through the official gateway (where its reports go to Central and `BAYLEE_DIRECT_REPORT_KEY` is set): the same, `channel = 'direct'`, the device's pseudonym under that key | Baylee Central's `reports` and `report_parts`, as a gateway's report | as a report in Central (row above for Central) | Central's sweep, or an administrator's purge |
| A client's record of a game it hosted (`record_origin = 'client'`, unverified) | `feedback_report.record` | with the report | with the report |
| Report (kind, text, game id, the client's `client` object, the record of a game its reporter sat at, or whose chair its host's seat bridge played) | the feedback service's own Postgres, `feedback_report` | until an admin deletes it; deleted in the UI it goes into the trash and is purged 30 days later | `DELETE /reports/{id}` on the service (final), or the UI's trash and its purge |
| Report filed with Baylee Central where the gateway is switched there (`BAYLEE_REPORTS_TO=central`): kind, text, game id, the client's build and a crash's message and place, the pseudonym, the gateway's name, address and build; the `client` object and the record as the gzip the gateway sent | Baylee Central's Postgres, `reports` and `report_parts` (baylee-central `central:docs/operations/reports.md`, its `docs/privacy.md`) | 90 days after it is done, 30 days in the trash, three years at most; its history (who changed what, never its words) stays | Central's sweep, or an administrator's purge from the trash |
| The one-time copy of the feedback service's open reports to Central (`baylee-feedback export-reports` into `central-service --import-reports-stdin`): each report as in the row above, its notes with their authors' names and its history with the actors' names (the service's admins), its ids and times kept | Baylee Central's `reports`, `report_parts`, `report_notes` (under the administrator who ran the copy, the author's name before the text) and `report_audit` (the actor's name in the line) | as a report in Central; its history as Central keeps any | as a report in Central. The copy passes through a pipe and is written to no file |
| Reporter pseudonym | `feedback_report.reporter` | with the report | with the report |
| Feedback admin (name, Argon2id password hash, since when) | the feedback service's `feedback_admin` | until removed | `baylee-feedback admin remove`, on the server only |
| Feedback admin session (SHA-256 of the cookie token, sign-in and last-use times) | `feedback_session` | 12 hours unused, at most 7 days | sign-out, lapse (deleted when next shown and at every sign-in), or the admin's removal |
| Triage audit (time, admin name or `token`, report id, action, its detail) | `feedback_audit` | indefinitely, also after the report is deleted (#311) | nothing yet |
| Triage on a report: the assignee (an admin's name), priority, labels, the report it duplicates, when it was done or put into the trash | `feedback_report` | with the report | with the report |
| Internal notes on a report (author, an admin's name; time; the admin's text, never a player's data by the UI's rule) | `feedback_note` | with the report | the author's removal; the report's purge |
| An admin's saved views (a name and a list's query string) and which reports they opened | `feedback_view`, `feedback_seen` | until the admin is removed (or the report purged) | the admin's own removal of a view; `admin remove` |
| Failed feedback sign-ins per address and per name | the service's memory | 15 minutes, a restart forgets them | the limiter itself; never written down |
| Wrong tokens on the feedback service's token routes per address (an IPv6 address per /64); a process on the server itself is not counted | the service's memory | 15 minutes, a restart forgets them | the limiter itself; never written down or logged |

- **The record names nobody.** Seats are numbers; the seat names the engine
  was told never enter it. The only link to a person is `game_record_seat`
  (who played a seat, or whose seat bridge did), which goes with the
  account. What stays after that is a game between
  numbered seats, with their decks and every card they held.
- **No seat or lobby route reads a record.** Two readers a route reaches:
  `POST /reports`, which attaches a game's record only when the reporter sat
  at that game (`docs/protocol/records.md` §"The game record"; for a host's
  seat bridge reporting on its seat token, only the game that token opens),
  and a replay job,
  which hands it only to an engine (below: a replay is a projection, never
  the record). The other is the operator's export below, which no route
  reaches. The operator has full access to every record (the database, the
  export); a player's sharing choice limits what other players are shown in
  a replay, never what the operator or the training reads.
- **Training and balancing use only the anonymised export.** The house AI's
  training and the balancing of decks read game records only as
  `baylee-gateway records export --out <dir>` writes them
  (`crates/baylee-gateway/src/recordexport.rs`), never the database; the
  trainer refuses any record that still carries a host time or an account
  number (`baylee_train::convert::anonymous`), and balancing has no code
  yet. The
  export leaves out the game's id (the join to `game_record_seat` and to a
  feedback report, and a time, being a UUIDv7) and `game_record_seat`
  altogether; sets every line's host time (`at`) to 0; sets a `Human`
  seat's account number to 0; writes a declared model id shaped like an
  address as `unnamed`; names each file by a count over a random order
  (`000001.jsonl.gz`), with no index of ids or times beside it; refuses a
  record with a line of a kind it does not know; and refuses a record in
  which the id, email, username or display name of an account
  seated at the game (or whose seat bridge played there) occurs, counting
  refusals without naming them. What stays is the game: the build, the
  preset (format, seed, seats by number with their teams, decks and
  printings, the house's profiles), every input with its seat and who
  answered it (a player, the clock, the house, a stand-in), chair changes,
  a seat's connection lost and back, what a seat said about showing its
  hand to teammates, each seat's declared mind (the model a seat said it
  was) and the end. Until 09.12.2026 the export refused a record with a
  connection or a hand line (#574), so the exports from 26.11. on lack
  every game with a dropped connection; a new export has them.
  Names shorter than three characters are not searched for. A deck list or
  a rare printing can still be recognised by someone who knows the deck;
  the export does not hide which cards were played. The export is anonymous
  to anyone without the gateway's database; whoever holds the database
  could still match an exported file to the stored record it came from by
  its content (the seed, the hashes), and that record to who sat there
  through `game_record_seat`, which replays keep (owner, 13.10.2026).
  Opting a player out of training is not built
  (`docs/history/2026-09-30-trainer-handover.md`).
- **The mana streams (#574) are pseudonymous, not anonymous.** The owner
  decided on 09.12.2026 that the game client writes one for every hosted
  game it plays, always, with no switch to turn it off: the terms of use
  and their AI training policy cover it, and a gateway keeps a stream only
  from a session that accepted the terms in force, which the stream's head
  names. The stream holds no name, no chat and no free text of a player's;
  its times are milliseconds since it began, never a wall clock, and the
  export names its game by the record's file stem. Unlike a record, an
  exported stream keeps a player key that is the same for every game of
  the account, so a player's games can be told apart from another's
  (training is split by player) without saying whose they are. The key
  is made under `BAYLEE_TRAINING_KEY`, which never leaves the gateway; the
  account's deletion empties it. The official terms' draft (§ 9.1,
  § 9.4, § 16.3, § 16.5) describes the mana record and its player key as
  such a link without a name; its basis is the contract (Art. 6(1)(b)):
  the records serve the training of Baylee's AIs (§ 9.3), which a player
  agrees to by accepting the terms, with no objection (owner, 09.12.2026). Exports
  already made keep the key after a deletion (owner, 09.12.2026).
- **What reaches the feedback service** is `docs/feedback.md`'s list: the
  gateway's name, public URL and build, the pseudonym (HMAC-SHA256 of the
  account id under `BAYLEE_FEEDBACK_KEY`, which the service does not hold;
  unset, the key is derived from the intake token, which the service does
  hold, so a gateway sets it),
  and what the player sent. Never a name, username, address, session or IP.
  The service has no column for an address or a name and logs no request's
  address. A report sent straight from a client carries no account at all:
  its reporter is HMAC-SHA256 of the client's random device id under the
  service's `FEEDBACK_DIRECT_KEY`, and the address it came from is counted
  in memory for an hour and kept nowhere.
- **What reaches Central**, where the gateway is switched there
  (`docs/feedback/gateway.md` §"To Baylee Central instead"), is the same
  list, with the client's build and a crash's message and place read out of
  its `client` object for Central's list, and that object and the record sent
  as gzip Central stores without unpacking. The pseudonym's key stays the
  gateway's. For administrator notifications, Central checks the live
  session the official gateway sends when filing a report and stores
  nothing of that proof. A reported chat message never goes there.
- **Bughunter submissions** follow the [disclosed account flow](feedback.md#bughunter-account-credit).
  For a manually submitted bug after the notice, the client can send an
  independent retry UUID outside the diagnostic dump. The official gateway
  adds a transient, verified Central session identifier to the intake
  metadata. This lets Central identify the eligible account while filing
  and recognize retries. Each submission uses a separate reporter alias
  to avoid linking older pseudonymous reports. Neither identifier goes into
  the uploaded client details, game record or triage views. Central keeps
  a deduplication digest for the submission and a separate account credit
  for qualifying bugs accepted from 2026-12-31 23:00 UTC. The counter
  survives triage and report deletion, and is removed with the account.
  Its visibility follows the profile settings. No existing report, guest,
  standalone login, delegated chair, direct report, automatic crash or
  feedback message is attributed through this mechanism.
- **The feedback web UI (#311)** is for the service's admins, who are
  developers, not players. Its one cookie (`__Host-baylee-feedback`,
  `HttpOnly; Secure; SameSite=Strict`) holds the session token and is sent
  only to the service's own origin; the page loads nothing from anywhere
  else (no CDN, font or telemetry) and opens GitHub only when an admin
  presses "Open a new issue on GitHub", and then with nothing of the report
  (owner, 08.10.2026): only a neutral technical summary the admin wrote
  themselves (the field asks for no personal data and no quotes from the
  report), a neutral category and the build. Not the player's text, not
  the pseudonym, not the client's details, and no link back to the report
  or the service; the admin reads it over on GitHub before submitting. The
  audit names the admin who changed a report; it names no player. Its
  Overview shows a gateway's numbers (counts only, above) and its keys.
- **Replays** (`docs/protocol/replays.md` §"Replays") read a record only to
  hand it to an engine on the engine link, which plays it again and sends
  back a projection: what one seat (or a spectator) was shown, never the
  record. A replay is a projection, never the record. The seated routes
  require a seat the account played. No tape is stored, on the gateway or on
  a device, and the job's log names no account. `GET /replays` shows a seated
  account the current handles of the people it sat with, as the table
  showed them, and a former player's seat as "Former player" once that
  account is gone.
- **Visitors to a public profile** must be signed in and cannot be guests.
  From the feature's deployment, a finished ranked game or an open room
  that allowed spectators can appear there. Private and invitation-only
  tables, live games and games closed by moderation or for a report stay
  out. Visitors see the game id, UTC day, format, table settings, seats,
  result and ranked rating change, and can watch the spectator view.
  Central receives the requested handle for ranked history and linked
  account ids for room profile checks. Room profile answers stay in
  gateway memory for up to 30 seconds. The gateway checks again for each
  tape. People without public profiles appear unnamed as opponents.
  AI seats stay recognisable. No visitor receives a private view, even
  when everyone shares. Making the profile private removes its list and
  name within a minute. A game can still appear under a public opponent.
- **Sharing with the table.** Which seats' hidden cards a seated player's
  tape holds is each seat's
  own choice, made per game in the end-of-game dialog or the Replays list
  (`game_record_share`; by default **shared** in a game recorded from the
  beta.7 deploy on, where the box is ticked and a player unticks it, and
  **not shared** in one recorded before, whose terms promised nobody at the
  table the recording; an AI seat is always shared): a tape drawn from a seat
  that unticked it, or all hands, holds only the public table for that
  seat, enforced on the gateway's side. A shared seat shows its whole seat
  view (its hand, its deck list as printings, what it looked at, its
  face-down cards, its log; `docs/protocol/replays.md` §"Replays", "What a
  shown seat reveals"); in *all hands* the other shared seats show their hand
  only. A player's own seat is always shown
  to that player. A player archives a game in the Replays list
  (`replay_archived`; still watchable from the archived list); the record
  is never deleted. Beside the record the gateway keeps what the list shows
  (`game_record.build`, `checked`, `allow_spectators`, `winners`, `turn`,
  `end_reason`; per seat `seated`, the deck's `colours` and `commander`):
  game and card data, not personal, kept with the record. A deleted
  account's games are gone from its list and its tapes, because the seat
  link that authorises them is the one deletion cuts. Asks are counted per
  account in memory for a minute.
- **Records are never deleted** (owner, 13.10.2026): they train the house
  AI and balance decks. A player who deletes their account is anonymised in
  every record (their seat link is cut); the game stays, with the seat's
  sharing choice. See the [gateway terms on game records and replays](gateway-legal/gateway-terms.en.md#5-game-records-and-replays).

## Reports and crash reports (#309, #310, #314)

Before submitting a manual bug, the player can separately request an AI
check. Only that button sends the draft (up to 2,000 characters) and,
if selected, a seat-visible log excerpt with placeholder names through Central to its
configured provider. Names or other personal data typed into the draft
remain in it. Without log consent only the draft is sent. The check never includes the
screenshot, technical diagnostics or full replay. The visible assessment
is attached separately to the bug until removed, the log is deselected,
the description changes or the form is reopened. A check never files a
report. Sending before it finishes skips the assessment.

The client's half; what the gateway and the feedback service do with a
report once it has it is theirs to describe.

- **When:** only when the player presses Send in the report form (F8, the
  table's game menu, the lobby's gear menu or settings), and, for a crash,
  on the next start once the player has said yes to crash reports.
- **Where to:** `POST {gateway}/reports` on the gateway the lobby is signed
  in to, with that session's bearer. Signed in nowhere, `POST
  {address}/client/reports` at the report address the settings
  (`report_url`) or the build (`BAYLEE_REPORT_PUBLIC_URL`, the official
  gateway in a release, which files it with Baylee Central) name, else at
  the feedback service the settings (`feedback_url`) or the build
  (`BAYLEE_FEEDBACK_PUBLIC_URL`) name, with no credential and the device's
  random id; knowing none, the form says so
  and nothing is sent, to the gateway, Scryfall or anyone else. A direct
  report, an account-linked bug or a report carrying a game's record
  requires a review listing its destination and the parts it carries.
  Only "Send now" submits the report.
  A crash report goes to the gateway the client was signed in to when it
  crashed, or, if none, to the live gateway every build knows
  (`gateway_list::PINNED`), and only once signed in there.
- **Account attribution for bugs:** A native client with an active Central
  login and a registered session at the official gateway discloses the
  account link both on the form and on the review page. A confirmed Bug
  submission includes a random, time-based UUIDv7 (`bughunter_request_id`)
  outside the diagnostics. The client keeps it in memory through retries
  of that draft in the same login. The gateway resolves the authenticated
  account. The report body carries no account ID for this purpose.
  Central can recognize repeat submissions before the counting period
  begins on 1 January 2027 at 00:00 Berlin time. A separate 2026 starting
  count requires consent and manual confirmation from player information,
  reports and, where available, screenshots. Central stores the aggregate and
  release time against the account. No report identifiers enter this import.
  Guest, direct and automatic crash reports, other topics and
  reports from older clients omit this field.
- **What, always:** the kind, the text the player wrote, this client's
  version and commit, and the game's id at the gateway when the report is
  written at a networked table. The gateway adds its own record of that
  game (#315). When the text names cards or players in brackets
  (`[Lightning Bolt]`, `[@steady 1]`), `client.refs` says which: positions
  in the text, the card's registry index and printing, at a table the
  object, zone and owner's seat number, and a player's seat number. Never
  an account; it is derived from the text, so it goes only where the
  text goes, and a name the player typed goes as typed. `#` offers only cards
  the seat's own view shows face up outside other players' hands
  (`bugreport::refs`), so no reference can name a hidden card.
- **Every attachment starts selected (owner, 10.10.2026).** Each box below
  and the game record's box are pre-ticked when the report form opens; the
  player can untick any of them before pressing Send, and only what is
  still ticked then is sent.
- **What, if ticked** (one box each, `bugreport::Category`; since
  10.10.2026 every box starts ticked on a device that holds no answer yet
  (owner), and the player unticks what should stay home; nothing leaves
  before Send, and "Show what is sent" shows every byte):
  - *System and hardware:* platform (OS/architecture), logical CPU count,
    graphics adapter and backend, window size and scale, interface
    language. Manual reports may include whether the UI reserves space at
    each axis, recent aggregate frame rate, frame time and slow frame count,
    plus the number and memory budget of cached card textures and their
    accounted size. The client keeps up to 240 frame intervals in memory.
    Only the summary enters the attachment. No frame series, timestamps,
    card keys, image URLs or new device identifiers are included. Automatic
    crash reports omit this runtime summary.
  - *The table as you see it:* the seat's `PlayerView` (which holds nothing
    hidden from that seat and names no player), the open question, the
    half-built answer, the turn and step.
  - *Your game log:* the seat's own log, written in English with the
    reporter as "You" and every other seat as "Player A", "Player B", …
    in seat order (`bugreport::seat_log`); no display name or handle is
    in it.
  - *Settings:* language, preview size, text view, zone view, music level,
    the number (not the addresses) of saved gateways, and the account's
    recognized key bindings, phase stops, automation switches, count of
    per-ability answers, and display and sound preferences. This is an
    explicit selection. It excludes deck variants, folders, tags, favourites,
    card lists, chat, unknown account fields, addresses and credentials.
  - *Picture of the Baylee window* (`Category::Screenshot`): a PNG of the
    client's own window as it was when the form opened (Bevy's
    `Screenshot::primary_window`, the frame the client rendered), at most
    1280 pixels wide. Never the desktop, other programs or other windows;
    the box says so. It can include other players' names; the box says
    that too. Native builds only.
- **The record of a game hosted here**, only when "Attach the whole
  record of this game" is ticked for this one report: the box starts
  ticked at every opening of the form (owner, 10.10.2026), a report
  carrying it always goes through the confirmation that names it, and the
  answer is kept nowhere. Its sentence says what it is: every move from the shuffle on,
  so every seat's cards, hidden ones too (hands, libraries, face-down
  cards), and no name. "Never offer to attach a game's record" is the one
  standing answer (`RecordConsent::Never`, per device). Sent gzipped, at
  most 4 MiB (a larger one stays home and the report goes without it); the
  gateway and the service keep it marked as the client's, unverified. A
  report at a networked table never carries one: that game's record is the
  gateway's.
- **The device id**, on a direct report only: 32 random hex digits made
  once, never derived from the machine, an account or an address, never
  sent to a gateway.
- **What, never:** a session, seat or guest token. `bugreport::seal` looks
  for every token the client holds in the serialised body, and in an
  attached record's own lines, and refuses to send a body that contains
  one, whichever field it got into.
- **Crash reports:** the panic hook writes `crash-report.json` next to the
  settings (the panic message and location, the thread's name, the time,
  the build, the backtrace, and on disk only the gateway it was signed in
  to), with the home directory written `~`. No network in the hook. The
  backtrace is the list of functions the program was in when it stopped,
  each with the source file and line it was compiled from (a dependency's
  under `~/.cargo`); it names code, not the player or the game, and is cut
  to its first 16 000 characters (`bugreport::BACKTRACE_CHARS`, the frames
  nearest the crash kept). The next start asks
  once (`CrashConsent::Unasked`); "Send crash reports" sends each crash
  from then on, "Don't send" deletes the file and asks no more. A crash
  report carries the error, its location, the thread, the time, the
  backtrace and the build, and the system details only if that box is
  ticked. The file is deleted once the gateway has it (or has
  refused it for good); unanswered, it waits for the next start.
- **Attachments are a choice before sending, not a consent** (owner,
  13.10.2026): the boxes are an opt-out the player uses before pressing
  Send (the legal basis the owner names for them is legitimate interest),
  and nothing is sent before Send. The form and its settings row call them a
  choice, never a consent. The choice is kept per device
  (`client-settings.json`, `reports`), shown and changed in the form
  itself; un-ticking a box holds from the next report on.
- **Crash reports stay a consent**, asked once (`CrashConsent`) and kept
  per device the same way; un-ticking the crash box withdraws it from the
  next crash on.
- **Game records (#315):** the gateway keeps each game's full record in
  its database without a time limit; the record numbers its seats and
  names nobody (see "Game records and reports" above).

## Contact messages

The landing page at the gateway's host (`web/site`, `#contact`) has a form
that posts, from the visitor's browser, to the feedback service's
`POST /site/contact` (`crates/baylee-feedback/src/contact.rs`,
`docs/feedback/service.md` §"The landing page's contact form").

| What | Where | Kept | Removed by |
| --- | --- | --- | --- |
| The message, the name and the e-mail address if given (a blank one is none), the page's language (`en`/`de`), when it came, whether and since when an admin marked it done | the feedback service's Postgres, `feedback_contact` | 90 days after it was marked done (`contact::DONE_KEPT`), 365 days after it came at most (`contact::KEPT`) | `contact::sweep`, run before each message is taken and each time the admins' list is read; `DELETE /ui/api/contact/{id}` by an admin |
| Who changed or deleted a message, when, and to what status (never its text or address) | `feedback_audit` (`contact_id`) | indefinitely, also after the message is gone | nothing yet |
| Messages per address and in all (the honeypot's and the refused ones too) | the feedback service's memory | an hour, a restart forgets them | the allowance itself; never written down |

- **Nothing about the request is stored:** no address, no user agent, no
  cookie, no device id. The log line says that a message was taken, by id.
- **The name and the address are optional,** and the form says so; the
  address is there only to answer. An answer is written by an admin from
  their own mail; the service sends no mail and passes nothing on.
- **A filled honeypot** (a field hidden from people) is answered as taken
  and nothing is stored.
- **The page says it beside the form,** in both languages, with a link
  here: what is kept, that no IP address, cookie or tracker is involved,
  and the two time limits.
- **Who can read them:** the admins of the feedback service's web UI
  (`baylee-feedback admin add`), signed in.

## The Impressum

The landing page's Impressum (`web/site/impressum.html`) gets its details
from the feedback service for a solved proof of work
(`docs/feedback/service.md` §"The Impressum").

| What | Where | Kept | Removed by |
| --- | --- | --- | --- |
| The operator's details (name, postal address, e-mail address, telephone) | a private file on the owner's machine and, as an obfuscated blob, on the server (`FEEDBACK_IMPRESSUM_BLOB`); never in the repository | as long as the Impressum is needed | the owner |
| Challenges asked per address (an IPv6 address by its /64), with their times | the feedback service's memory | an hour; a restart forgets them | the counter itself; never written down or logged |
| Addresses that asked the honeypot (a link no person sees) | the feedback service's memory | 24 hours; a restart forgets them | the mark's own expiry; never written down or logged |
| Challenges already answered (random numbers, no address) | the feedback service's memory | until the challenge expires (5 minutes) | the service |
| How often the honeypot was asked since the start (a number) | the feedback service's log | as the log is kept | log rotation |

What the page sends along with a challenge is three yes/no answers about
its own browser (`navigator.webdriver`, whether it names languages,
whether WebGL draws in software), used for that one challenge's
difficulty and not kept. No cookie, no third party, no fingerprint. Nothing
bans an address (owner, 13.10.2026: no fail2ban), and no access log is
written for the site (`scripts/server/site.caddy`).

The website's own privacy notice for visitors is `web/site/datenschutz.html`
(Art. 13 GDPR, both languages); it is drawn from this inventory and must
change with it.

## Open points

Found while writing this inventory. They are facts for the owner and the PM
to weigh, not conclusions.

1. **Uploaded images:**
   - they are readable by anyone with the id, without a session, and cached
     `public` for a year, so a copy can outlive the file's removal;
   - a gateway that stops between an account's deletion and the removal of
     its pictures leaves those files behind with no owner until it starts
     again: the deletion commits first, and the start's sweep takes them.
2. **The legacy import file** stays on disk after import, with e-mails and
   password hashes in it.
3. **Tokens in query strings** (listed under Logs): until 2026-10-31 an old
   client still sends its session or seat token in a socket's address, and
   `/auth/confirm?token=` always does; whatever access log sits in front of
   the gateway sees those.
4. **Retention of stdout logs** is set on the server, not in the
   repository. The system journal keeps 14 days (`MaxRetentionSec=14day`;
   journald deletes whole files once their first entry is that old), and
   the files rsyslog, fail2ban and ufw write from it rotate daily with
   `maxage 14` (since 25.11.2026). The owner's own user journal (deploy
   output, sudo sessions) keeps longer, by his choice (26.11.2026); it
   holds no player data as far as checked. Backups have their own
   (§"Backups"), set in the separate `baylee-backup` repository.
5. **Game records** (#315) are kept without a time limit. The record names
   no account; who sat in a seat is `game_record_seat.account_id` (and
   `delegated_by` for a host's seat bridge), both `ON DELETE SET NULL`
   (migrations `m20260927_000009`, `m20261006_000013`; held by
   `baylee-db/tests/schema.rs`): an account's deletion cuts its link to
   every record, and the game, between numbered seats, stays. Training and
   balancing read only the anonymised export (above). Records are never
   deleted (owner, 13.10.2026); the terms must say so before the gateway is
   public.
6. **Reports:** a screenshot can show other players' names, and the text
   the player writes can contain anything; neither is filtered.
7. **The assistant's provider** (§"The assistant") receives what a player
   asks and what they paste. Central's privacy text must name the provider
   as a recipient before the operator switches the assistant on in
   production (Central's `central:docs/website/assistant-settings.md` §6; an owner decision,
   like the provider itself).
