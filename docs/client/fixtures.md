# Reproducing a position

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Harness input, deal settings and the virtual clock. **Normative.** **For** test authors.

**In short.** Set up the cards before dealing. A click spans several frames. Slow the clock to inspect a transition shorter than the first step after a pause.

Seven things about it are load-bearing.

**It is a compile-time feature, not a runtime switch.** A remote-control socket
inside a game binary is a cheat vector, and the only guarantee worth having is
that the code is absent from the shipped build. `BAYLEE_DEV_CONTROL` being
unset is the second lock and loopback the third, never the first.

**Keys are written into `ButtonInput<KeyCode>`, not synthesised as OS events.**
That is both simpler and *more* faithful: `keys.rs` reads exactly that
resource, so an injected press travels through the account's `Keymap` like any
other — and focus stops mattering, which is the whole point. What does not
stop mattering is the **card cursor**: `KeyA`/`KeyD`/`KeyW`/`KeyS` are
`Action::CursorLeft/Right/Up/Down` and are the only thing that sets `hovered`
without a pointer. A harness that never presses one leaves `hovered` at
`None`, where `Enter` ("the card under the cursor, else pass") rightly does
nothing and `Space` has nothing to confirm — which is indistinguishable from
a dead screen, and at a cleanup `DiscardChoice` is indistinguishable from a
hung game.

**A click is five frames, and this is where the first version was wrong.**
Bevy's picking backend does not read `ButtonInput` at all: it reads
`WindowEvent` messages, keeps the last cursor location in a `Local`, and only
turns a press into a `Pointer<Click>` once a press and a release have landed on
the same hovered entity. Setting `Window::cursor_position` and pressing the
resource in one frame therefore answered `{"ok":true}` while nothing whatsoever
was clicked — the screenshot after the click was byte-identical to the one
before it. `/pointer` writes a `CursorMoved` on the frame it arrives, the press
and the release on frames of their own, mirrored into `WindowEvent` exactly as
`bevy_winit` does.

Two of the five came later, and each is a fault this harness had been
reporting as silence. **The move is written twice**, a whole frame apart,
because a single one is sometimes simply lost: measured with a click helper as
a pointer put on Palace Jailer and `hovered` read fifteen times running as
`None`, where sending the *same* move again named the object on the first
read. Repeated reading never repaired it and repeated sending always did,
which is the shape of an event that did not arrive rather than a state that
had not settled — so the harness sends it twice and stops guessing. **And the
answer waits one frame past the release**, which is written on the frame
*before* anything reads it: a caller that clicked Sheoldred's Edict and then
asked `/state` was shown `armed: None`, with the arming standing there a
moment later and no second click sent. A harness that answers before its deed
has been read has every measurement off by one.
`a_click_is_the_move_twice_then_a_press_a_release_and_a_frame_to_read_it` is
the sequence as a test.

A bare move rides the same machine — sent twice, answered on the third frame —
because the lost move was a bare one, and a `/pointer` whose answer does not
mean *the pointer is there* is the one call a caller cannot build on.

## Holding and scrolling

**A press can also be held, and that is a different tool.** `{"hold":true}`
presses and stops there; `{"release":true}` is the call that lets go, and the
answer says which of the three it did (`"clicked"`, `"held"`, `"released"`) so
a script cannot mistake one for another. Each of those two implies the press
it is a stage of, which this paragraph claimed before it was true: a body that
said only `hold` fell through to the bare-move return and answered
`{"ok":true,"clicked":false}`, a `200` that reads like a press that happened
— on the one route whose purpose is photographing what lives *between* a
press and a release. `devctl::button_deed` is where that is decided now, and
`a_held_press_does_not_have_to_say_press_as_well` holds it along with the two
halves that make it safe: a bare move stays a bare move, and `release` still
wins over `press`. It is the pointer's half of the pair
`/key` has always had, and it exists because press and release in one call
cannot photograph anything that lives *between* them: a drag, which this
document used to record as unprovable through the harness, and a card giving
way under the finger. That second one is what it was built for — a held press
on a hand card measured its top edge six physical pixels lower and its face
dimmer, and the screenshot after the release was byte-identical to the one
before the press.

**A wheel is written twice, for the same reason a click is.** `/scroll` sends a
`MouseWheel` *and* the `WindowEvent::MouseWheel` beside it, because it is
picking that turns a wheel into the `Pointer<Scroll>` a list listens for, and
picking reads the window event. Written only as the plain message, the wheel
reached everything except the lists. It lands wherever `/pointer` last put the
cursor, the way a real wheel picks the list under it — and without it the
harness cannot reach a control below the fold, which is how a lobby pager stays
untested.

Touch input also goes to both readers. In a native `dev-control` build,
`POST /touch {"id":1,"phase":"start","x":100,"y":200}` puts one finger
down in logical window pixels. Send `move`, `end` or `cancel` with that
same ID and absolute coordinates. Up to ten IDs may be down together.
Duplicate starts and unknown contacts fail. Cancellation can use the last
position even after a resize moves it outside the window.

The harness delivers one sample per frame in `First` before picking,
as both `TouchInput` and `WindowEvent::TouchInput`. Bevy creates and moves
the corresponding `PointerId::Touch` itself. Delivering a release in
`PreUpdate` would let `Last` retire the pointer before picking could
process the release. A successful response leaves in `Last` after the
input frame. This tests the client from the window event onward. The
operating system's gesture recognition still needs a device test.

`POST /pad` plays a controller the same way, as raw gamepad events
(`docs/client/input.md` §"Testing it").

