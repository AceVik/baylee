# Who can watch a game

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** limits on shared views.
**For** clients and anyone changing the host's projections.

**In short.** A teammate, a spectator and an administrator receive
different views. Check the recipient and the sharing settings separately.

## A teammate's hand (view version 34)

"Teammates may review each other's hands and discuss strategies at any time"
(CR 808.5, CR 809.7, CR 810.5). Here that permission is used by choice: a
seat shows its hand to the teammates it picks, and a teammate may ask to be
shown it. Everything below is per seat and the host's alone. The engine is
never asked, so a setting enters neither the journal nor the snapshot hash,
restarts no decision clock, and leaves a replay exactly as it was.
Changing a sharing setting rebuilds the teammate's views. Repeating
the same setting does no work.

**The message** (`PROTOCOL_VERSION` 3): `SeatSettingMsg { setting }`,
player → engine inside `SeatFrame`, forwarded unread like everything else a
seat says. `setting` is a `baylee_view::SeatSetting`:

| setting | JSON | meaning |
| --- | --- | --- |
| `ShareHand(SeatSet)` | `{"ShareHand":2}` | show my hand to exactly these teammates (a bitmask: 2 is seat 1, 0 is nobody) |
| `RequestHand(PlayerId)` | `{"RequestHand":1}` | ask seat 1 to show me their hand |
| `DeclineHand(PlayerId)` | `{"DeclineHand":1}` | turn down seat 1's request |
| `ShareHandOnce(SeatSet)` | `{"ShareHandOnce":2}` | show seat 1 the cards in my hand now, once (0 withdraws every such snapshot) |

`ShareHand` names the whole set, so showing, withdrawing and accepting a
request are one message. Showing a hand to a teammate who asked answers the
request.

`ShareHandOnce` was added after the other three and stays last: the binary
encoding names a variant by its place, so an older client's settings keep
their meaning, and an older engine refuses the new one as unreadable. It
freezes the cards in the hand at that moment: the teammate keeps seeing those
of them still in the hand, and nothing drawn later. `ShareHand` to a set that
leaves a teammate out, or `DeclineHand` of that teammate, withdraws the
snapshot shown to them.

**The table's rule** is `HouseRules::hand_sharing` (additive, omitted at its
default `Allowed`): `OnceOnly` refuses a non-empty `ShareHand` and allows
`ShareHandOnce`; `Disabled` refuses every share and request. A table hosted
through a room is `Allowed`, because the room does not offer the choice yet.

**The answer is the views it changed**, to each seat whose view changed, with
a new `seq`, and nothing else: no question is re-sent, so a teammate's share
never resets a seat halfway through an answer. A setting that changes nothing
(the set already in force, a request already made or already met, a decline
of nothing) is answered with nothing and costs no view. A refused setting is
answered with an `Error` to the seat that sent it and to nobody else, and no
re-ask, because the seat submitted no answer and still holds its question.
It is refused when:

- the seat has left the game, or the game is over;
- it names a seat that is not a teammate still in the game (a seat on no team
  has no teammates);
- it would show a hand to a chair the house AI plays;
- it asks again in the same turn it was turned down (from the next turn on,
  it may).
- the table's rule refuses it (`hand sharing is disabled in this mode`, or
  `continuous hand sharing is disabled in this mode; use one-time sharing`).

It is heard **before the curtain** as well: it is no decision and runs no
clock. Its views are the ones `Session::show` builds, with no pump and no
question.

**The view** carries four fields, all of them per viewer:

- `shared_hands`: hands revealed by rules or voluntarily shown by teammates,
  each as `SharedHand { player, cards, public }`, where `cards` are the
  `HandObject`s the owner's own view has. `public` defaults to false for older
  frames and marks rule-based visibility (for example, Revelation);
- `hand_shared_with`: whom this seat shows its hand to;
- `hand_requests`: the teammates asking this seat, not yet answered;
- `hand_requested`: the teammates this seat has asked, not yet answered.

