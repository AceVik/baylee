# Objects and setup

[Documentation](../README.md) › [Rules engine](../engine-internals.md)

**What this is.** How a preset becomes a board and how a card keeps its
identity. **Normative.** **For** authors of game modes and card abilities.

**In short.** An arena ID finds a slot. The zone-change version identifies
a particular stay in a zone. An ability on the stack can remember a
permanent that has left even if the same card has already returned.

## Compiled native setup packs

`NativeLookup<L, P>` binds a registry to one `NativeRulePack` at compile time.
An ordinary `CardLookup` refuses a nonempty `HouseRules::rule_pack`; no preset can
select a native executor or supply executable effects. The manifest contains a
nonzero pack/revision and canonical seat-ordered lists of nonzero definition IDs,
with at most eight references per seat and custom formats only. Each pack may
impose smaller limits and must validate its complete derived starting resources.
The adapter checks exact identity and every definition's shared presentation ID
before constructing decks. The marker adds no runtime storage.

Native definitions are setup-only modifiers, command-zone emblems or starting
token permanents. Setup places exactly the admitted sources; it does not execute
a token-creation effect, multiply the loadout or invent enters-the-battlefield
triggers. Permanents have ordinary removal/copy behavior. Emblems use the same
canonical ability collector as stored emblems. After setup there are no pack
callbacks, event bus, clocks, administrative commands or script interpreter in
the rules pipeline. A source's captured trigger survives its departure normally.

The frozen manifest participates in the continuation hash even when an item
changes only setup values. Absent manifests preserve historical JSON and hash
behavior. The compiled lookup travels with engine forks; hosted sessions must
carry that same type through construction, replay and resumption. This kernel
seam does not itself authorize a run or verify an operator's honesty.

`Session<D, Registry>` and `EngineRunner<D, Registry>` preserve that lookup in
recording, exact replay, perspective projection and fair AI simulation. The
Tower artifact binds `NativeLookup<RegistryLookup, tower::Pack>` in both live
and replay paths. Revision two derives opening resources from active catalog
definitions through `baylee-tower::v2::loadout`, requiring an exact two-seat,
unprivileged, frozen-policy preset with repetition detection off. It cannot start
through the unauthenticated development listener. Ordinary hosting identities
cannot start this registry, and ordinary registries cannot accept Tower identities.
Ownership, shop prices and durable verification remain the Tower authority's job.

## Opening hands and supplies

Custom presets may specify bounded `HouseRules::opening` overrides per seat:
1–9 cards per opening draw/redraw, a base hand limit of 1–9, and 0–7 free
London mulligans. The first explicit `SeatSpec::starting_hand` still wins over
the initial draw. An override does not change another seat's allowance; after
the free redraws, keeping bottoms one card per further redraw, and a seat cannot
redraw past a zero-card keep. Card effects still override the base hand limit.
An empty override list preserves existing serialized presets and continuation
hashes; nonempty rules participate in the continuation hash. Public ordinary
table setup does not accept these custom overrides.

Private Adventure tables use `HouseRules::adventure` alongside these overrides.
Expedition tables require one commander per seat and play in Commander mode.
Earlier Adventure tables keep their Freeform preset.
The realm freezes each active loadout. The gateway checks the deck, bans and
allowed card choices before moving a chosen permanent into the starting board.
A signature reserves one physical copy from that seat's shuffled library on
every opening deal. The registry supplies the starting Soldier, Food and
tapped Treasure as ordinary battlefield tokens. After all London bottoms,
each eligible seat scries once in starting-player order through a private
`Pending::Arrange`. Simulations can fork only after this window and discard
the opening effects, including the signature. Only nonempty effects enter
the preset serialization and the engine's continuation hash.

An explicit compiled native pack raises the structural opening/hand/mulligan
ceilings to 32. Its lookup still verifies the exact pack and derives the allowed
resources before allocating the game. Ordinary presets retain 9/9/7. The Tower
run's six equipment slots can therefore apply all their bonuses; they do not
silently clamp paid items to the older three-slot limits.

`HouseRules::supplies` is restricted to custom presets, with one entry per seat,
at most two combined potion charges and one starting seedling. A registry that
cannot resolve a requested supply refuses setup. Original Tower potion objects
are command-zone emblems with ordinary activated abilities: remove one charge
as the cost, then gain five life on the stack or choose one color and add one
mana without the stack. Life gain follows normal game rules and can exceed the
starting life total. Charges do not regenerate during a duel. Their definitions
share the append-only token/ability identity ledger for all view consumers, but
the engine and public status distinguish an emblem from a permanent token.
The seedling is an ordinary green 1/1 Plant token on the starting battlefield.
These are Baylee custom-mode rules, not additional card printings.

