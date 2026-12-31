# Touch, mouse and controller

[Documentation](../README.md) › Client

**What this is.** How the client chooses prompts, moves focus and reads
controller buttons. **For** designers and developers changing an interaction.

**In short.** Track what the player is using separately from what they can
use. A button can mean different things at the table and in a menu. See
[the key map](../keyboard-map.md) and [mobile input](../mobile.md).

## Two values, not one

- **`InputClass`** (`baylee-client-kit` `size.rs`) is what the layout is made
  for: `Pointer` or `Touch`. It says how large a target has to be and whether
  anything may depend on hovering. A change lays every screen out anew.
- **`Hands`** (`hands.rs`) is what is in the player's hand: `Keys`, `Mouse`,
  `Touch` or `Pad(family)`. It chooses what a prompt draws. A change rebuilds
  nothing.

A controller picked up at a desk keeps the desk's layout, and one picked up at
a telephone keeps the telephone's.

### What changes them

`Follow::step` holds the rules without Bevy, `follow_the_input` feeds it.

| What happens | Layout | In hand |
| --- | --- | --- |
| A finished touch | Touch | touch |
| A mouse goes 6 px or clicks | Pointer | mouse |
| A key | stays | keys |
| A controller's button | stays | that controller |
| The controller in hand is unplugged | stays | what was there before |

- Nothing changes while something is pressed, and a text field holds the layout
  until it is left.
- For 700 ms after a touch a mouse is not believed: browsers send one after
  every tap.
- A telephone's layout stays `Touch`. Its keyboard and its back button arrive
  as keys, and a layout for fingers shows no key caps.
- `PinnedInput` holds the layout and leaves the hand alone.
- A key wins over a controller in the same frame: whoever types looks at the
  keys. A stick that moves is no hand, because a worn one moves by itself. It
  says nothing until a button of its controller was pressed once, and it never
  changes what the prompts show. The keys a controller itself sends into the
  shell are counted as its own (`PadSign::Keys`).

## Prompts

`prompt::prompt(commands, kit, keys, pad)` draws one hint with both answers in
it, and `show_prompts` shows the one that fits the hand: the key's cap for keys
and mouse, the button for a controller, nothing for a finger. `key_cap` is the
same with the button chosen by the key (`Enter` send, `Esc` back, `/` search).
Do not write a key's name into a text of its own: a controller cannot follow
there.

The signs are our own (`art/baylee/pad-glyphs`), one letter each in
`BayleeSigns.ttf`; `glyph::pad::button` says which button wears which in which
family.

The table's prompt bar and its keycaps still show keys only.

## A controller

### Where it comes from

`bevy_gilrs` reads controllers on Windows, macOS, Linux and in a browser, and a
reader of our own does on Android. iOS has none yet. Whatever writes Bevy's raw
gamepad events is enough: `read_pads` does not ask where they come from.

**On Android** a button comes as a key and a stick as an axis, both through
winit, whose copy in `vendor/winit` hands the axes on (`vendor/README.md` says
why). `hud/scale/android/pads.rs` hears them and asks Android's `InputDevice`
for the name and the maker's number, and `pad/android.rs` holds what the numbers
mean and can be tested without a phone:

- The cross counts as keys and as axes, a trigger as a key and as either of its
  two axes. Sent twice over, it is one button.
- The right stick is `AXIS_Z` and `AXIS_RZ`, as Android's guide has it. The lower
  button is Android's A: its own tables see to the place for the controllers it
  knows.
- The cross of a controller that sends it as keys looks like a keyboard's
  arrows. Such a key is taken from the keyboard once Android has said that its
  device is a controller.
- An unplugged controller is noticed within two seconds, by asking again.

Tried on a Pixel 6 Pro with an imagined one of Microsoft's (`uinput`,
30.12.2026): it is recognised, shows its maker's letters, goes from the front
door into a game against the house and answers there, and is missed when it is
unplugged. A real one in somebody's hands was not tried yet.

A window behind others hears nothing, and a button that was already down as the
window comes forward counts only once it was let go. Of several controllers only
the one leads that was used last: a button went down on it, or a stick was held
away from the middle for 200 ms, which one noisy sample is not. It is heard and
it chooses the pictures. What the one before held down is over then, the menu
round the stick and the skip included. Plugging one in changes nothing until it
is used.

