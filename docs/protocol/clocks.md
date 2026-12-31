# How long a seat can take

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** limits and timeout behaviour.
**For** clients, seats and engine hosts.

**In short.** Count down from the time the engine reports for a question.
A decision timeout answers once. A lost connection starts a separate
window for taking the chair back.

## How long a seat has left (view version 25)

The decision clock has run since the engine moved into a process of its own,
and until now it reached no seat at all. On the default preset that means a
player saw nothing for ten minutes and then lost a decision in silence.
`PlayerView::decision_remaining_ms` is the number, and three decisions about
it are worth more than the field is.

**Relative milliseconds, not a deadline.** An absolute instant would make the
client's own clock a rules question: a seat whose machine runs a minute fast
would draw a minute it does not have, or lose one it does. A client counts
down from the number and takes the next view as the correction, so the only
thing that has to be right is the host's own arithmetic.

**Public.** Every seat is told the awaited seat's remainder, not only the
seat on the clock. A table where one player is running out of time and nobody
else can see it is a table where the pause reads as rudeness rather than as a
clock. It is read with `PlayerView::awaiting`, which names whose remainder it
is, exactly as `owed` is above. The opening mulligans are the one exception:
every deciding seat is on its own clock then, and each is told its own
remainder and nobody else's (below).

**`None` is six situations wearing one answer**: nobody is being asked, this
seat has kept while others still decide their mulligans, the table is
`untimed` (`decision_timeout_secs` at zero — no number because there
is no limit), the table has not opened yet (no clock runs before the curtain,
below), the awaited seat is an AI chair, or the awaited seat is on the
**stand-in** clock rather than the decision clock. That last one is the one
worth stating: its socket is gone, so it is not deciding at all, and a
countdown drawn against it on everybody else's screen would name the wrong
thing happening. Zero would be a seat with no time left, which is why the
field is an `Option` and not a sentinel.

### Every seat's clock, at every seat

Every player's plate shows, to every player, the time that player
still has. `decision_remaining_ms` cannot carry that, because it names one
seat — the one this view waits on, which during the opening mulligans is this
seat or nobody — so a seat that had kept never saw who was still thinking.
`PlayerView::clocks` is a list of `SeatClock { seat, remaining_ms }`, in seat
order, one for every seat on a decision clock now: during the mulligans every
seat still deciding, from turn 1 on the awaited seat. Same numbers, same
rules, read in one place (`Session::running_clocks` →
`Session::decision_remaining_ms` per awaited seat): relative milliseconds
from the moment the view was built, and no entry wherever that seat's own
number would be `None` (an AI chair, an untimed table, the stand-in window,
the curtain still down). Public, as `decision_remaining_ms` is: who is
deciding is already on the table (`awaiting`, `deciding`). Socket views only;
an agent's view carries none.

Additive: `#[serde(default, skip_serializing_if = "Vec::is_empty")]`, so an
older client ignores it, a newer client on an older engine reads it empty,
and `VIEW_VERSION` stays 55 (the wire-shape pair is re-recorded).

### Why the number is handed in rather than read

`baylee-gamehost` may not read a wall clock. The rules kernel is
deterministic and a session that timed itself would replay differently on
every machine, so the one value here made of elapsed time arrives from
outside: `EngineRunner` resolves it and `Session::set_decision_remaining`
stores it, per seat, **with the `Session::asked_at` it was true of**: the
`decision_seq` at which that seat was asked the question it owes.

That anchor is the whole of `Session::decision_remaining_ms`. A reading only
describes the question it was taken for, so once the question has moved the
reading is discarded and the seat is given the table's whole allowance — a
question just asked has had no time taken off it. Without that branch the
first view of every new question would carry the previous question's
leftovers, and a seat would be shown four seconds to answer something it was
asked a moment ago. It is anchored to a count of questions and not to a
timestamp for the reason that counter exists at all: it counts *questions
asked* rather than frames sent, so an opponent's priority hold cannot wind it.