Voluntary sharing requires all of these: the owner shows the hand to that
seat, the two are on one team, and both are still in a game that is still
going. A rule-based reveal independently makes the hand public. The union
contains each owner once; ending the rule reveal preserves any voluntary
sharing still in force. A hidden hand stays a count in `SeatView::hand_count`. Its printings reach the seat in a
`GameStaticMsg` before the view that shows them. That includes a seat coming
back from away, which may be sent a read-only snapshot.

**Who answers for a chair:**

- *A chair the house AI plays* shows its hand at once to a teammate who asks.
  Showing its own hand changes nothing its agent sees. It is never shown a
  hand, and cannot be named in `ShareHand`.
- *A chair the house holds for an absent player* keeps what the player set.
  A request to it waits for the player: the house does not decide about a
  person's cards.
- *A driven chair* answers over a socket, so it asks, shows and is shown as a
  player does. Released back to the house, it follows the first rule: every
  share made to it is withdrawn, and every request waiting on it is accepted.

**The house's agents receive public reveals, but no voluntary disclosures.**
`Session::agent_view` includes only rule-revealed `shared_hands` and leaves
the three sharing/request sets empty. `Session::show_hands` adds voluntary
shares on the socket path, and `view_for` and `observe_view` add them for a
seat answered over a socket or by an external model; a house chair is never
given one. The seat bridge's `house_view` retains entries
marked `public` while removing voluntary shares (`docs/house-ai.md`).

**The game log is unchanged.** Showing a hand shows the cards it holds now,
not how they got there, so a teammate is not retold the lines naming
earlier draws. While a hand is shown, the view names a card that the log
line for its draw still tells that teammate as `Hidden`. That leaks nothing
and adds no knowledge after the fact.

Tests: the hidden-information guarantees are in `crates/baylee-gamehost/src/view.rs`,
one per rule ("a teammate's hand is shown only while it is shared"). The
chair rules, the decline, the no-op and "moves nothing in the game" are in
`session.rs`, and the frame before and after the curtain is in
`baylee-engine-server`.

## Spectators (protocol 26)

A signed-in player may watch a public running table whose host allowed it.
An open room allows spectators by default (`allow_spectators` on
`POST /lobby/games`). A password always closes the table, even with an explicit
yes. Removing it restores the host's choice. The listing says
`spectators_allowed` and `spectators`, the count of open watch sockets.

- **Door.** `POST /ws-ticket` with the session and
  `{"socket":"watch","game":"<id>"}`. Every game unavailable to this
  spectator gives the same `404` as a missing game. The ticket
  opens `/games/{id}/watch?ticket=…&protocol=…`
  (`baylee_protocol::watch_socket_path`), which asks the same questions
  again before it upgrades.
- **Adventure.** Private tables stay closed to public spectators. After
  checking the player's eligibility, the authenticated coordinator sends
  `RealmOut::Watch` with that player's live connection and the encounter ID.
  The gateway resolves the active world table, excludes its participants
  and sends that connection `Event::Watch` with the game ID. This authorizes
  a guest or account to use the same ticket route within 30 seconds.
  The account, session, world connection, game and specific invitation must
  still match at upgrade. One successful admission consumes the invitation.
  Ending the world connection also ends its private spectator stream.
  The gateway omits this viewing activity from the friends list.
- **One stream.** Every spectator of a game is shown the same thing, so the
  engine sends one stream (`SpectatorFrame { envelope }`, engine → gateway)
  and the gateway hands it to every watch socket without decoding it. The
  gateway tells the engine its count (`SpectatorsChanged { count, joined }`);
  `joined` asks for a whole snapshot (payload, view, every log line, and an
  open curtain). A lagging watch socket asks the same.
  From engine link 2 it also says how many administrators follow the game
  unseen (`unseen`, `unseen_joined`; §"Watching as an administrator").
- **What it is.** The view is built as a `SpectatorView`
  (`baylee-view`): a type with no field for a private hand,
  a question, a looked-at card, a clock or a policy. `revealed_hands` holds
  only continuously public hands and defaults to an empty list in older
  frames. The client presents these through the existing zone dialog. Its objects are built by
  `gamehost::view::spectator_view` for `SPECTATOR`, an id above
  `SeatSet::MAX_SEAT` that no player has and no seat set holds, so a
  face-down object is a blank. The log is told as to that id: every line
  named to some seats only is `Hidden`. The payload's print table starts
  empty and grows only with what the spectators were shown, so no decklist
  leaks through it; `your_seat` is seat 0, the side the table is drawn from.
  The tests are `crates/baylee-gamehost/src/view/tests/spectator.rs`.
