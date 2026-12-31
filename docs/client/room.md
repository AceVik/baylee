# Getting ready in a room

[Documentation](../README.md) › [Client](../client.md)

**What this is.** What the host and the other players can change. **Normative.** **For** players and room developers.

**In short.** Check your seat, deck and team. A proposed change stays in the room editor until you accept it. Check readiness again when the rules change.

### Dedicated waiting room

The table search has one Create table action. Creation and joining no longer
require picking a deck beforehand. A granted waiting seat renders a dedicated
room inside the sanctuary frame, with host configuration on the left and seat
cards on the right. Smartphones target landscape orientation; shorter windows
scroll the room. Legal notices remain fixed and readable in the login area.
Other players choose a deck in their own seats and press Ready.
The host consents by pressing Start, which requires `startable` and
no unsaved changes. A host may choose a deck for an unclaimed chair,
a house player or a model. A reserved account keeps control of its deck.
With Same deck only the host chooses, and a change clears shared readiness
([room handlers](../../crates/baylee-gateway/src/routes/rooms.rs)). Deck name and format remain
visible. Shared rules are a draft with an explicit Apply action; unsaved rules
prevent starting. Configuration changes invalidate readiness. The live listing
follows the room id, so paging and a previous search cannot lose a seated room.

Use the [table choices](../client-lobby/create.md) for seat counts,
formats, life and extra modes. A seat can have its own life and up to 32
named starting permanents. A mixed room defaults to 20 life unless
overridden. Keep the mixed format when opening and applying the editor.

## Waiting-room controls

Seats run clockwise in two arcs
of up to four tiles. The table keeps its order during a team edit.
The host can drag a portrait or name onto a team, the new team target
or the solo target. Empty teams disappear when the listing updates.
The same choices are available by tapping a player or a target. Wheel
scrolling and swipes outside the drag handles still move the room.
The circular seat map highlights the viewer and the represented seat.
It opens the seat picker. Decks, starting positions and player details
open in sheets with a separate scroll position. The deck sheet takes
several decks for a chair an AI plays; the chair then says "One of 4 decks".

The rail counts occupied seats, decks and readiness. A registered
player's avatar and public rank share the profile cache and use the
same best player standing. The ribbon in the detail sheet opens the
profile. Its hint gives the format and career record for that standing.
Automatic splits alternate seats and send
one ordinary team change at a time. A changed listing or a failed request
stops the batch, leaving acknowledged changes visible.

The host can target one chair, several, a team or all in Starting position.
Quick changes and copying (including printings and counters) work locally.
Enter or Local preview reads a life total, exact counted deck rows or a
local card filter in the respective tab. Only Ask AI submits the prompt.
The optional Central assistant takes only the text entered for the chosen
task. A table answer may set life, shared mulligans or five basics. Card
lists must resolve completely to permanents in the local pool. Search
results need a further pick. Recipient selection stays local. A preview
can enter the draft only while its source is current. A change of player
or team at a selected seat discards an outstanding suggestion, even if
the starting cards stayed in place. Readiness alone keeps the preview.
Undo restores the previous draft and Save sends the room update.

The table assistant belongs to the current host. Guests have no entry,
keyboard target or editor. What it does with the host's words is written
under "The assistant at the table" below. A Central that offers only the
older `room` task is asked that one: it gets the words and the number of
seats and may suggest one existing control or draft change, which the
client resolves again before the host confirms it. Its examples fill the
field and preview the change here.

**The host removes a player.** Before the game the menu
of a seated player's chair ends with "Remove from the table…", in the ink of
what cannot be taken back. It is there where the gateway says so for that
chair (`GameSeat::removable`), which it does for the host alone and never at
a ranked, Tower or draft table; an older gateway never does. The question
that follows names the player with their whole handle, and the yes is about
that player: if somebody else has the chair by then, nobody is removed and
the status line says so. The removed player's client learns it from the
listing (`GameSummary::removed`, for that account only): it lets the ticket
go, is back in the lobby and says who did it and at which table, once for
each removal (`Lobby::removed_from`). A list that merely lacks their chair
is no removal. An offline table has nobody else to remove.

## The assistant at the table

The host says what the
room should be, and the assistant answers with a proposal for all of it.
Nothing in the room moves before the host accepts.

- **The question.** Central's `room_steps` task gets the words and the room
  in numbers: who has each chair (host, person, house AI, model, nobody),
  team, fixed seat, readiness, whether a deck is chosen, what the chair
  starts with, and the rules. A name goes along only where the host's own
  words have it, as it is written there. The room's name, the ban list's and
  every deck the words do not name stay here.
- **Whom the words mean.** A player's name in the words is told to the
  model by seat only where it can mean nobody else. What is an ordinary
  word of the host's language (`roomplan::words::ordinary`: the host,
  everybody, a team, an AI, and every word the interface itself says often),
  what two people are called, and the short start of a longer name name
  nobody. The card then repeats that piece of the host's words and asks for
  the seat.
- **Passwords.** Words that speak of one, or hold the one this client knows
  for the room, are not sent with either task: the card says where the host
  sets it. This is a help on this device, found by a list of words, and no
  promise about what may be written in the field.
- **The answer** is a list of steps of a closed set (`central-api`'s
  `assistant::steps`), never text that is carried out. Central checks it
  against the question, the SDK checks it again, and
  `client-core::roomplan` holds every step to the room as it is and turns it
  into lines: one change each, whether it can be done, is so already, or
  cannot be done and why. Each press a line needs is tried on a copy of the
  room first, with the seating rules the server itself uses (`Table::press`).
