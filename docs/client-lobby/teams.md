# Filling the chairs

[Documentation](../README.md) › [Lobby](../client-lobby.md)

**What this is.** Team assignments, AI decks and the checks before Start. **Normative.** **For** players and room developers.

**In short.** Check each chair and the rules of the room. A warning can leave Start available. A deck the room refuses must point its owner to the problem.

### Teams

Two-Headed Giant seats two pairs, initially seats 1 and 2 against 3 and 4.
The host can reassign chairs in the waiting room. Start waits for two
teams of two. It starts at 30 shared life, or at 60 for Commander,
and keeps individual starting boards editable. Leaving 2HG restores solo
chairs. Assigning teams at any other table keeps individual turns and life.

Table discovery keeps its filters and exposes full rooms separately.
Scrolling a long list retains the viewport, scrollbar and any rows still
in view. Only the rows entering and leaving the 24-row window and its
spacers change. A different page, sort order or set of table IDs refreshes
the list before any join action can use the previous indices.

In the waiting room the host drags a portrait to a team, another member's
tile, the new team button or the solo button. A floating label names the
seat and destination. The source tile flashes in its new colour only once
the listing confirms the move. A tap on the portrait opens the same
assignment choices. A background refresh preserves the drag across a redraw.
A release during the refresh waits for the response and is cancelled if
the room, host, source seat or team assignments changed.

Before play the host can also drag an occupied place on the seat map or in
the seating list onto another place. The portrait comes along with the
player's name and the seat number. This uses the same assignment and lock
as the seating controls, including a swap when both places are occupied.
A changed seating revision cancels the move. The create form only sets up
the chairs. Players take places in the waiting room.

The gateway-agent picker appears on open seats only after the gateway
lists profiles available to this host, including temporarily unavailable
ones. Its header counts ready agents. Each row names the model and provider.
Unavailable rows show a lock, the reason and any expected return time in
local time. Their keyboard and pointer tooltip repeats the same explanation.
Refresh asks the gateway again and suspends orders until its answer.

On touch the room header explains the portrait and seat-map gestures. The
info symbol opens seat details and the host's grip also starts a team drag.
Tapping a team instead opens its roster, so the host can assign or remove
players without dragging. The details of a new table show spectator access,
numeric ranges and clock examples inline.
Table buttons use at least 60 canvas units and the close target uses 72,
giving 32.5 and 39 logical points respectively at 844 × 390 in landscape.
With five to eight seats the wide touch layout tightens vertical spacing.
On desktop touch the local AI's MCP pairing action remains in its seat
menu without taking up a separate row under the deck.

At an online casual table, a registered participant can select **MCP / API**
on an unoccupied chair to offer an agent from their own desktop. The host sees
the proposer's numbered seat and adapter on the target chair. Selecting that
badge opens **Accept** and **Decline**. The proposer can withdraw an offer.
Once accepted, the proposer selects the approved adapter from the same
badge and connects it locally. A paired MCP companion needs separate approval
of its local instance. Only the offering desktop uses its key or pairing
credential. The gateway issues a separate capability for the delegated seat.
The proposer supplies its deck. The host can reopen the seat to remove it.

The central team strip shows members to all participants. The host can
select a team's pencil, name it and press Enter or Save. Reset restores
the localised number. The same names appear in the seat map, player
details and starting board choices. An offline room owns its names in
memory. If an older gateway omits the team name book, the host sees a
local-only notice. Those names stay in the host's session while they own
that table. No rename request goes to the older gateway. The server
contract and revision checks are in [the protocol](../protocol.md).

## Several decks for an AI

At a Same deck table the host chooses one list for all chairs. Everyone
at the table can read the cards in the rules panel before getting ready.
A changed list takes back everyone's ready. Each player keeps their own
sleeves and playmat and shuffles a separate copy.

Every chair of a room opens the same deck picker (`lobby/deck_picker`,
filled by `lobby/room/seat/picker.rs`). For the player's own chair a click
takes a deck of theirs. For a chair no person plays (the house AI, a
language model of this client, an MCP companion, a model the gateway runs,
or an open chair before it is given away) the host has two ways, one switch
at the top of the sheet:

- **One fixed deck**: a click gives the chair that deck.
- **Random from several**: a click takes a deck or puts it back, up to the
  number the server allows (12). The button at the foot gives the chair the
  set. "3 of 12 chosen" beside it lists only those.

The sheet closes once the table has the decks. If it refuses them, the sheet
stays open with the choice and says why.

The sheet offers the player's own decks, the house decks and the
preconstructed decks (`GET /decks/shared`), as tabs with counts. Search,
colours, sort, *Legal* and *Matching format* narrow all of them. A page has
twelve decks, because the server offers several hundred. A deck the table
does not take is shown off and says why: a blocked card, another format than
the table's, not legal in it, or the set is full. A mixed table, a freeform
one and a duel take any format. **Default deck** gives the chair back what
its AI plays by itself.

