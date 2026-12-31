# Playing and typing in landscape

[Documentation](../README.md) › [Mobile](../mobile.md)

**What this is.** Touch targets, safe areas and text entry. **For** players and mobile developers.

**In short.** Turn the phone sideways. Press a field to type. Lifting a form above the keyboard must keep the active field and its controls in reach.

## Touch operation in landscape

A short tap activates a control. On a labelled control, a stationary hold
of 380 ms reveals its explanation. It stays for five seconds after release
or until the next gesture. Tapping a disabled control with a reason shows
the reason immediately. The shell and table share this gesture and a
finger-sized reading panel. Moving more than nine logical window points,
bringing a second finger down, or cancelling disqualifies a tap even if the
finger returns to the original point. Scrolling and drag/drop still receive
their end events. These distances use window coordinates, before the canvas
is applied.

On the hand, battlefield, stack and choice cards, holding reads the card.
Slide sideways while reading to turn it. A swipe started before the hold
scrolls the hand. A player's plate opens details on tap outside targeting.
Holding the plate or the bottom player chip reads the details even when a
player is a legal target. The overlay has previous, next and close controls.
The short tap on a chip keeps its camera or targeting action.

Whether a finger held is decided by the frames that found it down. A page
that takes half a second to draw hands a short tap over with half a second
between its two ends; at most 100 ms of such a frame count
(`ui_button::let_go`).

### The table on a phone

A window lower than 500 points under a finger is drawn on a canvas 480
units high, so 44 points are about 54 units there. What is drawn and what is
touched are two sizes: a control is drawn about 35 points high, a text field
33, a row of a list 36, and a finger beside it still presses it as long as it
is within the 44 points around its middle and nearer to it than to any other
(56 for the answer that sends; `ui_button/reach.rs`). Letters have 11 points.
All these sizes stand in one file, `baylee-client-kit/src/phone.rs`, and only
a window that is a phone's glass takes them: a desk and a tablet have their
own and are not moved by a change there.

- **The bar** runs from end to end. The turn and its step stand at its left
  end, then what goes back (Cancel, Undo, None, Mulligan), the question in
  the middle, and at the right end the skip and the answer that sends. A
  question longer than its first sentence has a mark that reads the rest.
  Nothing lies over the bar in any state. A question the table itself
  answers (attackers, blockers, targets on the battlefield) keeps its sheet
  folded to one line in the middle of the bar, so that no card it asks for is
  covered; it says what the choice comes to, and a tap opens the sheet
  (`decisionfold`, `hud/ledge/drawer`). A fight that stands is told there
  too, in red where it reaches the player.
- **The stack** folds to its head over the board while only the player's own
  spells are on it, and opens for what another player adds
  (`StackFold::fold_by_itself`). A tap on its arrow does either.
- **The step** is written in words. A tap shows every step of both turns,
  which is also where stops are set (`hud/ledge/steps.rs`). The current step
  is marked, and one line says what the colours mean. The letters on the
  players' plates are left out.
- **Skip**: a tap skips the phase, a hold the turn (`hud/ledge/skip.rs`).
- **The hand peeks**: about 45 points of its cards stand over the window's
  edge and what can be played a little higher. Each carries its name and its
  cost in letters of a readable size (`hud/hand_drawer/title.rs`). A tap or a
  swipe up opens it,
  a swipe down, the arrow beside it or playing a card lets it sink. It is
  open while the engine asks for cards of the hand.
- **Playing a card**: two taps, the second on the armed card, also where the
  hand has sunk between them, or drag it out of the open hand past the bar.
  Lands take two taps as well; *Settings → Gameplay* has the switch for one.
- **The players** stand in a column of small plates down the left edge: life,
  hand, whose turn it is. A tap shows that player's board, a second tap or
  one on oneself brings one's own back, a hold reads the details. When a
  question could mean that player or a card on their board, the first tap
  shows the board and the second chooses the player.
- **One board at a time** from three players on (`boards.rs`,
  `client-core::tableview::boards`). A swipe sideways goes to the next. A
  fight is laid as the duel of the two it is between. A question whose cards
  lie on another board goes there by itself, a line says whose it is, and the
  view comes back when it is answered.
- **Cards** take the room there is: they grow while a board is nearly empty
  and shrink as it fills, two places at a time, so one new card does not
  move the rest (`layout/phone.rs`). Power, toughness and counters have
  letters of 11 points on the smallest card (`phonemarks`), and are turned to
  be read on a board across the table.
- **The doors** stand in a column down the right edge: the menu, the zones,
  and skip while there is something to skip. Log, chat and the rest are in
  the menu, whose door shows a dot when something in it is new. What they
  open stands beside them, so the same door closes it. The two standing
  orders are switches in the menu: a row says whether its order holds, and a
  hold says what it does. The menu opens at its head each time. A tap outside
  closes a menu, the steps and a card's abilities.
