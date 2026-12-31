# Arming and casting with keys

[Documentation](../README.md) › [Controls](../keyboard-map.md)

**What this is.** Choosing an ability or a way to cast. **For** players and input developers.

**In short.** Check the key beside a row. Some presses choose what you are about to do and a second press sends it. A mana action can take effect in one press.

## Arming

There is no undo in the engine, so anything irreversible is **two-stage**: the
first tap on a card *arms* it and puts nothing on the wire, and a second tap on
the same card — or the confirm key, or the deed's own button in the prompt bar
— sends it. `Esc` disarms. Tapping a different card is a change of mind rather
than a confirmation: it disarms and arms the new one.

**Mana abilities are the exception and stay one tap.** Floating mana is the one
cheap mistake in the game — it empties at end of step and a wrong colour is
fixed by tapping another source — so asking for a confirmation there would put
a second click on the most common action a player makes. What counts as one is
`abilities::AbilityOption::mana`, read off the card's own `mana_ability` flag
(CR 605.1) — not `legal.mana_abilities`, which carries the CR 305.6 shortcut
and granted abilities but not a printed `{T}: Add {G}`, and not the mana-source
list, which reduces a permanent to the one tap it usually has.

An armed deed is re-checked against the engine's *current* offer everywhere it
is read — the two keys, the button, and the row that draws it — so a deed the
engine has withdrawn between the taps disarms and says so rather than being
sent. A `Run` is a **payment's draft** between the two taps (`docs/client.md`
§"One payment draft"): its plan is the suggestion, lit on the table, and a
click on one of its mana sources corrects it instead of disarming — a lit
source is struck and the suggestion reaches for another, a dark one is
chosen. `Esc` first puts a corrected draft back as it was suggested, and
disarms only from there. An uncorrected run is re-read when it is sent: the
pool may pay it outright by then, and the run would float mana nobody asked
for. A corrected one taps what the player left in. Picking a row of the
ability sheet arms rather than sends: the sheet disambiguates, it does not
confirm. §"The ability sheet" below is the whole of that.

**Suspending is a fourth deed, and a run has two ends.** "Rather than cast this
card from your hand, pay {U} and exile it with four time counters on it"
(CR 702.62a) is not playing the card, so `Deed::Suspend` is its own arm rather
than a shape of `Deed::Play` — and one card can be both, which is why the tap
order in `input.rs` asks about casting first. A `Deed::Run` therefore carries a
`RunEnd` saying what the floated mana is spent on when the last land is tapped.
That choice is made when the run is armed and never when it lands: at the end
the engine's answer is a `LegalActions` with the card in *both* lists, and a run
that guessed there would cast a spell the player meant to suspend, which is not
an action anything can take back. The shelf's pay row says the price as pips,
filled where the draft pays a symbol and a ring where it does not, and the
card named beside it says what it is for.

**An armed deed is drawn as a sentence in two halves.** The card wears
`glow::ARMED` — a bright ring held tight against its printed edge, breathing in
place — and lifts to the height a chosen card sits at, keeping it when the
pointer leaves. Whatever an armed mana run would tap wears `glow::WILL_TAP`, a
cooler pulse a beat behind, because the price follows the verb and "Tap 3, then
cast" does not say *which* three. The armed card stops wearing the
`ACTIVATABLE` chase it accepted: one border carrying both would be saying the
same thing twice. `docs/client/card.md` §"The card surface" has the whole
register.

## The ability sheet

A permanent with more than one thing to do opens a **sheet** when it is
activated: a piece of parchment anchored beside the card itself, one numbered
keycap per row, the ability's own printed sentence beside it, and its cost as
pips on the right. It replaced a row of buttons in the prompt bar, which named
the abilities of a card at the far side of the screen and could only say
"Ability 2" about the ones it had no words for.

**A row is sent by the digit drawn on it** — `1` through `9`, and `0` turns
the page when there is a second one. A page holds nine because the keycap is
the key, and there are nine digits that are not zero;
`baylee_client_core::abilitysheet` is the arithmetic. Those digits are read as
**typed characters and not as keymap actions**, the way a number choice reads
them: nine rebindable rows called "the fourth ability" would be naming a
position on a sheet rather than a thing a player does.

And it is drawn as a **key**: a square with its corners taken off, sharing
`sheet::KEYCAP_R` with the row it sits in so the two read as one object. It
was a disc for as long as it existed, and a disc with a numeral in it is a
bullet — the ornament that numbers a list, which is exactly the thing this
one is not.

**The keycap says what the press will do.** A row whose whole cost is paid
out of the card — a mana ability (CR 605.1), or one that asks nothing beyond
the `{T}` it already implies — goes through on the first press, for the reason
§Arming gives: the next untap step gives that cost back. Every other row
**arms** instead. The keycap turns gilt, the card wears `glow::ARMED` with
it, the sheet stays standing, and the same digit again sends it. A different
digit is a change of mind and moves the arming, exactly as tapping a different
card does. `Esc` disarms and leaves the sheet open; `Esc` again closes it.