An expired decision clock cancels a cancellable cast or automatically
assigns the rest of the current creature's combat damage. The session
finishes consecutive shares of that division only, keeping each accepted
answer in its record. Ranked uses these two actions for their respective
questions. Its other decision and disconnect deadlines use the ranked
forfeit policy.

### Every seat is asked its mulligan at once (view version 32)

Before turn 1 every seat owes its own `Mulligan`, and later its own
`MulliganBottom` (`Engine::awaited`, `Engine::pending_for`), and a pump sends
each socket seat its own `ChoiceRequest` at the same time. The house answers
its chairs first, so an AI chair keeps while a human is still deciding. Each
seat is on its own clock (`EngineRunner::clocks`, one per awaited seat), and
the anchor is per seat for exactly this window: one seat's keep moves the game
without asking any other seat anything new, so a clock anchored to the shared
`decision_seq` would restart every other seat's deadline at every keep.
`Session::asked_at(seat)` moves only for the seat that answered and for a seat
asked something it was not asked before; outside the window every move asks
the one awaited seat anew, exactly as the shared count did. A seat's expired
clock keeps its hand (`choice::timeout_answer`).

The views follow. `PlayerView::deciding` is the set of seats that have
neither kept nor left, empty from turn 1 on. While it is not empty,
`PlayerView::awaiting` is per seat: this seat while it still has a question
open, `None` once it has kept. So `decision_remaining_ms` is this seat's own
remainder or nothing. A seat that has kept is told no other seat's clock,
because with several clocks running a bare number would not say whose it is.
Another seat's progress reaches a view only as `deciding` and as its hand and
library counts; what it is asked and the cards it looks at stay with it.
`baylee_gamehost::view::awaiting_for` and `view::deciding` are what every host
passes into the `SeatContext`.

