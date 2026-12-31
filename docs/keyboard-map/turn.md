# Combat and automatic passes

[Documentation](../README.md) › [Controls](../keyboard-map.md)

**What this is.** Keys for declaring combat and deciding where to stop. **For** players and input developers.

**In short.** Check the proposed attackers or blockers before confirming. A pass preference for priority must leave the other questions to you.

## Combat

Combat is the one choice where clicking a creature is not enough — the engine
also asks *what* it is attacking (CR 508.1b), and only it knows which
planeswalkers are legal defenders. So the client carries a **focus**: the
thing the next declaration will be pointed at.

- With one legal defender (the usual two-player game with no planeswalkers)
  the focus starts on it and there is nothing to aim. The prompt bar says
  nothing about aiming and the key does nothing.
- Otherwise `C` walks the defenders and the prompt bar says
  `Aimed at <name> (2 of 3)`. A pointer can skip that: tapping a
  planeswalker — or, when blocking, tapping an attacker — aims at it directly.
- Tapping a creature then declares it *against the focus*. Tapping it again
  calls the declaration off.
- `Space` sends what stands; `O` sends nothing at all. Both are real answers,
  and the step does not end until one of them is given.
- **`Space` is refused while nothing stands**, and the prompt bar drops its
  button with it, so the two answers left are the two that do something.
  `Space` is *also* "pass priority", which makes it the key a player presses
  in a rhythm to walk a turn forward — and the attack step arrives inside
  that rhythm. The next press in it answered the question with "no
  attackers": the step spent, a 2/1 left untapped against an open opponent,
  nothing on the prompt bar and nothing on the wire to take back. Declining
  now costs a key of its own, which is the repair — the press that declines
  is no longer the press already being made. The refusal is conditional on
  there being something to lose: a declare-attackers step with no legal
  attacker answers to `Space` as it always did. It is the same hazard the
  sheet holding a `ChooseCards { min: 0 }` closed by keeping this key for
  ticking a row; `input::committed_answer` is the combat half.

## Automation

Two independent things, both stored per account:

- **The phase rail** — one button per step of the turn, per side of the
  table. It was a strip across the top of the window and is now written on
  each seat's own mat: the twelve steps run along that seat's shelf, on the
  edge of the mat that reads as *above* the board from where the local player
  is sitting (`hud::seatbar`, `client-core/src/seatbar.rs`).
  A lit step means "ask me here", a dim one "skip", and a red one "ask me
  here even while skipping ahead": `Tab`, `⇧Tab` and "Skip turn" run past a
  lit step and stop at a red one, and so does passing through opponents'
  turns. An `F6` or `F7` hold runs past it
  too: the engine keeps those and does not ask. Each press moves a step on:
  dim, lit, red, dim. The untap row is dim and answers nothing, because no
  player receives priority there (CR 502.4). A fresh account starts on
  `Standard stops`. The two main phases and both declarations are stops
  on either turn. On another player’s turn the end step is a stop too.
  Your main phases and their end step start red. Keep a saved rail.
  Four **presets** write the whole rail at once, and only
  `Standard stops` has red steps —
  `Stop everywhere`; `Skip the quiet steps`; `Standard stops`, which is that
  default said out loud; and `Competitive stops`, which keeps both of your
  own main phases, both declarations on both turns, and the end step of an
  opponent's. None ever skips a row where *this* seat is the one declaring:
  a skip is `DeclareNoAttackers` / `DeclareNoBlockers` there, not a pass, and
  a preset that skipped a declaration step would be answering it.
- **`AutoRules`** — five switches (`prefs::AutoRules`): pass a window that
  offers nothing at all (off by default); pass through opponents' turns
  (priority only, never a block; off by default); pass whenever something is
  on the stack (`pass_stack`, off by default); answer "no
  attackers" when nothing can attack (on); the same for blocks (on). The
  second and the third are also **the shelf's two switches** (below).
- **Priority holds** — `F6` and `F7`, and the only automation that lives in
  the *engine* rather than in the client. The rail and `AutoRules` answer for
  a player who is still being asked; a hold tells the engine not to ask, which
  is what makes it fast enough to matter on a long stack and what makes it
  binding on a client that has been closed and reopened.