A chair with a set says "One of 4 decks" with up to three of their pictures.
A picture stands only where its painter fits beside it, else a plain card in
the deck's colours takes its place. Four chairs on a small desktop have room
for neither and say "4 decks" in words (`seat/deck.rs::SetFace`, chosen by the
laid-out width). The hint always lists the names. The button beside it is always
the other way: a pin for one fixed deck, or the dice for several. The dice
give the chair the decks this AI drew from last time at once, or open the
picker where there are none.

**The draw** is made by whoever starts the game: the gateway, or this
process for a local table (`offline/sets.rs`). It is even and never uses the
game's seed. Until the start everybody at the table, the host included,
knows the set and nothing more. The gateway's rematch draws again from the
same set (`docs/protocol/chairs.md` §"Several decks for an AI's chair").

**Remembered.** The client keeps each AI's last choice on this device
(`ai-decks.json`: deck ids only, by server and account; nothing before the
server has said whose session it is). A file that
does not read whole is put aside before the next choice writes it again, and
what reads of it is kept. The AIs are the six
house levels, each adapter of the language models, each model a gateway
runs, and MCP companions together. When one of them comes to a new table of
this player's, its chair gets those decks once (`aidecks::tend`). The chair
shows a bookmark and "Same decks as last time". It never happens to a chair
whose decks the host chose at this table, or that already has some. A deck
that is gone or that the table does not take is left out, and so is one of
the server's own that is illegal in its format. A sideboard the format has
none of does not count: the main deck plays as it stands, and the tile says
"Without sideboard". *Remember for this AI* in the
sheet switches it off and forgets that AI's decks. Only decks a table has
taken are kept. Remembered ones that a table's list refuses leave the chair
as it is, without a message, because nobody pressed for them.

**An older server** does not know the question and answers 404. The sheet
then says that this server takes one deck per AI and offers the player's own
decks only, without *Default deck*. If several are chosen, the client draws
one at once and the chair names it. The same happens when a server turns out
not to know sets only once one is sent. One deck is sent once: if the server
refuses it, the sheet says so. If the choice has decks of the server's own,
which such a server gives no AI, nothing is sent: the sheet says so and keeps
the player's own decks chosen.

The one-tap game against the house and ranked AIs have no such choice. An
administrator gives ranked AIs their decks on Central's website.

A room says what it holds a deck to in one line of its rules rail
(`lobby/room/rules.rs`): the formats admitted, whose bans hold and whether they must
be kept or only warn (`lobby::tablerules`); a running game adds the version it froze.
The host's *Formats & ban list…* opens the sheet that sets them
(`lobby/room/table_rules.rs`), and the Create-table sheet opens the same one: chips
for the formats, chips for the ban list, one switch between *Only a warning* and
*Must be kept*, and a row of its own for each format's list once several are
admitted. Over a room it holds a draft until *Apply* (`POST …/list` with `rules`);
over the Create-table sheet it writes into that sheet's draft, which goes out once the
room is open. At a gateway before 0.5.0 a choice it cannot hold is said and not sent.
Those at the table read a list's cards through *Read the list*, one button a list. To
anyone not at the table an own list has no name, because a list is its owner's
until a table uses it. A deck a table's list turns away is told why in a sheet over
whatever screen it came from (`confirm::draw_refusal`, `Lobby::refusal_lines`), a
sentence a reason, in the same words the deck builder uses, and what to do about it.
Own lists live on a gateway: an offline room (`lobby/offline/rules.rs`) has the same
formats and the same switch, with the bans compiled into the client or none. The
rules are `docs/play/banlists-and-formats.md`.

In casual rooms, a deck with format warnings carries a gold tab with the warning
triangle on the leading edge of its field (`seat/reasons.rs`), and the deck list
marks an unfit deck with the same plate. The triangle in the room breathes (2.4 s, still
with reduced motion). Its tooltip names the deck, the checked
format and every reported problem in the reader's language, a line each; at a
table that only warns it adds that the deck may still play. It
stands under its own seat and ends with it at the window's right edge. A missing
card catalog alone raises no tab, because it is missing for every deck of the
format: the rules panel says it once for the table, and a tooltip names it
beside a deck's own reasons. The pointer or the keyboard's focus opens it, a
press or a tap keeps it open, `Esc`, a second press or a press elsewhere closes
it. These warnings leave Ready and Start available; a deck the table's list
turned away does not, and the Start button names its seat. Seated players see
the affected cards for the deck's own format or a format confirmed by its owner.
After a host changes formats, everyone sees the reasons and the owner sees card
details. Choosing a deck again or marking it ready confirms that format.
Host-defined list conflicts keep card names private. Teammates sharing a
prohibited card trigger a team warning without revealing its name. The room
distinguishes a missing format catalog from a partial check. Offline rooms check
construction and compiled bans but lack current catalog verdicts.
