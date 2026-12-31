# Finding and joining a table

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Gateways, guests, room listings and seats. **Normative.** **For** players and lobby developers.

**In short.** Choose a gateway or play offline. Check the room before taking a seat. A list refresh should leave your place and the controls under your pointer alone.

## The lobby

Without a launch ticket the client opens `LobbyPlugin`. For an online
game, sign in and open or join a room. Keep a waiting seat in the
[room](room.md). Once the game starts, use the seat grant to make a
`SeatTicket`, connect `NetworkHost` and send `DuelCommand::Open`.

The split is the same one the duel uses. `baylee_client_core::lobby::Lobby` is
the whole state machine — screens, form fields, one request in flight at a
time — and answers input with a `LobbyRequest` rather than performing it; the
plugin turns that into an `ehttp` call and feeds the outcome back as a
`LobbyEvent`. So the flow is tested without a window, and the mapping onto the
gateway's routes is tested without a gateway.

**Which gateway.** An address typed into the gateway form is not saved as
typed. The client asks it `GET /info` first (`docs/protocol/connecting.md`
§"Which gateway is this? (`GET /info`)"), and saves it only if a gateway
answered: one that answers `/info`, or one from before that route that still
answers `GET /auth/config`. If nothing answered, the address stays in the field
with a refusal under it. Every saved address is asked again at startup and when
it is chosen, and its card shows what it said (`docs/client-lobby/accounts.md`
§"The choice of the gateway"). A version is spoken of only where it matters:
when this client's protocol or view version differs, or when the gateway is too
old to say, the card has a sentence with what to do in its numbers' place. The
verdict is a sentence and never a refusal: an incompatible gateway is still
saved, and whether a game opens is decided by the view check on its first
frame, as before. Everything a gateway sends here is untrusted, so
`client_core::lobby::gateway_info` drops control and bidi characters and caps
the name and the version before anything is drawn.