**Coordinates are logical pixels, screenshots are physical.** `/health` reports
`width`, `height` and `scale` so the ratio between the two is read rather than
guessed; on a Retina display a guess is wrong by a factor of two.

**The position is dealt, not played into.** `BAYLEE_DEV_SEAT_BOARD`,
`BAYLEE_DEV_SEAT_HAND` and `BAYLEE_DEV_SEAT_COMMANDER` are semicolon-separated
lists of card names, each optionally prefixed `<seat>:`, that fill a seat's
`starting_battlefield`, its opening hand and its command zone before turn one
— a semicolon because a comma is part of a card's name far too often. A
singleton in a ninety-card deck is not something a game reaches on request,
and ten turns of the offline duel put four lands and no creature on the table,
so anything about how a card is drawn or clicked would otherwise be
unprovable. The board and command variables append; the hand variable
**replaces** the deal, because a `starting_hand` is the whole hand.

The third one names a card no amount of playing can reach: a seat either
started with a commander or it did not. What it does **not** claim is that a
commander was unphotographable before — a deck names its own, and the
acceptance file's Allytifact sits down with General Tazri in the command zone
whether or not the variable is set. What it buys is *which* commander: the
measurement that wanted one wanted it castable on turn one out of a dealt
board and cheap enough to copy, and Tazri costs six.

All three are behind the `dev-control` feature — a shipped binary that seats
cards from the environment is a cheat — and all three are loud on a name they
cannot find, because a typo that quietly dealt nothing turns "this does not
happen" into a conclusion about the code. `host::deal_the_dev_board` is the
reader and `decks::deal_named` does the dealing, which is what keeps a board
dealt here from being a different board than the gateway's `dev-table` deals.

A dealt card wears the printing its seat's own deck pins
(`host::wear_the_decks_printings`; the registry's only where the deck names
none), so a board never draws a card unlike the same card in its deck. With
`BAYLEE_DEV_DECKS`, which lists the showcase decks offline in place of the
built-in ones (`lobby::offline::showcase`), a room's own starting board is
held to the decks too, and a card its seat's deck does not hold stops the
client: a picture we publish is dealt from those decks because their
printings are known to be no Universes Beyond card
(`docs/dev/media.md` §"Pictures for publication").

## Setting up a recording

**What a filmed scene stages beyond the deal** lives in this client alone.
`/seed {"past":{…}}` (`staged::Past`) lays a past over each view and roster as
it arrives: turns gone by, cards of the deal that lie in their owner's
graveyard, and the chairs' names, drawn as people's. The engine still has a
buried card in play, so only one that does nothing while it is shown belongs
there, and no creature of the own seat, which the attack would ask about.
`/shell {"filming":"true"}` hides the controls that are only tools
(`devctl/filming.rs`), gives a name plate the step panel's room on its board's
edge, and lets nothing of ours lie on a print: a hit is drawn between the
cards, and a keyword strip without room beside its card is left out
(`staged::filmed`). `/advent` takes `example_gallery` and `example_table` for
the designs of `BAYLEE_DEV_LOOKS`, and `gifts` for two personal gifts the lobby
then presents as after a sign-in. `/images {"pictures":true}` lists every
card picture the client holds and how many it still waits for;
`{"start_over":true}` first drops those no screen shows any more.

**The clock is a lever, because almost nothing worth photographing here waits.**
A card's exit lives 0.55 s, a sheen sweep less, and one `/screenshot` round trip
is a frame plus a file write — so the harness could prove an animation had
*finished* and never that it had happened. `/timescale` sets
`Time<Virtual>`'s relative speed, `/pause` stops and starts it, and `/step`
lets it go for a fixed number of frames and answers once they have run. Three
things make that the right lever rather than a knob per system. The whole
picture reads through the virtual clock — `table::glide`, `table::retire`, the
sheen clock and every shader's `globals.time` all take `Res<Time>`, which bevy
sets from it each frame — so a tenth speed slows the parts of one movement
together instead of pulling them apart. `pump` counts frames rather than
seconds, so the harness keeps answering while the picture is stopped. And a
step is counted in **frames**, because the request after a step is always a
screenshot and a screenshot is a frame; asking for a tenth of a second would
leave the caller to work out how many frames that was and get a different
answer on a different machine. Zero is refused by `/timescale` rather than
taken as a pause: a caller who could stop the clock two ways would have to
remember which one to undo. `/health` reports `speed` and `paused` for the same
reason it reports the scale factor — a harness that reconnected would otherwise
have no way to ask what it had left running.

**And `/step` cannot photograph anything shorter than a quarter second**, which
is the one trap in that lever and looks exactly like an animation that does not
exist. `Time<Virtual>` clamps its own delta at `max_delta`, 0.25 s by default,
and the first frame after a pause is handed that clamp rather than the
sixteen milliseconds a running frame would carry. So a `/pause` followed by
`/step {"frames":3}` advances the picture by a quarter of a second at the first
of the three — and the zone sheet's flight into the tray, which lives 0.16 s,
was over before the second.

`/timescale` is the route for anything under that, and it is not a worse one:
at a twentieth speed the same 0.16 s flight is 3.2 s of wall time, which is
four unhurried `/screenshot` round trips with the picture still moving between
them. Reserve `/step` for what it is good at — a counted number of frames
through something that lasts, and the frame-exact before-and-after of an edit
to a shader. A caller who reaches for `/pause` first and finds nothing moving
should suspect this before concluding the code does nothing.
