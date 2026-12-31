# Looking through a zone

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The card browser and questions answered inside it. **Normative.** **For** players and interaction developers.

**In short.** Open a pile to look around. A question can use the same window. Putting it aside must keep both the question and your draft.

## While a question waits

You can minimise a question that cannot be closed. This leaves the table
available to inspect. Only an action the pending question permits can go
to the host.

```mermaid
flowchart TD
    accDescr: Open a pile for a look and close it freely. A question can be folded, reopened or answered. Folding the window sends nothing.
    T(Table) -->|Open a pile| L(Look around)
    L -->|Close| T
    T -->|Host asks| Q(Choose cards)
    Q -->|Fold| F(Keep the draft)
    F -->|Reopen| Q
    Q -->|Answer| T
```

**Two kinds of opening.** *Looking* round the piles is free: the game goes on
beside the sheet and every door closes it. *Answering* is a question of the
engine's (`client-core::guard::in_dialog` says which kinds open the dialog,
arm by arm, without a catch-all): no door answers it, declines it or loses
anything of it. `Esc`, `G`, the minimise button, the shelf's door, the
controller's back button and a press beside the sheet all **put it aside**.
Declining is a button of its own, there only where the rules let a player
take nothing; where there was a card to take it asks back once
(`Duel::means_none`), and a changed choice takes the asking back.

**The bar** (`hud::tray::bar`) stands for a question put aside, at one place
over every layer of the table: what is asked, by which card, how many are
chosen, the clock, "back to the choice". A press on it, `Esc`, `G` or the
shelf's door brings the dialog back as it was. Its rim breathes while the
question waits and quicker in the last thirty seconds; with reduced motion, or
with no clock at the table, it stands still. Ten seconds before the clock runs
out the dialog opens by itself, once (`aside::reopen_in_time`): a player who
puts it aside again means it. The order of triggers has its own bar and is
under the same rule.

**One door out.** Everything the client sends goes through `Duel::submit`,
which asks `guard::admits(standing, action)`: the question standing, whose it
is, whether a spell being cast may be taken back, whether a payment window is
open, whether the question is put aside, and whether its answer has left. In a
question only its own answer goes, as the engine's own check
(`Pending::answer_fault`) knows it; in a payment window what pays; and at any
time conceding and the settings. A click, a drag, a key, the controller and
the client's standing orders all end there, so none needs a rule of its own.
`Standing::at_rest` is the same judgement for what only *begins* something
(arming a card, laying a plan, skipping the turn), which would otherwise stand
there until it could be sent.

**One door in.** What a press, a key or a gesture changes about an answer goes
through `Duel::building`, which is shut while the question is aside: nobody
changes a choice they do not see
(`the_input_changes_an_answer_through_one_door`). What is refused is said in
one sentence (`Held::sentence`), and the bar's rim flashes.

**The choice is kept** over a new view, the same question sent again, a lost
link, a resized window and a restart. A question is the same one when its
seat, its kind, its whole contents and the card that asks are
(`Interaction::is_draft_of`, `Duel::install_question`); the view's number is
no part of it, because every chat line brings a new view. An answer the game
refuses comes back as the choice it was (`Duel::take_back_the_answer`). Two
questions one after another never share a choice, however alike they read: an
answer that left takes its draft with it, and so does one the house gave for
this seat, which its log says (`Duel::hear_who_answered` reads the line's
number and how often it repeats).

**Over a restart** a small document beside the settings holds the question,
what was chosen, the words in the search box and whether it was put aside
(`client-core::waiting`, `aside::restart`). It names cards by their number in
the game and nothing else about them, is never sent, belongs to one game, and
goes with the answer. What it holds is put together again by the edits a
player makes, each held to what the question offers, and one that does not
come out the same is dropped.

`input::tests::guard` walks every kind of question that opens the dialog
through every way out and back, everything a player might try meanwhile, a new
view, a lost link and a refusal; `aside::restart::tests` through a restart.

## The zone dialog

