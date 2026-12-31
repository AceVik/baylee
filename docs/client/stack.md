# What resolves next

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The stack panel and its preview. **Normative.** **For** players and table developers.

**In short.** Read the top row first. The sentence can scroll while the targets stay visible. On desktop drag the heading to move the panel or double-click it to put it back.

### The stack panel draws it

`hud::spawn_stack_panel` is where that stops being theory. Each entry is a
card, not a line of text: the spell's own picture, or — for an ability, which
has no card at all — the picture of the permanent it came from, borrowed
through `StackKind::Ability { source, text }`, at the face `text` names.

**The entries are not peers.** The next thing to resolve is a *full* row — a
72-pixel card, the name at 16 px over up to two lines, what kind of thing it
is and whose (`Ability · Llanowar Elves — *You*`, the seat in the slant
because it is the one word that names a person), then an arrow and a picture
of everything it points at. Everything under it is a *compact* row at about
two thirds of that: a 46-pixel card, one line of name cut to fit rather than
wrapped, smaller thumbnails, no arrow and no subtitle. The size ramp **is**
the depth cue, which is why there is no numeral beside the rows — position
already carries the order and the badge already carries the count.

**On a desktop the player moves it** (*"Gib dem
Stack die Möglichkeit, frei verschoben zu werden"*). The panel's head — the
title, the count and whose answer is awaited — is its grip
(`stack::StackGrip`; the fold button on it stays a button): pressed and
dragged, the panel follows the hand anywhere over the table, held whole
there at the height it is drawn (`stack::place::placed`): edge to edge
across, and from under the corner buttons, where its column starts, down to
its column's foot over the hand zone, whose bar and hand would be drawn
over it, and over the players' strip where it stands beside it. The release keeps the place on this device (`ClientSettings::stack_panel_at`,
beside the zone dialog's and the chat window's places). A window made
smaller moves the panel inside at every read and never writes that clamp
back. A double click on the head puts it back in its column. Like the
zone dialog's sheet it is not a `PointerDrag`: the overlay is rebuilt on
every hover, so `stack::stack_drag` keeps the grip's offset from a press and
reads the cursor every frame, and the drag writes only the stored place,
which `stack::room_for` turns into the panel's room for both the rebuild and
`fold_the_stack`. A press that starts on the head and ends on an entry or
the table is no click on either. In return the seats' plates no longer step
aside for it ([seat plates](players.md#two-lines-and-a-plate-at-the-mats-end)). The game log, the
zone dialog and the Tower drawer keep left of the panel's column while
a stack is open and the panel stands in it (`stack::stack_clearance`); put
elsewhere, it leaves the column empty and they keep their own edges. A
phone's panel is not moved: it stands where `panel_room` puts it.

On a desktop the panel is capped at 76% of the window height (`stack::panel_room`). Its body scrolls through
all entries using a bounded rendering window and height-preserving spacers:
queued rows are a fixed 82 px, and the next entry is as tall as what it
draws, at least 164 px, measured from the body (`StackBody::full_height`).
Scroll position survives hover, selection and language changes.

**On a phone the panel is shaped for the height it has**. `stack::panel_room` decides where it stands: on a phone
(`TableFrame::Phone`) at the window's top, left of the hand drawer's tab and
of the corner's buttons (`right` = `EDGE` + the tab's width + 8), down to the
bar where the drawer has it this frame (`fold_the_stack` follows
`Duel::hand_shown`), ending beside the players' strip on the bar (measured off
its laid-out node) — or, where that would leave it narrower than 240 px,
stopping above the strip instead. The top row takes a queued row's card, its
name cut to one line with the arrow and the targets' thumbnails on that line,
and the sentence's two-line box under them; no subtitle, since the head says
whose answer is awaited (`STACK_PHONE_FULL_HEIGHT`, about 86 px). The run button and
the hints are left off (the bar already offers "resolve the stack", with the
marked stop), and the standing answers stand under the list, shown only while
they fit whole beside a top row (`StackControls`), never cut in half. So at
640 × 360 with the drawer open the top entry is whole: name, targets, the
sentence and its bar (`phone_stack_tests`).
Since 0.6.0 it folds by itself to its head, which then has the top spell's
name, while everything on the stack is the reader's own, and opens for what
another player adds (`StackFold::fold_by_itself`): it lies over the one board
a phone shows. What the player does with the arrow stands until the top
changes.