- **The order of triggers** stands at the lower edge over the whole bar, its
  answer where the bar's was.
- **Reading**: hold a card. Slide sideways to turn it, upwards for its words
  as text.
- **The guard**: an answer that sends is deaf for 350 ms after a new question
  appears, and until the finger that was down then has left
  (`input/answer_guard.rs`). A tap meant for the last question does not
  answer the next one.

For a reproducible offline check, run the `mobile_touch` end-to-end tests
with a dev-control client. `touch_sizes` photographs every place at two
phones, a tablet and a desktop and measures its controls and letters. They
inject native contacts into Bevy at 844 × 390. The development hook is excluded from release builds.

## Android landscape layout and typing

The Android activity draws behind the camera cutout. System bars hide on
focus and can be recalled by swiping. On focus or resize, the UI thread
measures the cutout after relayout. The larger inset on each axis applies
to both opposing edges for controls and camera framing. Backgrounds and
the main navigation strip still span the display. Modal scrims extend to
the edges too, with matching inner padding to keep the dialog in place.
The landscape minimum canvas fits inside that safe rectangle.

A field activation opens a single transparent Android editor. It holds
the IME connection across field changes. The lobby renders the text and
selection, translating Android UTF-16 offsets to UTF-8. Android window
panning is disabled. The lobby measures the covered height and lifts the
form only as far as the caret needs, keeping the UI scale constant.
Back dismisses the keyboard without submitting. With no keyboard up it means
what Escape means on a desktop: the topmost sheet, menu or prompt closes
(`standalone::back_is_escape`). The lobby and the deck builder hear it though
the system does their typing (`keyboard::go_back`), and a caret left in a search
does not hold its page. A desktop's Escape leaves neither the builder nor the
settings; Back does, as a controller's button does (`pad::WentBack`). A real
keyboard types on after Back, its arrows, Home and End too, and a field that a
cross or an Escape emptied is emptied in the editor (`Hold::follow`). Life and
mulligans use
numeric input and the clock requests time input. Android 11 and later use
IME insets. Earlier versions have a best-effort system inset fallback.

## A phone's keyboard in a field that reads keys

The report form, the chat's boxes, the question to the log's assistant, the name
a question asks for and the rows of the filter builder read keys on every
platform and say each frame that they have the caret and what they hold
(`SoftKeyboard::serve`, [two ways into a field](../client/phone.md#two-ways-into-a-field)).
`softkeys/relay.rs` lets the system's editor type for them. It knows nothing of
either system and is tested without one; `android.rs` and `ios.rs` do what it
orders and tell it how the editor stands.

- **It comes for a tap on a field**, or for Enter leading on from one, as in a
  browser. A caret that came by itself (a chat that opens) raises nothing. An
  app also brings it for a box that a tap opened to be written in, a chat's
  search or its question for a name (`Place::opens_to_write`), where a browser
  needs a second tap.
- **What the editor took becomes keys** (`strokes.rs`), so limits, suggestions
  and Enter are the field's own.
- **Enter is a line break.** Neither system tells of the key, so the editor for
  these fields has several lines (`TYPE_TEXT_FLAG_MULTI_LINE`, a `UITextView`)
  and its keyboard a Return key. A break among at most three new letters is
  that key; among more it came with a paste, which never sends a message.
- **What the field made of the text is written back** after two frames of
  silence, and only while the editor still holds what it was last seen with. A
  letter typed meanwhile is thus never overwritten; it goes to the game first.
- **Keys that reach the game directly** (a real keyboard's, a soft one's digits
  and deletes on Android) are read by the field itself and arrive in the
  editor by being written back. Only for the lobby's fields does
  `forward_keypad` pass them on. Android names such a key by the sign it makes,
  so a real Enter is a line break too, and the chat reads it as Enter
  (`social/keys.rs`).
- **Back puts the keyboard away and leaves the caret**, and so does a tap beside
  everything. The next tap on the field brings it again. Without a keyboard
  Back is Escape, as anywhere. A tap is judged by what was drawn when the finger
  lifted, before its press is answered: "Send" keeps the keyboard, though it
  goes dead with the words it sends.
- **A question to an assistant puts it away** (`SoftKeyboard::uncover`), so that
  the answer can be read. The chat, where one writes on, keeps it.
- **A finger that rests on a field for half a second pastes**, in the lobby's
  fields too. The system may say that the clipboard was read.
- **Everything over the table goes up** by what the tapped field lacks above the
  keyboard (`raise.rs`), and nothing moves while a finger is on the screen. The
  chat's question for a name was opened by a menu or a button and not tapped, so
  the game says where it stands. The lobby's own form goes by itself
  (`lift_form`), and the chat's window stands on the keyboard
  (`SoftKeyboard::covers_the_chat`), without its head while a message is
  written. A search puts the box to write in away as well, so that what it
  found is seen. When a press beside the field takes the caret from
  it, the keyboard waits for the finger to lift.