One dialog shows every pile at the table: libraries while a card is searched
in them, graveyards, exile, the stack, what is revealed, and the battlefield
or the hand where a question asks for cards there. It has two uses. **Looking**
is a player's own doing: the game goes on beside it and every door closes it.
**Answering** is a question of the engine's, and nothing closes it
(§"While a question waits"). `Browser` (`client-core::browser`) holds what it
shows and decides everything about it; `hud/tray/` draws it, `input::zone_keys`
and `input::clicks` hear it. Its words are `zone-dialog.ftl`'s.

Parchment is a sheet to read from, a dark panel is a place to work in, and
this is a place to work in: warm near-black (`palette::DIALOG` and the inks
beside it), candle for what is chosen or can be done, and never the retired
teal (`the_dialog_says_nothing_in_teal`).

### The frame

Five bands and one slot (`browser::frame`, arithmetic alone): the **head**
(which pile, the question, the card that asks, the clock, the ways out), the
**rail** with every pile at the table, the **row of controls**, the **list**,
and in a question what is **chosen** and the **foot** with the answers. The
slot beside the list holds the statistics or the assistant, never both; under
480 pixels of list it lies over the list instead.

- **The rail** names what no seat owns first, then every seat, the viewer's
  first and the others in turn order, each with the piles that hold a card.
  Its library and its hand are numbers and no piles: nobody may look through
  them (CR 401.2, 402.3). A press shows a pile alone, the box at its end adds
  it to what is shown; nothing ticked means all of them. A tick does not
  outlive its pile. Where every card a question offers lies in one pile, that
  pile is fixed (`Browser::locked`), and another one can be looked into and
  left again (`peek`) without the answer moving.
- **The place** is a rectangle in the band between the window's top and the
  hand. Looking keeps the one rectangle it always had
  (`ClientSettings::zone_browser`). A question stands where its *kind* was
  last put, kept as parts of the band so that it means the same on another
  window (`browser::habit`, `ClientSettings::zone_habits`), with the shape, the order and the edge it was
  docked to. One that was never moved comes to the middle, and where that
  would hide what it is about, against the first of the right, left and lower
  edges that does not (`tray::stand`). What is written in the search box, the
  chips and the ticks go with their question: a filter left from the last
  search would hide cards in the next.
- **The edges.** Dragged against the left, right or lower edge, the dialog
  stands there as a column of 420 or a shelf of 300 pixels, and the table
  beside it stays lit. Over the band it is large.
- **The veil** (`hud::dim_the_table`) darkens the table behind a question whose
  whole answer is in here (`Browser::dims_the_table`), and behind no other: a
  hand the player has to click is not darkened. It is cold where the dialog is
  warm, swallows no click, and its fade lives in the `Veil` resource, because
  the tree under it is built anew with every tick.
- **On a phone** the head is one line, the rail its marks and counts, what is
  chosen and the answers stand in a column at the right thumb (`tray::thumb`),
  and the search box is a lens until it is pressed. Nothing of that moves the
  layout at a desk.

The [opening and closing animation](../../crates/baylee-client-table/src/hud/tray/reveal.rs)
rises 12 px from 96.5% size over 200 ms. Closing takes 160 ms. Putting
the sheet aside shrinks it to 8% as it travels to the zone button.
Answering dismisses it in place. Reduced motion skips the travel. Let
`reveal_tray` retire the panel and its own veil after the last frame
so another sheet can keep its veil.

### The list

`Browser::rows` says which cards are listed and in what order,
`browser::group` lays them out. **Equal cards are one line** with their number;
where a question takes several of them the line has a `−` and a `+`. Another
printing is still the same card; a counter on it or the card that holds it in
exile makes it a line of its own, and the order cards lie in never stacks. **In a question what may be taken stands first**; what may not
stands last, folded where it is long. A long offer is cut under headings by
type or by cost, a look at the piles under the piles themselves. The first
order is one per kind of question (`browser::reading`): a search is read by
type, a graveyard from the card that came last, a price from the oldest.

A line is the card's picture in small, its name with the price beside it, its
type, the first words of its text, its size, and an edge and a wash in its
colours (`tray::looks`: gold for many, silver for none, brown-green for a
land). Quiet marks say what the client was told (`tray::marks`): when a card
came to its pile and from where, what holds it there, and whether it could be
played from there; a card new since the last look says so. The log does not
name what moved a card, so nothing here does. Three shapes share the lines:
detailed, large and tiles (`browser::ViewMode`), and none asks for another
size of picture than the one before it. The picture's own card is never
covered with words but in the corners.