## Reading a long entry

**The next entry's sentence scrolls; its targets never do** (*"Sometimes the effects on the stack are quite long and you
can't see the target"*). The row reads name, subtitle, the arrow and the
targets, and then the printed sentence in a box (`stack::StackTextBox`)
four of its lines tall — two below a phone's height
(`shellkit::size::PHONE_HEIGHT`) — with the whole sentence inside it. It was
a 164-px row with the sentence *cut* at four lines by a character budget,
and a two-line name over those four lines filled the row before the
targets were reached. What runs over the box scrolls under Bevy's own
scrollbar (`ledge::log::scrollbar_parts`, the panel's colours, the thumb
sized to the text and draggable), which stands only while the sentence runs
over; it is hidden, never taken out of the layout, so the text does not
reflow when it comes. The box is not pickable — it would take the row's
hover, which lights the row, previews it and answers a click on the
sentence — so a wheel over the row scrolls the box while it runs over
(`scroll::scrolls`, ahead of the hovered card's preview) and the list
otherwise; at the box's end the wheel is swallowed, as a list's is. The bar
is in the row, so a press or a drag on it is never a press on the spell
(`pointer` skips a `Scrollbar`'s lineage), and moving onto it is not
leaving the row (`pointer_hover` holds a hover while anything under the
pointer still stands for its card). With the pointer or the card cursor on
the entry, `↑`/`↓` (the stepper's keys, when no number is being chosen)
scroll a line and `PgUp`/`PgDn` (`Action::TextPageUp`/`TextPageDown`) a box
less a line. The offset and whether the sentence runs over live in
`stack::StackTextScroll`, keyed on the object, because the overlay is
rebuilt on every hover change; `stack::stack_text` stands a rebuilt box and
bar back from it and writes nothing at rest.

Selecting an entry marks a stopping point. “Resolve to selection” passes
priority until that entry reaches the top, then stops **before** it resolves.
The engine pauses standing yields at this boundary and the client also suspends
its phase autopilot until a manual action. Legal target selection takes precedence
over marking a stop. Removing the marked object also cancels the hold.

**A mark already on top has been reached**. A
player clicked their own fetchland's ability, the top entry, to read it and
then pressed the run button: the bar sent "until this is on top" for the
object that already was, `Engine::expire_holds` dropped that hold before it
began, nothing passed, and the seat was asked again — which looks like a
pass the game ignored. `Duel::stack_mark_ahead` is the mark only while
something still stands above it; on top, the button reads "resolve the stack"
again and `hold_action` sends `UntilStackEmpty`. The autopilot still stops at
a reached mark (`at_marked_stack_top`), so the stop is kept and only the
press resolves (`stack_tests`).

For the selected ability (or the top ability without a selection), "Always pass"
and Ask / Always yes / Always no edit what is remembered for it (`triggers.md` §"What the client
remembers"), across copies of that card; an ability that asks for a target says
"No target" and, once one was remembered, "Same target". Every button in the panel is one
line of words beside its mark on a 26-px button (they
stood 47 px tall with each label broken at its longest word); a set of
choices stands side by side only where all of its labels fit the panel
(`stack::controls::in_a_row`, from `hud::text_width`), else one under
another across the panel — French and Spanish "Always ask" — and "Stop
before {card}" cuts the name to fit
(`every_label_stands_on_one_line_in_every_language`, all eleven languages). Only optional, automatable yes/no prompts and the one
target of a trigger are remembered; payments and other choices remain manual.
A pass is applied to the
engine as a seat action, which moves no journal entry, and is included in
deterministic snapshots. The engine keeps a seat's automation for the whole
game, so the client sends each pass once a game: the view its card first
shows up in (`PlayerView::cards`), or when the settings change it. An order
for a card the table has not shown is not sent at all, so the host learns
nothing about the account's other decks. Explicit stops and
cancellation take precedence over standing yields.

Under the title sits one more line
the prompt slip cannot carry: whose answer the table is waiting for, from
`PlayerView::awaiting`, and nothing at all once the game is over. It read
`PlayerView::priority` until `VIEW_VERSION` 23, which answered a narrower
question than the line asks — a seat picking blockers or discarding to hand
size holds no priority, so the line went blank on exactly the questions
between two of an opponent's spells that it exists for.

## Width and symbols

**The panel is 352 px wide because 296 was not wide enough for the names.**
The name column of a queued row is the panel less the padding either side, the
row's own padding, the rail, the card and the gap, which came to 187 px —
measured against the advance widths of Inter, which the client shipped then,
58 of the 1475 faces in the pool (3.9%) did not fit that at the size they are
drawn, and a further two dozen were cut short by `fit`'s estimator although
they would have. (In the Faustina that replaced it only 3 of the 1475 overrun
that column, so the widening is not what the serif needed; it is what the
estimator needed, and that half of the argument is untouched.) The estimator is the part worth knowing about: it budgets characters at
a flat `0.52 × size`, and a real name runs anywhere between 0.41 and 0.70, so
it was wrong in **both** directions at once. Widening is what makes it safe
rather than merely luckier. At 352 the queued column is 267 px at 14 px, the
budget is 36 characters, and over all 1475 faces nothing clips and nothing is
cut that would have fitted — the longest, `Okina, Temple to the
Grandfathers`, is 245 px. The full row does not call the estimator at all: its
name *wraps*, capped at two lines by a `max_height` over a clipped node, which
is a bound rather than a claim about the pool — a printing this client has
never seen gets two lines and a clean edge instead of a third line that pushes
the queue out of the panel. If a name column is ever narrowed again, `fit` is
the thing to replace with a real measurement rather than to re-tune.

**The sentence *quotes* the card, so its mana symbols are marks and not
discs.** `{T}: Add {G}.` had been drawn with its braces, which is the one
place in this client a symbol was spelled out in letters, and the obvious fix
— `manaui::spawn_rich`, which every other surface uses — is the wrong one
here. That builds a wrapping flex row of words and discs; the name and the
subtitle directly above it are a real `Text` flow, so a third surface set by a
second typesetter would sit in the reader's eye every time the panel is open,
with looser word gaps, no kerning across a word boundary and a hand-rolled
ellipsis that no longer knows what four lines are. `manapip::inline` is the
other reader over the same brace scan: a symbol with one glyph becomes a bare
`Inline::Mark`, set as a `TextSpan` in the `mana` font at `STACK_MARK` of the
prose's size and in the **prose's own ink**, so the sentence stays one flow.
A hybrid has no glyph — it is one disc with two halves — and is quoted as the
two marks with a slash, the way the oracle text writes it.

The rule behind that is worth keeping, because it decides the next case too:
**showing a card is not quoting one.** The hover preview and the deckbuilder
*show* the card, and a printed disc belongs there — colour identity is
information a player reads off it. The stack sentence is a caption that quotes
the card's text, at twelve points in the row's muted ink, where the disc is
about ten pixels across and the mark inside it — the only part carrying "tap"
— is exactly what a disc that small takes the contrast from. Colouring the
bare mark instead would put the most saturated ink on the row in a register
that is otherwise muted, and a warm red glyph would land close enough to the
candle accent to be read as a claim about what the engine is offering — one
hue, one claim, which is the rule every other border and light in this client
already answers to. So the shape is the claim here and the grey stays. The
preview is not changed to match, and that is the point rather than an omission
— the two are almost never on screen together, and consistency *within* the
panel is the one a reader experiences.

Splitting comes before budgeting, which is the one thing easy to get backwards:
`{T}` is three characters of source and one mark on screen, so the old
`cut(block.text(), room)` charged a symbol three times over and dropped text
the row had the space for.

## Arrival and resolution

**A row arrives rather than appearing**: it lifts 14 pixels into place, grows
from 0.96, and its ink, its fills and its accent rail come up from nothing
over about a fifth of a second (`ARRIVE_RATE`, the same `1 - e^(-rate·dt)`
everything else in this client eases with). Three things about that are
load-bearing.

The progress cannot live in the row. The HUD is retained and rebuilt whenever
`HudRevision` changes, and *hover* is part of that gate, so a pointer twitch
mid-arrival despawns the row and spawns it again; progress kept in the entity
would restart on every one of those. It lives in the `StackMotion` resource,
keyed by `(ObjectId, is the row full)` — the shape is part of the key so that
a **promotion**, which is what a resolution looks like from the panel's side,
eases into the full row instead of cutting to it. Departure is not animated at
all, and deliberately: the object that resolved is gone from the view, and
drawing a ghost of it would be drawing something the view no longer carries.

**A promotion runs the arrival backwards, and that is the resolution
animation.** It was being drawn as an arrival — lifting into the slot from
above, which is the movement of a spell *landing* on the stack and the
opposite of what happened. A promoted row now starts `PROMOTE_LIFT` below its
place and at `PROMOTE_SCALE`, so it comes up out of the slot it was queued in
and grows, and its rail lands at `INK` and cools to `ACCENT` on the slower
`SETTLE_RATE` — still settling after the row has stopped moving, so the accent
mark is seen travelling one slot down the queue. That is "a spell resolved"
told as the movement it is, with no ghost of the object that left.
`a_promoted_row_comes_up_from_the_slot_it_was_in` asserts the *sign* of the
lift, which is the one thing that tells the two apart: the alpha ramp is
identical for both, and it carries its own counter-test — a spell that is
merely cast still drops in from above.

What is **not** there is a stagger when several rows land in one frame, and the
reason is not that the depth is out of reach: `spawn_stack_panel` walks the
stack in depth order and could bake a delay into the row on the way past, and
because the progress lives in `StackMotion` rather than in the row, re-baking
that delay onto a row already at rest would change nothing. It is the **fade**
that makes it expensive. A delay has to reach every node the arrival touches,
and `Arriving` is built at nineteen places in `hud/stack.rs` — or `StackMotion`
holds seconds instead of progress and every one of those nodes remaps it. The
panel's own fade and slide already cover a panel going from empty to populated,
so this is "not worth it today" and not "impossible".

The *other* direction of that key change is carried across instead of eased,
which is the case the panel is most often in. A spell landing on a stack that
already had one demotes yesterday's top to a queued row — a new key for an
object that has been there all along — and seeded like an arrival it would
fade in beside the newcomer, so the player would watch two spells land when
one did. `ease_the_stack_in` therefore seeds a new `Entry(id, false)` at
rest whenever `Entry(id, true)` was being tracked in the frame before;
`a_row_that_steps_down_does_not_announce_itself` holds it, and
`a_row_that_is_promoted_still_arrives` holds the asymmetry.

The card picture is faded by a **veil**, not by an alpha. The art is a
`MaterialNode` on a material shared with every card that looks the same
(`a_look_is_shared_by_exactly_what_looks_the_same`), so an alpha written there
would fade the player's hand along with it; an absolutely-positioned child the
colour of the empty slot fades exactly this one card and costs one node.

And every faded node says *which* colour it fades. `Node` requires a
`BackgroundColor` and a `BorderColor`, so a line of text carries a transparent
background whether it draws one or not — a system that wrote whichever colour
it found multiplied that transparent black's alpha back up and gave every
label in the panel an opaque plate. The first live shot of the panel was eight
of them where the words should be, while every arithmetic test passed;
`fading_a_label_does_not_give_it_a_plate` is the test that would have caught
it.

## Choosing an entry

**A row is a card, so it answers a click like one.** This is the one place the
panel was unfinished rather than merely plain: a duel stopped dead on a
`ChooseTargets { options: [200], min: 1 }` whose only option was a spell on
the stack, and there was no way on either device to say it. The pointer found
nothing — every node in the panel carried `Pickable::IGNORE` except the
66-pixel picture inside the row — and the keyboard found nothing either,
because `cursor_grid` was built out of the *board* and the stack is not on the
board. The model had always allowed it: `Interaction::toggle` takes "a
permanent, a card in a zone, or a spell on the stack". Both halves are wired
now. The **row** carries `HandCardVisual`, so a click on the picture, the
name or the printed sentence goes through `activate_card` and lands on
`toggle_group`, which for anything but a merged table card is `toggle` —
nothing earlier in that chain is ever true of an object on the stack — and the picture inside it is `Pickable::IGNORE`, because a pickable
child would take the row's hover for itself and the row would never light.
`cursor_grid` gains the stack as its last row, which is the topmost, because
the panel is drawn highest. `a_click_on_a_stack_row_answers_the_question_it_was_asked`
goes through the real `pointer` system and the real message rather than
calling `toggle` by hand, and `the_card_cursor_reaches_a_spell_on_the_stack`
is the keyboard's half.

What a row then says about itself is the hand bar's grammar, unchanged. A
spell the pending question would accept wears the same `ACCENT` halo a card in
hand wears, at the same three weights — 0.70 offered, 0.85 offered and
hovered, 1.0 chosen — out of the same `hand::halo`, because "the rules accept
this as an answer" is one claim and a player must not have to learn it twice.
It goes on the **picture** and not on the row, which keeps the row's own teal
honest: the rail marks a *slot* and is a bar, the halo marks an *object* and
is a glow around a card, so a counterspell aimed at the top of the stack reads
as "this card, in this slot" rather than as a louder slot. Hover is the row's
own ground one step lighter — `PANEL_HOT` for the full row, alpha 0.62 for the
second, 0.30 for a row that rests at nothing — and it is built into the tree
rather than animated by a `Feel`, because `ease_the_stack_in` writes that same
`BackgroundColor` for as long as a row is arriving, and two writers with
different opinions about the alpha would fight for a quarter of a second every
time a spell is cast. The overlay is rebuilt on every hover change anyway.

`devctl`'s `/state.cards` reports the stack as a third zone beside `table` and
`hand`, read off the `StackRowCard` marker. It is not a convenience: a driver
could read `interaction.pending`, see a `ChooseTargets` naming object 200, and
have no way at all to find object 200 on the screen.

The resolution happens in `baylee-client-core`, not in the renderer:
`BoardModel::from_view` turns each `TargetRef` into a `StackTarget { what,
name, art }` by looking the object up through `PlayerView::object`, which is
the one place that has the view. A `TargetRef` alone is a handle; a panel that
wants to *show* what is being targeted needs a name and a face, and doing that
lookup once, testably, without a GPU, is the whole reason the split exists.
Player targets keep `name: None` deliberately — seat names live in
`GameStatic`, which the board model has never carried — so the renderer spells
those out and draws them as a chip rather than as a rectangle pretending to be
a card.

Two consequences worth knowing. A target's art is added to
`BoardModel::required_images`, because a spell can point at a card in a
graveyard that nothing else on screen is drawing. And an ability whose source
has already left the battlefield (CR 113.7a) has no picture to borrow: it
draws as a name with an empty plate, never as a missing entry.

### And the hover writes it out in full

The panel abbreviates on purpose — a queued row draws no sentence and a full
row cuts one to `STACK_SENTENCE_LINES` — so **the hover is where the whole
sentence is read**. `hud::slip` hangs a sheet of parchment under the preview's
card carrying that one sentence entire: the player's own printing, in the
player's own language, with `{T}` and the pips as marks and the reminder text
in the same quieter slant the row uses. The sheet is as wide as the card,
unless what it says would then be cut or run past a low window: such a text
gets a width of its own (`slip::hang`; the Ring's four stages at 1280 × 720).

**Keep the row still.** Put the full text in the preview bubble. The overlay is rebuilt on every hover change, so a row that grew
under the pointer could push the pointer out of itself, which changes the
hover, which rebuilds the row collapsed — a two-frame oscillation that
`pointer_hover`'s grace window would not suppress, because the pointer really
has moved relative to the tree.

**It is the sentence and not the card.** A card prints several abilities and
the stack holds one; `stack_sentence` already resolves which. For a *spell* it
is the cast face's whole rules text, because on the stack the object **is**
its text about to resolve — the stack is the one zone where "what does this
card look like" is never the question. The exception is the text face: when
the player has asked for it (`FaceCtx::always` — the held modifier or
`prefer_text_view`), the face is the slip and the sheet is not drawn. Asked
about the *choice*, never about `preview_face` having returned something: a
constructed face is also what fills in while art is in flight, which is the
ordinary case offline, and is exactly the case where a card scan with English
rules text on it looks as though this already worked.

**Paragraphs are split before `split_blocks` is asked, not after.** A card
prints paragraphs and `card_face::split_blocks` does not say where they ended:
it splits on the newline and on a reminder's brackets alike and hands back one
flat list. Drawn flat, Aminatou's three loyalty abilities came out as
`…oben auf deine Bibliothek.−1: Schicke…`, with the second one starting in the
middle of the first one's last line — the first thing the live shot showed. So
the printing is cut on `\n` first and each paragraph handed to `split_blocks`
on its own, which is then exactly the reminder split a paragraph wants. Each
becomes a `Text` of its own, `SLIP_PARA_GAP` apart, and the wipe stays **one**
veil over the whole page: the ink is meant to arrive down the sheet in one
movement, not once per paragraph. An ability on the stack is one sentence and
therefore one paragraph by construction, which is why only the spell branch
splits.

**The progress is a resource.** `SlipWash`, for the same reason `StackMotion`
is one: hover is part of the HUD's rebuild gate, so the slip is despawned and
respawned by the very pointer movement that opened it. The nodes are spawned
**at rest** and `wash_the_slip_in` runs after `sync_overlay` to take the ink
back off — a rebuild after the wash has finished therefore draws nothing dim,
and one mid-wash re-attaches where it was. Walking down the panel re-inks the
sheet without rebuilding it: the ground restarts only when there was no slip a
frame ago.

The wash itself is three stages, and the middle one is the only thing in this
client that is not an exponential. The sheet comes out of the card's foot at
`ambience::FEEL_RATE`; the ink fades up at the same rate under a veil whose
edge travels down the page **linearly over a duration**, because an
exponential wipe rushes the first line and crawls through the last and reading
order is the whole reason the wipe exists; and the ink lands a quarter of the
way back towards the sheet and dries to its own colour on the stack panel's
own settle rate. Wet ink is lighter and browner. Legible at about 200 ms,
finished at about 450, and `reduce_motion` collapses all of it to a sheet that
is simply there, written, on the first frame.

Two smaller things the sheet costs. It is part of the bubble's *size*, so it
is resolved before `preview_art_size` is asked how large the picture may be —
a card sized to the window with a sheet hung under it would put the sheet off
the bottom of the screen. And the resize handle is measured from the card's
foot rather than the bubble's, or it lands in the middle of a sentence.

What is deliberately **not** here: a hint on the queued rows that there is
more to read. The hover is the invitation and the full row's ellipsis is the
honest sign; a glyph saying "more" on six rows at once would be the wall of
text the ramp exists to prevent.
