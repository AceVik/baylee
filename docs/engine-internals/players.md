# Players, teams and table modes

[Documentation](../README.md) › [Rules engine](../engine-internals.md)

**What this is.** The **normative** rules for opponents, shared turns,
victory and departure. **For** anyone adding a table mode or a rule that
depends on who is still playing.

**In short.** Ask the game who counts as an opponent. Sharing a turn,
sharing a win and seeing a teammate's hand are different decisions.
A player leaving can change control before the next question.

## Sides and opponents
A seat carries a `team` from the preset. `GameState::side_of` answers which
side it plays for — its team, or itself when it has none — and `Side` is an
enum rather than an `Option<u8>` so that two teamless seats cannot compare
equal. Every rule that says *opponent* (CR 102.3) asks
`GameState::is_opponent`: who may be attacked and whose planeswalkers, "each
opponent", "target opponent", hexproof (CR 702.11a — a teammate may target
it), "during an opponent's turn", Teferi's sorcery-speed lock, Ashiok,
Opposition Agent, an opponent's graveyard. Rules that say *each other player*
— a draw offer, a symmetrical effect — deliberately do not, because a
teammate is not an opponent but is certainly another player.

In ordinary games `game_result()` counts the
distinct sides still standing, so one side left is a win and none is a draw.
The winner is a `Victor`. A team wins as a team
however many of its members died getting there (CR 104.2c);
`Session::winning_seats` turns one back into the seat list `GameEnded`
carries. `GamePreset::validate` refuses a table where every seat shares a
team, which would otherwise be over at the first state-based-action pass.

`team` is deliberately absent from `snapshot_hash`: it is preset-constant, so
it can tell no two states of one game apart. Ordinary teams keep individual
turns and life totals. `HouseRules.two_headed_giant` selects two teams of two
with shared turns, life and poison.

### Star

Star is a house rule for five seats in a circle. Seat `i` has exactly two
opponents, `(i + 2) % 5` and `(i + 3) % 5`. Leaving the game never moves a
seat. The two neighbours are other players with sides of their own. They
may target through hexproof, receive no teammate privileges and cannot be
attacked. Attack options follow the opponent, the controller of a
planeswalker or the protector of a battle (CR 508, 802). Each seat takes
its own turns and keeps its own life and poison totals.

After loss prevention and replacements, `after_departures` checks the whole
batch of simultaneous losses once (CR 704.3). A concession or a loss by
effect also completes a batch. Every survivor whose two original opponents
have left wins immediately, even under a prohibition on winning (CR 104.2a).
One winner gives `Victor::Player`, several give `Victor::Seats`. The latter
records membership directly, independent of teams or who is still in play.
No survivors means a draw. An explicit win, including one replacing a draw,
still follows CR 104.2b. A draw by agreement needs every remaining player.
The first decision stands.

Only a specialized game has `VariantState`. Star needs just a tag. Setting
it uses no randomness. Checkpoints and forks retain it, and only its
presence adds bytes to the state and loop hashes. The ordinary game has
the same hashes at every rules revision as before.

### Traitor

Four to eight individual seats each get a card. Stream 9 of the game
generator shuffles them, leaving play and each seat's mulligan stream
alone. Only the Baron starts face up, at twice the format's starting
life. The other total defaults to the format's. Both and the truce
belong to `TraitorSettings`.

The people, including the hidden Traitor, play against the Baron. For
three rounds by default, neither side can attack or target the other or
its permanents. This follows control and leaves untargeted effects alone.
Crossing the original starting seat in normal turn order counts a round,
including skipped turns and excluding extra ones.

The Traitor can turn up at instant speed. One private priority offer per
choice destroys a nonland permanent or counters a spell or ability. A
choice is compulsory if there is one. The choice and reveal take effect
together without targeting or going on the stack. The Traitor joins the
Baron's side, including for the truce. They take separate turns and can
block for each other. The Traitor adopts the Baron's life without a
gain or loss event. A lock on the Baron's life protects both players.
A lock on the Traitor's life leaves the Baron free to change the total.