- **Nothing in.** A spectator answers nothing: the gateway drops whatever a
  watch socket sends, the engine drops a frame in no chair's name, and
  `Session::act` refuses a seat that is not one. A spectator is never
  waited for by the curtain, never on a clock, and may leave at any time.
- **Seats are told.** Each attached seat is sent `Spectators { count }`
  (inside its `SeatFrame`) when the count moves and when it attaches.
- **Spectators are told too.** The watch socket is sent the same
  `Spectators { count }` after a snapshot and whenever the count moves while
  anybody watches.

### Watching a friend

The seated account asks its gateway for `watch_offer {game}` on the social
socket. The gateway checks the seat and table independently of the lobby
page. Open games against the house, team games and eligible ranked duels
qualify. Draft pairings, lab, Tower, Adventure and private challenge presets do not. No current
challenge declares that showing its starting position is safe. For a
rematch a spectator can ask with `previous` as well. The gateway answers
only for a public playing game whose parent is that exact game.

`POST /ws-ticket` takes `{"socket":"friend_watch","game":"<id>","tag":"<player>"}`.
The gateway derives the viewer from the session. At purchase and again at
upgrade it checks the kind of game, a different seated account, both
sharing settings, visibility, blocks in either direction and the current
friendship. The single-use ticket binds the game, viewer session and target
account. A game id or a name supplied by the viewer proves no relationship.

