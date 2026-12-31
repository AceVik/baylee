# Choosing from a list

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Choices without a target on the table and the details of Tower items. **Normative.** **For** players and interface developers.

**In short.** Read the offered choices. A row can move when the list changes. Send the identity it represents, even after sorting or paging.

## The Tower item overlay, and its levels

Every run item's detail hover is one overlay (`towerui::detail`), wherever the
item is shown: the shop, the bag, the completed run, the table's equipment
drawer, the stack, the trigger order and the log. Its head is the portrait, the
name and the rarity in the interface's language (`words::rarity`, the deck
builder's Rarity phrases), then the per-turn pill where there is a cap; under a
hairline its effect lines. It is placed only by the measured path
(`shellkit::tooltip::place_detail_tooltips`): hidden until its real size is
known, never at a guessed box.

A relic has four levels, its rarity tiers. Its overlay ends in one quiet line,
the Shift key and "Compare levels" ("Stufen vergleichen"), in muted ink; a
potion, the mythic ingredient and a card offer have no levels and wear none.
While Shift is held (`towerui::ladder::compare_levels`) the overlay widens to
two columns and shows the item's level ladder under its description, past a
hairline: the four levels two by two (1 2 / 3 4), each headed by its rarity's
pip and "Level N · rarity". The item's own level heads in the kit's accent with
a "current" tag, and levels below it are drawn quieter. Level 1 says all its
lines; every later level says what it changes and what it adds against the
level before: a number that changed is bold in the accent (a changed cost's pip
is underlined in it), a line the level before lacks stands behind a `+` in the
accent, and the lines it keeps word for word are folded into one quiet "and N
lines as before". The hint is put away while the key it names is held, and
releasing Shift returns the overlay to rest.

What changed is read from the levels' own sentences
(`baylee_client_core::echoes::ladder::step`), never from a second copy of the
balance numbers: lines pair by equal text, then by equal text with every digit
run and `{…}` cost masked, then by the most alike leftover (so a plural or a
once-per-turn tail dropped at the top level is a change, not a new line); the
newer line's tokens outside the longest common run are the change. A test walks
all 178 families in both languages and holds that every level changes or adds
something and drops no line, since the ladder would not show a dropped one.

The ladder is built the first time Shift is held over its overlay and then only
shown or hidden. Either way the overlay changes size, so it is set hidden in
that frame and the measured path places it again from the new geometry before
it is drawn: no frame at the old anchor, none off screen. At rest, and while
Shift stays held, the system writes nothing (`towerui::tests`). There is no
animation, as the overlay has none, so reduced motion changes nothing here.
Every item's open overlay fits a 1280 × 720 window at the default text step
(a test measures all 178 in German); at larger text steps or smaller windows
the tallest can run past the window's foot. While a ladder stands it claims
Shift (`flip::ShiftClaimed`), so a card preview open at the same time does not
also turn over; a run item's own hover opens no card preview.

## A choice you answer by picking, not by clicking the table

Four of the engine's seventeen pending choices name something that is not on
the table: a colour, a seat, one of several ways to cast a spell, and a
creature type. The prompt bar drew the headline for all four and nothing else
— no button, no hint — and `Interaction::choose_index`, which is how all four
are answered, was never called by anything in the client. A tapped Underground
Sea therefore printed **Choose a colour** and the game stopped there. For
good — in any deck with a dual land, the first time one was tapped for its
mana.

`crates/baylee-client-table/src/choices.rs` is the list, and it is a sibling of
`abilities.rs` for the same reason: the *label* needs mana symbols and seat
names, which `baylee-client-core` does not carry. It reads `Prompt`, never
`Pending` — the prompt already carries every option the engine offered, in the
engine's order, and **that order is the answer**, so nothing there may sort. A
colour is drawn as its mana pip and no word beside it, because a `{U}` disc
says "blue" in every language there is.

Picking sends. There is no second "OK" for these, because there is nothing to
combine — one colour, one seat, one way to cast — and the list is rebuilt from
the *current* prompt when the button is pressed, so a bar drawn a frame ago
answers nothing rather than the wrong thing. That is the same rule the ability
chooser follows, and for the same reason.

A creature type is the same list with a filter in front of it, because the
engine offers all three hundred and fifty and three hundred and fifty buttons
is not a chooser. A box takes what is typed, twelve matching rows are drawn,
the cursor walks them and OK takes the highlighted one. Every key that writes
is the box's, Space among them, so the button wears the confirming key that
writes nothing (Enter, by default; `ledge::keys_beside_a_box`). Cavern of Souls
is why this is not a nicety: it asks its question **as it enters**, so the
lock it caused was a land drop rather than a deliberate tap, and the card is
`Coverage::Implemented`, so the deckbuilder offers it.

A card name (Pithing Needle) is the same box over a longer list, and one the
engine does not send: `Prompt::ChooseCardName` carries no options, because any
card's name may be chosen and the pool is the list. `choices::card_name_at`
is every face of this build's pool in one fixed order, alphabetized, and a row
is its place there; typing narrows it to names that begin with what was typed
and then names with a later word that does ("needle" finds Pithing Needle), in
the pool's English. Every press goes through `choices::pick`, which tells the
model the card and face the row stands for (`Interaction::choose_card_name`)
where an indexed choice is told a position, and `choices::picked` is the row
the highlight stands on. The permanent then carries a label with the name
(`hud::chosen_type`, `Phrase::ChosenName`), as a named creature type does.