The resolution happens twice per frame, and the second time is not
redundant. Registering a socket moves the awaited seat off the reconnect
window and onto the decision clock, and that happens after the frame has
arrived and before any view is built — including the snapshot a resyncing
player is sent, which is the one view in the system whose whole job is to
tell a returning seat where it stands. That clock is a whole one, or at a
ranked duel what is left of the question (`ranked.md` §"Gateway-hosted
ranked duels").

### Guarded answers on an ordinary seat socket

A freshly started ordinary or single-host Ranked engine advertises guarded
answers by including `ChoiceRequest.decision_id` on each actionable question. Zero is a valid
opening ID. The value comes from `Session::asked_at(seat)`. It stays stable
through view updates, socket reconnects and another seat's opening keep.
A client can use the operation once the curtain opens. A missing field
means the client must withhold guarded submissions. This also covers older
engines, replicated Ranked, Tower and challenge tables, terminal messages and games
reconstructed from a stored record.

The client sends a `GuardedAction` with that decision ID, a strictly
increasing request ID for its seat and the encoded `PlayerAction`. It
keeps one request outstanding. The engine resolves the seat from the
authenticated socket, compares the decision ID and applies the answer in
one synchronous operation. Standing automation settings use their existing
input path. The sender receives an `ActionReceipt` before any view,
participation ending or game ending produced by the action.

| Receipt status | Meaning |
| --- | --- |
| `accepted` | The rules applied the answer. Wait for the next offer or the end of the game. |
| `illegal` | The rules refused the answer or the payload could not be read as a move. The current offer remains available. |
| `stale` | The seat no longer owes that question. Use its current offer. |
| `conflict` | The latest request ID already names a different decision or normalized action. |
| `outcome_unknown` | The engine has no retained receipt for this request. Resynchronize the seat before submitting against a new offer. |

A seat socket that loses a reply can retry with the same request ID,
decision ID and action. The live engine retains the latest receipt for
each seat across socket reconnects. A matching retry returns just that
receipt. A subsequent request evicts the previous receipt, and an engine
restart loses the receipt window. Only an authoritative receipt establishes
whether a particular request took effect.

### A clock-shaped field must not reach a rules decision

The host builds this number into the views it sends to sockets and leaves it
`None` in the views it hands its own agents. `HeuristicAgent::act` takes a
`PlayerView`, so an agent that read a remainder would answer the same
position differently on a slow machine than on a fast one — legally, and
invisibly, because nothing about the resulting play looks wrong. Machine
speed is not an authorized input to a decision; the invariant is that with
identical authorized inputs an agent's answer cannot change, and it is the
same invariant as the house AI drawing from the game's own seed.

Anyone adding another field of this shape to `PlayerView` inherits the rule:
if it is made of wall time, it belongs in the views that go to sockets and
nowhere else.

### The two limits, stated at join (view version 26)

The remainder above is what moves; `GameStatic::decision_secs` and
`GameStatic::reconnect_secs` are what it starts from. Since a room picks its
own clock they are per table, and until version 26 a client was told neither.

**Join is the only moment for the reconnect window.** A client is
disconnected for exactly the window it would be counting, so no in-game
payload can reach it while the number matters. That alone puts it on
`GameStatic` rather than on a view.

**And the lobby row is not enough for either.** `GET /lobby/games` has
carried `clock: { decide_secs, reconnect_secs }` since the room learned to
pick a clock, but three ways into a game read no lobby row at all:
`xtask dev-table`, a rematch, and taking over an AI chair. A seat sheet fed
from the listing would be right for a lobby game and blank for the rest,
which is the kind of half-working that is noticed by the first player to
take a rematch.

So they ride the payload every seat gets on every socket, beside the roster
and the print table — the same shelf as everything else that is known at
join and constant for the game.

**Both are `Option<u32>` because the house rules spell *no limit* as zero,**
and zero on a screen reads as the opposite: a seat with no time at all. A
gateway room cannot choose either zero for the window
(`clock::MIN_RECONNECT_SECS` is 10) but a local harness can, and the payload
has to be honest about a table this gateway did not make. One reading,
`view::no_limit_is_none`, does the translation, so no client has to know that
the rules and the wire disagree about how to say "never".

These are the *room's* numbers and `PlayerView::decision_remaining_ms` is the
*question's*; they are deliberately not one field. A fraction of the limit
would show a thirty-second table its clock for three seconds, which is why
the limit is stated once here and the warning threshold is flat.

## Why a seat lost, and who answered for it

`SeatView::loss` is why a seat is out of the game, and `None` while it plays
on: `Life`, `EmptyDraw`, `Poison`, `CommanderDamage`, `Conceded`, or `Effect`
when an effect said the seat loses, such as a pact left unpaid (CR 104.3e).
The type is `LossCause`, a mirror of the engine's `LossReason`, so an engine
rename cannot move the wire. It replaced the bare `has_lost` flag, which is now
the method `SeatView::has_lost()`. It is public, because a seat going out is
announced at a real table and so is why. The engine keeps the first loss:
a seat that is already out and then concedes still lost the way it lost.

`SeatView::house_answered` is who answered the seat's most recent decision
in its place: `Clock` when its decision clock ran out with the socket
attached, `StandIn` when the socket was gone and the house was holding the
chair. `None` means the seat answered its last decision itself.

- **It clears only on the seat's own next answer over a socket.** Reconnecting
  does not clear it (the last decision is still the house's until the player
  makes one), and neither does an automation setting, which is not an answer.
- **An AI chair never carries it**, driven or not. The roster's `is_ai`
  already says the house plays that chair.
- **It freezes at a loss**, because a seat that is out is asked nothing more.
  That is what lets a client draw a loss to the clock as one:
  `loss.is_some() && house_answered == Some(HouseAnswer::Clock)`.

**The host records it; the engine does not know.** The engine has one door,
`apply(player, action)`, and takes an action without asking who produced it:
a rules kernel with a second door would have a second set of rules. Only the
session knows which answers were its own, so it records them.
`Session::answer_by_clock` is the clock's door: `EngineRunner` calls it when a
`Deadline::Decide` expires, and it refuses (answers nothing) when the seat it
names is no longer the one being asked, so a timer that fired after its
question moved on cannot take another seat's decision. A stand-in is marked
where `Session::pump` plays it. Both marks are set before the views of that
answer are built, so the frames that carry the answer also say who gave it.

### What the clock answers

The answer that does nothing, where the
question has one (`baylee_engine::choice::timeout_answer`): pass priority,
attack with nothing, block with nothing, keep the hand, and "no" to a yes/no
whose decline leaves things alone (`YesNoPrompt::declining_does_nothing`).
The attack timeout chooses a legal declaration satisfying
`ChooseAttackers.minimum_required` (or every legacy `required` creature when
that field is absent), respecting `alone` and defender limits. The block
timeout uses the question's `obeying` blocks, so the engine accepts both. The house answers
the rest: a discard, targets, a search, an ordering, and the two commander
questions, where declining would cost the commander. The house also answers
if the engine refuses the do-nothing answer (`Session::answer_by_clock` →
`by_clock`), which a requirement a question does not state could one day
cause. A stand-in uses the full house policy. A client calls
`timeout_answer` on the `Pending` it received and draws the countdown
on the button that sends that action.

A normal timeout answers one question. Repeated timeouts alone do not
install a stand-in. [Ranked play](ranked.md) has its own concession rule.
The replay follows the actions regardless of who supplied them.

`EndReason` is unchanged. It says how the *game* was decided (CR 104), which
is the same sentence for every seat; why one seat lost is that seat's.

### Which clock a table plays at

Every game this gateway hosted ran the same clock — 600 s to decide and 60 s
to reconnect — because nothing between a room and a `GamePreset` ever wrote
`HouseRules`. **The wire was never the missing part:** the gateway sends the
whole preset to the engine as JSON, house rules included, and gamehost has
always decoded them. What was missing was a way to say which one.

`HouseRules.starting_player` is `null` for a game that chooses its starting
seat uniformly from the preset's seeded RNG. An explicit non-negative seat is
accepted only for controlled games and is range-checked at setup. Old records
without the field keep historical seat 0; the protobuf path always starts a
new game with the seeded choice.

`HouseRules.auto_discard_empty_optional_triggers` is `true` in a new game: an
optional trigger whose empty target answer provably has no effect and no
follow-up question leaves the stack without resolving. Records without the
field read it as `false`, preserving the target questions their historical
inputs answer; the protobuf path enables the new behavior for every new game.

`POST /lobby/games` takes `clock` (a name) and, overriding it,
`decision_timeout_secs` and `reconnect_window_secs`. Nothing said is the
first row, `classic`. Its three minutes match `HouseRules::default`
(`DEFAULT_DECISION_SECS`), including a table opened without a room.
One allowance for every question a seat is asked — priority, attackers and
blockers, a discard, the opening hand; the reconnect window is its own clock
and did not move. There is no `custom` sentinel: a name picks a row and a
number replaces one field of it, so "blitz but longer to come back" needs no
extra preset.

There are fourteen presets, default first, then fastest to slowest,
then `untimed` (zero disables the clock). A
name is never taken back or given another pace, because rooms, rematches and
older clients name them; no two rows share a pace, because a client names a
listed table's clock by its numbers (`table_clock_label`).

| Name | Seconds to decide |
| --- | --- |
| `classic` | 180 |
| `bullet` | 15 |
| `blitz` | 30 |
| `rapid` | 45 |
| `quick` | 60 |
| `brisk` | 90 |
| `standard` | 120 |
| `relaxed` | 300 |
| `casual` | 600 |
| `leisurely` | 900 |
| `patient` | 1200 |
| `unhurried` | 1800 |
| `marathon` | 3600 |
| `untimed` | 0 |

Every clock uses `BAYLEE_RECONNECT_SECS` (default 180 seconds).
A room may name its own `reconnect_window_secs`,
and `GET /auth/config` publishes the gateway's value on every row.

`GET /auth/config` publishes this table with a one-line blurb each, so a
client builds its picker from what the gateway accepts rather than from a
copy that goes stale. The Create-table sheet steps through it (a stepper,
not a row of segments: fourteen do not fit a phone), in the player's words
for every name the client knows and with the gateway's blurb for one it does
not.

**Zero is not symmetric, and that is deliberate.** A `decision_timeout_secs`
of zero is a *choice*: the engine reads it as no deadline (`clock()` returns
`None`), which is the only way to play a game that cannot be lost on time. A
`reconnect_window_secs` of zero is **refused**, although the engine would
accept it — with no stand-in clock a seat whose player closed their laptop is
on no clock at all and every other player at the table waits on them
forever, which is the exact failure `reconnect_window_secs` was added to end.
(A table with nobody else at it is paused on purpose instead, and held for a
day: `seat-socket.md` §"Leaving, and losing the connection".) That is a
gateway policy about hosting strangers, not a rules one; a local harness may
still choose it. Anything between 1 and 9 seconds is refused on both, and an
hour is the ceiling: under ten seconds is not a fast game, it is one nobody
can read a board in.

**The limit is in the listing and not in the game.** Every lobby row carries
`clock: { decide_secs, reconnect_secs }`, because a player choosing a table is
choosing a pace and finding out by losing a decision is not a choice. It is
deliberately *not* sent to a seat during play: the in-game warning is drawn
from the remaining time alone, so a thirty-second table does not get a clock
for three seconds. A room has no preset until it starts, which is why the
number lives on the lobby model rather than being read back off one.

A rematch inherits the clock. Pressing *play again* at a blitz table is a
request for another blitz game, and there is no screen between the button and
the new room on which anyone could have said otherwise.

## Resuming a seat

`Session::resume` handles `ResumeGame{last_seq}` without pumping the
game. Otherwise reconnecting could play the computer seats' next moves.
A current client (`last_seq >= seq`) gets nothing. Zero requests a full
snapshot. The server sends nothing when it cannot retell this seat's
state. A lagging socket can recover from a snapshot.

The engine process keeps time outside deterministic rules. For each
seat it uses `Session::asked_at`, the value of `decision_seq` when the
session asked this question. Only a new question restarts that clock.
Once the table opens, a connected player has the decision limit and a
disconnected one has the [reconnect window](seat-socket.md#leaving-and-losing-the-connection)
measured from the loss. A house chair has neither. Even an untimed
game needs a way forward when someone leaves.

They also expire into different things. A decision timeout answers *once*,
because the seat is there and simply took too long over this question. A
reconnect timeout changes *who answers*: `Session::stand_in` puts the house in
the chair, because a player who is not there for this question is not there
for the next one either, and answering once would put the table back where it
was one decision later. `SeatAttached` hands the chair straight back
(`Session::hand_back`) — no window, no second deadline — and both directions
re-check the race, since a socket can return between a timer firing and the
expiry being applied.

It is the mirror of `SeatKind::Driven`, and the two are why a chair and
whoever is answering for it are separate questions in `Session`. A held chair
is **not** relabelled as an AI: `SeatIdentity` gained `away` beside `is_ai`
(`VIEW_VERSION` 12), because a seat that renamed itself to the house after a
thirty-second hiccup would be telling the table something untrue, and would go
on saying it after the player was back. The roster travels in `GameStatic`,
which is normally sent once per socket. A handover invalidates every
seat's roster and the next view carries a fresh one.

Still open here: `time_extension_votes`, which unlike everything above does
need the wire — `TimeExtensionRequest/Vote/Result` are not in the proto.

### The listening harness

The engine server exercises a session over a real socket in
[its end-to-end test](../../crates/baylee-engine-server/tests/e2e.rs).

On the **listening** harness a socket names its own seat: `seat_token` is a
seat number, because that socket authenticates nothing and the field would
otherwise be read by nothing. Naming an AI chair takes it over
(`Session::take_over`), so the questions the house AI would have answered go
out over the wire instead, and hanging up gives the chair back. Two rules
keep it honest — a seat another socket is already driving is refused, and a
seat that is not at the table is refused — and the reason it is loopback-only
is now larger than it was: a connection is handed the hidden information of
whichever seat it names.
