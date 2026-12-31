# What a seat can decide in advance

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** seat policies and account settings.
**For** clients and computer players.

**In short.** Restate a seat's policies when it reconnects. A saved
account preference and an instruction to this engine have different lives.

## Standing answers

A seat can tell the engine "always say yes to this ability" — that is the
`answer` of `PlayerAction::SetAbilityPolicy { ability, pass, answer }`,
addressed by `AbilityRef { card, index }`. The handle names a *card's* ability
and nothing about the table it is set at, which is what makes it a preference
an account can keep: the client holds its policies in the preferences
document (`ability_orders`, [`/settings`](#client-preferences-settings)) and
sends them as seat actions once it has a view, and again whenever one
changes. Setting one is not a game action (the pending question stays
exactly as it was), so a reconnect simply restates what the seat already has.

The gateway neither stores nor replays standing answers. The old
`SeatAttached.standing_json` field is reserved and `/automation` is retired.

[`YesNoPrompt::automatable`](../../crates/baylee-engine/src/choice/prompts.rs)
accepts exactly two prompts. `MayDo` asks about a printed "you may"
inside a resolving ability. `CommanderZone` asks about moving a
commander from the graveyard or exile into the command zone.

Only add a prompt when saying yes costs nothing beyond the choice.
An `AbilityRef` alone is insufficient. A kicker, two life for a shockland,
a tax or a miracle can cost the player resources. `CommanderReplace`
depends on the prompt's `to_library` flag, which a saved boolean cannot see.

Nothing checks a kept handle against the registry: `/settings` is opaque to
the gateway, and the engine files whatever handle it is sent. One that names
no ability this build has never fires, and fails silently — the seat is simply
asked a question it believed it had answered for good.

The reserved indices are **wire constants**. Moving one would silently
change every saved answer that uses it. [`AbilityRef`](../../crates/baylee-core/src/ids.rs)
reserves the range from `FIRST_RESERVED` through `u32::MAX`. For example,
`COMMANDER_ZONE` (CR 903.9a), `COMMANDER_REPLACE` (CR 903.9b) and
`UNSPENT_MANA` (CR 616.1) are `u32::MAX` minus 6, 7 and 8 respectively.
Keep the two commander questions separate. Returning a commander to
hand can let its owner cast it without paying commander tax.

An activation in `LegalActions` uses a different set of indices.
[Granted abilities](payments.md#who-granted-it-view-version-31) have
stable registry identities. `choice::PREPARED_CAST` names a special
action. Neither index belongs in a saved answer. A synthetic stack
handle uses `AbilityRef::SYNTHETIC`.

In view version 16, `AbilityLoc.card` became an `Option<CardIndex>`.
A token, token copy or emblem can have an ability without a card
(CR 111.1, 114.2, 707.2). `StackItem::Ability` then carries `None`
in `ability: Option<AbilityRef>`. Keep the source object for the picture.
Never substitute `CardIndex::new(0)`. It names a real card and could
apply that card's standing answer to an unrelated ability.

The engine can still put a synthetic trigger on the stack, including
ward and prowess on a copy. A loyalty activation or a copied spell's
scry effect can also work without that card identity.

## What a policy answered (view version 35)

A standing answer and a yield (`pass` of `SetAbilityPolicy`) act for a seat,
but never silently. Each time one of them decides something the seat would
otherwise have been asked, the engine journals `GameEvent::AutoAnswered`:
only where the per-ability policy made the difference, so a pass a priority
hold would have made anyway is not one. The host reads those into a window
per seat (`Session`, the latest 16, numbered from 1 over the game) and sends
it as `PlayerView::policy_acts`: **the viewing seat's own and no other
seat's**, for `priority_held`'s reason below. The seat's own decision through
`Session::act` clears its window; a clock answer does not.

Each act names its ability as a log line would (`LogAbility`): in full while
the ability is on the stack, by its handle alone once it has resolved, and
not at all where the seat may not know the source. The game log itself writes
no line for it: a line reaches every seat, and one kept to a single seat
would stop a loop the seat yields to from folding for the whole table.

## Priority holds (view version 9)

The other half of a standing answer is `PlayerAction::SetPriorityHold`, and
it is deliberately **not** kept per account: a hold names a condition inside
one game ("until this stack empties", "for the rest of this turn"), so there is
nothing about it to carry to the next table. It is a game action in the same
sense a standing answer is — it changes no pending question — and like one it
is accepted from **any seated player at any time**, not only from the seat
being asked. `Engine::apply` handles `action.is_automation_setting()` before
the "who is being asked" gate, and `Session::act` checks only that the seat is
human. Without both of those a hold could be set and never taken back, because
a held seat is by definition not the one being asked.

A setting that says what already stands is answered with nothing and leaves no
line in the record. One that changes something and lets nothing run on is
answered to its own seat alone, with its view and its question; the other seats
hear of it only if the game moved. A seat holds at most 4096 yields and 4096
standing answers (`SeatAutomation::MAX_ENTRIES`), and an entry past that is not
kept. No setting counts towards the loop watch, and a cast taken back or a draw
offered starts its count again.

Every `PriorityHold` cancels itself. `UntilStackEmpty { depth }` ends when the
stack empties **or** when anything is added above `depth`, which is what makes
a stale client safe: a view is a snapshot, so a client that sends the depth it
last saw is sending a number the engine may already have passed — and the
engine reading a larger depth cancels the hold, which is exactly the right
answer, because somebody just responded to what was being let through.
As the engine observes the stack shrink, it lowers this boundary. A response
that restores the original depth after one object resolves therefore also
ends the hold. Without `HouseRules.stack_hold_tracks_objects` this remains a
depth-based check: a resolution that replaces itself with a trigger before the
next check need not expose an intermediate smaller depth. For example,
the trigger from Thassa's Oracle can replace the spell at the same depth.
`new_table` and `ranked` turn the switch on. When off, it is absent
from the preset. When on, the hold also remembers the objects below
`depth` as they stood when it was set (`SeatAutomation::hold_stack`), and any
other object on the stack ends it, at whatever depth. The wire is unchanged:
the client sends the same `UntilStackEmpty { depth }`. Neural seats currently
use individual priority passes, keeping their observation and decision loop
active, rather than these client holds.

A hold or a per-ability yield passes **priority** and nothing that only looks
like it. A payment window (CR 601.2g, 605.3a: the seat said yes to a tax, owes
a Pact, or is paying for the spell it is casting) is put to its seat as
`Pending::Priority`, and a pass there ends the payment with whatever is
floating. `auto_answer` therefore never passes the seat a window is open for,
whatever hold it left standing: a hold set "until the stack is empty" once
closed the window an Esper Sentinel tax had just opened, nothing was paid, and
the opponent drew. The client must not stand in for the hold either —
it presents the window as the payment question it is.

What the client is told is one bool, `PlayerView::priority_held` — **the
viewing seat's own hold and no other seat's**, because a hold is a statement
about what its owner intends to respond to and telling the table would hand
out precisely the read a player is entitled to keep. A bool rather than the
enum for two reasons: `baylee-view` does not depend on the rules kernel, and
the client has only two questions (light the indicator; does the key set or
cancel), neither of which the flavour changes. `PassWhenNothingToDo` reports
as **not** held — it answers only where passing was the seat's sole legal
action, so it never withholds a decision; `PriorityHold::suppresses` is the
one place that partition is written, and `auto_answer` reads the same function
so an indicator cannot disagree with the engine. That is
**`VIEW_VERSION` 8 → 9**.

`crates/baylee-gamehost/src/view.rs`'s `player_view` therefore takes the hold
as a parameter, the way it already takes `priority`: both live in the engine
rather than in the `GameState` the view is built from, so only the caller can
read them.

## Client preferences (`/settings`)

Keys and standing orders follow the **account**, not the machine: a player who
rebinds confirm at home finds it rebound at a friend's table.

- `GET /settings` → the stored object, or `{}` for an account that has never
  saved any. Never a 404: the client's own defaults are the right answer, and
  making it tell two failures apart buys nothing.
- `PUT /settings` **merges** its body into the stored object, per top-level
  key (WG-5, since beta.6). The body is an object of top-level keys, no
  wrapper. Each key it names replaces that key's value **whole** (a keymap
  is one value; nothing is merged below the top level); a key whose value is
  `null` is removed (a `null` deeper down is a value and is kept); a key it
  does not name is left as it was. The answer is `{"stored": <bytes>}`, the
  merged object's size. Merging happens in one statement under the row's
  lock, so two saves naming different keys both land.

Why a merge and not a replace: a client from before a preference existed
sends its whole struct without that key, and under a replace it erased what
a newer client on the player's other device had written there. After the
merge a client can no longer drop a key by leaving it out; it sends `null`.
No client relies on omission.

The gateway keeps the object **opaque** and checks exactly two things: that it is
a JSON object, and that it — the patch and the merged object both — is under
16 KiB. It cannot check more, and should
not: knowing what a keymap is would mean linking `baylee-client-core`, which
is the client's brain and pulls in the engine behind it — the one dependency
the gateway does not have. The second reason is deployment order: a client
that learns to remember a new preference must not need a gateway release
before it can store it.

The shape is `baylee_client_core::prefs::Preferences` — a `Keymap`, the phase
rail's `PhaseOrders`, the `AutoRules` switches, the standing answers and the
display and sound choices — and every field of it is `#[serde(default)]`.
The client reads it **one field at a time** (`Preferences::from_json`): a
top-level value it cannot read costs that field, which falls back to its
default, and nothing else; a key it does not know is kept in
`Preferences::rest` and written back as it came, after the known fields. Only
text that is not a JSON object falls back to the defaults whole, because
preferences are a convenience, and a player mid-upgrade should get a working
keymap rather than a screen that will not open.

**What this does not make safe: changing the shape of a key that exists.**
A new key is safe across versions. A key whose type changes is not: the
older client reads the new shape as unreadable, falls back to its default,
and its next save writes that default, which the merge then lays over the
newer client's value. A preference that needs a new shape takes a new key.

Not stored here: the preview's size, the interface language, and the gateway
address. Those are properties of a *device*, they stay in the client's own
local store, and putting them in the account would mean a phone and a desktop
fighting over one number.