### Which pictures

`padfamily::recognise` goes by the maker's number, then by words in the name,
and falls back to **neutral**: four dots with one filled. Wrong letters are
worse than none.

| For | Letters | Shapes | Letters, A on the right | Neutral |
| --- | --- | --- | --- | --- |
| Accept | A, lower | cross, lower | A, right | lower |
| Back | B, right | circle, right | B, lower | right |
| Third | X, left | square, left | Y, left | left |
| Send | Y, upper | triangle, upper | X, upper | upper |

Only accept and back change places. `PadChoice` overrides the pictures and the
side; the settings for it are not there yet.

### What a button means

One fixed table, `padmap`, outside the stored keymap. A button never answers by
itself: at the table it becomes an `Action` in `keys::Fired`, in the shell one
of the shell's own keys or a `ShellAction` that passes the resolver's rules
(`shellkeys::allows`). So a sheet, a held question and an empty attack guard
themselves against a button as they do against a key. No system reads a button
directly.

| Control | Shell | Deck builder, on a row | Table |
| --- | --- | --- | --- |
| Left stick, cross | the focus goes that way | the row above or below | the cursor; a number up and down |
| Right stick | a page up or down | the same | a page of the text being read |
| Accept | press what has the focus | add one | play, choose, tick what the cursor is on |
| Back | one step back | the same | cancel |
| Third | search | one fewer | undo |
| Send | the lead action | the card's window | confirm, pass |
| Behind, upper two | the place beside this one, in the open book the bookmark beside, or the focus back and on | the focus back and on | the part of the table before and after this one |
| Behind left, held | – | accept adds to the other zone | accept takes the whole group, send the whole series; with a direction the menu round the stick |
| Behind right | – | a page further | held for 0.6 s the next phase, for 1.5 s the next turn |
| Left stick pressed | the list of keys | search | the hand's drawer |
| Right stick pressed | – | – | the card's picture stays open; with the lower left button behind held, the card as text |
| Small left | friends | friends | the next target of an attack, or the next seat |
| Small right | settings | settings | the game's menu |

- **A direction passes over the choices of a new table**, and Accept takes the one
  with the ring. With the keyboard an arrow takes what it lands on, because `Tab`
  leaves the row; a controller has only directions to go by.
- **Accept never sends.** It is `ActivateCard` and not `Primary`, whose last
  step confirms. Send is a button of its own.
- **Back** is `Escape`, which closes the innermost thing. The deck builder and
  the settings are not left by it, so with nothing open there the button takes
  the page's own way out (`InShell::bare`), with its question about unsaved
  changes. A room is left by its own button only.
- **A new question does not hear send** for 350 ms, or less in a hurry (below):
  the press that comes with it was meant for the one before
  (`Duel::question_number`). Nor does a sheet or a screen that has just come up.
- **The skip counts while its question stands.** Let go of after 0.6 s it is the
  next phase, held to 1.5 s the next turn. Another question ends the hold.
- **What is not seen is not pressed.** After a mouse no ring is drawn, and under
  a sheet that has just opened the focus is still behind it. The first direction
  or Accept then shows the ring, in the sheet if one stands, and does no more.
- A tap that begins and ends between two frames counts.
- The shell's keys are real `KeyboardInput` events (`pad/shell.rs`), because
  some forty sheets and menus read `Esc` themselves. They carry no text.
- **The lead action** is the one live button marked `Lead` in what is on show.
  The kit marks the button whose key is the answer's (`Enter`, `Ctrl+Enter`), and
  a screen marks one that has no key. Its weight says nothing: a chosen chip is
  primary too. It wears the send button's picture (`LeadStop`). With none or
  several, the screen's own shortcut answers: Create, Start, New deck, Save.

## At the table

The table has no order of stops. `pad/reach.rs` finds its controls anew on every
press: whatever is drawn, takes a click and is not covered. A control that
somebody adds is reached without being named anywhere, and a question that a
finger can answer a controller can answer too.

- **The parts** (`Zone`), in the order the upper buttons behind go round: the
  cards, the shelf with the question and its answers, the dialog of the zones,
  sheets and menus and the corners, the stack, the players. A part with nothing
  to press is passed over.