An engine hold for empty windows lets every face-down seat decide
locally. Otherwise the stop itself could identify the Traitor. Other
holds and per-ability yields follow the same rules for all seats. A
reveal alone causes neither an automatic client stop nor a model wake.
When the game ends the public table names the dealt Traitor, even on a
draw. This final disclosure has no effect on play. On an agreed draw
or an endless loop the driver copies its result to `game_end` for that
view alone. The hash keeps the original empty field in those two cases.
Draws by effect or simultaneous losses still enter the hash.

If the Baron leaves first, the hidden Traitor turns up and continues
with their own board and life. If play continues,
the Traitor can destroy one nonland permanent or counter one spell or
ability at their first priority, at the same speed as a voluntary reveal.
Using the action or passing that priority ends the opportunity. Closing
a mana payment window does neither. No hold or yield passes the action.
Only the Traitor
can then win for that side. Otherwise the Baron wins with the Traitor,
even one who left early, when the last loyal Peasant leaves. The loyal
Peasants win when the Baron leaves after a voluntary reveal or when
neither the Baron nor the forced Traitor remains. With neither side
left there is a draw. A batch of simultaneous losses counts once.

The fork audit refuses a Traitor table before copying the state. Its
sampler replaces hidden cards but cannot safely replace a private role
and decisions derived from it.

### Hidden teams

The host sets the team sizes and X. Stream 10 shuffles the team numbers
across individual seats. Only the engine knows the deal. Once everyone
has kept, stream 11 chooses one of each player's top X cards. These
streams leave the opening hands, turn order and ordinary shuffles alone.
Neither the team nor the chosen card can be sampled by a simulation fork.

The engine remembers the objects still in the library from that group.
Each shuffle, including shuffling cards back from the top, binds the team
again among as many cards at the new top as remained. A search counts
its finds after placement, even when it shuffles before placement. No
find reveals a team, whatever its destination. With no places left, the
next top card carries the team. A separate draw limit ensures the team
is known by draw X even if other cards were put on top.

Drawing the bound card, milling it or exiling it from the library turns
up just that player's team. The draw stays private. A replaced draw
counts only if it actually draws. Every face-down player is everyone's
opponent, even when the sizes and face-up teams make their team plain.
Only hand sharing may use that deduction. Two face-up teammates cease
to be opponents and keep their own turns and life totals.

After a batch of losses, the engine checks the actual teams still in
play. A sole remaining team wins immediately, including its players who
left. A departure itself never reveals a team. Every team becomes public
when the game ends, even in a draw. The private snapshot hash covers the
deal and the binding state. Neither enters a view digest. The loop
detector compares only revealed teams, so a change of binding can
neither cause nor delay a stop.

### Emperor

The six seats form two teams with individual turns. `is_emperor_game`
governs formation, combat, deployment and team loss. `limits_range` selects
official range. Only then does `Influence` freeze the living ring before
each turn. Wide range uses the ordinary team result and loop paths.
The [Emperor inventory](../play/emperor.md) lists the routes that limit an
instruction to its controller's range and the families refused at setup.
The combat step chooses one defender before priority. Deployment uses
the regular grant, cost, stack and control layers.

### Archenemy

The host chooses one chair against two or three allies. This house variant
omits schemes and uses individual totals even with Commander decks. The
archenemy takes the first turn and draws. Choosing the starter consumes
no random number. Only this variant hashes its turn group bookkeeping.

Under CR 805 the first living ally leads the group. The archenemy declares
mulligans first. Redraws wait for the other team. Each nonempty hand gets
the same opportunity to act under CR 805.3b. Only its owner sees which
cards qualify. The allies may answer in any order. Each player draws, plays
lands, spends mana and loses independently. A team passes only after all
its living members pass in succession. Its primary orders the team's
triggers and makes one attack or block declaration. A controller chooses
which active player a singular effect means. An extra or skipped turn
applies to the whole team. Combat payments come from each controller in
order. A declined declaration returns reversible payments.

An ally leaving hands the lead to the next living ally if necessary.
Eliminating the archenemy wins for the original allied team, including
members who left (CR 104.2c). Losing both sides at once draws the game.

### Two-Headed Giant totals

