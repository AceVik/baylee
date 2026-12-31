# Choosing how to cast

[Documentation](../README.md) › [Client](../client.md)

**What this is.** How costs, modes and prepared spells appear. **Normative.** **For** players and interaction developers.

**In short.** Choose a way to cast before committing mana. When a spell permits several modes, tick the choices and check the whole set before casting.

### Which way to cast it is asked before anything is tapped

`Engine::cast_options` counts a spell's ways against the mana that is
**already floating**, which is right and unavoidable: the engine has no
planner and cannot know which lands are about to be tapped. The planner does
have one — and it used to float *exactly the printed cost* and then send
`CastSpell`. By the time the engine counted there was one way left, so it
asked nothing, and the client had chosen for the player in silence.

The silence ran both ways. An alternative cost **dearer** than the printed one
could never be picked by clicking: Reveillark's evoke is `{5}{W}` against a
printed `{4}{W}`, so seven open mana cast it the cheap way with three lands
still untapped. And a **free** alternative was taken just as quietly in the
other direction — Solitude with an empty pool is already in
`LegalActions.castable`, for its evoke, so the click exiled a white card and
the printed `{3}{W}{W}` was unreachable for a player who would rather keep it.

So the question moved in front of the floating. `Duel::cast_menu` is the same
chooser the engine's own `Pending::ChooseCastMode` opens — it *is* a
`Prompt::CastMode`, drawn by `choices::options` like any other, with the same
rows, the same costs and the same `ChoiceButton` — built one step earlier, out
of `baylee-client-table/src/castmodes.rs`. A row **arms** rather than sends, the way
the ability sheet's rows do, because there is no undo and a spell on the stack
is the least undoable thing in the game. The answer is then remembered in
`Duel::cast_answer` and spent when the engine finally asks, which is several
round trips later: the taps, the cast, and only then the question.

When a card can be cast or suspended, the same sheet offers explicit Cast
and Suspend rows with their separate costs. Suspend uses the engine's paid
or unpaid special-action offer and checks it again on confirmation. A
suspend-only card arms directly.

Three things about it are load-bearing.

It is remembered as a **`CastModeKind`, never an index**. The engine numbers
its options by position in a list it rebuilds against the pool of the moment,
and the pool of the moment is exactly what the run in between has changed.

It is **not carried on the `ManaRun`**. `advance_mana_run` clears the run on
the frame it sends `CastSpell`, so the `ChooseCastMode` arrives to no run at
all — and the free-alternative case has no run in the first place. It lives on
`Duel` and is written off when the seat gets priority back with nothing armed
and no run going, which is the shape of "the spell is on the stack and the
engine had only one way to offer".

It **refuses what it cannot read**. A row offered here that the engine will
not offer is a row that lies, so a way is listed only when every part of its
cost can be evaluated from the view: the mana through `manaplan` as always, a
life payment against the seat's own total, and a pitch (`ExileFromHand` with a
colour filter — Force of Will's blue card, Solitude's white one) against the
hand, where the card being cast is never a candidate for its own pitch.
Anything else takes the way off the list. So does everything but `Normal` and
`Alternative`: a modal spell's modes need `casting::mode_has_a_legal_target`,
which takes the `GameState` this client does not have and must not
approximate, so Damn's overload is still cast the cheap way when the click
finds one. That is a hole in *this* list and not in the chooser: a modal spell
the engine asks about — Sheoldred's Edict, which is affordable at three
different modes — opens `Pending::ChooseCastMode` and is answered through the
same rows.

A face other than the front, cast from the hand (an Adventure, CR 716.3; the
other side of a modal double-faced card, CR 712.8b), is the one way the list
reads off the engine rather than the card: whether that face may be cast now
is a question about it alone (CR 601.3e), and `LegalActions::cast_ways` asks
it and names its whole price, and what restricted mana may pay for that face
(`Spend::cast`): an Ancient Ziggurat pays for the Borrower and never for
Petty Theft. Brazen Borrower beside two Islands was dark
until it was listed: the creature's `{1}{U}{U}` is out of
reach, Petty Theft's `{1}{U}` is not. Alone in reach it is a chooser of one
row, as a kicker is, so the row says which spell the click casts.