The front door's colophon ends on the source line (AGPL §13, #270): the
address the chosen gateway gave in `/info`, else this build's repository.
Since #299 it is a link (underlined, `Press::OpenSource`) that opens the
address in the player's browser through `webbrowser` (its `hardened`
feature: http(s) only), and on a tablet or a desktop the same address is a
QR code under it (`lobby::source`, two logical pixels a module, nearest
sampling, the standard's quiet zone, near-black on paper). A phone draws no
code, since it cannot read itself. Both are drawn, and the address opened,
only when it passes `gateway_info::web_address` again at the door
(`source::keep_the_code`, `source::open`), because a hostile gateway's
answer is the thing being drawn; otherwise the line stays plain text.
`docs/legal/source.md` §6 is the reason for the line.

**The gateway's legal notice**: a gateway that names an
Impressum in `/info` (`impressum`, `docs/protocol/connecting.md` §"Which
gateway is this? (GET /info)") gets a link
`Legal notice (Impressum) · <host>` (`Phrase::ImpressumLink`) on the
front door's About sheet (under the source line), on the terms sheet
(under its title) and in Settings → Network (beside the gateway's facts).
The host is always in the words, so the player sees where it leads. It is
kept only when it passes `gateway_info::legal_address` (`https://`, a
host, no user before it, no whitespace, control or bidi character, at
most 200 characters), and a press (`FrontPress::OpenImpressum`,
`SettingsPress::OpenImpressum`) opens exactly that address through
`lobby::source::open`, which asks `front::impressum_link` again. A
gateway that names none, or has not answered, draws nothing.

**Framing and empty states.** The front-door composition uses vertical auto
margins above the fixed legal footer on tablet and desktop. Spare height centres
the logo and form together; when height runs out, the margins collapse and the
whole form remains reachable by scrolling. Phones start at the top. Desktop
forms are 600 logical pixels wide, with 44-pixel controls; the gateway save
button keeps its intrinsic label width instead of wrapping into a taller key.

The lobby has a centred 1480-pixel maximum width. Its heading, search tools and
room form are separate rows; captioned fields and buttons align at their bottom
edges, placeholders stay on one line, and the seat count stays together. The
non-scrolling headers do not shrink over one another. Phones scroll the whole
lobby, with panels sized to their content; desktops scroll the panel area.

`lobby::empty` draws three original geometric card backs above a centred title,
explanation and context-appropriate actions. A new collection offers house decks
or a new deck; hosting controls appear after choosing a deck. An unsuccessful
table search has a distinct explanation and `Press::ClearSearch`, which empties
the query and requests the first unfiltered page. A selected deck keeps just one
room-submit control rather than repeating it in the empty listing.

## Joining without an account

**Playing as a guest** (#269; `docs/protocol/accounts.md` §"Playing as a
guest"). When the chosen gateway's `/auth/config` says `guests_enabled`,
the sign-in face draws the guest's way in first, above the tabs and ruled
off from them: a box for the name to play under (empty is the gateway's
`Guest`) with "Play as guest" beside it, the gateway form's address row in
shape and behaviour, Enter in the box pressing the button. A gateway that
has said nothing about guests is offered none: it may have no route for
them.

A guest is its session, so the client keeps it: `ClientSettings::guests` holds
the token and handle per gateway address, and the entry then reads "Continue
as Guest#1a2b" and goes straight to the tables with that session, without
asking the gateway first; if the session has ended, the deck list that
follows is a `401`, the kept guest is dropped and the player told
(`Lobby::session_ended`). That makes the settings file a credential store,
so it is written `0600` on unix, new or over an old one
(`settings::store::write_at`), and `KeptGuest`'s `Debug` prints no token.
In a browser the token sits in `localStorage` under `baylee:client-settings`
with the rest of the settings, readable by any script on the client's origin
and with no mode to narrow; it is never logged, there or natively.
Removing a gateway from the list leaves its guest kept, as it leaves an
account's decks on the gateway.

For the whole of a guest's visit the tables screen says what a guest is:
deleted with its decks about thirty days after its last visit (29 to 30:
the gateway renews a guest's session at most once a day, on any call made
with its token, `docs/protocol/accounts.md` §"Playing as a guest").
Signing a guest out asks first, because nothing signs in as a guest again;
on yes the kept guest is dropped and the session ended on the gateway,
which deletes the guest. Every sign-out now ends its session on the
gateway (`LobbyRequest::LogOut`, fire and forget: the lobby has already
forgotten the token, and a gateway that did not hear it lets the session
lapse). The client has no sleeve or mat upload yet; the gateway refuses
one from a guest, and a control for it has to be hidden from a guest
(`Lobby::guest`).

**Deleting the account** (#292; `docs/protocol/accounts.md` §"Deleting an
account"). The settings screen's header carries "Delete account" while an
account or a guest is signed in. It opens a confirmation over that screen,
drawn from the lobby's own state (`Lobby::deleting_account`,
`lobby::confirm::draw_deletion`) and not from `Destructive`, because it types
into a field and answers the gateway. A registered account types its password
again, into the confirmation's own box (`Field::AccountPassword`, never the
sign-in form's), because a session left signed in on somebody else's machine
is not enough; nothing is sent without it. A guest has no password and
confirms on its session alone. The request is `DELETE /account` signed with
the session and a JSON body, `{"password":…}` or `{}`, since the gateway
refuses an empty one. A `204` forgets the session here as a sign-out does,
drops a kept guest, and says "account deleted" at the front door. A wrong
password (`403`) or too many tries (`429`) leaves the session good: the
confirmation stays up with the gateway's words under the box, and what was
typed is cleared. A `401` is the session already gone, as everywhere, and
closes it. Enter sends and Escape cancels, which gives the caret back where
it was.

## Room listings

Each row shows the room, host, seats and their readiness. Pick an
open chair or [create a table](../client-lobby/create.md). The host can
pass the room to another seated player. If the host leaves, the earliest
remaining player takes over. The last player out closes the room.

See [the waiting room](room.md) for deck choice, Ready and Start.

**The list arrives by itself.** `lobby/feed.rs` holds a websocket to
`/lobby/ws` carrying the page this client is reading, re-sent whenever anything
in the lobby moves — a chair taken, a room started, a game over. It is opened
for the *query*, not just the account, so typing in the search box or stepping
a page closes it and dials again; that is also why the URL is built from the
same `GameQuery` the HTTP route uses. A socket that could not be opened is
retried every four seconds, and `Feed::live()` is what the old two-second poll
now waits on: it runs only while nothing is pushing.

A panel takes its height from its content with the screen as a floor
(`align_self: Start` plus `min_height: 100%`). Stretched to the row instead —
what a flex item does unasked — it is exactly one screen tall while its rows
carry on past the bottom, so a scrolled list leaves its own panel behind and is
drawn straight onto the backdrop. Nine tables was the first time anything was
long enough to show it.

**SEARCH** matches a table's name and its host's, and **‹ Back / More ›**
appear only when there is more than one page — a lobby with four tables in it
should not have to explain what page it is on. Both are sent to the gateway
rather than filtered here: the client holds one page, not the lobby.

One box, two uses: **ROOM PASSWORD** locks a room as it is opened and is what
a locked one is joined with. Never two boxes — they are never both wanted at
once — and it is spent on the next open or join and then cleared, because a
password left lying in a text box is the next room's password by accident.

Both boxes on this screen are typed into for the first time: text entry used to
be the sign-in form's alone, so the room password box could be focused and not
filled. Tab rings between the two, Enter runs the search, and `typing_here()`
is what stops a keystroke landing in a field the screen on show does not draw —
the caret survives a change of screen, and without that guard a password ends
up half-typed into a search box.

The seat rows are drawn from the listing verbatim, which is why they carry no
account ids — the client is shown display names and a `you` flag, and has
nothing else to leak.

For a quick game against the house (`mode: ai`), the gateway
orders the engine immediately. Joining an open room grants a seat
only. Wait for `playing` before opening the seat socket, because
the room has no engine until it starts.

The builder can add the starter deck from the `Allytifact` acceptance
list. Offline play needs no account. Use the platform’s [local host](hosts.md).
When you return to the lobby, `came_back` closes the offline table.
`reclaim_a_seat` must never ask for a fresh ticket offline, since there
is no remote seat to reclaim.

Use `Lobby::unseat` for a failed connection and `Lobby::stand_up`
for an ordinary ending so only a failure gets a red notice. The lobby
has its own 2D camera while `DuelPhase::Closed`.

### A language model in a chair

A host's room offers a language model in every chair not taken (`→ language
model`), on a desktop at a gateway only: offline the house plays alone, and a
browser or phone starts no process. The press opens the chair's sheet
(`lobby/room/chair.rs`), a form like the Create-table
sheet's (`lobby::form`): the adapter with *Add* beside it, its access (the
local server answering, or the key box of an API's address), the model, the
effort and the deck.
Each choice is one dropdown (`controls::select`; its rows are a menu drawn
over the sheet by `menus::draw_select`, as wide as the select, scrolling
past ten rows, the chosen row lit and in view), where the chair's card used
to carry a chip per profile, model and effort. The client starts no agent CLI and looks for none: an
agent pairs over MCP instead (`docs/client/client-mcp.md`). An adapter is
added and its key kept in the sheet, without a visit to Settings. The sheet
chooses on a draft (`client-core::llmseat::chair::ChairDraft`): nothing is
planned and no process starts until *Seat*, and Cancel, the cross, the scrim
or `Esc` forget it (`Esc` first leaves the key box, then closes an open menu,
then the sheet). Nothing in the sheet moves the rows under it: what cannot be
chosen yet is drawn off in its place with its reason, and a line under a
control keeps its height whether it has words or not.

The client then starts a tethered seat bridge for the chair once
the gateway lists it open, and holds it by its stdin (`tableseats.rs`;
`client-core::llmseat::seating` decides which bridges to start and stop, and
is where the tests are). Closing the room, removing the model or quitting the
client closes that stdin, and the bridge lets go of the chair. The flow, its
limits and the key are `docs/llm-seat.md` §"A language model at your table".

A debug build adds a panel to the duel (`tablellm.rs`, `TableLlmPlugin`,
added only where `seating::LIVE_CHANGES`) that changes such a chair to the
house or another profile, model or effort from its next decision
(`docs/llm-seat.md` §"Changing a chair during the game"). Every game opens
it folded to one `LLM` button in the square beside the report button
(`hud::BESIDE_CORNER`), above `hud::TOP_CLEAR` and on no seat's place at any
desktop window (`camera_tests::
the_corner_beside_the_report_button_lies_on_no_seat_s_place`); a press lays
it out below `TOP_CLEAR` at the right, over the table until pressed again.
What it lights is `TableSeats::lit`: the house alone while the house plays
the chair, else its profile, model and effort. It is rebuilt only when what
it shows changed (`TableSeats::revision`, or a fold), and the
room's systems that run the bridges touch the lobby's state only when a
bridge, a listing or a key answer moved it (`bypass_change_detection`, then
`set_changed`), so an idle room rebuilds nothing.

### The booster draft

`lobby/drafting/` draws the draft; its rules, packs and wire types are
`baylee_cards::draft`, and what a drafter's page has to work out is in
`client-core::lobby::draft` (`grid`, `pool`, `journey`, `shelf`).

- **Every card of a pack is seen at once.** `PackLayout::of` measures the
  cards from the room they have: among four to eight columns the widest card
  wins, at most 260 wide. Under 120 px, and on a phone, they stand in one row
  that moves sideways and rests on a card. A running draft takes the window
  below the header; the memorial's footer gives its room to the pack.
- **Choosing is not taking.** A card is taken only by a press that means it:
  the button, Enter, a double click or a second tap. One pick is in flight at
  a time and none is sent again by itself: a pack that moved on holds other
  cards.
- **Nothing the gateway did not say.** The page shows the own pack and pool.
  It asks for the pictures of the current pack only; a picture request for a
  hidden pack would tell what is in it.
- **A picture never moves anything.** The card's text stands at the print's
  size until the print is there, and where the player reads text. Prints are
  shown as they are printed, with nothing drawn on them.
- **The clock is written in place** (`DraftClock`, `ClockBar`): a second that
  passes rebuilds nothing. It runs on while the line is down.
- **The deck builder is the lobby's own**, scoped to the drafted copies
  (`DeckBuilder::for_draft`). `drafting::build` hands every change to
  `DraftDesk`, which registers the deck.
- **Leaving the page leaves nothing behind.** The desk belongs to one session
  of one gateway. `draft-seen.json` keeps the id of the draft and how much of
  its pool this player saw, so a return can name what the house picked, and
  `draft-deck.json` the deck as far as it was built (`drafting::kept`).
- Tests and the harness put `drafting::fixture::Pod` behind the page's one
  seam, `drafting::http`: the real packs and house drafters without a
  gateway. `POST /shell {"draft": "door"}` stages it after `ranked_lobby`.

### Stable table discovery

The lobby retains the header subtree across search, list refreshes and popover
changes when its visible identity is unchanged. Page teardown detaches it first;
changes to language, layout, account or navigation redraw it. Header materials
are attached before layout in PostUpdate, so a fresh bar never renders a plain
fallback frame before its surface arrives. Header ghost controls use eased tint
rather than a separate resting sheen.

Header menus measure the trigger relative to the safe area's origin. They use
the unrounded panel width to avoid feeding pixel rounding back into layout.
The first measured frame moves the panel, pointer and hit targets together
before display, including when a camera cutout shifts the header.

Table discovery shows gateway context, live counts and room actions. Online deck
selection belongs to the room; offline play keeps its deck-and-house controls.
A protected room requests its password in a modal identified by game id, with
Enter/Cancel/Escape and a modal tab order. A changing listing cannot redirect
that prompt to another table by index.

Loading stays in a reserved status row inside the table panel (150 ms appearance
delay, 300 ms minimum dwell). Normal websocket query resubscription is not a
connection failure. An empty pending listing shows skeletons rather than a
premature no-results claim. Rows have aligned occupancy/action columns, fixed
virtual-list pitch and eased hover tint/rim without changing their hit areas.
All new motion follows reduced-motion preferences.


## Gateway addresses

An address you type may be normalised, but a client update must keep your
saved sign-ins, chat identity and place at the table. The
[gateway list](../../crates/baylee-client-core/src/lobby/gateway_list.rs)
pins the original address. `FORMER` is empty, so `moved` currently leaves
addresses alone.

- Use `moved` on read for settings, uses, guest tokens, terms, resume and
  crash files. Keep both guest tokens if both addresses have one. Show the
  synced list through `renamed`. Normalise links and typed addresses too.
- Use `keyed` for the vault, legacy chat folder, keychain and chat records.
  The original spelling is part of the vault’s associated data. A second
  spelling can also create a second chat identity on another device. Write
  the synced list with `filed` so older clients see one pinned row.
- A Central sign-in gives chat the account archive. Chat never unlocks the
  password vault. Both official addresses share the Central chat scope
  (`chat_origins`). Browser storage belongs to its page origin. A guest
  saved in one origin stays there.