Three things about holds are load-bearing. Every one of them **cancels
itself** (`PriorityHold` in `crates/baylee-engine/src/choice/automation.rs`): `F6` ends
when the stack empties *or* when anything is added to it, because the moment
somebody responds to what was being let through is exactly the moment a player
wants the question back. A hold that could outlive its reason is a hold that
loses a game quietly, which is why neither key starts one that lasts.

Both keys **cancel** a running hold rather than replacing it, so a player who
has stopped being asked does not have to remember which key did it. And a
running hold is **drawn**, in the middle of the shelf and exactly where a
question would have stood: the sentence says the seat is not being asked and
the single answer beside it is the way out. Without that the state would have
no symptom at all — the shelf is empty because the seat is not being asked,
which is exactly what an idle turn looks like. The **autopilot** is drawn by
the same pair of lines, because to a player the two are one state ("you are
not being asked, and here is how to be asked again"); the difference is the
key cap, which only the engine hold wears, `F6` and `F7` being the keys that
cancel a hold and not a run of turns the client is playing out.

Unlike every other answer, a hold is sent while this seat is **not** the one
being asked; the engine accepts an automation setting from any seated player
at any time (`Engine::apply` handles it before the "who is being asked" gate),
and without that a hold could be set but never taken back.

That is also why the decision clock is anchored to `Session::decision_seq`
rather than to `Session::seq`: a hold produces a frame without moving the game,
and a clock counting frames would restart on every press of `F6` at the other
end of the table. Nobody but the seat being asked may wind its clock.

### The shelf's two switches

At a large table you may have to pass many times in one turn. Two
switches stand at the shelf's right end for as long as this player has a seat
in a live game, asked or not (`hud/ledge/switches.rs`):

- **Auto-pass turns** (de *Züge automatisch passen*, a fast-forward mark):
  `AutoRules::skip_opponent_turns`, the same switch as *Pass through
  opponents' turns* in Settings › Gameplay, so a press on either is one
  write and the other redraws. On another player's turn it passes priority;
  this seat's own turn is untouched, and a red rail step still asks, as it
  did. With another side's spell or ability on the stack it asks, as it did.
- **Auto-pass stack** (de *Stapel automatisch passen*, the layer-group mark
  with a small fast-forward): `AutoRules::pass_stack`, its own row in the
  settings. Whenever this seat gets priority with anything on the stack,
  whoever's it is and on any turn, it passes. It is the one pass a red step
  does not hold, because a red step names a step and the step's own window,
  with the stack empty, still asks; and a cleanup window with a trigger on
  the stack is a stack like any other.

Both stay on until pressed off (they are the account's, like the rail), and
each draws its state: a lit ground, a candle ring twice as wide and a candle
mark when on, a quiet mark when off. They are icons, and the tooltip says the
name, whether it is on, what a press does and what the order is. A mouse is
answered on the **press**, before the orders act on that frame; a finger when
it lifts, because a hold asks for the tooltip.

Each has a row in the keymap (`Action::AutoPassTurns`,
`Action::AutoPassStack`), without a key, as `Friends` has: a stored keymap
from before reads as it was and gives neither a key, and a player binds one
in Settings → Keys. The key then stands in the switch's tooltip.

Why they are safe to leave on where a hold that outlived its reason was not:
they answer **only a plain priority window** (`Pending::Priority`) and
nothing that is a decision. Declaring attackers or blockers, targets, modes,
a "may", the mulligan and its bottom, a discard, the order of triggers, a
number, a card, a player, a colour or a pile is asked exactly as before
(`automation::shelf_switches`, an exhaustive match over the engine's
questions, so a new kind of question does not compile until somebody says
which side it is on). Nor do they pass a payment window (a miracle, a tax),
a run's equipment resolving, a stack stop the player marked, or under a plan
of taps in flight. The engine holds (`F6`, `F7`) are unchanged and still
cancel themselves; the switches are the client's and never reach the wire.
Together, the two leave a seat asked for its own turn's empty windows, its
red steps and its decisions.