**Ranked duels.** Only a named visit at the single host can open one.
The host leaves the game out of listings and answers an ordinary ticket or
link just as for a missing game. A named request at either host of a
two-host duel gets `409` and its own explanation. Neither host offers it.
For a single host, [Central confirms the seat](ranked.md#friends-at-a-ranked-duel)
before the gateway returns an offer. The name carries “Ranked” and the
format. It gives no authority. At both admission checks Central must also
confirm the friendship and that the viewer sits in neither chair and has
no block in either direction with either player. AI accounts count too.
The same six-second refusal covers all these decisions. The host checks
again once a minute. A missing confirmation ends a ranked visit.

A ranked visitor receives only the public stream, also after a reconnect.
They have no table conversation, reactions or emotes. Both seats see the
count. The visitor's presence names no watched game. The final public
result ends the visit, with no rematch or replay rights.

Local accounts start with the gateway's stored sharing settings. A Central
account starts with both switches off for publication and admission until
the client sends its pair through `PUT /social/settings` after the first
snapshot. The snapshot still carries the saved values for older clients.

For local accounts the gateway reads the relationship itself. For Central
accounts the gateway cannot read the contact list. It takes the viewer's
public tag from Central's signed admission and verifies the seated tag
against its own admission. A locally reassigned tag proves nothing about
Central's friends. The gateway sends a one-use
`watch_ask {request,game,tag}` with the viewer's public tag to the seated
account's authenticated social sockets. Only that account may answer
`watch_answer {request,allow}`. Its client checks the shared game, settings
and visible session, reads accepted contacts afresh from Central and checks
again before agreeing. Silence, a failed read or a six-second timeout denies
the visit. Every refusal after the ordinary door has the same words and comes
after the same six seconds, so a viewer cannot tell a block from a switch or a
silence. A viewer has one question open to a player at a time. The player's
client looks at no more than 60 questions a minute, so a gateway cannot try
every public tag to learn who the player's friends are. This proves the seat's consent to that visitor. A modified seat
could consent to a stranger at its own public table. It cannot grant access
to a closed game, speak for another player or change the spectator view.

A seated client that never asked for its own `watch_offer` is older than named
visits and would never answer. The ticket is then refused with `422`, as by an
older gateway that does not know it. Only at a public game does the viewer's
client try `watch`. At a ranked duel it explains that a newer version is needed.

After admission only the followed account receives `watching {game,tag}`.
The count and the public stream are unchanged. The gateway looks at the
permission again every two seconds: when the player turns either switch off or
becomes invisible, the visit's socket closes and a new ticket is refused. For
local accounts the end of the friendship closes it too. For Central accounts
the gateway repeats the question once a minute while the public stream
continues. An explicit no ends the visit, including after a block or the end
of a friendship. A missing reply or failed contact read changes nothing on
a running visit. The ordinary spectator door of a public table stays open.

### Watching as an administrator

An administrator of a gateway may follow a running game there without anybody
at the table being told, a table closed to spectators
included. They are shown what a spectator is shown, built from the same
`SpectatorView`, and beside it, where the operator switched that on and on a
stream of its own, what the table hides (§"What the
administrator sees"). They see no chat, and nothing they send is read.

**Watching is on unless the operator sets `BAYLEE_ADMIN_WATCH=off`.**
This switch is independent of other administration. When it is off,
`POST /manage/games/{id}/watch` answers `409` to everybody, `/manage/live` says
`switched_off` for every table, and no socket opens this way.

- **Door.** `POST /manage/games/{id}/watch` (`orders.md` §"Administration from
  the client") answers the ticket; `POST /ws-ticket` gives none. The socket is
  `/games/{id}/watch`, as a spectator's.
- **Nobody is told.** The gateway counts these sockets apart
  (`SpectatorsChanged.unseen`): they are in no `Spectators { count }`, no
  listing, no presence and no friends list, not even in `/admin/live`.
  Beside a spectator they are sent the spectators' stream, and the snapshot that
  brings them up to it is a `SpectatorFrame` marked `unseen`, which the gateway
  hands to these sockets alone. **While no spectator is counted every such frame
  is marked so**, from a stream of its own: the spectators' channel stays
  silent, and whoever arrives next begins with a snapshot, as at any table (a
  watch socket passes over whatever comes before its `GameStatic`). The rules,
  the record, the clocks and every engine hash are what they would have been.
- **No trace in the log.** A line that was told somebody no longer takes a
  repeat in (`GameLog::seal`), and the record notes how far that went. Telling
  the unseen settles nothing: when a line they hold grows, they are told it
  again. `an_unseen_watcher_changes_no_byte_for_anybody_else`,
  `an_unseen_watcher_leaves_no_trace_in_the_record` and
  `nobody_notices_an_administrator_who_follows_a_game` hold all this byte for
  byte.
- **Not every game.** `409` for a game that is not being played or whose
  engine is still coming, one whose engine speaks an engine link below 2
  (started before the update that brought this: it would count the socket as
  a spectator), one the administrator has a chair in, any pairing of a draft
  they were in when it began (its players are their next opponents, with the
  same decks; one who leaves the draft waits until that pairing is over), a
  ranked match two hosts run together, and an Adventure encounter, a Tower run
  or a challenge, whose own rules say who sees them. They end none of the first
  two either.
- **Bounds.** Two games for an administrator, two administrators for a game,
  eight sockets for a gateway (`429`).
- **The end of the right.** The socket is bound to the administrator's
  session: it closes when Central revokes that, and when Central's last word on
  it is 15 minutes old. A frame waits five seconds for a watcher who does not
  read, so they do not outlast it either. Every dial takes a new ticket, and with
  it Central's word of that moment.
- **Dressed as its players see it**.
  `GET /manage/games/{id}/looks` and `POST /manage/games/{id}/look-art` tell the
  administrator's session what the seat routes tell a seat, for as long as they
  may follow the game: a sleeve and a playmat are on the open table and hang on
  no switch for the hidden cards. A gateway from before them answers `404`, and
  the table shows its plain backs. In a ranked match the gateway knows neither
  the names nor the looks; Baylee Central tells both to its own administrators
  (`Ask::Seated`, and `TableLooks` with `AssetScope::Equipped`), where its
  operator set `admin_ranked_players`, and the client asks there. Who administers the gateway alone sees the pseudonyms.
- The gateway logs administrative changes. Watching counts as a read.

### What the administrator sees

At a [Hidden Teams table](rooms.md#game-types) no administrator frame
carries the secret deal, a marker on a card or a count of remaining
places. The public frame carries the same reveals as every other
spectator sees.

Every dealt role in Traitor, every hand, every library in its order from the top, the sideboards where a
game has them, the face of every permanent and exiled card that lies face
down, and which seat is being asked right now and for how long. It is the one
exception to "hidden information is unrepresentable in a view", and it is an
exception by being no view: `PlayerView` and `SpectatorView` have no field for
any of it (`docs/architecture.md` §"The one exception").

- **Off until the operator switches it on**
  (`BAYLEE_ADMIN_WATCH_EVERYTHING=on`). Until then every game is followed as a
  spectator sees it, whatever a socket asks for: no watcher counts as one who
  wants everything, so no engine builds a frame of it. The deck lists of finished
  games and of players (`/manage/games/{id}/decks`, `/manage/players/{id}/decks`)
  hang on the same switch, for the terms that come with a gateway say that no
  administrator sees cards.
- **Asked for.** The watch socket is opened with `&everything=true`. That says
  something only on a ticket of `POST /manage/games/{id}/watch`; on a
  spectator's it changes nothing. Of the ticket's answer, `everything` says
  whether this game shows it, and where it does not, `withheld` says why:
  `switched_off` (the operator), or `before_update` for an engine link below 3
  (a game that began before the update). Such a game is followed as a spectator
  sees it, and the client says which of the two it is in one line.
- **Who has seen it takes no chair there.** The gateway remembers, for as long
  as it holds the game, which accounts were given the hidden cards, and hands
  that on to the game's rematch, which plays the same decks: joining, a seat
  bridge, a hosted model and an agent in their name are refused with `409`. A
  chair is only ever taken while a table waits, so in the running game itself
  there is none to take. It is in no listing and in no kept row: a restart
  forgets it.
- **Engine to gateway.** `SpectatorsChanged.unseen_everything` counts the
  sockets that asked. While there is one, the engine sends
  `AdministratorFrame { envelope }` (link 3), a message of its own and no mark
  on a `SpectatorFrame`: a gateway that does not know it passes over it. With
  no such socket none is built, and with one only when the game moved, a seat was
  asked anew or somebody came. It goes out behind what the same step tells
  everybody else (`deliver`), and counts in no game's traffic. `unseen_joined`
  starts the stream again with a whole frame.
- **Gateway to socket.** The envelope holds an `AdministratorTable { layout,
  frame }`. Layout 2 carries each seat's role beside its number. A reader
  refuses a different layout before decoding. The gateway keeps it on a channel only these sockets listen to, in
  a type only their code can open (`routes/watch/hidden.rs`), and asks before
  every frame whether the right still stands and the administrator has no chair
  in the game. A frame for a seat or for the spectators that is one of these is
  dropped and logged without a card.
- **`frame`** is an `AdministratorFrame` of `baylee-view`
  (`administrator.rs`), postcard as every view is, in the layout `layout`
  names (`ADMINISTRATOR_VERSION`, apart from the views' own). Layout 2
  pairs each seat with its dealt role where there is one. The first frame
  is whole. Later frames carry changed piles and any change to the roster
  or deal. A client that misses one
  opens a new socket, and one that does not know the layout shows the
  spectator's table and says so. The frame brings the printings of the cards
  in it, since the public print table holds only what the public has seen.
- **Beside the public stream, not in it.** The two are not ordered against
  each other. A client keeps the hidden cards apart from its view and draws
  them over it by object id, so a card that is on its way between two zones is
  for a moment in both or in neither.
- **Nobody else.** A seat, a spectator, the record, the tape, the log and every
  engine hash are byte for byte what they are with nobody watching: the three
  tests above run with everything shown as well, and
  `a_hidden_card_is_named_to_the_administrator_and_to_no_other_socket` (the
  engine) and `the_houses_hand_reaches_the_administrator_and_no_other_socket`
  (the gateway) read every message to every other socket of such a game. The
  reader every other table's
  client uses drops both messages (`baylee_local_link::host_message`).
- A table on the local network, a Tower run and a match of two hosts send none.
