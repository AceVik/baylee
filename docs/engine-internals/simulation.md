# Trying a play in a private copy

[Documentation](../README.md) › [Rules engine](../engine-internals.md)

**What this is.** The **normative** limits of lookahead. **For** authors
of a search policy or an evaluation harness that owns an engine.

**In short.** A fork keeps the point reached in play but deals unseen
cards again with an independent seed. The caller must justify the deck
knowledge it supplies. If the engine cannot hide the real cards while
preserving the rules, it refuses the fork.

## Forking a simulation (training and evaluation)

`Engine::fork_for(seat, decks, policy_seed)` (`engine/simulation.rs`) is
the lookahead seam for whoever already owns the real engine: the host's own
house search (`baylee-gamehost`'s `session/foresight/`, which the engine
server and the client's own table run within each level's bound and the
host's, `docs/house-ai.md` §"Foresight at a host") and the evaluator,
`eval4`, which runs its games in-process through
`baylee_gamehost::session::Session`. A seat playing over the gateway
has no engine to fork. The engine's `fork` feature requires
`L: CardLookup + Clone` and is enabled by gamehost's `foresight` feature.
Keep the harness (gamehost's `simulation`) out of defaults. Workspace
feature unification can otherwise pull it into a hosting binary.
`cargo dev gate shipped-features` checks that boundary.


A harness that plays through a session forks the session instead:
`Session::fork_for(seat, decks, policy_seed)` (`decks` passed through;
`baylee-gamehost`,
`session/simulation.rs`, under gamehost's `simulation` feature and in its own
tests through a dev edge) wraps the engine's fork in a `SimulationSession`.
Every chair keeps its kind — a driven chair stays driven, and `release`
hands it to the agent it kept — and every house agent is the chair's own,
reseeded from the policy seed (never from the table's game id or deal).
Agent views and house answers are built by the same code as the table's
(`session/table.rs`), so the searching seat is shown what the table would
show it and the house plays as it plays there; there is no record, log,
envelope, clock or spectator, and `act_slice`/`pump_at_most` return counts.
It takes `&self`; `session/tests/simulation.rs` pins that a table forked and
played on records, byte for byte, what its twin records.

### What the copy keeps

`fork_for_with_shared` also takes the set of hands actually shared with
this seat. A shared hand stays visible just like an otherwise revealed
hand. A communal planar deck uses the separate `planes` stream. See
[the fork procedure](../../crates/baylee-engine/src/engine/simulation.rs)
and [concealed supplies](objects.md#opening-hands-and-supplies).

A fork is the whole engine copied field by field, so it carries the complete
driver continuation — priority holder, passes, a regrant owed, combat
declaration progress, the cleanup stage, loyalty used, the loop watch's step
count — and no resume point has to be rebuilt. `Engine` is deliberately not
`Clone`: an undisguised copy is the real game's hidden cards and random
stream, so the copy (`simulation::driver::duplicate`) is private and
`fork_for` disguises it before returning. Then, in the fork:

- **Hidden cards are dealt again.** Pools per owner: each opponent's hand
  and library together (the seat knows each one's size and nothing about
  which card is where), each opponent's cards outside the game, and the
  seat's own library. A pool's identities (card, print, rules print, deck
  choices) are sorted by identity — never by `ObjectId` or position — then
  shuffled on the policy seed's `belief` stream and dealt into the same
  zones at the same sizes as **new objects** with fresh ids, version 0 and
  timestamp 0. The old objects are removed from the fork's arena. Ids are
  handed out in deck-list order at setup, so a kept id would name its card
  to anyone holding the list; new ids are allocated in zone order and say
  nothing. What the seat can see now stays out of the deal, the same
  objects in the same places: a hand revealed by a static (`hand_revealed`:
  Revelation, Stromgald Spy), the hand of a player the seat controls
  (`may_inspect_private`, CR 724.4), and a library top a static reveals
  (`library_top_revealed`: Courser of Kruphix, Field of Dreams) — dealing
  those would put a card there the seat knows is not, and with Courser
  change which lands can be played from the top. What the seat knew earlier
  about a hidden card (a top it saw, a card revealed from a hand and kept
  there) is lost with it — losing knowledge is accepted, leaking it is not.
- **Randomness** comes from the policy seed's `future` stream
  (`GameRng::stream`: the policy seed's ChaCha8 key on a stream named for
  its purpose). The real seed, word position and call count are not in the
  fork.
- **The journal** keeps its length and sequence numbers, because rules read
  back into it (spells cast this turn, damage dealt since a source arrived,
  an event's object by its sequence number) and the driver's cursors are
  sequence numbers. `GameStarted`'s seed is zeroed; a move between two zones
  the seat cannot see, and every mention of a removed id, name
  `ObjectId::NO_SOURCE`; a developer command loses its text.
- **Notes about hidden cards** that no rule in the fork can read any more
  are dropped: the copies `damage_sources` keeps of every object as it left
  a zone (`remember_damage_source`, pruned only at the end of the turn), for
  each one taken in a library, outside the game or in another player's
  hand — a draw keeps a copy of the card drawn; `per_turn.drawn`,
  `instruction_drawn`, `wand_of_ith_targets` and `ability_fires` entries
  naming a removed id; the dealt cards' entries in `printed_pt_cda` and
  `offboard_static_candidates`, which the new objects take afresh; and the
  `effect_text_overrides` of effects whose source the deal removed (parked
  ones included, collected before the statics are re-synced, and dropped
  only if the effect is still gone after the sync) or that quote a removed
  card, as the end of the turn would drop them
  (`prune_damage_sources`) — each names a removed card. No other override
  goes: a phased-out permanent's statics are parked, not gone (CR
  702.26b), and keep theirs.
- **Settings**: no seat has capabilities; every other seat's standing
  answers and priority holds are the defaults (they are that seat's private
  setting); the forking seat keeps its own.
- **Derived caches are rebuilt**, not copied: statics are synced
  (`sync_board_rules`, which drops the removed objects' effects and
  registers the dealt cards' off-battlefield statics), the projection is
  invalidated and refreshed, and the priority offer is computed again.

### What the seat knows

`DeckKnowledge` says where the hidden cards are dealt from. Under `Known`
the multiset dealt is read off the real game, which is the opponent's
submitted deck less what has been seen; that is the seat's to read only
when every deck list is public to it (a published precon, a deck the harness
chose). The interned names and the base cache are functions of the submitted
lists and public play, so such a fork keeps them. `Unknown` is refused.
`Prior(&PublicPrior)` is for a seat that knows its own list and no other,
which is every fair level of the house; it is described below.

Every field of `GameState` is classified in one place,
`GameState::audit_fork` (`state/fork.rs`), which destructures the state
without `..` as the snapshot hash does, so a new field does not compile
until somebody has said what a fork does with it: **carried** (public, or a
function of the deck lists), **idle** (a continuation that must be empty —
the entry pipeline, the state-based-action and counter-order choices, a
graveyard-order batch, the draw, discard, miracle and copy queues, token
cleanup — or the fork is refused), **rewritten** (by the deal, the journal
rewrite or the settle), or **checked** for a public record naming a hidden
card. The driver's fields are classified the same way in
`simulation::driver`.

**The invariant:** for fixed seat-visible facts and policy seed, the fork's
hidden zones and future randomness are the same whatever the real hidden
cards and RNG; forking and advancing the fork leave the real engine's
state, hash and RNG unchanged. `engine/simulation_tests.rs` pins both
halves against twin games, together with continuation (the same actions
take source and fork to the same board; a pass already made is kept) and
every refusal below.

### When the other lists are private

**Dealing from a public prior.** A `PublicPrior` holds, for each other
player, a weighted list of cards (`PublicPrior::new().with_player(player,
cards)`; a card listed twice is one entry with the weights added, and the
order of the list does not matter). The caller builds it from what the seat
can see — its own view and its own deck list — and asserts that nothing
else went into it; the engine cannot check that, and a prior computed from
an opponent's list is that list dealt back into the fork. Under
`DeckKnowledge::Prior` the seat's own library is dealt as under `Known`,
from its own hidden cards. Every pool of another owner — a hand the seat
does not see, a library below a revealed top, the cards outside the game —
keeps its zones' sizes, which are public, and has each slot drawn from that
owner's list, with replacement and with probability proportional to weight,
on the policy seed's `belief` stream. A drawn card is a card as a deck entry
with no printing of its own would make it: `PrintRef::UNKNOWN`, no physical
rules print, the default deck choices, and its rules and printed face
admitted through the door setup admits a deck entry by
(`GameState::admit_printed_card`: linked rules, the interned face, its own
power and toughness, its off-battlefield statics), since no deck at the
table need hold it. So the fork takes the engine's `CardLookup`.

The real cards of such a pool are removed unread. `redeal` marks the pool
`Source::Prior`, takes from the game its zones' sizes and its ids — the ids
name what the fork removes and what the journal rewrite forgets — and never
asks an object of it what it is, what it carries or how often it has moved.
Whatever a card there carried (a rider from a reveal, counters, a stale
status) goes with it, where under `Known` it refuses the fork: the mark
belonged to a card the fork does not hold. `SimulationSession` follows:
under a prior the house in every chair but the seat's is told the prior's
cards as its deck, not the real list.

One fact about every deck list is decided again: setup turns graveyard
ordering on (CR 404.3) when any list holds a card that reads the order of a
graveyard, and from then on owners are asked to order simultaneous
arrivals. A fork on a prior asks that of its own cards after the deal
(`GameState::decide_graveyard_order_from_cards`), so a card in a list the
seat has never seen turns nothing on and one the prior deals does.

**The invariant under a prior:** for fixed seat-visible facts, prior and
policy seed, the fork is the same whatever the real hidden cards, **deck
lists** and RNG: the same card under the same id in every slot of every
zone, the same offer, the same journal, the same stream, and the same game
as both are played on with the same answers.
`engine/simulation_tests/prior.rs` pins it against twins whose lists share
no card, with the missing, empty, weightless and unknown-card priors
(`ForkRefusal::UnusablePrior`, each a fact about the prior and the zone
sizes), the seat's own library, determinism and the untouched source.

What remains of the real lists in such a fork is in three places, none of
which a rule can read, each of which a reader of the raw engine can, and
each of which is in the snapshot hash and the fingerprint — so a fork's hash
must not steer a fair seat's play. The **name table** keeps every name the
game interned and the **base cache** every card's rules and printed face,
the other decks' included. Rules reach them only through a card or a name
the fork itself holds: a name's number is compared for equality and never
ordered or iterated by (the legend rule groups by it, "N different names"
sorts and counts), `Names::find` and the cache's lookup are asked about a
card in the fork or a face of one, and a name the real list interned
compares equal to no object once its cards are gone. But the numbers the
dealt cards' names take count the names interned before them, so two forks
of twins print the same game under different numbers unless the lists
interned as many names and the prior lists cards of neither.
The **effect table** keeps its count of registrations, which is the id the
next effect takes, and its generation, which keys the projection: a hidden
card with a static that works in a hand or a library (Grist, the Hunger
Tide) has moved both. Its effect and its text overrides are dropped by the
settle; the two counters stay, and no rule reads them but to tell two
effects apart or to know a cache is stale. The table's monotone hints are
the same kind of record.

### Refusing a fork

**Refusals under a prior** are the refusals below, sorted by what they are
a function of. Kept as they are, because the seat saw the thing happen: no
such seat, the game being over, the opening hands, every suspended
operation and idle continuation, the loop watch, anything but priority or a
declaration (what the engine is in the middle of, and whom it is asking
what, is taken as visible to every seat); a face-down object or card in a
public zone; a commander in a hidden zone, and everything public that
points at a hidden card, each judged by the id alone. A continuous effect
about a hidden card of another owner is refused whichever incarnation it
names, where under `Known` only the current one is: which incarnation the
card is in counts its hidden moves. Not asked at all of another owner's
hidden cards, because the answer is that owner's secret: rules state of
their own (`MarkedHiddenCard`, every mark `plain` lists) and a static that
works where the card hides. The seat's own library is asked both, as under
`Known`. Neither kind: `PrivatePolicy`, another seat's standing answer in
the journal, is a function of that seat's private setting and not of a
card; it is refused under a prior as under `Known`, and tells the seat that
such an answer has been given once.

The invariant is about the hidden **arrangement**, not about **history**.
A public object carries how it got where it is: a card's `version` counts
every zone change it has made, the hidden ones included — a card put on the
bottom by a London mulligan, or put back by Brainstorm and drawn again,
shows more moves than its neighbour once it is public — and the effect
table's identities and generation count every registration. A fork keeps
that history as the game has it (a reader of the raw engine can count a
public card's past moves, which the seat's view does not show); it deals
the present, where every hidden card is, and does not rewrite what
happened.

**Refused** (`ForkRefusal`), because v1 cannot deal under them without
leaking or dropping a rules fact: the opening mulligans (they run on streams
of the real seed); any question but ordinary priority or a combat
declaration (declare attackers, declare blockers: a turn-based action asked
at the start of its step with nothing suspended, whose offer — attackers,
defenders, the blocks each blocker may make — is public); any suspended
operation, named by its driver field (a resolution, a payment window, a
cast or activation in progress, queued triggers, entry questions, delayed
or upkeep work, a library-top announcement, a draw or discard being asked,
a reflexive trigger, triggers not yet scanned, and a miracle check queued —
which the opening draws and each turn's first draw leave in
`pending_miracle` until the engine has offered it (`offer_miracle`), so the
upkeep of turn 1 is refused and a main phase is not, and a player's first
draw in another's turn (their Brainstorm in my main phase) leaves it until
everyone has passed on the empty stack (CR 702.94a); from rules revision 1
a drawn miracle waiting for its reveal (`miracle_draws`) or a reveal that
stands (`miracle_reveals`) is refused the same way); a loop watch
holding a signature (it hashes the real hidden cards) or breaking a loop;
any face-down object (CR 708.2) and face-down exile (CR 406.3); a commander
in a hidden zone; a hidden card with rules state of its own (counters, a
status, riders, a copy's base, a face other than its front) — but not a
stale `kind`: a permanent bounced to a hand is still marked a permanent
there; a hidden card with a static that works in a hand or a library
(`ZoneRef::Hand`, `Library`, `NotBattlefield`: Grist, the Hunger Tide),
because every move between the two registers it again, moving the effect
table's identities and generation and leaving a text override naming the
card — a record of where it has been that a deal cannot rewrite; anything
public pointing at a hidden card — an object's targets, its event object,
its attachment, the source of the ability it is, what was discarded,
sacrificed or tapped to pay for it, its riders; a play permission, a
discovered card, a payment for a card, a delayed trigger's condition or
action, a continuous effect about the card's current incarnation; another
seat's standing answer in the journal (`AutoAnswered`; never in `eval4`,
whose seats send no automation settings); an unknown deck. Every refusal
depends on what the seat can see — when draws happened, what is public,
what the pool's multiset is — never on where a hidden card is.

### When an activation ends

**An activation is in progress from its press until it ends**, and what it
captured for its push is part of it: `activating_abilities` (the source's
ability list, read before a cost can move the source — the Glasspool Mimic
case) and `activating_grant` (a granted ability's definition). Each way an
activation ends empties both: the push takes them, and a mana ability, which
goes on no stack and resolves at once (CR 605.3b), and a reversal after an
answer (`reverse_activation`) release them
(`Engine::release_activation_capture`). So the fork's refusal on these two
fields names an activation still being made. The decision checkpoint and
`fingerprint` include both captures. The snapshot hash excludes them.

`activation_target_choice` records who is activating and which seats
were named. It exists only for an activation, so a special action such
as turning a card face up leaves it empty. Release it when a loyalty
ability reaches the stack too. The snapshot hash includes this field.

For the tests and the rule for converting earlier hashes see
[the activator boundary](../history/2026-11-12-engine-records.md#the-activator-boundary).

### Checking a fork

The twin-game test compares the two forks with `Engine::fingerprint` (every
field) and their whole journals, so a new field or note that carries a real
hidden card into a fork fails it as soon as the fixture exercises it — that
is how the `damage_sources` copies were found, and the review's Grist
override. It exercises draws, land plays, casting and passing, sideboards,
a card defining its own power and toughness and one with a graveyard
static; mechanics it does not reach (searches, wishes, cards put back into
a library) are covered by the refusals and the field-by-field rules above,
not by a twin comparison yet.
