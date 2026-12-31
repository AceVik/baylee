# A question above the hand

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The question sheet, the Ring, dungeons and targets. **Normative.** **For** players and table developers.

**In short.** Read the source and the offered answers together. Fold the sheet to inspect the board. Reopen it to answer the same question.

### The question's sheet, and its fold

Folding a question must always leave it open to answer. Use a **decision sheet** for
every question it draws that is this seat's own (`drawer::sheet::is_sheet`:
targets, a creature type, a card name, a colour, a number, a player, a pile,
the legend rule, cards to choose, a mana ability, damage sources and
effects, prevention, a word change, a discard or the cards to the bottom;
combat stays on the creatures and the cast choosers on the parchment beside
the card):

- **Head**: the question as the shelf would say it (`shelf_headline`), the
  source's own words under it (`choices::target_question`: whose question,
  the sentence), and at its left the source's picture — a `ChoicePreview`,
  so the pointer on it opens the table's preview of that object and a press
  answers nothing. The source is what the view names
  (`PlayerView::targeting`); the view names none for the other questions
  (a creature type chosen as a land enters has no object on the stack), so
  their head has no picture rather than a guessed one.
- **Foot**: the shelf. The sheet grows out of the shelf, so the shelf's row
  of answers with their key caps is its foot for every question; while the
  sheet stands the shelf drops its own sentence (`sheet_up`).
- **Cancel cast**: while the view names a cast (`PlayerView::casting`,
  only in the caster's own view, through the cast's mode, X, target and
  extra-cost questions and its payment window), the shelf's last answer is
  *"Abbrechen"* / *"Cancel cast"* with `Esc`'s cap, and `Esc` is its last
  rung, under a half-built answer and a visit (`Duel::cancel_cast`). It
  sends `PlayerAction::CancelCast` and ends the client's `ManaRun` for the
  card, so a cast-first run never taps the lands the engine just untapped.
  A cast an effect made, or a mana ability's colour asked in the window,
  names no cast and offers no cancel.
- **A discard and the cards to the bottom** are sheets too (`is_sheet`:
  `Prompt::Discard`, `Prompt::BottomCards`, and a discard asked as
  `ChooseCards`): the same head with its fold, so the hand under a folded
  sheet is all there is to pick from
  (`a_discard_and_the_cards_to_the_bottom_fold_like_a_target_question`).
