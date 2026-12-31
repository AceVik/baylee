# Reading the state of a game

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** view stream, from opening data to
recovery. **For** clients and seat implementations.

**In short.** Start from the snapshot for your seat. Apply a patch only
to its named base. Ask for a fresh view if the base is missing.

## Views as patches (view 90, protocol 42)

A seat is told its view whole once and then only what changed. Both ends work
from `baylee_view` (`crates/baylee-view/src/patch/`): a host keeps a
`ViewSender` per seat and whoever reads the seat a `ViewReader`, and above the
two everything goes on holding a whole `PlayerView`. `StateDelta.view_frame`
holds a `ViewFrame`:

```text
ViewFrame = Snapshot(view)
          | Patch { seat, base, seq, zones, hand, seats, fields, digest }
```

- **A patch is computed from the seat's finished view, and from nothing else.**
  `diff` takes two views and has no way to a game state, so what a `PlayerView`
  cannot represent no patch can carry, and hidden information needs no second
  check. A sender is one seat's. It refuses to patch across seats and goes whole,
  and a reader refuses a patch naming another seat.
- **Objects are the unit.** A new or changed object goes whole, a removed one by
  its id, per zone (`Zone`, one id may stand in two zones and say different things
  in each). A zone says its order only where taking the removed out and adding
  the new at the end does not leave it. A zone that holds an id twice goes whole.
- **The rest goes field by field** (`ViewField`), a seat line whole per seat that
  changed, and `target_objects` and `policy_acts` as a `ListEdit` (keep a slice,
  add what is new, keep the tail).
- **`seq` is `PlayerView::seq`.** `base` is the view a patch applies to and `seq`
  the view it leaves. Frames arrive in order on one socket, so a client no longer
  drops a view as not newer: every frame is applied, and a `base` that is not the
  `seq` held means a frame was lost.
- **`digest` is the fingerprint of the view a patch leaves** (`baylee_view::digest`,
  a walk of the view's `Serialize` in little-endian words, so every build reads
  the same). A reader checks it after applying. It detects a wrong patch and proves
  nothing against a host, which writes the view anyway.

**When a seat is sent a snapshot:** its first view; every view after
`Session::retell`, which a new socket gets (it holds nothing, and whatever went
to the chair while nobody sat there was dropped); `Session::snapshot`, which a
resync, a `ResumeGame` from a client that is behind and a lagging socket get.
A snapshot moves nothing in the game, and what it told is what the next patch
starts from.

**When a reader cannot place a frame** (a gap, an unknown id, a wrong digest,
bytes that do not read, a patch of another seat): it keeps the view it holds,
asks once with `ResumeGame { last_seq: 0 }`, having seen nothing being what gets a
whole view whatever the table thinks, and passes over what comes until the
snapshot does. A seat is answered four times at one `seq`; past that a
`ResumeGame` gets nothing until the game goes on, since a few bytes would
otherwise buy the whole view and log every time. The player sees a table that
catches up. The net's seat ends the
game instead: a view it never saw is recurrent history it cannot get back. A
refused answer is handed its question back as a patch, since a refusal loses no
frame.

**Spectators run the same way, on one stream.** The public view is built as a
`SpectatorView`, which has no field for a private hand, and goes out as the
`PlayerView` it draws from seat 0 (`SpectatorView::into_player_view`), so a
spectator is read by the same reader. One sender serves every watching socket.
A spectator arriving, or a socket falling behind, makes the gateway ask for
`spectator_snapshot`, and that whole view goes to all of them, so the next patch
is right for every socket. A spectator
whose own frame does not place has nobody to ask: it dials again, and a watching
socket opens with the whole table.

**What keeps whole views.** Records hold inputs and no view at all, and a tape
holds whole views as JSON: a reader jumps to any moment, and a moment stands on no
other (`Session::tell_views_whole`). No stored thing holds a patch.