**One row neither arms nor sends: a mana row the pips could not stand for.**
Harabaz Druid under a Great Divide Guide offers all five colours twice, and
one pip per colour is all there is, so the pips go to the tap a player can
predict and the Druid's own `{T}: Add X mana of any one color` stays a written
row. Pressing it steps *into* that tap — the sheet becomes a bubble of its
five colours with `X×` before them, and the press that answers is what taps
the card. `Esc` there is one step back to the sheet rather than the way out,
which is what `Esc` does everywhere else on this list: it takes back the last
thing the player said.

Clicking a row does all of the above identically — the pointer and the digit
go through one function, because a second click that re-armed while a second
press sent would be two answers to the same question. A player who would
rather not count reaches the same rows with the card cursor, and the activate
key takes the row the cursor is on.

**The cursor is two-dimensional here and nowhere else in the client**, because
this sheet is the only one with two directions on it: a permanent that makes
mana carries a centred **row** of coloured pips above its column of written
rows ([question sheet](../client/questions.md)). So `W` and `S` walk
the whole column, pips included, and turn the page by walking off the end of
one; `A` and `D` belong to the pip strip, wrapping inside it and never
reaching a sentence. From a written row either of them **arrives** on the
strip in one press, at the end it was travelling towards — rightwards at the
first pip, leftwards at the last. A sheet with no pips has nothing horizontal
on it, and there `A` and `D` step the list exactly as `W` and `S` do, so a
player holding one of them need not know which permanents have a header.
`baylee_client_core::abilitysheet::step_down` and `step_along` are the
arithmetic.

The sheet owns the keyboard while it stands, *after* an armed deed and before
the card cursor. That order is the arming rule seen from the other side:
arming is where choosing ends, so a confirm key that reached the sheet instead
would pick a second ability rather than send the first.

**The sheet takes no key it was not offered.** It reads the keyboard only
while nothing else is typing — the zone dialog's filter box is the case that
exists — because the digit path drains the whole key queue rather than the
digits alone, so a sheet that read unconditionally would eat the letters going
into that box and open an ability with the digits.

## The cast chooser

A card in hand with more than one way to be **cast** opens the ability sheet's
sibling, in the prompt bar rather than beside the card: the same chooser the
engine's own `ChooseCastMode` opens, asked one step earlier because this
client is what floats the mana and the engine cannot count a spell's ways
until it is floating (`docs/client/casting.md` §"Which way to cast it is asked
before anything is tapped").

The keys are the ability sheet's, one dimension shorter. `W`/`S` and `A`/`D`
all walk the single column and wrap; the primary key, confirm and the activate
key take the row the cursor is on; `Esc` puts the chooser away with nothing
said. Clicking a row is the same press through the same function.

**A row arms rather than sends**, which is §Arming's rule and not a second
one: a spell on the stack is the least undoable thing in the game, so the
press that answers *which way* leaves the deed standing in the bar and the
next press is what pays for it. The chooser closes on that first press, the
way the ability sheet closes when one of its rows arms.

One way is not a question and no chooser opens — the click then arms what it
always armed, in two presses rather than three.

**A spell that chooses more than one mode ticks** ("choose one or more",
"choose two", spree; `docs/client/casting.md` §"Which way to cast it is asked
before anything is tapped"). Its rows are its modes, each with a box, and a
last row that casts what is ticked and carries the `Enter` cap instead of a
digit. The keys are this sheet's own (in `docs/client/zones.md` §"The zone
dialog" `Enter` takes a card): a digit ticks or unticks the mode on its row and
casts nothing, so several digits in a row tick several modes; `Space` and the
activate key tick the row the cursor is on, or press it when it is the cast row
or another way to cast; `Enter` casts what is ticked, and with nothing castable
ticked holds the frame and does nothing. `W`/`S` and `A`/`D` walk every row,
the cast row included. A mode that cannot join what is ticked (a third mode of
"choose two", a mode with no legal target) is drawn dim and refuses the tick.
The cast row arms, as every row here does, and the next press pays. `Esc` puts
this client's own chooser away with its ticks; the engine's own cannot be put
away.

While it stands it holds the **whole** prompt bar: the pass and skip-turn
answers are not drawn under it, because those answer the priority window it
was opened inside and not the question on the headline — and the keys already
went to the chooser, so the bar was drawing a primary button the keyboard
would not press. `Esc` is therefore the one way past it that is not an answer,
which is the rule the ability sheet and every dialog here already follow. A
click on **another card** also puts it away — §Arming's change of mind — and
takes the way that was chosen with it, exactly as `Esc` on an armed deed does.

And a row **reads like the ability sheet's**, which is the whole of what makes
the two siblings rather than lookalikes: a mode and an alternative cost are
printed sentences, so the row carries the card's own words in the player's own
language instead of "Mode 2" — `docs/client.md` §"Which ability is on the
stack" has the table that answers it.