- **Among the cards** the card cursor walks, as it does for the keyboard. In
  every other part a ring stands on a control, a direction goes to the one on
  that side, and Accept presses it. What the table hears is the click of a mouse,
  so what guards an answer from a click guards it from a button. Back closes what
  stands open, or goes back to the cards.
- **Every question has its focus as it comes**, and the button that takes it is
  drawn there. A test goes through all of them. `padmap::asks::begins` says for
  every `Prompt` how a controller answers it. It has no arm for the rest, so a
  new question does not compile until somebody has decided that.
  - A question with buttons: the ring on *Keep*, on *Yes* or on the first row,
    and never on a refusal.
  - An attack, a block and targets: the ring on the first row of the sheet that
    takes something, a target that is not the player's own first. The sheet lies
    over the table, so the cards under it are not what is looked at.
  - Other cards (to discard, to choose, to put below): the card cursor goes to
    the first that the question takes, unless it stands on one.
  - A list that is walked by itself (a pile, a source, a creature type): its
    first row.
- **Accept waits** 350 ms on a control of a new question, like Send. A player who
  taps on need not stop for it: the first press after that is heard.
  - The same holds for a ring that was *put* somewhere, as on a menu that opens,
    for words that *change* under it, and for the cards after the ring was lost
    with its question, so that the tap after *Yes* plays no land. What ticks or
    counts on a control changes no words.
  - A pass that follows the player's own pass waits only 120 ms, unless something
    new is on the stack. In the last three seconds of a clock everything waits
    only 150 ms.
  - The ring, and the sign of the button that sends, is dim for as long as a press
    would not be heard.
  - *Concede* and *Leave the table* ask back, and the ring then goes to a row of
    the menu that ends nothing. The player goes to the row again.
- **Something else in hand** hides the ring. The first press of a button brings it
  back to where it stood and does nothing there: a mouse is easily bumped.
- **A question in a sheet** is entered anew at its first row. Only the game menu,
  the log, the bar of a replay and the button in the corner keep the ring when
  another question comes.
- **What a finger may do is not said to a controller.** The line under a sheet's
  title on tapping and holding a card goes while a controller is in hand.
- **In a dialog that holds the answer** Accept ticks a row, and Send is
  `Action::Primary`, which sends there.
- **An order** (triggers, the top of a library) is made with the same three:
  Accept takes a card up, the directions move it while the ring stays on it, and
  Accept puts it down.
- **A name** (a card's, a creature type's) is written with letters that are drawn
  while a controller is in hand (`pad/letters.rs`): a to z, the space, the digits
  and `-`, `'`, `,`, `.`. The rows narrow with each. The search reads plain
  letters for those with marks and finds a name by any words in it, so any other
  sign is left out and every name of the pool is still found.
- **A number** is counted by all four directions. Where each row has a number of
  its own, a prevented amount between its sources, up and down go to the row and
  right and left count.
- **The menu round the stick** (`padmap::wheel`) stands open while the lower left
  button behind is held: the holds, the two passes, *remember*, chat, log and
  piles. Each has an eighth of the circle, with its picture from the bar, the
  chosen one is filled, and the middle says what it does and which button does
  it. It is drawn after a quarter of a second, and the stick or the cross
  chooses once it has been in the middle since: the same button is tapped for
  whole groups with the stick on its way. Letting go does what is chosen, and the
  middle does nothing. Neither does a controller that is unplugged or a window
  that goes behind another. Until a new question hears an answer only chat, log
  and piles are done.
- **The skip** draws a ring that fills once for the phase and once more for the
  turn, and says which of the two letting go would do.
- **The signs**: whatever names a key names the controller's button instead while
  one is in hand (`pad::sign`): the answers, on a telephone too, the way out of a
  sheet and of a reveal. Most answers have none written on them. Accept's sign
  then stands at the lower corner of the ring (at the upper one a cross means
  "close"), or over the card under the cursor if the
  question takes it, and Send's at the button that it presses
  (`pad/overlay/badge.rs`). The rows of a sheet lose their digits. A telephone's
  sheet does not speak of tapping and holding.
- **The picture of a card** (`pad/glance.rs`) does not follow the focus, which
  always stands somewhere. It comes when the focus was moved and has rested for
  450 ms, on a card or on a row that names one. It stands beside the card, clear
  of an open sheet and of the middle third of the window. It goes at once with
  any deed, with a new question and with any change of the game, else after six
  seconds. The right stick pressed holds it open until it is pressed again, the
  focus moves or anything is done; Back then puts away the picture and nothing
  else. The picture says so under the card. While none is up Back shuts what is
  seen, and the card cursor stays where it is. On a telephone the picture stands
  over the bar of the answers, and held open it has the whole height.