A way alone in reach that only the lands' taps reach and that is not the
printed cost was lit and then refused: the click planned the printed cost
only and found nothing (report 01a263cb: Skewer the Critics beside two
Mountains after an opponent lost life, named by the engine at `{2}{R}` and
for spectacle at `{R}`). A price the turn lowers and nothing more (spectacle,
surge, prowl, freerunning: `castmodes::lowered_by_the_turn`) and a mode with
a price of its own (an overload-only Cyclonic Rift) are armed by the click
itself (`input::sole_way`), as their row would arm them: the way is
remembered in `cast_answer` and paid at its own price. Any other alternative
cost alone in reach (an evoke, which sacrifices the creature; a pitch) is a
chooser of one row, as a dash is, so the row says what the cast costs
besides mana. The hover shows the way too (`mana_for` falls back to the
first way in reach that is not the printed cost). A card the engine already
casts off the pool keeps its own path (`auto_pay_tests`).

Flash an effect grants by a filter (Sigarda's Aid's "Aura and Equipment
spells", CR 601.3b) rides on no field of the view, so where the card's own
timing is closed the list is the engine's: the ordinary row stands where
the engine offers the ordinary way (`timing::offered_ordinary`), and every
row stands only for a way `cast_ways` names. Concealed Weapon
beside Sigarda's Aid in an opponent's upkeep offered its disguise, a
face-down creature spell without flash, beside the Equipment; it is now one
way and one click (`granted_flash_tests`). The refusal under a card says
"not now" only where the engine does not offer it either.

## Picking more than one mode

**A spell that chooses more than one mode is ticked, then cast** (report
01a27b3fc058). The engine offers "choose one or more", "choose
two" and spree (CR 700.2a, 702.172a) as one option per **set** of modes,
`CastModeKind::Modes(mask)`, each at that set's price. Drawn one row per
option, Farewell was fifteen rows that all said `{4}{W}{W}`, the sheet drew the
first nine, and the cursor stood on "Exile all artifacts" alone, which a
player who meant two modes cast. The sheet now draws one row per **mode** in
the card's own words with a box to tick, any other way to cast the card as an
ordinary row, and one row that casts what is ticked, with the price once: the
ticked set's, or before anything is ticked the cheapest set's, so the row
never changes width. `client-core::modepick` is the arithmetic and reads
nothing but the offer: the ticks are the option whose mask is exactly them; a
mode may be ticked only where some offered set holds it beside what is
already ticked, so "choose two" refuses a third tick, a mode whose targets
the board lacks cannot be ticked at all and is drawn dim, and a spree set the
mana does not reach cannot be built. Nothing is ticked at first unless the
offer is one set. `crate::modesheet` reads the question from either end — this
client's `CastMenu` and the engine's own `Prompt::CastMode` (a free cast, a
cast from a pile) — and the cast row answers through the door a row always
did: the set's kind is remembered in `cast_answer` and the cast is armed, or
the engine's option is picked. Ticks live on `Duel::mode_ticks` for one card
and start over when a chooser opens. The rows, their words and spree's
`+ {N}` are read off the face whose modal spell is cast (`modesheet::spell_face`:
the face the card shows if it prints one, else the first that does), not
always the front; a `Modes` option names no face, so
a card with such a spell on both faces cast by its back from exile would
still read the front. A spell's mode line in the log and its
stack row already named the modes' words; the report's own log did not (its
lookup had no `mode` and wrote "mode: Mode 1") and reads the compiled Oracle
now. `RepeatedModes` (a mode chosen more than once, CR 700.2d) is a count per
mode, not a tick, and stays one row per option.

One way is not a question, and the click then does exactly what it always did.
`fire_armed` had to learn one thing for this: a chosen way with taps left to
make goes to the run and **never** to the engine's standing offer, because
that offer is the wrong answer by construction — Solitude is `castable` the
whole time, for the way the player just declined.

While it stands it takes the prompt bar **whole**, answers included. Every
other row there reads `interaction.pending`, which is the ordinary priority
window the chooser was opened inside, so the bar drew "Choose how it is cast"
as its headline with a gilt "Pass priority" underneath — two primary buttons
on one sheet saying opposite things, and the one the keyboard would press was
not the one drawn as primary. The engine's own `ChooseCastMode` draws no
answer row either, a row there *being* the answer, so this is the same chooser
in the same clothes rather than a special case. `Esc` is the way back out.

The **rows** left the bar in AX step 6c and stand on the card's own parchment
now, beside the card in hand — `abilities.md` §"A question about a card is a
sheet" below, where the two models and the three things that tell them apart
are set out. What stayed on the shelf is the sentence and the answers it
takes away.

And a tap on **another card** puts it away, which is the change of mind that
already disarms. Only `activate_card` opens either menu, and it now closes the
other before it takes any branch — without that line a card with one way, a
land, or a permanent with abilities each left the previous card's question
standing over the new card's deed, and a row press then armed the card the
player had stopped looking at. The chosen way goes with it, and with an `Esc`
that disarms: `cast_answer` outlives the run that spends it by design, so
every gesture that *is* a player leaving a card has to say so, or the engine's
next `ChooseCastMode` about that card is answered by a decision that was
abandoned.

## Words on a choice

**A row says what the card says.** `Mode(i)` and `Alternative(i)` are the
whole of what the engine tells anyone about a mode or an alternative cost, so
the chooser reads the [generated sentence](sentences.md), in the printing and language the player chose: Sheoldred's Edict
offers its three bullets, Solitude offers "Evoke—Exile a white card from your
hand". The same chooser asks a modal **trigger** — `Pending::ChooseCastMode`
is the one question for both — so Charming Prince and Aether Channeler read
theirs too, once the table stopped being silent about a trigger's modes.
Where it cannot, the number stays and is the right answer: Derevi prints one
sentence for two modes, and no row could draw words that tell them apart.
Reminder text is dropped — it is the card explaining itself, which is
worth a line on a card and is not what a button says — and the bullet a modal
card lists its modes under goes with it, the row already being one of several.
Four marks, and they are read off the catalog rather than guessed: `•` in
English, Portuguese and Chinese — which leaves no space after it — `*` in
German, French, Spanish and Italian, and `・` in Japanese. Only the drawing
is affected; the index is computed against Scryfall's English and every one
of those printings splits into the same number of lines.
The cost stays drawn beside the words even where the sentence prints it too,
because that is what the ability sheet does with "Cycling {B}" and the two
choosers are meant to be indistinguishable. A printing that does not pair,
or no text at all, reads the compiled English Oracle (`cardtext::sentence`).

**The normal way is its cost and no words**. It said "Printed cost",
which is the client describing a button rather than the card saying
anything; the row now draws the face's mana cost as pips beside an empty
label, and a spell cast for nothing draws `{0}` rather than an empty row.
A sheet that also offers Suspend labels the normal row Cast. An
alternative cost whose card the view cannot name has no words either (it
said "Alternative cost"). A **mode printed inside a sentence** (Inspirit,
Tireless Provisioner) draws the card's own English words for it,
"a +1/+1 counter" (`lines::inline_mode_words`): English, because nothing can
say where inside a translated sentence the choice sits, and English is the
fallback everywhere card text cannot be paired. Only a mode that is neither
keeps its number, "Mode 2": one whose card the view cannot name, and the
effect-less mode that declines "choose up to one", which no card prints.
`choices::tests::every_mode_in_the_pool_is_a_row_in_the_card_s_words` walks
every modal ability in the pool and holds each row to words its card prints.

**A choice made while something resolves or enters says what it does.**
"Target creature gains your choice of flying or haste" (`Effect::ChooseOne`,
CR 608.2d) and "it becomes your choice of a 3/3 or a 2/2 with flying"
(`EnterModifier::ChooseShape`, CR 614.12) are asked with the same
`Pending::ChooseCastMode` as a mode, and no card prints a sentence per
option, so Emeria Shepherd's two ways back were "Mode 1" and "Mode 2".
`baylee_client_core::choicewords::option_words` writes each option from its
effects, through the locale files (`interface/choice-words.ftl`), for the
chooser and for the language-model seat's menu alike. The card's own words
are never the row: they are part of a longer sentence and lie without it,
as "first strike" did for Urborg, which takes first strike away. A row
begins with a large letter and the locale files hold what follows a comma in
small ones, so each phrase reads inside a row ("-1/-1, double strike").

The sides a card names itself (a Siege's two clans, "fame" and "fortune")
are told by name in the player's language (`choicewords/sides.rs`), and a
side the definition describes in an English sentence is told by what it does.
Declining a price says what follows ("Pay nothing: its controller draws a
card"), which is why a player would pay.

Which ability asks is in the note beside the question
(`docs/protocol/decisions.md` §"What a question is about"), which the host's
message carries to the table (`HostMessage::Choice`, `Interaction::note`,
`choices::Search::asks`) as the language-model seat reads it, so both are
told the same. Without a note it is read from the view: the ability on top of
the stack where the asking object is its source (CR 608.1), a grant's rules
face where another card gave the ability, and else the object's own face.
Where a card also prints modes of its own and nothing says which question is
asked, the row keeps its number: a wrong word is worse.

The engine drops an option that is impossible and numbers the rest anew, so
the words are matched against the numbers offered. Of two prices it offers
the one that can be paid without saying which, and the table mostly does: an
empty hand has nothing to discard, and lands alone are no nonland permanent.
Where neither is out of reach as far as the view shows, the row names both.
`choicewords::tests::every_option_of_the_pool_says_what_it_does` walks every
such choice in the pool, granted ones and those of earlier rules revisions
included, in every language, and fails for an option without words of its
own. A new effect inside a choice is an arm in `choicewords/words.rs`, a new
name for a side a line in `choicewords/sides.rs`.

## Prepared casts and space for the chooser

**A prepared cast is the spell it casts**. Emeritus of Woe offers a
copy of Demonic Tutor under the reserved `PREPARED_CAST`, which is no
ability on the card, and the row said "Cast the prepared spell". It now
draws the linked card (`AbilityDef::Prepared { card }`,
`abilities::prepared_of`) the way a card is drawn: its name over its whole
text, in the player's language where it has arrived and in English before
(`abilities::prepared_words` over `CardTexts::face`), with the spell's
printed mana cost in the cost column. The linked card is asked for with the
cards the view names (`cardtext::wanted`), since no view ever names it; the
link is printed on the permanent, so asking tells the gateway nothing new. A
permanent's printed row with neither sentence nor cost symbols has no label
either: it said "Ability 4".

Drawing a sentence where two words used to go is what found the slip's other
half. A row was a button with no width of its own, and Force of Will's
alternative cost is 143 characters in German: it came out as one unbroken line
**914 logical pixels** wide, hanging 147 px past each edge of the 620-wide
parchment it was drawn on. `max_width` binds a node's own box and not its
children's, so the sheet stayed 620 and the answer walked out of it. An answer
is now capped at `SLIP_INNER_W` — the slip's content box, edge to edge — with
a `min_width` of zero under it, and both are needed: without the floor a flex
item's automatic minimum size is its own content, so it refuses to shrink and
the cap only moves the overflow. The line inside wraps on its own once
something narrower than the sentence tells it where, `manaui::rich` being a
wrapping row of words and marks. Measured: 914 × 31 before, 574 × 49.5 after,
two lines on one sheet, and a press on the second line still answers.

`activatable` is the board's half of the same idea, and it is the engine's own
answer: every source named in `LegalActions.mana_abilities` or `.abilities`.
It reaches the shader as a fourth glow bit, and is drawn as a *moving* warm
light running round the border rather than as a steady sheath — the keyword
glows say what a card **is**, this one says what a player **could do**, and
two different kinds of claim must not read as the same light. It rides on
`CardLook` like everything else, so a Forest that becomes tappable becomes a
different material and stops being one the moment priority moves on.

`CardGroup::activatable` is true only when *every* permanent the card stands
for can act — all, not any. A card standing for three identical creatures that
lit up because one of them could be tapped would be inviting a click that is
refused.

Manual activation is the other half, and the half that did not exist at all:
`Interaction::activate` was written and nothing called it, so a Forest, a mana
dork and a planeswalker were equally inert under the pointer.
`baylee-client-table/src/abilities.rs` is the list — built only from `LegalActions`,
in a stable order, each entry labelled from the registry, because "Ability 2"
is a label a player has to guess at and "Tap for {G}", "+1" and
"{T}, Sacrifice this, Pay 1 life" are not — a printed ability with neither a
colour nor a loyalty cost is named by what it costs to activate, which is the
half of it a player is actually deciding about. One
option activates on the click that found it; several open the **sheet** below.
Either way the answer goes out by *position*: the list is rebuilt from the
current `LegalActions` when the row is pressed, so a sheet drawn a frame ago
cannot send an ability the engine has since withdrawn.