**In binary (view 89, protocol 41).** These game payloads use binary encoding.
`StateDelta.view_frame` and `.log`, `ChoiceRequest.pending`,
`GameStaticMsg.statics`, `PlayerActionMsg.action` and `SeatSettingMsg.setting` are
`postcard`, through `baylee_core::wire` and nothing else. It names no fields, so a
reader goes by position and a field cannot be left out, and the order of a type's
fields and variants is the wire: `wire_shape`, a frame's pinned bytes
(`patch/stream_tests.rs`) and `VIEW_VERSION` guard it. Peers must agree
on the layout for [this game](connecting.md#which-side-checks-the-protocol).
JSON stays what it was, byte for
byte, for everything that is not a frame: tapes, records, tools, and the hashes
kept beside stored research data (`view_hash_fnv1a64`, `pending_sha256`, which are
of JSON). The wire types leave a default field out through `wire::left_out`, which
holds only while no frame is being written.

**The payload goes the same way (protocol 42).** `GameStaticMsg.statics` is the whole
`GameStatic`, on arrival, in a snapshot and when more than the print table moved. A
printing earned goes alone in `GameStaticMsg.more`, a `MorePrints` with `statics` empty:
the entries and how many printings the reader should hold before them. A `StaticSender`
per seat writes it from that seat's finished payload, as a `ViewSender` writes a patch, and
a `StaticReader` adds it: a count that does not match, an entry past the table or over one
it holds changes nothing and the reader asks for a whole view, once, which brings the whole
payload with it. Spectators are sent the whole payload each time, since they are one stream
and it was never what they cost. A replay's moments stay whole (`tell_views_whole`).

**The foreign bytes.** A guest's frames reach an engine unread and a host's reach
every client, so `wire::decode` and `apply` hold both to the same rules:

- No panic. A frame that does not read is an error, and on any refusal the view
  held stands. An action that does not read is dropped.
- No allocation on a claim. A string's length is checked against the bytes left,
  and a list grows as its elements arrive, whatever it says it holds.
  `crates/baylee-view/tests/hostile_frames.rs` and
  `crates/baylee-engine/tests/hostile_actions.rs` hold this to a counting allocator.
- No recursion. `postcard` keeps no count of depth, so what a client sends may not
  nest: `PayWindow` holds `PaymentStep`s, and a payment inside a payment has no way
  to be written. Written as a recursive type, the same 64 KiB frame aborted the
  process on a thread's default stack. `SeatSetting` and every other field of an
  action are flat, the deepest being `Arrange`, two lists down.
- No bytes left over.
- `apply` does work of `n log n` in what the view and the patch already hold.

`tests.rs` and `stream_tests.rs` beside the code prove the rest on damaged and
made-up patches, and `engine-runner/src/tests/hostile.rs` sends the frames through
the engine's own door.

## Commanders (view version 13)

`SeatView` used to carry `commander_casts: Vec<u32>`, and it was two things
at once: built as `GameState::commander_casts` — one running total per
*seat*, which is what Commander's Insight counts — and read by the client as
the per-commander tax, indexed by the card's slot in the command zone. At a
duel where both seats have one commander the two shapes coincide exactly, so
the mistake was invisible: every seat but the first drew seat 0's number, and
a seat with partners could not have drawn the second commander's at all.

It is now `SeatView::commanders`, a `CommanderView` per commander — `object`,
`card`, `name`, and the `casts` that CR 903.8 charges `{2}` apiece for, taken
from `Commander::casts` where the tax actually lives. A client matches it to a
card by `object` and never by position. Beside it, `commander_damage` is the
second life total CR 903.10a defines: `CommanderDamage { source, amount }` for
each commander that has hit this seat, public to the whole table because
twenty-one is a number everyone at it is counting.

`PublicObject::commander` and `HandObject::commander` mark the card itself.
Strictly redundant — the ids are in `SeatView::commanders` — and carried
anyway, because every renderer that draws a card already holds one of these
and would otherwise need the seat list threaded down beside it; the gamehost
test asserts the two never disagree. It is also in `ObjectSummaryKey`, so a
commander never collapses into a stack with an ordinary copy of itself.

Unlike `PublicObject::card` beside it, the marker is **not** gated on what the
seat is entitled to see, and neither is `CommanderView::card`: CR 903.3
designates a commander openly, so every seat learned this identity from the
command zone before the first turn and is told it again in every zone —
including its owner's hand, where declining CR 903.9b leaves it. Gating one of
the two and not the other would have been worse than either answer, because
they are one claim.

Manifest is the case that will break this, and gating the marker would not
have fixed it. A commander manifested off a library is a card nobody
announced, and `CommanderView::object` names its handle: blanking the card
field still leaves it identifiable by cross-reference against the face-down
permanent. That needs the handle hidden too, and nothing sets `FACE_DOWN` yet.

`PlayerView::prints` walks the commander lines, which it has to. That hand is
a zone no other seat's view walks, so without it a seat is told a card
identity whose printing it was never given, and draws a hole where the card
should be.

## What an ability on the stack says it does (view version 17)

`StackItem::Ability` carries a third field, `text: Option<StackText>`, and
what it names is a **sentence of a printing**: `{ face, line, of }` — which
face of the card the ability was printed on, which of that face's sentences
it is, and how many sentences that face has. The client owns the text in the
player's own language, so the host sends a coordinate rather than prose and
nothing on this wire has to be translated.

It is a field beside `ability` rather than more of `AbilityRef`, and that is
the whole design. The handle above is what a **standing answer** is filed
under: it names an ability across games and across printings, and it is a
wire constant for exactly that reason. A sentence index is about one
printing's text — a different printing of the same card can lay its lines out
differently, and a reprint is free to. Putting one inside the other would
make every stored answer depend on which piece of cardboard was in front of
the player when they gave it.

`of` is the guard, and it is why the field is a triple rather than a pair.
An index out of range is caught by anyone; the case that needs catching is a
text one sentence *shorter*, where the index lands in range and points at the
sentence beside the right one — precise text that is confidently wrong, which
is worse than the label it replaced. So the count travels with the index and a
text of a different length is refused whole. The count is of the **English**
text, because that is what the host generated its table from
(`baylee_cards::lines`), and a translation that splits its lines differently
is a translation the client will not index into.

The face is the one that is easy to get wrong, and the trap is that the wrong
answer is right most of the time. An ability on the stack is independent of
its source (CR 113.7a): the source may have transformed, or left the
battlefield entirely, while the ability waits. Reading the source's *current*
face therefore names a sentence the ability never came from — and on a card
whose two faces have the same number of sentences, `of` cannot catch it,
because both counts are English. The host answers from the ability list the
object took with it when it went on the stack (CR 608.2), which
`crates/baylee-gamehost/src/view.rs` recovers the face from by identity.

The field is absent — and the client falls back to the label it drew before —
for an ability whose source is a token, a token copy or an emblem (there is no
printed card to index into, CR 111.1 and CR 114.2), for one a continuous
effect granted whose granting sentence is not known, and for a keyword ability
that is printed as a word rather than as a sentence of its own.

**A triggered ability a continuous effect granted** (Sheltered by Ghosts:
"Enchanted creature … has lifelink and ward {2}") goes on the stack
as a synthetic ability of the permanent that has it,
and its `ability` is that permanent's card at `AbilityRef::SYNTHETIC`, the
handle a standing answer is filed under. Its sentence is printed on the
grantor (CR 113.10), so `rules` names the **grantor's** face and `text` the
grantor's granting sentence where the host knows it
(`baylee_cards::lines::ward_grant_line`: ward, read off the compiled English
Oracle, the one sentence of a face granting ward and no other trigger that
says the word, its own ward line aside); elsewhere `text` is absent. So
`rules.card != ability.card` says "granted" and nothing else does: a copy's
ability names the copied card in both. A grantor the seat may not know (face down) is named by nothing, and
the entry then carries no `ability`, `rules` or `text` at all. A permanent
that prints ward (`Ward {2}`) names its own face and its own keyword line, the
ward trigger told apart from the permanent's other synthetic triggers by what
it is about: the one spell or ability on the stack that targeted it. No field
was added and `PROTOCOL_VERSION` is unchanged: a host from before this sends
`rules` and `text` absent for both, as it did. So does this host for a game
below rules revision 1 (`HouseRules::rules_revision`: training, evaluation,
Tower, the Daily and Weekly packages, every record played before it), because
the trained AI hashes each observation over the whole view and such a game
must be seen byte for byte as when it was recorded.

## The opening payload, and a client that is not the server

`GameStaticMsg{game_id, view_version, statics, more}` is the one message a
networked client cannot do without and could not previously receive. The seat
roster and the print table are built from the `GamePreset`, which a client
never sees — so `LocalHost` built them out of the preset it happened to be
holding, and nothing on the wire carried them. A socket client had a print
table of length zero and every `PrintRef` named no card.

`Session::game_static_envelope` now produces it and it is always the first
thing on a seat's wire: `EngineRunner` sends it on `SeatAttached` (and again on
a reconnect, since that is a new socket), the engine-server's dev harness on
`CreateGame`, `Join` and `Resume`. `LocalHost` takes it off the wire too, through the same
`host_message` decoder the networked host uses — a field only the in-process
path filled in would be missing in exactly the case nobody tests at a desk.