The parts of the table are no `Action`: they are not in the stored keymap, which
an older client must be able to read.

## What the player can choose

Settings › Controls (`client-core/controls.rs`), kept with the device:

| Row | Choices |
| --- | --- |
| Interface | automatic, for a mouse, for fingers. The last two hold the layout (`PinnedInput`) |
| Controller buttons | automatic, A below, shapes, A right, dots |
| Confirm with | automatic, the lower button, the right button |

Automatic follows the controller: one with A on the right confirms on the right.
A file in which nothing was chosen has no `controls` at all.

Under a finger the section has these rows alone: the keys, their search and the
reset that would put them back unseen are left out. The section itself stays,
because it holds the way back from *for fingers*.

The gear of every page wears the button that opens the settings while a
controller is in hand, and the first time a controller opens them they stand on
this section: a controller that says nothing about its maker may confirm on the
wrong side.

## The focus goes to a side

`Tab` follows each screen's written order. A direction goes to the control that
lies there (`shellkit/focus/spatial.rs`): straight ahead first, then the
nearest, the innermost list before what is around it, and what a list hides is
scrolled into view. Only a controller walks by it. An arrow key does what it
always did: it goes along the controls of one name, and everywhere else it is the
screen's, which scrolls the terms by it and moves a slider.

A place that reads the arrows itself says so in `Walked` (`lobby/orders.rs`) or
with `OwnArrows`: the home's table, a pack's cards, the builder's rows, a
slider. A direction is an arrow key there. At the end of its list the step goes
on to what lies past it (`Keeps::Focus`, `Keeps::Cursor`). Where it changes a
value (`Keeps::Value`) no direction leaves that way: another side does, or the
buttons behind. Register such a place when you
write one, or the focus leaves it, or moves twice. `begins` names the control a
first step goes to where `Tab` would begin at "Back".

`lobby/tests/steering.rs` lays out the front door, Play, the sheet of a new
table, the decks, the builder and every section of the settings: for a mouse at
1280 × 720 and 844 × 390, for fingers at 844 × 390, 915 × 412 and 1180 × 820. It
fails where a control cannot be reached or left by directions. The rooms, the
profile's book, the draft, Tower, replays and the operator's page are not in it.

## A finger

What a finger does at the table and in the shell, and what a phone's table
looks like, is in `docs/mobile.md` §"Touch operation in landscape". Three
rules hold for every new control:

- A finger reaches 44 points or more each way, 56 for the answer that sends;
  letters have 11. On a phone the control is drawn smaller than it is reached
  (`docs/mobile/touch.md` §"The table on a phone"): a `UiButton` has that
  reach by itself, a control that answers presses by a component of its own
  asks for it with `#[require(ui_button::Reachable)]`. `Controls::of`
  (`hud/ledge/controls.rs`) and `ShellMetrics` have the sizes in the canvas's
  units, `shellkit::phone` those of a phone's glass.
- What hovering explains, a hold explains (`ui_button::TouchHelp`). A control
  with a hold of its own asks `ui_button::held_long` and never the clock.
- What a press outside puts away under a mouse goes with a tap outside too:
  ask `input::Pressing`, which knows both.

## Testing it

- `POST /pad` of dev-control plays a controller: `{"connect":{"name":"…",
  "vendor":1356,"product":3302}}`, `{"press":"south"}`, `{"down":"…"}`,
  `{"up":"…"}`, `{"stick":"left","x":0,"y":1}`, `{"disconnect":true}`. The
  buttons are named by place (`PadButton::name`). It is heard in a window that
  is not in front. `{"steps":true}` answers what has the focus and where every
  control on show leads.
- `crates/baylee-client-e2e/tests/pad.rs` goes from the front door into a duel
  with a controller alone; `Client::pad_walk` finds the way to a control by
  directions.
- `/state.hands` has the layout, what is in hand, the family and how far the
  skip is held.
- Only a real device shows how a controller reports on each system (which
  position is which button, disguised ones, a browser's name for it), dead
  zones, and how it feels.