- **The card** groups the lines (remove from the table, seats and teams, AIs
  and decks, rules and start, room, new host), shows the seats now and after
  in the teams' colours, and has a switch for each line. Accept says how many changes it makes; Refuse puts
  the lines away; the field under them takes the next words, which go out
  with what was proposed, left out and refused. The chips above the field
  need no model and no account. Giving the room to somebody else stands by
  itself in gold, with their whole name and what follows from it, because
  only the new host can give it back. Removing a player stands by itself in
  the same gold, above everything else, with their whole name and "No undo";
  it is proposed only where the host's own words name that player and send
  them away (Central's rule), and never because of what a name, a deck or
  the chat says. A card this client does not know is
  "an unknown card": what the answer called it is not shown.
- **A room that changed** meanwhile is met line by line: a step still means
  the person it meant, wherever they sit now, and a line that stands
  otherwise than before is marked as checked again.
- **The presses** (`lobby::room::assist::run`) go one after the other through
  the handler of the host's own press (`RoomPress::act`); only a removal
  leaves out the menu's question, which the accepted card has answered. One
  counts as made
  once the server has answered it and the listing shows what the plan said;
  the first answer is the press's, whatever becomes of the list read after
  it. A refusal, a change by somebody else, the host's own unsaved rules or
  Stop ends them there, with a sentence and the server's own words. Where no
  answer came the sentence says that the change may have been made, and
  Undo takes it back once the room shows it. Nothing else is asked of the
  server while they are under way.
  An AI's decks go in one message a chair, and name, chairs, rules and
  starting positions in one form. Undo goes back from the room as it is then
  and says what it cannot bring back. Closing the sheet or `Esc` stops the
  presses; what was done and its Undo are there when it is opened again.
- **What stays by hand:** the password, a person's deck, name and
  readiness, clock and spectators of an open room, counters and artwork of
  starting cards, pairing an own program, leaving.
  The assistant says so instead of trying.

`Enter` in this field asks, and the line above it says what is sent. In the
other fields of the room `Enter` stays local and only Ask AI shares text.

Pairing opens a per-chair MCP setup sheet with registration commands,
JSON, a game prompt and the current approval request. The public address
and executable path come from the live pairing and current client. The
prompt refers only to the server name. Closing the sheet keeps the grant.
See [Game Seat setup](../client-mcp.md) for all six registration options.

The Seating view selects a destination on the numbered roster. The host
can select a different source, lock or release an assignment, or exchange
only the setups. Incoming human offers and host decisions appear inline.
The host sees both starting positions before choosing which should move.
The authenticated listing supplies the current seat for the existing
handover. Offline the local keyboard follows the player into the game.
The roster reserves its scrollbar gutter across rebuilds. Local tables
refresh on edits and MCP events, without the network fallback timer.
Legacy gateways omit `places`, so their clients keep the usual roster.

**A sheet's scrollbar never changes the sheet's width.** A sheet body that
may scroll (`surfaces::sheet_box_headed`, `sheet_box_with`) used to stand its
bar beside the content and take it out of the layout while nothing ran over
(`scrollbars::band_when_needed`). A sheet is rebuilt at every press in it,
and each rebuild began with the bar out, so for one frame the content was a
bar wider: the sheet "flickered in width" at every click. The bar now lies over the content's own right padding
(`scrollbars::band_overlaid`: absolute, `StableGutter`), shown and hidden by
`Visibility` alone, so no frame lays the content out at another width.

The clock controls are on the [Create-table page](../client-lobby/create.md#entering-numbers).

### Room card editor and full-width lobby

The lobby and waiting room use the viewport width. Table results have their own
scrollbar. The room’s two panel edges start together. Keep each readiness
badge visible. Confirm again after a deck or shared rule changes.

Starting permanents are per-copy badges with thumbnails, hover previews and a
remove action. The search dropdown matches localized and English permanent
names; Enter accepts its first suggestion. Each copy opens the existing catalog
picker for edition, language and finish without changing the saved deck. The
expanded badge editor adds/removes initial counter types and adjusts their
amounts. Counter names use the engine vocabulary: signed P/T pairs, loyalty,
lore, time, charge, poison, energy, rad, lifelink, level and numeric custom IDs.
Amounts are bounded to 1–999 and there are at most 32 counter types per copy.
These are initial-state counters, not an in-game effect or extra capabilities.

### Compact gameplay annotations and offline lobby

See [permanent labels](marks.md#labels-beside-a-permanent) for the controls at the table.
The empty offline play area provides the single direct house-AI start action
and explains the alternative room setup; it does not ask for online invites.
An empty table list no longer creates a scrollbar. UX evidence and follow-up
observations live in `docs/history/ux-review-2026-10-02.md`.

### Compact room preparation

Seat cards put player/readiness and deck/deck-picker on shared wrapping rows;
readiness is a non-interactive text badge. Team and AI selectors share a row.
Starting permanents are behind a per-seat expander with their count visible
when collapsed. Switching or closing an editor retains the draft and search
buffer but moves focus out of hidden card/counter inputs. The desktop/tablet
room header stays above the scroller so Start and Leave remain reachable;
the room now has a scrollbar. Offline guidance describes local deck/AI setup
and omits the online host-succession explanation.

Where the seats stand in several rows and the window is too low for full cards
(`ShellMetrics::low`, below 1024 at the default text step; pointer only), a
card is low (`seat::low_cards`): the picture beside the name, one line for the
deck, and the short controls in the line under the name. Eight seats stand
whole above the open chat at 1280x720.