`SeatSupplies::concealed` marks run inventory as owner-private. Its absent/false
encoding preserves earlier presets. This contract is admitted only for two-seat
custom games, never for multiplayer. A concealed seat always receives the same
two command-zone source objects, including zero stock, marked by the internal
`PRIVATE_INVENTORY` bit. The bit changes no public object status. Opponent and
spectator projections omit these objects and exact source inspections; control
of another player's turn grants the usual owner access. A paid effect is still
public on the stack. Counter log lines for these setup identities are withheld,
including after their owner leaves before a batched journal is consumed.

Fair simulation forks assume zero unseen opponent consumables. They clear the
private counters, original supply settings and counter-history values, while
preserving fixed source IDs and already-paid effects. Own/controlled inventory
is retained. The regression compares complete continuation hashes and journals
between otherwise identical games with different initial and remaining stock.
Normal games with no concealed supplies return before scanning command zones.
Once any seat has lost, a concealed-inventory search fails closed with
`PrivateInventoryDeparture`. This also covers the unusual continuation where a
win-prevention effect keeps the surviving seat from winning; historical source
copies and already-retired source IDs are never handed to a search policy.

Result verification must retain the original potion source identities and read
the paid counter-removal events, including after a player is eliminated. Treating
an eliminated player's absent command zone as zero remaining charges would
incorrectly consume potions the player never used. Only a verified record may
change the run inventory; the public view is not a consumption receipt.

Command-zone emblems resolve triggered and static abilities through the canonical
object ability lookup, including immutable native definitions. Stored/copied
abilities keep precedence over a definition. The trigger captures that same list
for later resolution, so the collector and stack cannot disagree about its index.
`command_emblems_tests` checks actual upkeep resolution, controller scope, static
non-duplication and stored-list precedence under the compiled loop policies.

## Object model

An `ObjectId` has a 24-bit slot and an 8-bit generation. The
[arena](../../crates/baylee-engine/src/arena.rs) holds objects.
Each object has a zone. Each zone orders its IDs, so shuffling changes
the order of the library. [`ObjectKind`](../../crates/baylee-engine/src/object.rs)
distinguishes cards, spells, permanents (including tokens), emblems
and abilities on the stack. A `CardRef` pairs the rules index with a
`PrintRef` used only for presentation.

The *printed* characteristics are shared, not inlined: an object holds an
`Arc<Characteristics>` handed out by `GameState::bases`, so every copy of a
card in a deck, every token of the same kind and every ability of the same
name on the stack point at one allocation. **Every write goes through
`GameObject::base_mut`**, which splits the sharing first; assigning
`obj.base` a fresh face is the only other legal way to change one. This is
why copying a state need not copy each card's printed characteristics.

The arena is copy-on-write a chunk at a time: slots live in two-slot chunks,
each behind its own `Arc`, a clone shares every chunk, and a write copies only
the chunk it lands in, preserving exact slot order and generations in each
snapshot. `Engine::apply` takes a full decision checkpoint per answer (a
refused or numerically failed answer restores it), so an answer pays for the
chunks it wrote and not for every object in the game. The checkpoint keeps the
event journal's *length*, not the journal: it only grows, and a restore cuts
it back, as `GameState::roll_back` does for a canceled payment. Names, retained
damage sources and the base cache are shared by a clone the same way. Measured
costs are in `docs/dev/perf-baseline.md`.

### Attachments (CR 704.5m, 704.5n, 704.5p)

`eval::permits_enchantment` reads `CantBeEnchantedExceptSource` for Consecrate
Land. Attachment SBAs apply it alongside the enchant filter and protection.
The zone-entry door rejects a forbidden Aura before any battlefield move or ETB
journal entry: it stays in its non-stack zone, or goes from stack to graveyard.
An existing Aura's `AttachSelf` attempt leaves its old attachment intact when
forbidden. The source Aura itself is exempt; another copy is not. Targeting is
still governed separately by the enchant keyword and targeting restrictions.

`sba::attachment_sbas` checks range first in games with limited range
of influence (CR 801.8–9). An ordinary Aura out of range goes to its
owner's graveyard. Other attachments out of range come loose. Then
apply these checks in order.

