# Editing a search with controls

[Documentation](../README.md) › [Client](../client.md)

**What this is.** How the filter sheet reads and writes a query. **Normative.** **For** players and search developers.

**In short.** Open the sheet to inspect your search. Only an edit may change the query. Keep words the controls cannot represent.

## Taking a filter string apart

The gear inside the search box opens a builder, and the builder has one
property the whole thing is designed around:

```text
FilterForm::of(&query).query() == query
```

for **every** query, not only the ones the controls understand. A dialog that
decomposes a string and recomposes it differently rewrites what the player
typed the moment it is opened — and the first thing anyone does with a builder
is open it to look.

`baylee_client_core::filterdialog::FilterForm` is a **list of parts in written
order**, and that is what buys the property. Each top-level part is either a
`Row` — a term with the minus that may stand in front of it, which a control
can draw — or an `Opaque`, a branch that has no on/off reading and is carried
whole. `t:creature (c:r or c:g) mv:3` opens as control, chip, control, and
closing it gives back that exact line.

Two shapes were rejected on the way. **A struct of named fields** — one
`name`, one `mv`, one colour rule — loses a query a player may perfectly well
have written: `mv>=2 mv<=4` is a range and `t:creature t:goblin` a pair of
types, and a single field would drop one of each on the way in. And **taking
the terms out and appending what is left** is how most builders are written,
and is why most builders reorder the line they were opened on; keeping each
part in its place means the rebuilt query is the one that came in.

What a control may stand for is the top-level conjunction and nothing deeper.
A control says *this term is on*, which is a reading a term only has where
everything beside it must also hold — `a or b` minus `a` is `b`, a different
question — so a term inside a bracket is never lifted into a ticked box. That
is the same line `FilterPart` draws, said from the other side.

`Control::of` maps a key to the widget it wants (text, colour pips, a
comparison and a number, a tri-state tick, a mana cost, a choice from a list),
and a key nothing knows gets a plain text box rather than being hidden:
`frobnicate:yes` is
still something a player can read and edit. `FilterForm::unanswerable` names
the rows the surface the dialog was opened from cannot answer — it is a
warning beside the control and never a refusal, because a term this surface
cannot answer hides every row, which reads exactly like a search that found
nothing, and this is the one place the client can say so before it happens.

### Opening it writes nothing back

`FilterPanel::written` answers `None` until a row has actually been changed,
and that is the sharpest edge in the feature. What is proved above is about
*queries*, and a box holds a **string**: `Key::render` picks one spelling out
of the several Scryfall accepts, so a builder that wrote its own reading back
on opening would turn `color:red cmc:3` into `c:r mv:3` — the same search, and
a box rewritten by nothing but being looked at.

A fresh row is written into the box straight away, though, which means every
one of them has to be a term that **narrows nothing**. Two of the five word
keys read the other way round until the builder began opening rows — `o:""`
and `!""` matched no card at all — and two were worse than wrong: `""` and
`!""` were read back as `Query::Anything`, so a row a player had just added
vanished out of the box that was holding it. `wrote_nothing` is the
distinction the parser was missing, and it is only visible before `unquote`:
`""` is a value somebody wrote and a bare nothing is somebody mid-word.
`cardquery::tests::a_value_nobody_has_typed_into_narrows_nothing` is the
guard, and it asserts the parse beside the match because the corpus round trip
cannot see this one — an `Anything` written and read again is an `Anything`.

### One caret, and the buttons carry the meanings

The builder is a **mode of the search box**, not a window: the box keeps
showing the string, the gear inside it stays lit, and a tap in the box shuts
the builder and takes the caret. At most one row of the builder holds a caret
at a time, and while it does, the whole chord set goes there — Backspace,
Delete, the arrows by character, word and line, shift-extended selection, ⌘A.
What gets typed is put through `cardquery::value_of`, the parser's own reader,
so a row arrives at exactly the value the same letters typed into the box
would have made. That is also what reaches the things a keyboard of six mana
symbols cannot spell: `{W/U}`, `{R/P}`, `{X}`.

Every button in the panel carries a `filterdialog::Act`, and
`crate::filterui` — the one drawing, in either register — calls no method on
the panel at all. The owner reads the component and hands the `Act` over. A
control added to the builder is therefore wired by being drawn, which is the
failure this crate has shipped before: `Interaction::activate` sat written and
reachable from no button, and a test that calls the method cannot tell.

The two exceptions carry a marker instead of an `Act`, and both for the same
reason: the gear and the panel's *Done* are about whether the panel is on
screen, which is its container's business and not the model's. A model that
could close itself would be a model that knew it was drawn.

### A row is drawn by what it holds

`FilterPanel::control` and not `Control::of(&term.key)`, because one key
spells more than one kind of value: `c:r` is a set of colours and `c>=2` is a
count of them, `is:token` is a flag and `is:permanent` is a word this language
does not know. Drawn by the key alone, the second of each pair was a row of
unlit buttons — saying nothing about what it held, and one press away from
overwriting it. What no control can draw is drawn as a text box, which draws
whatever was written.

Three things had to move with it, and all three are the same mistake in
different clothes: a control that knows the key but not the value. The stepper
read `Value::Number` alone, so `+` on a `c>=2` row read nought and wrote
`c>=1`; `SetNumber` *wrote* a `Value::Number` whatever the key was, which
under `c` renders the same string and parses back as a `ColorCount`, so the
box was right and the form held something the box could never have produced;
and the `gerade`/`ungerade` pair is offered only where the key itself reads a
number, because `c:even` goes through the same reader every value does and
comes back an unreadable word. The number a button writes now goes through
`cardquery::value_of`, which is the same door the caret types through.

The caret is the exception that proves it. Typing re-reads the value on every
keystroke, so its kind changes mid-word — `toke` is a word and `token` is a
flag — and a row that swapped controls on the `n` would take the box out from
under the letters while the caret still named that row. A row being typed into
is a text box until the caret is given back.

All of this was found by **photographing** the dialog, not by a test: the
round trip was green throughout, because the form was carrying the values
faithfully and only the drawing could not show them.

### A choice row

`Control::Choice` is one word out of a list (`filterdialog::choices`): a
rarity's six, with the comparison strip because a rarity has an order; a
format's, the ones a player reaches for first and then the rest of what the
table holds; a set's, a dozen at a time by code or name, a code that begins
with what was typed first, newest first within each. A format or a set row has
a box, and it is the one row that stays what it is under the caret: its value
is a word whatever the letters are, so nothing changes kind mid-word, and the
list is what the letters narrow. A press writes the word through `value_of`,
and a press on the word it holds takes the row back to nothing, because a list
has no other way of being asked for nothing. `Act::Choose` carries the word
inline (`ChoiceWord`), so it stays `Copy` and a button means what it says
however the list moved since. A value no list holds, `r:frobnicate`, is a text
box like any other.

### One drawing, two registers

`filterui::Register` is six colours — a ground, a control's ground, a line,
two inks, and one colour that means *on*. The zone dialog passes
`Register::TRAY` (candle on dark oak) and the deck builder `Register::LOBBY`
(teal on slate), and nothing else about the panel differs. That both surfaces
draw from one function is the test of whether the split was made in the right
place; a second drawing would be a second set of buttons to keep in step with
the model.

The two differ in one thing that is not a colour: the `Surface` they hand it.
A zone row is a projection and a pool row is a printing, so the flags an `is:`
row offers and the rows the panel warns about are not the same on both.
