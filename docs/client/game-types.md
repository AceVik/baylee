# What changes with the game type

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The seat labels, information and special actions of a table. **Normative.** **For** players and developers.

**In short.** A seat can belong to a team without showing you which one. A role, an offer and a shared hand each come from the view. Never infer one from another.

In Hidden Teams the seat bar shows a question mark until that player's
team turns up. This applies to your own seat and to an administrator too.
The game menu offers hand sharing, requests and answers for the pairs
the host allows and shows cards shared with you. A sharing permission
never changes who is an opponent. The result lists every team's members.

At a Traitor table the seat bar shows your card and the face-up cards.
An administrator watching with all hands shown sees every role. Switching
to the spectator view hides the private roles too. When the game ends,
everyone sees every role, including in the last frame of a replay. The
result names the Traitor even if the card stayed down throughout play.
Star keeps both neighbours on the board as neutral players.

In Archenemy the ring seats the archenemy opposite the allied row.
The step lights follow the living members taking the turn together.
Seat labels identify the players who declare attacks and blocks.
The hand, mana window and life counter still belong to each player.
Each nonempty opening hand gets a chance to act or pass. The automatic
pass for empty priority windows is off at this table, so a pause cannot
identify a hand with a response. Explicit passes and stops still work.

In [Emperor](../play/emperor.md) each row has a crown between two shields.
The seat bar marks legal defenders while you choose attackers. Seat hints
explain wide or official range. Select a ready creature to find deployment,
confirm the activation, then choose a teammate. Mouse, touch and controller
use the same ability and target choices.

The priority row opens the granted-actions sheet. Pick a permanent,
spell or ability and confirm the reveal in one action. When the Baron
falls and forces your reveal, the same sheet offers one action at your
first priority. It expires on use or on passing. The client always stops
for this offer, including during a batch. A voluntary reveal alone
never holds up an automatic pass. The same goes for a planar roll at
any price. Either action stays available while you have priority.

Only the hidden Traitor has the eye switch *Keep the reveal ready* beside
the pass switches, even while the table waits for someone else. On a
phone it is with them in the menu. It starts off each game. Turn it on
to stop whenever the client receives a reveal offer, even while skipping
ahead or passing the stack. Others can see the table waiting for you.
Engine holds and yields can still pass before the client gets an offer.
The switch stays on this device for this game alone. As with the other
switches, you can bind a key in Settings.


## Keeping the seat’s view

For Duel, Free for All, Teams and Two-Headed Giant, start with the
[seating rules](../client-lobby/create.md) and [team controls](../client-lobby/teams.md).
Use [`GameType::rules`](../../crates/baylee-core/src/preset/game_type.rs)
for seat bounds and combinations. `initial_teams` seeds a new table only.
Never resize a joined room to fit a draft.

Read roles, team marks and granted actions from the current view. An
observer who changes perspective must lose the old perspective’s private
labels. The [pass controls](../../crates/baylee-client-table/src/hud/ledge/switches.rs)
test the role and reveal state on this view. Keep `keep_reveal_ready`
on the live duel so a new game cannot inherit the last game’s choice.