- **Fold.** The head control and the `X` key (`Action::FoldDecision`) slide
  the sheet into a centred one-line bar. The bar carries the question, a
  category icon, the selection count where applicable, and a restore control
  with its key cap. The shelf still holds the answers, and every eligible
  target on the table takes a press
  (`a_fold_leaves_the_table_to_pick_on_and_the_question_standing`). The fold
  belongs to the question it was made on (`client-core::decisionfold`, keyed
  on the view's `seq`), so the next question opens unfolded; folding sends
  nothing. What hangs from the drawer is decided from its reading alone
  (`decisionfold::reconcile`): with no question the pill goes at once and
  an open sheet runs its way out, whatever ended the question (beta.6: a
  resolved Path to Exile's and Swords to Plowshares's pill stood for
  turns), and a pill whose reading changes while it stands is rewritten,
  never left an empty blob
  (`a_folded_pill_whose_reading_changes_keeps_its_words`).
- **A fixed centre.** Expanded and compact views share the same horizontal
  anchor throughout the animation. Player, planeswalker and creature rows
  carry their own symbols. Combat rows use action symbols with full tooltips
  and keep the named choices available above the shelf.

### The Ring

The Ring is an emblem a player keeps; nothing on the table was it. The view
says three facts of every seat (docs/protocol/view-notes.md §"The Ring and
completed dungeons (view 118)"): how often the Ring tempted its player,
which creature bears it, and how many dungeons they completed. The client
shows them in five places, for every player alike:

- **The plate and the chip**: the last item of the second line
  (`seatplate::Detail::Ring`), the Ring and the level, from the first
  temptation on. The Ring is a small picture of ours (`hud::ringmark`, a
  plain band without an inscription, `art/baylee/table/ring`), and it shines
  as its level does: `ringsign::stage` is the one table of how bright, for
  every place that shows it. A bar squeezed to its caret (`Density::Mark`)
  has no items and wears the bare emblem on its seat's swatch. A line with
  more than eight items leaves out the exile, the graveyard and the library,
  in that order: those piles lie beside it with their own numbers.
- **The plate's sheet** (`hint::seat::ring`), at its foot: the level, who
  bears the Ring or that nobody does, a row of the four stages with those
  reached shining, and the four abilities in their order, those not in force
  in a softer ink.
  The sentences are the Oracle's (`baylee_core::ring::ABILITIES`), in
  English in every language: no card prints them, so no translation of them
  exists to read. Completed dungeons are a line above.
- **The bearer** has a steady gold rim on the felt round its card, wider and
  hotter with the level (`glow::bearer`; a question or a selection is said
  instead while it stands), and wears a crest, gold on dark. It stands alone
  in its row whatever its twins do (`board::Individual::RingBearer`), and its
  preview says "Ring-bearer · level n" over the row of stages and the
  abilities in force (`slip::says`).
- **The moment** of a temptation (`client_core::ringsign`,
  `ringmark::show_the_temptation`): the emblem rises out of the seat's mark,
  takes the light of its new stage and sinks back, 0.9 s, while every plate
  of that seat lights its rim and a low hum sounds; the number changes under
  it. No veil, and nothing is laid out on the way. It plays at the seat's
  board, or on the chip where no board shows a plate; near an edge it keeps
  inside the window. Several seats go one after the other to one sound. With
  reduced motion the rim alone stands for 1.2 s. It is read off the raw
  count, so the fifth temptation shows like the first, and the first view of
  a table, a reconnect or a jump in a replay shows none.
- **The log** says who was tempted and which creature bears the Ring
  (`LogEvent::RingTempted`).

`/state.journeys.ring` lists every emblem drawn and how many are in the air.

### Dungeons

A dungeon stands in its owner's command zone as the engine's object with its
room's name on a badge, and the ways through it were drawn nowhere: a
question named the next rooms and nothing said where they lead. Now it has a
map (`client_core::dungeonmap`, `hud::dungeonmap`): one worn sheet of
parchment over the table, its rooms painted scenes, its ways sunken passages,
everybody in it a figure in their colour. The pictures
(`art/baylee/table/dungeon`) show the kind of a room; no printed dungeon card
is one of them or was followed. One rule draws every dungeon: a room's column
is the longest way to it from the entrance, and a way that skips a column
passes an empty slot, so no line crosses a room or another
(`no_map_crosses_a_line_or_covers_a_room`). `Paper` is where everything
stands, in every window and with a finger.

- **What it says**: the room the player is in is lit, the ways out of it
  open, the rooms further on lie in mist, and what cannot be reached any more
  is grey. The dots of the way walked are the way this client watched; where
  it did not (a reconnect), only what every way to the room has in common.
  At its foot are the name and the printed effect of the room under the
  pointer, the keys or the last tap, else the player's own. The names of
  dungeons and rooms are the Oracle's, in English in every language, beside
  names and sentences that are translated: the engine's data has no other.
- **Counting** ("2/4", on the badge and a tag) counts columns, so it says how
  far along the dungeon a player is and not which number a room has
  (`dungeonmap::progress`).
- **To look at it**: a press on the dungeon card or its badge, anyone's. On a
  phone the players' strip stands over the command zone; the badge stands
  beside the strip then, as tall as a finger. It lights up once when its
  player goes on. While a question stands no other map opens behind it. A
  tag for every player in a dungeon changes whose map stands. The card
  again, the control at its head, a press beside the sheet or `Esc` puts it
  away; the cursor keys walk the rooms, unless a text is being typed or a
  chooser stands, which have them first. Any new question of this seat's own
  puts it away, a priority too, because the clock runs under it; one the
  standing orders answer does not.
- **To answer on it**: `ChooseCastMode` asking for a room or for the dungeon
  to enter is answered on the same sheet and nowhere else: the drawer and the
  shelf show nothing beside it (`dungeonmap::answers_here`), and folded away
  it is the drawer's pill. The asked rooms are lit and numbered and their
  effects stand in the strip. A press or a digit takes a room, and the map
  closes what that choice gives up; "Enter {room}" then stands on the paper.
  A second press on the same room, that button, Enter or Space sends it.
  Nothing is sent by the first press, because no room is left again; on a
  folded map a digit only opens it. The dungeons to enter are an answer each
  in the strip, under the taken one's map, unlit, and another one's map comes
  up through blank paper (0.12 s each way).
- **Motion** (`dungeonmap::motion`): the sheet comes down blank and its
  drawing comes up; mist drifts, the lit rooms breathe; a figure walks the
  passage in 0.6 s, and its new room lights up and clears when it is there.
  All of it is transforms and tints of what stands. Put away, it is no map
  any more and fades in 0.15 s. With reduced motion everything stands at once
  and the new room's mount is brass for a moment. A step and a completed
  dungeon have a sound each; somebody else's step only over an open map.
- **A completed dungeon** is sealed (`dungeonmap::seal`): a wax seal comes
  down where its name stood on the badge, stands for 1.4 s and goes, for
  everybody who saw the badge there. The card leaves with the view that says
  so, so the badge's last place is remembered. With reduced motion the seal
  stands and goes.
- **With a finger** (a phone, or a table squeezed into a phone's window)
  every room and control is 44 px on the glass and a tag that tall. The first
  tap after a mouse changes the sheet once the finger has lifted
  (`kit::hands::follow_the_input`): redrawn under it, the sheet would lose
  the tap.

`/state.journeys.map` reports the map standing: every room's state and box,
the marker and the words; `/state.journeys.badges` the box of every badge
that has its place, and `/state.journeys.seals` whose seal stands.

### A copy's new targets, one at a time

A copy of a spell may be given new targets (CR 707.10c), and the engine asks
for them target by target (`TargetPrompt::Retarget { current, index, of }`):
an empty answer keeps the target where `min` is 0, and a target the engine
will not let stay (another target of the copy already holds that object, so
moving one target can make the next one a must) comes with `min` 1. Correct
and, at ten targets (Jin-Gitaxias copying a ten-target spell), ten questions
that did not say where they were. The shelf now says "Target 3 of 10: keep
it, or choose a new one" or "Target 3 of 10: choose a new one"
(`Phrase::RetargetKeepOrChange`, `RetargetMustChange`), the sheet still names
the current target ("Previous target 3 of 10: …"), the confirmation still
reads "Keep current target" with nothing picked, and beside it stands "Keep
all remaining (n)" wherever the question may be kept and more follow
(`keep_targets::KeepTargets::offered`). That is a standing instruction for
this run alone, driven as `combat_auto` is: it answers this question and
every later one of the run with the empty answer, and a question that must
change waits for the player and does not end the run. A different question,
a new turn or a run of another size ends it.

**Every copy of a batch at once**. A storm
trigger makes its copies one at a time, and each asks about its own targets:
Brain Freeze after seven spells asked "Keep current target" seven times, one
target each, so no copy's run was longer than one and "Keep all remaining"
never stood. Beside it now stands "Keep for all copies"
(`Phrase::KeepTargetsForAllCopies`, `PromptAction::KeepCopies`) wherever the
question may be kept and is about a copy a trigger of the copied spell is
making (`KeepTargets::offered_for_copies`): the top of the stack a spell with
the rules of the question's source (`PlayerView::targeting`), over only more
of them, over an ability of that source (storm, replicate, casualty). That is
not a spell changing another's targets as it resolves, nor a single copy
another spell makes (Twincast lies under its copy). The view does not say how
many copies are still to come, so the button names no number. A press is a
standing instruction for that batch alone (`KeepTargets::begin_copies`): it
keeps this question and every later one whose source is the same and whose
stack is the stack the batch began over with copies added on top
(`Batch::place`), every target of every copy, once per question. Whatever is
not that ends it: the priority round after the last copy, a copy that
resolved, another trigger's batch over a stack that has moved, a new turn.
A copy's target that must change is left to the player, and the batch ends
once they have answered it; picking a target anywhere undoes it at once
(`requested_batch_answer`, `KeepTargets::is_batch`). The engine still asks
copy by copy, so a record and its replay hold the same answers the player
would have given (`a_storm_asks_once_per_copy_from_one_source_with_each_copy_on_the_last`
holds the view's half on a real storm). A language-model seat answers each
copy's question as its own, as before.

**One question for each opponent.** "For each opponent, … up to one target
creature that player controls" (Mass Mutiny) asks opponent by opponent, with
the same words each time; only what may be chosen differs. The headline
therefore names the one it is about, "Choose a target (only Ben's)"
(`Phrase::TargetForPlayer`, `targeting::asked_for`: the source's card asks
player by player, and every object offered is one player's). It is not "For
Ben: …", which says for whom you decide. A language-model seat is told the
same in its question.

### The creature type

The type chooser in the sheet is three things over the
filter box (where `Space` types a space and `Enter` takes the highlighted
chip; arrows walk the chips, quick list first):

- **The quick list** (`client-core::typechooser::quick`, `choices::type_lists`):
  the offered types the seat's deck's creatures carry most, each chip with
  its count (`Elf · 8`), at most eight, ties by name, none at zero. The deck
  is the seat's decklist where this client hosts the game itself
  (`DuelHost::own_deck`, `Duel::own_deck`); a networked seat is never sent
  its list, so there it counts the seat's own cards the view has shown it
  (hand, permanents, graveyard, exile, command zone). **A changeling counts
  for no type**: it is every type at once (CR 702.73a), would raise all of
  them alike and only push the deck's real tribes down.
- **The letter groups** `A–D · E–H · I–L · M–P · R–T · U–Z` (Q under R–T,
  umlauts under their base letter): with nothing typed the full list shows
  one group, so every offered type is reachable without a scrolling list of
  three hundred; typing filters across all of them instead.
- **The full list**: alphabetical in the player's language
  (`type_names`), filtered by the shown or the English name. Only offered
  types appear anywhere, and every chip answers with the offer's own index
  (`a_creature_type_is_answered_from_the_decks_quick_list`).