**A handful of cards is shown as cards.** Up to eight (`browser::FEW`) stand as
large as all of them can, the dialog no higher than they need, the keyboard on
the first; where that is smaller than an ordinary tile (several piles on a
phone, the statistics beside them) they are tiles in a list that scrolls. The
shape of a handful is remembered apart from the shape of a list.

**Two piles side by side.** Tick two piles, or look in another while a
question holds its own. Each has a heading and scrolls on its own. The
question stays on the left and can still be answered. The two lists share
the filter and order. The statistics follow the card pressed or reached
with the keys, starting on the left. The columns button joins the lists
again, or returns to the other pile alone while answering. A phone, a
side dock and an order always have one list. Two lone commanders also
share a row in the overview where there is room.

**Comparing cards.** Press the scales and then two cards, or start with
`Ctrl`/`Cmd` + `D` on a card. While the strip asks for cards, pressing one
names it for comparison and changes nothing in the answer. The second
replaces the list with the two pictures and their full text in the
player's language. There the ordinary presses take cards again. The plus
returns to the list for one more, up to four at a desk or two on a phone.
Each cross removes its card. With one left the strip asks again.
`Esc` or the scales end the comparison.

The comparison keeps only object numbers. A new view takes away every
card no longer visible in a pile, even while the dialog is put aside.
Changing the filter or the piles keeps the cards. Closing the dialog or
ending its question lets them go. An order, a short target offer and a
list with fewer than two visible faces have no scales.

**An order** (`Pending::Arrange`) is answered by moving cards, and
`client-core::arrange` is its whole model: every card starts in the first pile
that takes them all, so a player who is content sends at once. A few of them
lie in trays side by side, "top" and "bottom" for a scry, each card with the
number of its turn. A card is carried to its place, or pressed and then its
place, or moved by the arrows once it is taken up. Where the piles are long
they stand one over the other with an end to press.

The grip remembers the card, pack, seat or deck through a redraw. On release
it checks the subject and destination again and gives the usual presses to
`clicks`. Escape, a second finger, a lost window focus or a release outside
a destination leaves the original in place.

- *An order follows its card.* The draft moves with the pointer
  (`Interaction::carry_to`), so the others make room, the numbers change and
  the gap stands where the card will lie, all by the one layout there is. The
  whole way is one step to take back. Over no pile that would take it, it lies
  where it lay.
- *A choice changes when the card is let go of*: into the tray of what is
  chosen, which lights up under it, or out of it. A card that may not be
  chosen, or one too many, does not come along, and the shelf says why; on a
  phone, where the dialog covers the shelf, the column at the thumb does. The
  reason goes with the next card taken or put back (`aside::let_a_reason_go`).
  That tray has no order of its own: some cards put what is chosen on a
  library in the order it was picked, and no question says that it does, so
  the dialog claims nothing about it.
- *Nothing is answered by it.* The click that ends a carry is no click,
  neither in the dialog nor at the table behind it. `Esc`, a second finger, a
  window that is left, the dialog put aside and another question put the card
  back, and the hand has to come up before it presses anything again.
- The card is drawn under the pointer after the layout
  (`draw_the_carried`), so a redraw under it is not seen.

