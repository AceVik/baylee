# Questions and answers

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** choices and their legal answers.
**For** authors of clients and computer players.

**In short.** Choose from the options in this question. Check bounds,
pairings and order before sending the answer.

## The order of triggers (view 86)

A player who controls several triggered abilities going on the stack at once
puts them there in any order (CR 603.3b). A table asks; training and evaluation
games do not (`HouseRules.order_triggers`, absent means off, and it is not
written while off). The question comes per controller, in APNAP order, before
any of that player's triggers asks a mode or a target (CR 603.3c, 603.3d).

**The question** is `Pending::Arrange` with `prompt: TriggerOrder` and one pile,
`ArrangePile { place: Stack, min: n, max: n, ordered: true }`. Its `cards` are
**no cards**: each is an `ObjectId::queued_trigger(place)`, a handle at the far
end of the arena's slots that names no object, is found by no lookup, and lasts
as long as the question. They are offered top of the stack first, in the order
the timestamps would give.

**The answer** is `PlayerAction::Arrange { piles: [[every handle once]] }`, read
like every other pile: **top to bottom. The first handle listed goes on the
stack last, is on top, and resolves first.** The last listed goes on the stack
first and resolves last. The offer sent back unchanged is the order a game
without the question plays, so it is what `timeout_answer`, the house AI and a
seat of the trained net answer; it is an answer a client can write on its
countdown button. Refusals are `Misarranged`.

**The rows** are `PlayerView.trigger_order`, one `OrderedTrigger` per handle in
the order offered, in the view of the seat that answers and nowhere else:

| Field | Says |
| --- | --- |
| `handle` | What the question offers and an answer names. |
| `item` | The `StackItem::Ability` it will be on the stack: `source`, `ability`, `text`, `rules`, `token`. |
| `name` | Its source's name, as this seat may read it. |
| `twin` | Rows with one number need no order between them. |
| `about_object`, `about_name` | The object its event was about, while this seat can see it. |
| `about_player` | Who controlled that object, else the player its event was about. |
| `amount` | The amount its event carried ("that much"). |
| `asks_targets`, `modal` | Whether a target or a mode is chosen as it goes on the stack. |

- **What to remember a player's preference under** is `item.ability` (the card
  and its index, the handle a standing answer is filed under, the printed card's
  for a copy), else `item.token` (registry token and index). Both hold across
  games and printings. A keyword's trigger is `ability` with index
  `AbilityRef::SYNTHETIC`, so two keywords of one card share a key; a rule's own
  trigger (`source` is `NO_SOURCE`) has neither. `handle` and `source` hold for
  one question and one game.
- **What it does** is the sentence `item.text` and `item.rules` place
  (`docs/client.md` §"Which ability is on the stack (and how a client names it)"), and the compiled ability
  `item.ability` names, which a client has locally.
- **Interchangeable rows.** A question is asked only when two rows differ. Two
  rows share `twin` when they do the same thing about the same thing and swapping
  them leaves a game nobody could tell apart: two of one Dingus Egg's triggers
  about one player's lands, or the same of two Eggs alike in every way. A client
  may draw them as one row with a count, as long as its answer lists every handle.
- **Hidden information.** A question goes to the triggers' controller, and only
  the asked seat has rows. What a trigger is about is told only while that seat
  can see it: an object gone to a library or another hand is left out, and
  `about_player` is all that remains. Two sources count as the same only where
  every player can read them.
- **Leaving.** The asked player leaving takes their triggers with them
  (CR 800.4d) and the next player is asked. Another player leaving leaves the
  question and its handles as they were.

Automation does not answer it: a priority hold and a standing answer are about
priority and yes-or-no questions. As with views 84 and 85, view 86
introduced the check for readers of this question without changing the
outer protocol number. See [the binary layout](views.md).

## Combat enumerates its own answers

`Pending::ChooseAttackers` carries `attackers` beside `defenders`, and
`Pending::ChooseBlockers` carries a `BlockOption` per creature that may
block, naming the attackers it may block. Evasion is a pairing question,
so a flat list of "creatures that may block" would be wrong for every
flier on the table. Read those pairings from the offer. What the pairings
cannot say, how many creatures may block one attacker (menace), is
`ChooseBlockers.bounds` (§"What a question holds an answer to").