- An attached creature or battle comes loose and stays on the battlefield
  (CR 704.5p). This includes an Equipment that becomes a creature.
  Reconfigure keeps its Equipment attached because it stops being a
  creature while attached (CR 702.151b).
- For an Aura check the enchant restriction and the host, including a
  player. An ordinary noncreature Aura with a missing or illegal host goes
  to its owner's graveyard (CR 704.5m). Equipment comes loose if its host
  is illegal (CR 704.5n).
- A bestowed Aura that comes loose loses `Rider::Bestowed` and stays as
  a creature (CR 702.103f, `apply_attachment_sbas`). If its target is
  illegal as the spell starts to resolve, it resolves as a creature
  (CR 702.103e, `progress/stack.rs`).

After these checks group the remaining Roles by host and controller.
Only the newest Role in each group stays attached (CR 704.5y).
`collect_role_uniqueness_sbas` breaks timestamp ties by keeping the
higher object id and sends the others to their owners' graveyards.

The check also leaves an unattached Aura creature without bestow on the
battlefield. It detaches other permanents that are neither Auras nor
Equipment, except Fortifications. It does not check whether a
Fortification's host is still a land (CR 301.6, 704.5n).

### A permanent spell keeps what was done to it (CR 400.7a)
An effect a resolution registers on one object names it by id and version
(`EffectFilter::ObjectIs`), and the permanent a spell becomes is a new object
(CR 400.7). The one exception is CR 400.7a: an effect from a spell or ability
that changed a permanent spell on the stack goes on applying to the
permanent. `GameState::move_object` re-points those effects, the
`EffectOrigin::Resolution` ones naming the spell's version, on the move from
the stack to the battlefield (`EffectTable::follow_into_permanent`), and no
other move. A Lace cast at a creature spell makes a creature of the new
colour.

### Source incarnations on the stack (CR 400.7)

Stack abilities and their resolutions retain the source's zone-change version.
A card returning to the battlefield is a different source even when its arena
id is unchanged. Before adding counters, `resolve::counters` checks that
the source still has the captured version.

At resolution, source power queries and source-counter amounts and comparisons
read that exact incarnation, live while it remains and from its departure
snapshot after it leaves (CR 608.2h). Paying
a sacrifice cost can remove the source before its stack ability is created.
Immediate mana abilities retain the pre-payment source version in their
resolution context because they have no stack object. Counter amounts use the
counters remaining after any earlier counter-removal cost, and a color choice
retains the amount across suspension. `engine::cost_source_lki_tests` covers
these paths, a returning source, and power changing before resolution.

Damage uses the retained source incarnation and its last known characteristics.
Tests for all five Circles of Protection distinguish earlier incarnations
of the same source. Choosing an earlier source differs from choosing the current
permanent. Death triggers capture the source before departure, separately from
their new-zone event object. Granted abilities test their recipient against that
same historical incarnation. Explicit event-object damage is distinguished from
ordinary source damage even when their arena ids match. Internal event context
alone grants no source-choice eligibility: the ability must actually read it;
copies retain that eligibility. Omnath and undying regressions cover both sides.
For the limits of version checks see [state triggers](triggers.md#state-triggers-cr-6038)
and [rechecking targets](resolution.md).

Ice Cauldron's linked abilities keep three identities separate (CR 400.7,
607.5). `Rider::ActivationManaNote` belongs to the source permanent's exact
incarnation and rules acquisition: a returned Cauldron has no old note. The
independent `PlayLifetime::WhileExiled` permission belongs to the exact exiled
card incarnation and ends when that incarnation leaves exile. Producing mana
records that exile's version in its provenance; payment accepts that incarnation
or its immediate stack successor (`version + 1`), never a same-named object or a
later exile incarnation. Declining a later optional exile replaces the noted
mana types but retains the previous last-exile reference. Both note halves and
the permission participate in deterministic state hashing.

### Class levels (CR 717.2)

Every permanent defaults to level one. A class level bar changes the
designation of the same battlefield incarnation and journals the new level
once per change. A copied activation that assigns the same level again
produces no second trigger. The designation survives phasing, control
changes and type changes. A copy starts with its own level, and returning
to the battlefield starts a new incarnation. Level counters on a creature
with Level Up remain in the ordinary counter store.

## The counters an ability is about

`Trigger::CountersPut` keeps what was put, by kind and in the order it was put
(`PendingTrigger::event_counters`), as `Rider::CounterJustPut` of the ability
on the stack: `CounterDonor::JustPut` reads it there, whatever has happened to
the permanent since. The riders are hashed with the object (tag 1028).