**The chips** (`browser::chips`, over eight cards) are the filter's words one
press away, each with the number of cards it leaves: the kinds the list holds,
a cost that halves it, its colours, what is new or can be cast. A chip writes
its word into the search box and a second press takes it out, so what is
typed, pressed and built is one text (`search.md` §"What the search box
understands").

What a search found before stands first (`triggers.md` §"What a search found
before stands first"). The dialog has no memory of its own beyond that: what
a scry showed is not kept.

### The statistics

`Ctrl`/`Cmd` + `I` or the button at the end of the controls opens them beside
the list (`browser::figures`): kinds, curve, colours, creatures, and what
rules count in a graveyard, each gauge under the name the card's own text
gives the ability in the player's language. Under five cards one sentence is
all there is to say.

**The own library is counted from the player's own list**, less every card the
player has seen elsewhere (`figures::odds`), and never from what the host
holds. It gives the chance of a card of each kind in the next draw and over
the turns ahead. Where the list is not known the block is left out, and where a card
of it may lie elsewhere, face down for one, the cards are called unseen and
not "in the library". Everything in the
statistics is counting what the player may see, so it is there at every table,
ranked included.

### The assistant beside the list

The wand (`Ctrl`/`Cmd` + `J`) opens it. It does two things: it writes a filter
for the player's words (Central's `search`), and it answers a question about
the cards (`zone_help`, `client-core::assistant::zone`). What Central does not
offer is not drawn, and without an account the wand is drawn off and says why.

- **It chooses nothing.** An answer is up to three marks, each with a
  sentence, and a few lines beside them. A mark is a wand and a number on the
  card, never a tick; it moves no card up the list; and nothing takes "the
  marked ones". A filter goes into the search box, with one press back, and
  not over words the player has typed since.
- **What goes along.** To explain: the question, the card that asks, and the
  cards pointed at or chosen. To advise: the cards the list shows, this seat's
  hand and the board too. Cards go as the catalogue's own numbers, seats
  without names; a face-down card, a token and a card the catalogue lacks are
  only counted. A library's order is not told. A list too long for one
  question goes as far as it may, says so, and is narrowed with the search
  box. The small print under the field says all this before anything is sent.
- **Advice is for a game against the house** (`zonehelp::advice`): every other
  seat is the house's, nobody is away, and no rank is at stake. Elsewhere only
  explanations are offered, and the aside says why. The rule is this client's:
  Central cannot see a table.
- **An ask belongs to its question.** It runs while the dialog is put aside,
  and is called off when the question ends or the assistant is shut; a late
  answer lands nowhere. Under twenty seconds on the clock nothing is sent. A
  card Central lacks is left out and the rest asked once more, uncharged.
- **How it travels.** The table's crate knows no account: the dialog and the
  client crate's `zone_assistant` meet in the `ZoneHelp` resource, and the
  account's one job carries the ask. It is held to the same secrets check as
  the log's questions (`log_assistant::transmit`).

### What it is drawn from

**It is drawn anew only when it shows something else** (`tray::sync`,
`TrayRevision`). The gate holds what the dialog is drawn from, the
`BrowserGate` field by field (`the_browsers_gate_is_filled_field_by_field`),
the snapshot, what is ticked, the arrangement, the window; and no hover, because
a list of a hundred rows rebuilt under a moving pointer went out as it was
reached. A gate field may not be a projection that throws state away: a gate
that held the box's `String` instead of its `TextBuffer` never saw the caret
move. What changes in place is written in place, the clock, the text fields and
the assistant's seconds among it.

**A rebuild is not seen.** The rows hand their warmth on
(`tray::carry_the_rows`), the scroll stays, and **a press outlives the drawing
it began on**: a control is what it does and not its entity
(`ui_button::know`, `tray::presses`), or the first press after the dialog
opened, which already takes the keyboard out of the search box, would land on
nothing. A press held down is let go of when another question comes.

**Motion** says where something went: the dialog comes out of the shelf's door
and goes into its bar, a chosen card settles into its tray from its row, and
one that was carried from where it was let go of (`tray::settle`). With reduced
motion all of it is there at once.

**The keyboard is in the search box from the start**
(`input::browser_takes_the_keyboard`), because a term typed into a panel that
did not listen was a row of deeds at the table. The keystroke that opened the
dialog is not the box's. Where the platform has a keyboard of its own the box
waits for a tap. The keys are `docs/keyboard-map/zones.md` §"The zone
dialog".

**One question has one place to answer it.** `Browser::answers_here` is the one
predicate: the dialog draws its foot exactly when it is true, and the shelf
draws no answers exactly then. A graveyard opened by hand while the engine asks
about the battlefield has no foot.

`hud::Z_VEIL` to `Z_WAITING` are the order of the table's layers, in one
place: the veil, the shelf, the dialog, the menu, the preview, and the bar of a
question put aside over all of them. A large preview stands beside the dialog
and never over the question.