`view_version` is duplicated outside `statics` on purpose: a client that
cannot render this version must be able to say so without first decoding the
structure whose shape is what changed.

Sending it exposed the one hidden-information leak the view design had no
field for. The print table is deduplicated **per card across the whole game**,
so `prints` is the union of every decklist at the table — a seat that received
it could subtract its own deck and read the opponent's. `prints` is therefore
`Vec<Option<PrintEntry>>` now, filled in per seat: `own_prints` seeds a seat
with the printings of its own deck, sideboard, opening hand and starting
battlefield, and `Session::reveal` marks the rest as the seat's views show
them, re-sending `GameStaticMsg` **before** the view that points at the new
entry. A hole rather than a shorter list, because the index is the `PrintRef`
every object in every view carries. That is **`VIEW_VERSION` 6 → 7**.

What stays readable is the table's *length* — how many distinct cards are in
play across every deck, and therefore how many the opponent plays that you do
not. That is a deck-diversity number, not a decklist, and hiding it would mean
padding the table with entries no object points at.

`GameStatic::print()` already returned `Option<&PrintEntry>`, so almost no
client code changed; what did change is that `textures.rs` no longer preloads
the whole table (it was prefetching art for every card in the opponent's deck)
and `cardtext.rs` re-asks the catalog when the table grows.

`Session::describe(game_id, names)` supplies the parts the rules kernel has
never heard of. `Session::snapshot` deliberately reveals nothing: it rebuilds a
state a `pump` already showed that seat, so the printings were earned there.
The gateway's lag resync does re-send the payload around it, because the update
that granted a printing travelled the very broadcast that socket just dropped
messages from.

`NetworkHost` (`crates/baylee-client-table/src/net.rs`) is the second
`DuelHost`. It is handed a `SeatTicket{gateway, game_id, seat, seat_token}`
buys a socket ticket with the seat token (`POST /ws-ticket`, the token in
`Authorization`), then connects to `/games/{id}/ws?ticket=…`; `poll` picks up
the ticket, opens the socket, drains it without blocking, and `submit` sends a
`PlayerActionMsg`. The token is *not* repeated in each frame — the socket is
already bound to one seat of one game, and the seat comes from the ticket's
seat token rather than from anything the client says later.
The seat in the ticket is only a hint: the host believes `GameStatic.your_seat`.

`reconnect()` buys a fresh ticket, re-dials and sends `ResumeGame{last_seq}`. It is deliberately
not automatic: only the application knows whether a player is still sitting
there, and a host that redialled by itself would hammer a gateway that is
down.

`ewebsock` is the transport for the same reason `ehttp` is the HTTP client —
one API that is a background thread natively and the browser's own
`WebSocket` on wasm. The browser's socket handle is neither `Send` nor
`Sync` and a Bevy resource must be both, so on wasm it is wrapped in
`SendWrapper`: a run-time thread check that panics rather than an
`unsafe impl` that would be a claim nobody could enforce.

Where a ticket comes from: `BAYLEE_GAME` + `BAYLEE_SEAT_TOKEN` in the
environment natively; a browser is handed none. Without one the client plays
solo against the house AI, in process, exactly as before. A ticket that is
present but unusable is a hard stop, not a quiet fall back to solo play:
somebody is waiting at that table.

Still not done here: the client has no lobby of its own. Logging in, listing
games and picking a deck are HTTP calls somebody still has to make; the
client only knows what to do once it has the ticket.