Both player states mirror the same life and poison totals. Apply replacement
effects to the affected player and attribute damage, gain and loss to that
head. Mirroring the result does not create a second event. For each commander,
sum combat damage dealt to either head. Both states mirror that total
([Wizards format rules](https://magic.wizards.com/en/formats/two-headed-giant)).
Check defeat for the whole team,
including a concession or the fifteenth poison counter. The variant is
opt-in so historical games with ordinary teams keep their own rules and
state fingerprints.

### Two-Headed Giant priority and step triggers

The lower seat of each team is its captain. `turn.active` names the active
captain. `GameState::is_active_player` recognizes both heads for timing,
land plays and abilities that say "your turn". Hands, mana pools, land
allowances and first draws are per player. A control effect on one head
covers both heads (CR 805.8).

The engine serializes team priority through the usual single-seat questions
(CR 805.5). The captain goes first. A pass lets the partner act, and two
successive passes hand priority to the opposing captain. An action resets
the pass count and returns priority to the actor, so even a partner who
passed earlier may respond. Four consecutive passes resolve the top of
the stack or end the step. `apnap_player` and `apnap_distance` put both
active heads before both opponents, with seat order within each team for
simultaneous choices (CR 805.6).

One `StepChanged` event represents the shared step. `trigger::shared_step`
binds a step ability that refers to "that player" separately to each
qualifying head (CR 805.4d). The stack records that head as `EventPlayer`.
The condition at collection, its recheck and the resolution read the same
player, even when the ability's controller is on the other team.

## Custom modes

The host can switch on [table modes](../protocol/rooms.md#table-modes) beside the
game type. Their rules live in the engine. A game without
[Planechase](../play/planechase.md) has no planar deck, draws no random
numbers for it and writes nothing for it to the state hash.

### One planar deck for the table

The preset lists the planes in card order. Setup admits their rules in
that order and shuffles the deck with the table's stream after all the
libraries. Only `GameState::planar` holds the shuffled order. It contributes
to both hashes. A simulation fork sorts the remaining cards and deals
them again from the policy seed. It keeps the face-up plane and each
player's roll count.

After the last opening-hand action the starting player turns up the first
plane. The journal's `Planeswalked` has no `from`, so no arrival ability
triggers (CR 901.5). The face-up plane is an object in its controller's
command zone. At the start of a turn it passes to the active player. When
its controller leaves, it passes to the next surviving player in turn
order before anything leaves with the departing players. Both transfers
keep the same object and its counters (CR 311.5, 901.15b).

Star, Traitor and Hidden Teams can use that same deck, with or without the five
starting lands. Each seat has its own turn, plane control and roll
price. On departure the plane passes in turn order regardless of
alliances (CR 901.6, 901.15b). In Star an opponent on a plane is one of
the two opposite seats. In Traitor the public sides apply, including
to chaos. The truce still bars targets across sides and leaves effects
on each opponent alone. A roll tells the table only the roller and
the die face. It never turns up a role.

In their main phase with priority and an empty stack, a player can take
the granted action `PLANAR_ROLL`. Its generic cost counts the rolls that
player has paid for this turn, including the free first roll. Abandoning
payment returns reversible mana activations. A roll an effect calls for
does not raise the price. Each roll takes one draw from the table's
stream. The die has four blanks, one chaos face and one planeswalk face.
The roll has no numerical result (CR 901.9).

Chaos triggers the plane's own ability under the planar controller.
The planeswalking ability has no source and belongs to the roller. Both
use the ordinary trigger queue and stack. When the walk resolves, the
planar controller puts the old plane under the deck and turns up a new
object, even with just one plane. Effects lasting until a player
planeswalks end here. The old plane's last abilities hear its departure
and the new plane's abilities hear its arrival in the same trigger scan.

When an effect reveals planes for their chaos abilities, each gets a
temporary source object (CR 311.7). It stays out of the command-zone
list and contributes no static abilities. The deck stays intact during
the choice. `planar::put_back` checks the chosen group against the top
cards before putting them underneath in the chosen order. A simulation
cannot fork during this choice.

In Two-Headed Giant the captain holds the plane. Both heads can roll,
each at their own price. A plane's static ability applies to both heads.
Naya's unlimited land plays continue after the turn counter fills.
The counter stays full, so walking away restores the ordinary limit
without giving either head a fresh land play. A sum of finite bonuses
never grants unlimited plays.
For the limit on triggered abilities and the size of the shared deck see
[where the table departs from the rules](../play/planechase.md#where-a-table-departs-from-the-rules).

## A player leaving the game (CR 800.4)

`sba::eliminate_player` follows CR 800.4a in order:

1. Everything the leaver owns leaves the game. It leaves without
   `move_object`, so `eliminate_player` invalidates the projection itself:
   what stays may have counted it, as Pyrogoyf counts the card types among
   cards in all graveyards.
2. Every `GainControl` effect for them ends, so what they took goes back to
   whoever controls it without them. A Gilded Drake'd creature goes back to
   its owner. Under a later thief it goes back to the earlier one. Their
   control of a player ends too, both ways the engine keeps one as an
   effect: Opposition Agent's `SearchTakeover` hold on a searching player
   (CR 724.2), and Mindslaver's control of a player's next turn
   (`GameState::turn_controls`, CR 724.1), waiting or under way, whether
   they are its controller or the player it controls. A search they were
   making for somebody else when they left goes back to that player, with
   the same cards and limits, to finish as their own search (CR 723.5).
3. What a permanent of theirs held "until it leaves the battlefield" comes
   back (CR 610.3, `GameState::return_what_departed_hosts_held`): their
   permanents left without a move, so this is the one departure
   `move_object` does not see. If they were the monarch, the crown passes
   as they leave (CR 726.4, `GameState::monarch_leaves`): to the active
   player, or, when the leaver is the active player, to the next player in
   turn order still in the game, and to nobody when nobody is left. It
   passes through `set_monarch`, so Palace Jailer's exile ends if the heir
   is an opponent of the player who exiled.
4. `sba::exile_what_the_departed_control` removes what they still control:
   an ability or a copy of a spell on the stack ceases to exist, and
   everything else is exiled through `move_object` with
   `Cause::PlayerLeft`. That leaves what they control by default: a creature
   they reanimated out of another player's graveyard, a spell of another
   player's they cast.

`every_card_that_controls_a_player_has_a_departure_rule` reads the Oracle
text of every implemented and partial card and fails the day one controls
a player some other way than the three it knows: Opposition Agent's search
takeover, Mindslaver's `Effect::ControlPlayerNextTurn`, and Word of
Command's `Effect::ControlPlayerPlayCard`, which is no effect a departure
has to end, since it is read off the play under way at every decision
(`Engine::controlled_actor`) and is gone with it. Step 2 then has to end
the new one as well.

A turn control waits through every turn its player does not take, other
players' and extra turns among them, and through a turn of theirs that is
skipped, which never begins (CR 724.1b). As the player's turn begins,
`Engine::begin_turn` stamps the control with that turn's number
(`PlayerTurnControl::began`); `controlled_actor` reads it only during the
turn it was stamped with; and the next turn's beginning ends it, whoever
takes that turn, the player's own extra turn included ("the effect doesn't
end until the beginning of the next turn", CR 724.1). Of two waiting for
the same player, the later works (CR 724.1a). Keyed on turn numbers alone
it was dropped once two turns passed before the player's (seat 0's on seat
3's, at four seats, or after its controller's two extra turns) and lasted
on through an extra turn the player took right after
(`player_control_tests`).

CR 800.4c is the same rule seen later. A creature the leaver reanimated,
which somebody else had taken until end of turn, is exiled as that effect
ends. The same function does it, from `run_machine`'s step 0a, whenever the
refresh found the effect table changed and someone has left. That comes
before the game-over check and before `sba::run`, because this is not a
state-based action. Effects that end at the end of combat, as a turn or an
untap step begins, or as their source leaves are all followed by that pass
before anybody gets priority. So are the "until end of turn" ones: the
cleanup step's check is that pass, inside the step, so the exile is stamped
in the cleanup step. It is not a state-based action, so by itself it opens
no window. A trigger it causes does (CR 514.3a).

The residue is a resolution: an effect that ends in the middle of one exiles
at the next pass, not inside the resolution.

CR 800.4b has four doors. A `GainControl` effect for a player who has left
applies to nothing (`layers::apply`), and neither `gain_control` nor a
resolution's `CreateContinuousEffect` registers one. A search is never taken
over by a player who has left. A card put onto the battlefield "under your
control" by a leaver's resolution stays where it is. Check the recipient
of tokens and spell copies too.