Typing chooses the first row it leaves without sending it, and a press on a
row or `Enter` names the card. A line under the box says which: "Type a name,
then click it or press Enter." until a row is chosen, then "“Forest” is
chosen: press Enter, or click it, to name it." (`choices::naming_hint`,
`Phrase::NameChosenHint`).

A Room's locked doors are the same kind of label: "Locked: Forgotten Cellar"
(`Phrase::LockedDoors`, the halves by their English names as a named card
is), gone once every door is open. Unlocking one is a row on the permanent's
ability sheet, as turning a permanent face up is: "Unlock Forgotten Cellar"
(`Phrase::UnlockDoor`) at that half's mana cost (`abilities::unlock_label`,
`offered_cost`), never a mana ability and never a printed index.

## Selecting a number

The number stepper answers two questions, and the headline tells them apart.
`Prompt::ChooseNumber` carries the engine's `reason`: an X reads "Choose a
number (0–50)", and a replicate cost reads "Replicate {U}: pay it how many
times? (0–2)" (`Phrase::ReplicateHowOften`), because over a Lose Focus
"choose a number" did not say what the number bought. A multikicker reads the
same (`Phrase::MultikickerHowOften`), and its top is capped at what the seat's
own mana pays as an X's is (`Duel::cap_x`, `manaplan::greatest_repeat`): the
engine leaves it open, up to its ceiling of 50, while a land is untapped.

The damage sheet names the source and current recipient, the share's position,
and how much damage is still available. Minimum, lethal and all set the
displayed number within the bounds of the question. Confirm sends the selected
number. When trample still applies, the sheet identifies the player,
planeswalker or battle it attacks. On the final blocker it previews the exact
overflow for the chosen amount. "Assign the rest automatically" takes lethal
from the question when supplied and respects its bounds (`CombatAuto`,
`docs/protocol/decisions.md` §"What a number counts: ChooseNumber.reason").

A resolved spell two "instead"s want asks where it goes
(`docs/protocol/decisions.md`, "Where a resolved spell goes"): "Where does the
spell go?" over one row per ending, each saying what it does ("Back to your hand
(buyback)", "Exile it, cast it free next upkeep (rebound)";
`Phrase::SpellEnding*`). It is a `Prompt::CastMode`, drawn on the decision sheet
like the other resolution choices and not beside a card
(`hud::sheet::casts_beside_card`), because no card in hand or on the table is
being cast.

Buyback is the sheet's yes-or-no, with the whole price in the question:
"Buyback: {3}? The spell comes back to your hand as it resolves.", or "pay 3
life, discard a card at random" where the card asks that
(`headline::buyback_price`, from `YesNoPrompt::Buyback`'s `parts`). A yes the
pool does not cover opens the payment window, as a kicker's does. What a spell
was cast with stands under it on the stack, a line each, for every seat
(`StackItem::announced_costs`): "Kicked 3 times", "Buyback paid: returns to
hand as it resolves".

The filter forces one thing that is easy to get wrong and silent when you do:
**a row's position stops being its answer.** Twelve rows out of three hundred
and fifty are on screen, so `ChoiceOption` carries the engine's own `index`,
the button is keyed on that, and both the overlay and the click handler get
their rows from the same `choices::options` call. A chooser that sent the
position would name the wrong creature type — only for players who typed, and
without ever erroring.

What is typed lives on `Duel`, not on the `Interaction`. The interaction is
rebuilt from scratch on every `HostMessage::Choice` (`lib.rs`), and a re-sent
snapshot — a print table earned, a seat reattaching — would empty the box under
the player's fingers. It is cleared when an action is sent and when a choice
arrives that is not asking for a type.

The keyboard is swallowed whole while the box is up, and that is not caution:
letters *are* chords. `W` walks the cursor and `E` activates a card, so a
player spelling "Elemental" would otherwise play half their turn. Only the
keys that mean something to a list survive. The gate also sits **before** the
`Fired::quiet()` early return, because a letter typed into a filter is usually
bound to no action at all — `Fired` is empty for exactly the keys the box cares
about most.

The half of this that has nothing to do with buttons: a choice answered by
**clicking** has to say so. "Discard 1 card(s)" stood alone at every cleanup —
no button, because nothing is submittable until a card is picked, and no hint,
because none existed. A player who did not already know to click their hand
had no way to find out. That sentence is twice history: the bracket in it is
gone as well, and `words.md` §"The interface's own words" says why a counted
sentence is written twice instead. There is a line under the headline now, and
the cards the choice would accept glow, from `Interaction::is_selectable`
rather than from the board model: `selectable()` is empty for a discard *by
design* (the engine does not enumerate a seat's own hand, which is already
private), so the per-card question is the only one with an answer.

The reason this survived a green test suite is worth writing down.
`tests/duel_flow.rs` plays whole games through the client's own path and it
answered a colour with `PlayerAction::ChooseColor(options[0])` — built by
hand, in the test. So the suite proved that the *engine* accepts an answer,
never that anybody could give one. Those arms go through
`choices::options` → `choose_index` → `confirm` now, and
`a_dual_land_can_be_tapped_and_the_colour_answered` seats an Underground Sea,
taps it, and answers the question the way a click does.

What the tests do not cover is the row on screen, and no live game reached it
either: `manaplan` pays a dual's pip without ever asking, so the only route to
that question is tapping the land by hand. The row is `abilities.rs`'s chooser
node for node on the same prompt bar, and the test walks the identical path up
to the spawn — which is the claim, and all of it.
