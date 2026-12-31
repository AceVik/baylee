# Attacking and blocking

[Documentation](../README.md) › [Client](../client.md)

**What this is.** How to aim, correct and confirm a combat choice. **Normative.** **For** players and interaction developers.

**In short.** Select a defender and choose attackers. Check the proposed attack before sending it. A change of aim can redirect a creature already in the attack.

**Blocking with many creatures.** *"With many
creatures it's hard to click the right ones to block."* Two answers, neither
with a rule in it. The creatures a declaration can take now wear the gold
offer light on the felt (`reach::activatable` adds this seat's creatures
`Interaction::is_selectable` names while it declares attackers or blockers;
for a block that is the creatures that may block the attacker in aim, so
the flier's one possible blocker is the one lit). `table::track_proposals`
rebuilds the board when that set moves with the aim. And the block
declaration is a named list in the drawer, as the attack declaration is
(`drawer::block`, `interaction::BlockRow`): every attacker as
"Attacker: Earth Elemental · 1 blocking" (the one in aim drawn chosen), then
"Block: Grizzly Bears → Earth Elemental" for each creature that may block
it and "Take back: … → …" for each already blocking; a row is the click the
table takes (`Interaction::toggle`), the blockers page and the attackers stay,
and the ordinary confirmation still sends.

**A creature pressed before its defender.** In a five-seat
Commander game three players' attacks went to the same player, whom none
of them had picked (reports 01a27b18b198, 01a27b283da7, 01a27b2b9c9b). The
record settled it: the declarations already named that seat on the wire.
A declaration starts aimed at the engine's first defender, which at a
table of several opponents is the first of them in seat order and nobody's
choice. The players pressed the creature and then the planeswalker or
player meant for it; the press only moved the aim, so the creature stayed
at the first opponent, and two creatures pressed in turn with a defender
after each went one defender late each. A seat's plate refused the press
outright, and a seat's tab moved the camera to that seat instead, a
sudden change of view in the middle of the declaration. Now
`interaction::attack::Lead`
holds the creatures sent at an aim the player did not choose, and the next
defender chosen takes them there, through `attack::aim`, the one door
every way of choosing goes through: a planeswalker or battle on the table,
a seat's plate or tab (`Interaction::toggle_player`, which aims during an
attack as it targets during a spell, so the tab leaves the camera home),
the list's *Aim* row and the aim keys. Aiming first works as it always
did: a defender chosen with nothing waiting is the aim, and creatures sent
at it wait for nothing. A creature a defender took is placed and waits no
longer: the next creature waits anew, and a defender pressed before any
new creature is the aim and moves nothing already sent. A placed creature changes defender when it is
pressed again where the aim now is (report 24's re-press). The aim key
(`C`) walks to a defender a step at a time, so a run of its steps is one
choice and carries what its first step took to where the walk stops; a
press on a defender, or a creature sent or withdrawn, ends the run. With one
player to attack the first aim is a choice already
made and nothing waits, so a duel declares as before, report 24's re-press
included. A lead the rules keep from a defender (`AttackLimit`) stays
where it is and waits on. Undo takes a carried lead back with its aim, and
the same question asked again (a re-sent view) keeps the draft, aim and
lead with it (`Interaction::new_keeping`), where it used to put the aim
back on the first defender unannounced; once the declaration is sent
(`Duel::submit` marks it, `Interaction::mark_sent`) the same question is a
new one and starts empty. Pinned by `interaction::tests::attack_lead` and,
through the real `pointer`, `input::tests::combat`'s
`at_five_seats_each_creature_attacks_what_was_pressed_after_it` and
`an_attack_re_sent_keeps_its_draft_until_it_is_sent`.

With one player to attack (a
duel, or the last opponent standing) a creature pressed before a planeswalker
stays at the player, and pressing it again moves it (report 24). At a
table of several, a creature sent and confirmed without any defender
chosen still attacks the first opponent in seat order; a creature
pressed again where it now goes is withdrawn; and while an attack is
declared a seat's tab aims instead of visiting, so a parked board in
Spotlight or the Focus ring is reached by the seat keys (`F`, `⇧F`) then.

**The three action dialogs read alike.** Use the same layout for targets, attackers and blockers so that
the answer stays in sight as a row wraps.

- **A chooser that wraps stays in its panel.** The answer row wrapped
  without a width of its own, so the layout measured it as one line and
  sized the panel to that; the panel grows up from the shelf, so with six
  attackers the last line hung out of its foot over the shelf's own answers
  ("Declare attack", "None") and hid them. `drawer::chooser` now spans the
  panel (`a_chooser_that_wraps_stays_inside_its_panel` lays it out).
- **Chosen is drawn, never written.** The target picked, the defender or
  attacker in aim and the seat a target list is filtered to wear the taken
  row's candle edge and wash (`ChoiceOption::chosen`), as a picked row
  always did; the three dialogs wrote `[x] ` into the label instead, and
  the seat filter said nothing about which seat was in force.
- **One page, one pair of arrows.** `choices::Page` is the one reading of a
  page for targets, attackers, blockers and damage (an asked page past the
  end is the last one everywhere), and `choices::page_arrows` the one pair
  of arrows, worded "‹ Back" / "More ›" in all four (two said "←", "→").
- **Captioned groups in all three.** The attack list stood in captioned
  groups (Players, Creatures); the block list ran attackers and blockers on
  in one wrap and now stands under Attackers and Blockers (with the page's
  range, as the attack list's creatures); a long target list stands under
  Targets, its seat filter under "Show the targets of" (the seats' chips had
  read as the list's seat rows said twice).
- **The commit leads.** The combat shelf's first answer wears the candle,
  and it was "Aim next" even where one defender or one attacker left it
  nothing to aim at. The commit ("Attack", "Block") now leads once
  something is declared, "Aim next" stands only where there are two or more
  to aim at (its key `C` moves the aim wherever there is one), then "None".
- **Words.** The incoming tally says what its number is: "steady 1: 1
  attacking, 2 damage unblocked" (it read as two creatures). A target list
  names the chosen targets only where the page does not show their row.

The board model also builds a text chip row per seat (`board::TokenChip`,
`12× 1/1 Soldier · 3× Treasure`) and a one-line threat read
(`ThreatSummary`: power ready, blockers, open mana, cards in hand), meant for
an unfocused pod at eight seats. **Neither is drawn** — measured for #210,
nothing in `baylee-client` reads either.

### Combat and table panels

Combat arrows use the projected life-value anchor from the seat identity,
including opposite seats and camera rotation. Object defenders still use the
actual card position. Their continuous warm core, soft halo and moving current
keep attack and block paths readable without hiding card faces.

`client-core::strike::between` reads damage-step edges, using the previous
battlefield so creatures killed by that damage still participate. A first
snapshot and repeated snapshots are silent. `combatfx` sends a tapered gold
arc for first strike and an amber one for normal damage. Reciprocal strikes
pass on opposite sides. The impact ring and sound coincide with the arriving
tip. The lunge holds the visible combat poses through contact before letting
the cards glide home or into a pile. The camera stays put.
Only confirmed hits emit sparks and lifelink can send light back. Each batch
draws up to 24 strikes within a shared limit of 64 live effects. Reduced
motion keeps a stationary fading ring. Sound respects the player's preference.

The stack, zone dialog and ability menu share the table's dark surface and
gold accents. The stack's plus/minus button animates a clipped, scrollable body;
its title and count remain visible. Its fold progress survives HUD rebuilds.
The zone dialog opens at 1020 × 738 logical pixels, fitted to its band, and
its entrance does not restart when filtering or receiving artwork. A question
opens it where its kind was last put, else in the middle of the table
(`zones.md` §"The zone dialog"). The stack panel leaves that middle fixed, with
equal space on both sides when the window allows.
Since the panel moves freely (0.4.1) the rule is the window's centre unless
the sheet would cover the panel (reports 01a266f2, 01a2667b: a trigger order
and a stack target browser stood left of the centre beside the panel). In its
column on the right edge the panel narrows the sheet evenly from both sides,
so the centre holds (`stack::stack_clearance`). Wherever else the player put
it (`stack::placed_panel`, the room it is clamped to at every read, top down
to the most it may grow), a sheet it would lie under steps sideways by the
least that clears it, 12 pixels off the panel and the window's edges, and
keeps its size (`tray::step_aside`); where neither side has that room it stays
centred over the panel. A sheet opened by hand keeps the place the player gave
it. Asked when the sheet is built, not every frame: the panel dragged over an
open sheet moves nothing until the sheet is next built.
The ability panel has a 440-pixel maximum width and high-contrast keycaps.
Where the printed text has not arrived, a row draws its **cost** and its key
and leaves the words empty. Use the printed text in the client language
with English as fallback. A category made up by the client could give one
card two different wordings.

Hand hover raises a card by 12 pixels through the existing touch spring and
keeps that card in front. A known draw travels face down from the library to
its measured hand slot and shows its face as it settles. A hand card seen
entering a public graveyard or exile travels to that pile. Flying creatures
hover and bank through their motion target. Inverse-parent transforms keep shadows flat on the
table while they bank and tap. Losing flying restores the original contact
shadow. Inspection and reduced motion stop the idle banking.