`Pending::ChooseBlockers` also carries, both `#[serde(default)]`:

- `capacity`: each offered creature that may block more than one attacker
  (CR 509.1a), as `BlockCapacity { blocker, most }`, `most: None` for any
  number. A blocker not named blocks one.
- `obeying`: one legal declaration, as `(blocker, attacker)` pairs out of
  the offer, that obeys as many block requirements as the engine holds a
  declaration to (CR 509.1c: a lure, "blocks each attacking creature if
  able"); empty when none is in force. It is not a list of blocks that must
  be made: another declaration obeying as many is as legal, and one obeying
  fewer is refused (`"a creature that must block if able does not"`). The
  clock sends it (`timeout_answer`), client-core preselects it, and a seat's
  automation never declines blocks while it is not empty.
- `demands`: each offered pair a requirement asks for, as `BlockDemand {
  blocker, attacker, count }`, `count` the requirements asking for it; empty
  when none is in force. A declaration obeys the sum over its pairs, and
  `answer_fault` refuses one whose sum is below `obeying`'s
  (`AnswerFault::MustBlock`). A blocker that can't block unless its
  controller pays (Myr Prototype) is offered and named in no demand: nobody
  has to pay to obey a requirement (CR 509.1c), so it neither must block nor
  obeys one in another's place, and `obeying` never uses it.

## Attacking a planeswalker (view version 3)

`PlayerAction::DeclareAttackers` carries `(ObjectId, Defender)` pairs
rather than `(ObjectId, PlayerId)`, where `Defender` is
`Player(PlayerId)` or `Planeswalker(ObjectId)`. `Pending::ChooseAttackers`
now carries the legal `defenders` list, and the engine validates a
declaration against exactly that list — "which planeswalkers may I attack"
(CR 506.2) is a rules question, and a client re-deriving it would be a
second, divergent implementation of the rule. `AttackerView::defending`
changed the same way, which is what took **`VIEW_VERSION` from 2 to 3**;
a client checks that on a game's first `GameStatic` and refuses a host it
cannot render.

`Defender` is an externally tagged serde enum over two transparent ids, so
the JSON is `{"Player":0}` or `{"Planeswalker":1234}` where a v2 payload
had a bare `0`. A v2 client therefore fails to deserialise rather than
silently reading a planeswalker attack as an attack on seat 0 — which is
the point of the version bump being mandatory rather than advisory.

### Target context and bounded repeated answers (view 37)

The chooser's `PlayerView.targeting` names the source, its captured printed
rules, an optional `StackText`, `whole_spell`, `second` and `batch_count`.
Other seats receive no targeting context. `whole_spell` requests the full
non-modal spell face; a selected mode/ability uses the exact text locator.

`side` is `Harmful` or `Helpful` when the rules of the effect asking say what it
does to what it names: the selected mode's effects, or an Aura's statics on its
creature (`baylee_engine::target_side`). It is a reading of the card and says
nothing about which target is best. It is absent for a clone, a fight, a redirect,
the second of two target clauses and anything the reading has no row for.
Neither `PROTOCOL_VERSION` nor `VIEW_VERSION` moves: a reader that does not know
the field never sees a difference.

`PlayerAction::ChooseTargetBatch { objects, players, count }` explicitly
answers 2 or more consecutive identical triggered-ability target questions.
The engine checks the current chooser, advertised count, target membership,
cardinality and duplicates. Each occurrence takes the ordinary answer path;
intervening choices, different effects and invalidated targets stop the batch.
There is no persistent automatic targeting policy. Replay records retain this
action and deterministically expand it through the same path.

View 37 also adds `LogEvent::TurnedFaceUp`. Prototype and disguise extend
`CastModeKind`; `TURN_FACE_UP` is a reserved ability-menu index naming a
special action outside the stack. These changes belong to protocol 7.

### What a number counts: `ChooseNumber.reason`

`Pending::ChooseNumber` asks for an X, and since Lose Focus also for how
many times to pay a replicate cost (CR 702.56a). The two are the same
answer, `PlayerAction::ChooseNumber(n)`, and differ in what the question
means, so the question says: `reason` is `NumberPrompt::X` or
`NumberPrompt::Replicate { cost }`, the cost paid each time. A missing
`reason` decodes as `X`, which is every question sent before it existed, so
neither `PROTOCOL_VERSION` nor `VIEW_VERSION` moves. A replicate question
offers `0..=max`, where `max` is the most payments the caster's mana can
cover; the copies then ask their new targets as the trigger resolves, with
the question every copy asks.

`NumberPrompt::Multikicker { cost }` is the same question for a multikicker
(CR 702.33c), and it is a variant a reader before `VIEW_VERSION` 85 cannot
parse. Its `max` is what the floating mana pays once nothing is left to tap,
and the engine's ceiling of 50 (`REPLICATE_CEILING`) while something is, as an
X's is: a client that plans its mana narrows it (`Interaction::cap_number`),
and a count the window cannot reach reverses the cast. So 50 is the most a
spell can be kicked in one cast while lands remain. No printed multikicker asks
for a count near it, and the rule itself sets no limit.

`NumberPrompt::CombatDamage` is one creature's share of a division of combat
damage. Where the attacker has trample and the table asks (CR 702.19b,
`HouseRules.divide_trample`, absent means off, and it is not written while off),
it carries `lethal`: what is lethal to `recipient` (deathtouch and marked damage
counted). The last blocker is then asked too, with `min` that lethal or all that
is left if less, and what it leaves over goes to the player, planeswalker or
battle attacked once every blocker has lethal. A share short of lethal ends that:
`lethal` is absent from then on, nothing goes past them, and the last takes the
rest unasked, as in any other division. So does a share with one answer. Absent
`lethal` decodes as `None`, which is every question sent before it existed, and a
reader of 86 ignores the extra field and still reads `min` and `max`, so neither
`PROTOCOL_VERSION` nor `VIEW_VERSION` moves.

### Where a resolved spell goes

`Pending::ChooseCastMode` also asks where a resolved instant or sorcery goes,
with every option a `CastModeKind::SpellEnding(SpellEnding)` (`VIEW_VERSION`
85), when more than one "instead" wants the move to the graveyard: `Hand`
(buyback), `Rebound`, `Adventure`, or `Exile` (an effect that replaces the
graveyard). `player` is the spell's controller (CR 616.1), so a controlled
player's question is answered by their controller, and `object` is the spell,
still on the stack with its effects done. The answer is
`PlayerAction::ChooseMode` with the option's position. It is not a way to cast:
`cost` is zero, nothing can be cancelled, and no question follows it.

### What a buyback question carries

`YesNoPrompt::Buyback { cost, parts }` (`VIEW_VERSION` 85) is asked as a spell
is cast, with the other additional costs, and only when a yes could be paid.
`cost` is the mana as it stands, after `Modifier::BuybackCostsLess`; `parts`
(`BuybackParts`) counts what else it asks, because the card's own cost parts
hold `'static` filters no wire can carry and a reader must still be able to
name the whole price. The objects are asked after a yes, as `ChooseCards`.
`source` is the card's `AbilityRef::ADDITIONAL_COST`, and no standing answer is
stored under it. `LegalActions::buyback_less` tells a planner what comes off
the buyback cost before the cast begins; absent means none.

`PublicObject::times_kicked` and `PublicObject::bought_back` say, for a spell
on the stack, what was announced for it (CR 601.2b). Every seat is told; both
are absent on anything else, so they cost a view nothing.

### What a question holds an answer to

`apply` refuses an answer only for a reason its question states, and takes
every answer inside what it states. `Pending::answer_fault(&PlayerAction)`
returns that reason as an `AnswerFault`, or `None`; the engine runs it
first and refuses with `IllegalAction(fault.reason())` (`MismatchedAction`
for an answer of the wrong kind), so a client or an agent that checks an
answer with it before sending is never refused for it. Only the seat is
checked before it: a seat the question does not ask gets
`MismatchedAction` whatever it answered, so a refusal never tells it what
the question holds (a search's options are cards in a hidden library).
Three fields carry the bounds a seat needs to check.

- `ChooseCards.total: Option<CardTotal>`. `CardTotal { of, weights,
  at_least, at_most }`: `weights[i]` is what `options[i]` counts for, as
  the engine counts it, and the chosen weights add up to at least
  `at_least` and at most `at_most` (each inclusive, `None` = no bound).
  `of` (`Measure::Power`, `Toughness`, `ManaValue`) says what is summed,
  for a label. Crew N (CR 702.122a) is `of: Power, at_least: Some(N)`
  over each creature's power; a negative power counts below zero
  (CR 107.1b), which a client summing the view's powers floored at zero
  would get wrong. Fault: `TotalTooLow` / `TotalTooHigh`.
- `ChooseBlockers.bounds: Vec<AttackerBound>`. `AttackerBound { attacker,
  min_blockers, max_blockers }`: that attacker is blocked by no creature or
  by `min_blockers..=max_blockers` of them (`u32::MAX` = no most). Menace
  (CR 702.111b) is `2..=u32::MAX`; an attacker not listed has no bound.
  Each blocker is named once (CR 509.1a: it blocks one creature). Faults:
  `TooFewBlockers` / `TooManyBlockers`, `Repeated`.
- `Mulligan.can_take: bool`. `false` once a further mulligan would leave an
  opening hand of zero cards (CR 103.5); `MulliganTake` is then refused
  with `NoFurtherMulligan`.
- The combat requirements (CR 508.1c–d, 509.1c), from fields the
  questions carry: a declaration of attackers satisfying fewer than
  `ChooseAttackers.minimum_required` entries of `required` faults `MustAttack`.
  An absent minimum means `required.len()` for compatibility. `alone`
  defaults to empty; declaring one of its creatures with any other attacker
  faults `NotOffered`, as does sending a creature in `limits` elsewhere.
  A declaration of blockers obeying
  fewer requirements than `ChooseBlockers.obeying`, counted by `demands`,
  faults `MustBlock`.

Each field decodes as `None`, empty and `true` when missing, which is every
question sent before it, and a reader that does not know a field skips it,
so no extra change to `PROTOCOL_VERSION` or `VIEW_VERSION` is needed
for these protocol 8 fields. What `apply` still
refuses, and why no field states it (a card not in the seat's own hand, a
name the pool does not print, another seat's answer), is surveyed in
`docs/pending-constraints.md`.

### Dash (`CastModeKind::Dash`)

A card with dash (CR 702.109a) is offered `CastModeKind::Dash` in
`Pending::ChooseCastMode`, with the dash cost as the option's cost, beside
`Normal`. Dash belongs to the protocol 7 cast options.
The client labels the row with the
keyword in the player's language. The haste and the return at the next end
step are the engine's; the return is an ordinary triggered ability on the
stack, with no question of its own.

### Escape (`CastModeKind::Escape`)

A card with escape (CR 702.138a) in its owner's graveyard is offered
`CastModeKind::Escape` in `Pending::ChooseCastMode`, with the escape mana
as the option's cost, once the graveyard holds enough other cards to exile.
The exile is asked next, as `Pending::ChooseCards` with
`ChoicePrompt::CostExile` and `min == max`, over the other cards in that
graveyard. Like dash, escape belongs to protocol 7 and needs no separate
version change. `PublicObject::flashback` carries the
escape mana to the owner while the cast can be paid, so a planner taps for
it. The client labels the row with the keyword in the player's language.

### Keeping cards during an equalization (protocol 10, view 45)

`ChoicePrompt::Keep`, `KeepLands`, `KeepCreatures` and `KeepPermanents`
identify `ChooseCards` selections whose chosen cards stay; the unchosen cards
will be discarded or sacrificed. The prompt names the correct zone/type in
the client and seat narrator. Exact counts remain
`min == max`. Counts greater than 255 use successive choices over the remaining
options, without applying the sacrifice/discard between those choices.

`LogEvent::CardsKept { player, cards }` announces permanent choices in turn
order so later players can see the earlier decisions. These references preserve
face-down visibility. Private hand choices never produce this event; discards
become public only once everyone has chosen. This adds enum variants, so older
protocol/view readers must refuse the session rather than silently omit them.

## Spell cost planning (protocol 11)

`LegalActions.spell_increases` carries `(ObjectId, CastModeKind, u32)` entries
for generic increases other than commander tax. It defaults to empty and is
omitted when empty. Normal applies to alternative costs; explicit face, prototype
or disguise entries override it and may be zero. Only the acting seat's own
candidate zones and explicit play permissions contribute identities. Clients and
AI plan the additional mana before casting, then consult the refreshed legal
list. Protocol 11 requires all peers to upgrade together: an older planner would
stop at the printed price under Gloom even though the JSON field is additive.

The same version adds default-empty `activation_increases` entries
`(ObjectId, u32)`, identifying generic increases on controlled permanents.
These keep mana planners from treating taxed activations as free mana sources;
manual activations remain governed by the authoritative legal-action lists.

### Spell cost reductions (compatible addition)

`LegalActions.spell_reductions` is the other half of `spell_increases`: the
same `(ObjectId, CastModeKind, u32)` shape, the same identities (the acting
seat's own candidate zones and play permissions) and the same override rule
(`Normal` applies to alternative costs and flashback; face, prototype and
disguise entries override it and may be zero). The amount is the generic mana
the cast's total cost is reduced by: rules effects (Goblin Warchief's "Goblin
spells you cast cost {1} less", `SpellsCostLessPerCounter`) and the card's own
printed reduction (affinity, Surgical Metamorph), which the view cannot
evaluate. A disguise cast has no printed reduction. It defaults to empty and is
omitted when empty, and it never changes what `spell_increases` says: an entry
in the increases still means only the increases.

A planner prices a cast as CR 601.2f determines its total cost: increases
first, then reductions, which take off generic mana only and never go below
`{0}` (CR 118.7a). In the workspace that is one function,
`baylee_ai::spell_price`, which the house, the LLM seat's reach and the
client's planner all call. An older planner that ignores the field prices
the printed cost, which is what every planner did before it existed: it
offers a reduced spell late and taps one land too many, and the engine
still charges the right price. No protocol or view version moves.

Protocol 12 adds `ChoicePrompt::RemoveLandCounters`, identifying the land whose
linked counters will be removed. The German/English client and seat narrator
explain the consequence before confirmation. No view schema change is needed.

### What a question is about

`ChoiceRequest.context` (field 4, additive: absent or empty reads as no
note, and an old client ignores it) is a `baylee_core::wire`-encoded
`baylee_engine::engine::DecisionNote`: the public part of the engine's
`DecisionContext` for the question it rides with, owned. Which printed
ability or mode asks (`printed` as card and face, or a registry `token`,
`ability` as its place in that printed list, `mode`), how far a resolving
ability has run (`done`), the cast route (`cast_mode`, `alternative_cost`,
`cost`), the X (`x`, `life_x`, `x_targets`), the second instance of
"target" and what the first chose (`second_instance`, `first_targets`),
and whether the question is what a clone enters as a copy of (`copying`,
`copy_mods`). An offer of other tokens than those about to be created
(`YesNoPrompt::MayDo`, or `TargetPrompt::CopyOf` where the original is chosen)
has `tokens_instead`: everything that is created after a no (`declined`) and
after a yes (`accepted`), what the other replacements of the same tokens add
included, and whether the offer stands alone, `Before` those (a no brings it
once more behind them) or `After` them. A kind of token is a registry number as
in `PublicObject::token`, a card face it is a copy of, the permanent chosen with
the question, or unnamed; each stands once with its count, first what the offer
is about. A seat that answers as the house does rebuilds the context
from the card registry (`baylee_ai::noted`), so `baylee-seat --mind house`
and its house fallback answer from the context the table's own house reads
(`docs/house-ai.md` §"The seated house").

It tells the seat nothing its view does not:

- **Who is told.** Only the seat that answers the question
  (`decision_actor`), never a spectator or a replay, and only about its
  own announcement: the context names the player whose cast, activation,
  trigger or entering permanent it explains (`DecisionContext::actor`), and
  the note goes to the seat that answers for that player (itself, or its
  controller under CR 724) or to none (`Engine::decision_note_for`). A
  question another seat answers in the middle of someone's announcement (an
  opponent naming the targets) carries no note. A resolving spell or
  ability is on the stack for everyone, so its note goes to whichever seat
  it asks.
- **Which card it names.** The asking card only where the seat may name the
  source: in a zone its view shows, read as the player entitled to look
  (its own hand, a controlled player's hand, the public zones), and not
  face down to it (`view::may_name`). And only where the seat is shown every
  card the note points into (`view::card_shown`; a card in `tokens_instead` it
  is not shown reads as unnamed): a granted ability's text
  is printed on its grantor, a copy's modifications on the copy's card, so
  a grantor in an opponent's hand is never named through the ability it
  granted. Otherwise the note keeps the route, the X and the targets the
  seat named itself and drops which card asks
  (`DecisionNote::without_identity`). The targeting context of the view
  (`targeting`) follows the same two rules.
- **What a reader accepts.** A note that does not read is no note; the
  question stands as before. `tokens_instead` is the last field, and an engine
  from before it (the frozen version-113 workers among them) ends its note ahead
  of it: `DecisionNote::from_wire` reads both, and every reader goes through it.
  `first_targets` reads at most `DecisionNote::MAX_FIRST_TARGETS` (64) and a
  list of tokens at most `TokensInsteadNote::MAX_KINDS` (16, past which the
  writer puts the rest together as one unnamed kind); a frame that names more
  does not read; the house reads an X or a target count past `u16::MAX` as that,
  and an index past its list, a card or token the registry does not hold or
  a card with no face as nothing (`baylee_ai::noted::Noted`).

The gateway forwards it as every seat frame, without decoding it.

## Mutate and dungeon resolution choices (protocol 35, view 82)

`ChooseCastMode` also carries resolution decisions: `MutatePosition(bool)` selects
above/below the existing permanent, `Dungeon` selects an ordinary venture dungeon,
and `DungeonRoom` selects one of its connected rooms. These choices have no mana
cost and appear in the decision drawer even when their source is not a visible
card. Older peers cannot decode these enum variants and must refuse the new
protocol version.

The public object's `TOKEN` status distinguishes an actual token permanent from
`MELDED_CARD`, a physical melded permanent that uses a registered back-image token
identifier. Image identity alone is not rules identity. Internal merged
components are omitted from the command-zone view; the battlefield permanent
shows its top printing and retains its existing object handle.

## Votes (protocol 37, view 83)

A vote (CR 701.38a: each player, starting with a specified player and
proceeding in turn order, chooses one of the choices) is asked of each voter
in turn as `Pending::ChooseCards` with `ChoicePrompt::Vote`, `min == max == 1`;
the options are what that player may vote for. A player with no legal choice
is not asked. Each ballot is announced as it is cast (CR 608.2d), so the next
voter knows every vote before theirs, and nothing about a vote is hidden:

- `LogEvent::Voted { player, object }` is written to every seat's log as the
  ballot is cast, not when the vote is counted. `object` is a `LogObject`
  with the ordinary visibility of what was voted for.
- `PlayerView::ballots` (and `SpectatorView::ballots`) is the vote in
  progress: every `Ballot { voter, choice }` cast so far, in the order cast,
  the same in every seat's view and a spectator's. It is empty outside a
  vote, absent on the wire while empty and read as empty when absent.

The prompt and the log line are enum variants an older reader cannot
decode, so `PROTOCOL_VERSION` is 37 and `VIEW_VERSION` 83; `ballots` alone
would be additive. The client heads the question "Cast your vote" and ends
the prompt line, the voter's and every waiting seat's, with the tally
("Votes so far: …"); the LLM seat reads the prompt in its own words and the
ballots in the log it is narrated.

Protocol 37 also distinguishes the counter kind in
`YesNoPrompt::ApplyAdditionalCountersNext`: `kind: Some(kind)` introduces
that kind through an entry replacement, while `kind: None` adds to each
kind already being placed. The client and LLM narrator name the specific
kind when present. Replacement applicability is recalculated after each
choice (CR 616.1f); an entry replacement must introduce the first counters
before a counter doubler can apply.
