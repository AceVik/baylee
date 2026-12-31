# Casting and paying

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** payment fields and answers.
**For** planners, seat authors and the client.

**In short.** Read the offer and its cost together. A seat can see a
payment in progress without having permission to cancel it.

## Colorless mana pays generic costs first (view 116)

Where the engine chooses which floating units pay a cost, it pays the colored
and colorless symbols with their own mana and the generic rest white, blue,
black, red, green and colorless last. A table and a ranked duel instead spend
colorless mana on the generic rest first (`HouseRules.colorless_pays_generic_first`,
on in `HouseRules::new_table` and `HouseRules::ranked`).
Energy Refractor's `{2}` out of Sol Ring's `{C}{C}` and a
Forest's `{G}` takes the colorless and leaves the green. Only while colorless
mana pays no colored symbol; under a permission that lets it (Mycosynth
Lattice) it is the one mana that pays everything, and the old order keeps it.
The rule is absent and off in `HouseRules::default` and `for_a_table`. Only
games using that default, including older training and challenge games, pay
as before, and a record without the field replays its payments unit for unit.
A ranked duel bound before the change keeps the rules it began with
(`HouseRules::is_ranked`). The rule is folded into the engine's continuation
hash only when on.

`ManaPoolView.colorless_first` tells every seat which order its pool is
spent in, so a planner that walks a paid mana ability through the pool
(`baylee_client_core::manaplan::after_step`, the client's and the language-model
seat's) spends it as the engine will. The flag moves `VIEW_VERSION` to 116.
`PROTOCOL_VERSION` stays 70, and the frozen version-113 layout leaves the
field out and reads it as `false`, exactly as for `does_not_untap` above.

## Granted mana (view version 11)

Chromatic Lantern gives a land a mana ability that the land itself
does not print. The engine projects what the land can produce.

`PublicObject::granted_mana` is a projected characteristic in exactly the sense
`power` and `subtypes` are, and is carried for the same reason: a client cannot
run the layer system. It is `Option<GrantedMana { slot, colors, amount }>` — "n mana,
of one of these colours" — and `None` both for a permanent with no such ability
and for a grant too complicated to reduce to that sentence, which keeps the
honest-stub rule the card pool already obeys. It also names **which** granted
ability it describes (`slot`), because a permanent may be granted several and
the mana one is not necessarily the first: Urza's Saga is granted chapter I's
`{T}: Add {C}` and chapter II's `{2}, {T}: Create a Construct`, and a client
told only "this makes mana" would tap the slot next to the one it was
promised. View 10 introduced the field and view 11 the slot.

Use `PublicObject::granted_mana_options` to read the per-grant outputs
and the single projected output without counting the same slot twice.
`baylee_cards_dsl::simple_mana` recognises unrestricted production of a
fixed amount in one `AddMana`. The planner also uses it for printed abilities.

The [engine](../../crates/baylee-engine/src/choice.rs) gives each grant
a stable runtime identity. `choice::granted_ability(n)` encodes
`0x8000_0000 | n` for `n < 0x7fff_ff00`. The top 256 values are reserved
for special actions. `GRANTED_ABILITY` names slot zero. On the view,
`slot` carries the identity without the high bit.

## Who granted it (view version 31)

The grantor may say a permanent "has" an ability (CR 113.10).
`PublicObject::grants` contains one [GrantSource](../../crates/baylee-view/src/objects/mod.rs)
per granted activated ability. In wire order its fields are
`slot, ability, mana_ability, mana, source, rules, text, taps`.

- `slot` identifies the offer. Use `granted_ability(slot)` even when the
  grant moves in the list.
- `ability` identifies an inherited printed activation on `rules` when
  available. `mana_ability` classifies the ability even if its output
  depends on the board. `mana` describes a simple tap for mana.

- `source` is the grantor's `ObjectId`, taken from the effect's source
  (`effects::GrantedAbility::source`).
- `rules` is the card and face the sentence is printed on. It is its own field
  and not the grantor's `rules`, because a copy has the copied card's
  abilities and still prints its own copy clause: Machine God's Effigy's
  "except it has `{T}: Add {U}`" is on the Effigy.
- `text` is the line of that face, found **by value**
  (`baylee_cards::lines::grant_home`: the first ability whose grants include an
  equal `Modifier::GrantActivated`). The copy clause is found by trying the
  grantor's own abilities first, then every face of the card it physically is.
  A source that wrote nothing equal to the grant (an Opt named as the source
  of one) gets `rules` and `text` both `None`. There is never a nearest match.
- `taps` says the ability's cost includes `{T}`, so a planner keeps the
  permanent out of the mana that pays for it (Urza's Saga's Construct). Omitted in JSON
  when false. It is about the ability and not the grantor, so a hidden grantor
  leaves it set.

**Hidden information.** A nontoken card keeps its handle across zones,
so a grantor's id or sentence would say which card in a hidden zone it is. A
grantor is named only if the seat is sent that object (battlefield, stack,
graveyard, exile, command, or its own hand) and it is not face down; otherwise
the entry is all `None`, the same as a grant with no source at all.
`PlayerView::cards` asks text for `GrantSource::rules` too, and that field is
`None` whenever the grantor is hidden. The gamehost tests hold both
(`a_grantor_this_seat_cannot_see_is_not_named`).

## Casting before the mana is made (`LegalActions::payable`)

`LegalActions::castable` keeps its meaning: the mana is already floating.
Beside it, `payable` lists the cards in hand or the command zone that every
other rule lets the seat cast now and its pool does not pay for, offered
only while the seat has a mana ability to activate. `CastSpell` for one runs
the cast's own questions (mode, X, targets) and then opens a payment window
(the section below): the mana is made inside the cast (CR 601.2g), so a
trigger that mana sets off (City of Brass, a painland beside "whenever
you're dealt damage") waits until the spell is cast (CR 601.2i) and goes on
the stack above it. Passing the window with the cost unpaid reverses the
cast (CR 601.2h, 734.1) as `CancelCast` does (below), and the player keeps
priority (CR 734.2). Whether the seat's sources can
make that mana is not checked; a client plans it (`manaplan`). The reverse
holds as well: a planner taps toward nothing outside `castable` and
`payable` (`LegalActions::castable_once_paid`), because a card in neither has
failed a rule other than mana, such as having no legal target (CR 601.2c). The
house, the LLM seat and the client all read it that way. The field is
an additive JSON field defaulted when absent, and an old client never sends
`CastSpell` for a card outside `castable`, so engine and clients may deploy
in either order. During the window the card is still in its zone; the
engine moves it to the stack as the cost is paid, not first (CR 601.2a).

`cast_ways` lists, for a card of either list that prints a price of its own
(entwine, overload and any other mode with its own cost, a kicker with its own
targets, an alternative cost with mana in it, dash, mutate, a prototype, a back
face), and for every card of either list that lies anywhere but the hand or
the command zone (a graveyard, exile, the top of a library), every way it may
be cast with every rule asked but the mana, each at its whole price. A card
cast from a graveyard or from exile is as often as not cast at a price that
is not its mana cost, and which price is a fact of the game: its flashback
(CR 702.34a), escape (CR 702.138a), a disturb face's cost (CR 702.146a,
`Face(i)`), a foretell cost after the turn it was foretold (CR 702.143a), a
permission's. A planner prices such a card from this list, never from the
card: a foretold Doomskar is `{1}{W}{W}`, not its printed `{3}{W}{W}`. The
whole price holds every increase and reduction the engine applies, the
commander tax included, and leaves out what delve and convoke pay, as
`spell_price` does. It is a planning hint, as `unpaid_abilities` is: the mode
question lists what the *pool* pays, so a planner that taps first and wants a
dearer way has to tap for it before it casts. The field is additive and
defaulted when absent, and empty for every other card; a client facing an
engine that names no way for a graveyard card falls back to
`PublicObject::flashback`.

A card in `castable` may cost more than what floats once its X is announced
(CR 601.2b). While the seat still has a mana source to tap, its X question
is open (`ChooseNumber.max` is `u32::MAX`, as for a `payable` card and an
activation), and a total the pool does not cover gets the same payment
window after the cast's choices (CR 601.2g); from there it is paid, or
reversed when passed short, exactly as a `payable` cast. With nothing left
to tap, `max` is the greatest X the floating mana pays for the whole cost,
so an X the question offers is always one the cast can complete. A client
bounds its X entry by `max`, never by its own count of the pool.

## What restricted mana may pay for (protocol 43)

Mana that may be spent only on some payments (CR 106.6: Cavern of Souls'
coloured mana on a creature spell of the chosen type, Ancient Ziggurat's on
a creature spell, Eldrazi Temple's on colourless Eldrazi) is a rules question
about the payment: the spell's types, the face it is cast as (CR 601.3e), the
source's chosen type. A view says what a land makes and, for mana already
floating, how much of each colour is restricted, and never what it may pay
for. So the offer says it, for the asked seat's own sources and own pool
only, server to client:

```text
LegalActions.restricted_taps:     [RestrictedTaps]
RestrictedTaps = { taps: [(source ObjectId, ability index u32)], spends: [Spend] }
LegalActions.restricted_floating: [(Spend, [u32; 6])]   // by ManaColor::index
Spend = Cast(ObjectId, CastModeKind) | Activate(ObjectId) | Owed
```

- `restricted_taps` names the restricted mana abilities of `abilities` in
  classes: the abilities of one class make mana that is admitted alike (the
  same restriction, read through the same text, with the same captured
  choice and controller; every Powerstone is one class, each Cavern of Souls
  naming a different type another), and `spends` is every spend that mana
  may pay. A seat asks `LegalActions::restricted_taps_for(spend)`.
  `restricted_floating` names each spend the restricted mana floating may
  pay, with how much of each colour. A spend no such mana pays is left out,
  and so is a class whose mana pays none.
- The lists grow with the board and not with its square: the engine asks
  each class once per spend, with the spend's object built once
  (`engine::restricted_offer`), so a thousand Powerstones beside a thousand
  Clues are one class of a thousand taps and a thousand spends. A backstop,
  `choice::RESTRICTED_ENTRIES` (4,096), bounds the taps and spends of
  `restricted_taps` together and the entries of `restricted_floating`, and
  sixteen times as many asks bound the work (sources whose restriction
  reads the source itself are a class each); past either the offer names
  less and never something else, and the payment asks again.
- `Cast(card, kind)` is a way of casting a card of `castable` or `payable`:
  a face other than the front or a form (`Face`, `Prototype`, `Disguise`,
  `Foretell`) is named as itself, every other way as `Normal`, which casts
  the front as it is (`Spend::cast` folds a kind the same way for a reader).
  `Activate(source)` is an ability of a source of `unpaid_abilities`. `Owed`
  is the payment the CR 605.3a window the offer is made in is open for.
- Both are planning hints, as `unpaid_abilities` is: the payment asks
  again, with the same reader (`casting::provenance_allows`). The engine
  computes them only while the seat has a restricted mana ability on offer
  or restricted mana floating, so they are empty in most offers. Only the
  asked seat's own abilities and own pool are named; an opponent's
  restricted land or floating mana never is.
- Every planner but the frozen house reads them through one module,
  `baylee_ai::spend`: the client's reach and its payment window,
  the language-model seat, BayleeAI's menu. A restricted tap is then a source
  like any other, and as many as a price needs are tapped; restricted mana
  floating is counted as ordinary mana for the spend it may pay.
- **Protocol 43.** A frame writes every field by position
  (`baylee_core::wire`), so a peer of 42 refuses a frame of 43 and the
  reverse (`version_refusal`), and engine, gateway, agent, seat and clients
  are deployed together. In JSON (records, tapes, shadow labels) both fields
  are left out when empty and default when absent. A client decodes them as
  it decodes every frame: a list grows as its elements arrive, so a claimed
  length allocates nothing for the claim (a class's own lists included), a
  truncated or overlong frame is refused, `Spend` cannot nest
  (`crates/baylee-engine/tests/hostile_actions.rs`, module `offers`).
  Nothing a client sends changed.

What changed in protocol 43: the two fields above, `RestrictedTaps` and
`Spend`, and nothing else.

## A suspend still to be paid for, a division on the stack, a log line's step (protocol 44)

Protocol 44 adds three fields sent only from server to client.

```text
LegalActions.unpaid_suspend: [(ObjectId, ManaCost)]   // the asked seat's own hand
PlayerView.divided:          [Division]               // public, beside the stack
SpectatorView.divided:       [Division]               // the same
Division = { object: ObjectId, shares: [(TargetRef, u32)] }
LogEntry.step:               Option<Step>             // public, beside LogEntry.phase
```

- **`unpaid_suspend`** names the cards in the asked seat's hand that it could
  suspend (CR 116.2f, 702.62a) once the suspend cost is made, with that cost
  in the protocol-8 notation: every rule `suspendable` asks holds but the mana,
  and the seat has a mana ability to activate (CR 605.3a). It is a planning
  hint, as `unpaid_foretell` is, and never authorizes `PlayerAction::Suspend`:
  only membership in `suspendable` does, so a client makes the mana first and
  rechecks the offer. Without it no seat that plans its taps could suspend at
  all, and a card that prints no mana cost (Ancestral Vision, CR 202.1b) has
  no other way out of the hand. A card is in one of the two lists, never both.
  A payment window and split second narrow it as they narrow `suspendable`.
  The language-model seat and BayleeAI's menu (`eval4 --menu-payable`) plan
  it through `baylee_ai::suspend_plans`, the client through its own sources
  (`mana_run::suspend_mana_for`), each as an activation's cost, so mana that
  may be spent only on spells never pays it. The house never suspends
  (`docs/dev/observed-faults.md` 74).
- **`divided`** is how each spell or ability on the stack that divides its
  damage among its targets divides it, as announced when it was cast or put on
  the stack (CR 601.2d, 603.3d): the stack object, and each target, by the same
  handle its `targets` names it, with its share, in the order announced. The
  division is announced to the table, so every seat and every spectator is
  told it, not only the caster in the question it answered
  (`PlayerView::division(object)` reads one). It stands beside the stack and
  not on its objects, so a `PublicObject` keeps its shape: what the house
  hashes a position by (`stall::position`, which seeds its foresight) is the
  same bytes as before. An entry goes with its object off the stack.
- **`step`** is the step of `phase` a log line happened in. A combat with a
  first or double striker deals damage in two steps of one phase (CR 510.4),
  and a reader that groups by phase told both as one run: a seat read a
  Frostburn Weird as hitting in the first-strike step. Two lines alike in two
  steps no longer fold into one. `None` where `phase` is.
- **Bounds.** `unpaid_suspend` is no longer than the asked seat's hand,
  `divided` than the stack and a division's shares than its object's targets;
  a step is one of twelve. A client decodes them as it decodes every frame: a
  list grows as its elements arrive and a cost's notation is checked against
  the bytes left, so a claimed length allocates nothing for the claim, a step
  past the twelfth is refused, and a cut or damaged frame is refused with the
  view held (`crates/baylee-engine/tests/hostile_actions.rs`, module
  `unpaid_suspend`; `crates/baylee-view/tests/hostile_frames.rs`,
  `a_division_on_the_stack_survives_the_wire_and_every_damage`,
  `a_claimed_division_allocates_nothing_for_the_claim`,
  `a_log_line_s_step_survives_the_wire_and_every_damage`). A patch carries
  `divided` whole as the field it is (`ViewField::Divided`). Nothing a client
  sends changed.
- **Protocol 44.** A frame writes every field by position, so a peer of 43
  refuses a frame of 44 and the reverse, and engine, gateway, agent, seat and
  clients are deployed together. In JSON (records, tapes, shadow labels) all
  three are left out when empty and default when absent, so `VIEW_VERSION`
  stays 90. `LegalActions`, views and the log are in neither snapshot hash,
  and none moves an answer the engine takes. A shadow label written before
  binds another question where the offer names an unpaid suspend
  (`docs/history/2026-11-12-engine-records.md` §"The protocol-44 boundary");
  the division and the step are in no observation a label binds.

What changed in protocol 44: the three fields above and `Division`, and
nothing else.

## The permanent a life payment is for (protocol 45)

Cleansing asks each player, land by land, whether to pay 1 life.
The player needs to know which land a payment would save. Protocol 45
names it in the server's question. The answer stays the same.

```text
YesNoPrompt::PayLife { amount: u32, permanent: Option<ObjectId> }
```

- **`permanent`** is the permanent the payment is for, where it is for one:
  Cleansing names the land it asks about. The choice is made as the effect
  is applied (CR 608.2d), and "that land" is what it is about. A permanent
  on the battlefield, so public: every seat already sees it and its name.
  `None` for every other life payment the engine asks, which is about no one
  permanent: ward's (CR 702.21a), a resolving "you may pay N life", a
  Phyrexian symbol's 2 life (CR 107.4f), and another player's life for a
  revealed draw to go to its owner's graveyard instead.
- The language-model seat says it with whose it is and its handle ("Pay 1
  life for P2's Plains #25?", and the answers "pay 1 life for Plains #25" or
  "don't pay for Plains #25"), the client's headline with the name it draws
  ("Pay 1 life for Plains?", `Phrase::PayLifeFor`; without a name, the line
  it read before).
- **Bounds.** One `Option<ObjectId>`: a tag and, where it names one, a
  handle. A cut frame is refused and a damaged one is read or refused,
  never panicked on (`crates/baylee-engine/tests/hostile_actions.rs`, module
  `pay_life`). Nothing a client sends changed.
- **Protocol 45.** A frame writes every field by position, so a peer of 44
  refuses a frame of 45 and the reverse, and engine, gateway, agent, seat and
  clients are deployed together. In JSON (records, tapes, shadow labels) the
  field is left out at `None` and defaults when absent, so `VIEW_VERSION`
  stays 90 and a record written before reads as it was. A `Pending` is in
  no snapshot hash, and no answer the engine takes moves. A shadow label
  written before at a Cleansing question binds another question JSON (the
  question names the land now): convert such labels with the runtime that
  wrote them.

What changed in protocol 45: the field above, and nothing else.

## Taking back a cast (`PlayerAction::CancelCast`)

A seat may take back a cast it began from priority at any of the cast's own
questions (mode, X, targets, an extra cost's choice) and in its payment
window. `PlayerView::casting` names the card while that is possible: it is
set only in the casting seat's own view and only then, so a client shows a
Cancel exactly when it is `Some`, and sends `PlayerAction::CancelCast`, which
answers no question and is taken in every one of them. It is `None` while a
mana ability inside the window asks its colour (answer that first) and for
every cast an effect makes (rebound, a miracle, "you may cast it"), which only
the effect can take back.

The cast is reversed as CR 734.1 reverses an action that is not completed:
the card stays where it was (the engine moves it to the stack only as the
cost is paid), the costs chosen for it are not paid (a sacrifice chosen in
the wizard was never made), and the mana abilities activated for it are
reversed with it, which the rule lets the player do ("may also reverse any
legal mana abilities"): the lands tapped for it are untapped, their mana is
gone, mana that floated before the cast is in the pool again, and what a
reversed mana ability did beside its mana is undone with it, since "no
abilities trigger and no effects apply as a result of an undone action": a
painland's damage is not dealt and City of Brass's trigger never goes on the
stack. A cast whose mana touched a library (moved a card to or from it,
shuffled it, revealed from it), which CR 734.1 forbids reversing, is still
taken back and its mana abilities stand. The player keeps priority
(CR 734.2). The journal records `GameEvent::CastCancelled` with its
`reason`: `Withdrawn` for `CancelCast`, `Unpaid` for a window passed short
(CR 601.2h allows no partial payment), `Illegal` when the card moved or an
object a cost named is gone. The game log writes no line, because the card never left its zone and naming it would
reveal a card in a hidden hand.

## Paying a window in one action (`PlayerAction::PayWindow`, protocol 30)

Every payment window — a spell's own cost (CR 601.2g-h, the `payable` road
above), an activation's (CR 602.2b), and every "pay or …" price (CR 605.3a:
Rhystic Study, Esper Sentinel, Smothering Tithe, Pact of Negation's upkeep,
ward) — takes one action that pays it whole:

```text
PlayerAction::PayWindow { steps: Vec<PaymentStep> }
```

The decision before the window is unchanged: a "pay or …" price is still a
`Pending::YesNo` (`YesNoPrompt::PayTax`, `PayPact`, …). No pays nothing. Yes
pays at once when the pool already covers the price, and otherwise opens the
window: a `Pending::Priority` narrowed to mana abilities, with
`PlayerView::owed` naming the whole price (the section below). While it is
open the client stages taps locally — the offer's `mana_abilities` and
`abilities` are the sources it may use, and the remaining cost is the owed
price less what is staged and what already floats — and a mistaken tap is
simply un-staged. Nothing reaches the engine until the player confirms.

A bounded variable generic payment opens a mana-only `Pending::Priority`
with `owed = ManaPayment::Variable { min, max }`. The payer may activate mana
abilities and pass. If the pool covers the minimum, the engine asks
`Pending::ChooseNumber` with `NumberPrompt::VariableManaPayment` and a
maximum capped by spendable mana. The payment happens on that answer.

`steps` (`PaymentStep`, each spelled as the action of its name, and no other
action can be one) are the actions the seat would have sent one at a time in that
window, in the order they apply: `ActivateManaAbility`, `ActivateAbility` (a
mana ability: the window offers nothing else), `TakeGrantedAction`, and the
answers the activations ask for, each straight after the activation that
asks it (`ChooseColor` for "one mana of any color", `ChooseMode`,
`ChooseNumber`, `YesNo`, `ChooseObjects`, `ChoosePlayer`). Each step is
checked and applied exactly as it would be alone, so its side effects happen
in the listed order and only because the payment went through: a painland's
damage, a Mana Confluence's life, a sacrificed Treasure, a triggered mana
ability. The journal records the individual activations, so a replay or a
log reads them as if they had been sent one by one. Mana floating before the
window counts toward the price, and an empty `steps` pays from the pool
alone.

After the last step the window must stand on its own priority again (no
question left open), and then it settles as passing would. If any step is
refused, a step's question is left unanswered, a step closes the window, or
the pool then does not pay what is owed, the whole action is refused
(`EngineError::IllegalAction`, in one sentence) and the game is exactly as it
was before it arrived — nothing tapped, made or paid, the journal unchanged
— with the window still open for a payment that does cover it. Outside the
seat's own payment window the action is refused the same way. Passing the
window keeps its old meaning (short is unpaid: the effect's other branch, a
reversed cast), and the one-at-a-time actions keep working, which is how the
house AI and the seat bridge pay.

`Pending::answer_fault` checks the action's shape only (every step one of the
kinds above); whether a window is open is the engine's check.

## What a seat owes (view version 24)

A player who agrees to pay ward's tax is handed a mana window (CR 605.3a) so
they can make the mana. The window is deliberately shaped like nothing: an
ordinary `Pending::Priority` offering mana abilities and no new question
type, which is what lets a client draw it and an agent answer it with what
they already have. That is also why neither could tell it apart from a quiet
priority pass with no plays — the house agent said yes, saw two untapped
Plains and nothing castable, passed, and its own spell was countered.

`PlayerView::owed` is `Option<ManaCost>`, the **total** that was asked, and
is read with `PlayerView::awaiting`, which already names who owes it: the
payer holds priority inside its own window, so the two fields are one
sentence. It must not be inferred — deducing "I owe something" from an offer
of mana abilities with nothing castable would tap lands in every other quiet
window too.

A cost and not a number, on two measurements. The engine's `u16` is generic
because `Effect::PlayerMayPayOr` carries an `Amount`, a tax being allowed to
be its own source's power — a statement about *when* the number is known, not
about what it may hold — and by the time a window is open it has been
evaluated, so the view inherits none of that. And both readers on the far
side already take a cost: `manapip::cost` draws one, `manaplan::plan` solves
one, so a number would be converted at each of them on the way in.

Mana-only by construction rather than by omission. The other payment this
engine can ask for — a Karoo's "return an untapped Plains you control",
`AwaitingOp::PlayerMayPayCost` — is answered by naming an object from a list
the pending choice already carries, and opens no window at all.

One projection, `view::owed_payment`, for the same reason `granted_activated`
is one lookup: an offer and a projection that disagreed would be a window the
player is told to use and a price the engine does not charge. It is gated on
the window and not on the suspended resolution, which holds the price for the
whole of the yes-or-no question too — reading the operation alone reports a
debt while the seat is still deciding whether to take one.

### Announced spell context for native training

An additional **experimental native-only** projection is available through
`Session::view_for_with_announcement_context` and its passive counterpart
`observe_view_with_announcement_context`. It extends the payment projection
with optional `PlayerView.announced_x`, the settled X of the current spell
announcement. Absence means X is not yet settled or there is no announcement;
`0` is an explicitly settled zero (including X fixed at zero by the casting
cost). The source is `announced_cast`. Only its resource owner and authorized
CR 724 controller receive these facts. Commit, cancellation and reversal clear
the context; suspended miracle and nested mana windows retain it. This is
observation, not permission to cancel, and makes no affordability promise.
Existing payment/default/socket methods leave `announced_x` absent, so their
serialized bytes and observation contracts are unchanged. Encoder 9
can read this context in a native observation.

`PlayerView::announced_cast` is an optional, owner-only spell identity used by
the opt-in native payment-context projection. It survives a nested mana ability
asking for a color. It does not authorize `CancelCast`: `casting` retains that
separate meaning and can be absent while `announced_cast` is present. Default
and archived projections omit the field; it defaults to `None` when reading
older views. This additive field does not change view version 82. The live
socket has no payment-context capability yet, so encoder 8 must refuse live
deployment until that capability is implemented and checked.
