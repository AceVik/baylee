# Performance Baseline

Hardware: MacBook M1 Max, 64 GB. Measured with `cargo bench -p baylee-engine`
(criterion, debug assertions off for benches). CI runs the benches
(`--quick`) so they never rot; comparing numbers against this table is a
**manual** step — shared-runner timing is too noisy for a hard regression
gate. (An earlier version of this paragraph claimed automated 10 %
budgets; that job never existed.)

## M1.S4 (2026-08, Rust 1.98)

| Path | Baseline | Blueprint budget | Status |
|---|---|---|---|
| `setup/from_preset` (2×60-card decks, shuffles, opening hands) | 13.8 µs | — | — |
| `state/clone` (full game state, AI lookahead primitive) | 8.6 µs | < 5 µs | ⚠️ optimize in M2 (arena layout) |
| `state/snapshot_hash` | 5.3 µs | — | — |
| `engine/priority_pass_x4` (4× priority pass incl. legality computation) | 3.7 µs | < 50 µs per `legal_actions` | ✅ far under |

Notes:
- Clone is currently dominated by `Vec` allocations in zones/arena; the M2
  plan is copy-on-write zone storage or arena slabs with shared tails.
- Legality is recomputed per priority grant; M2 adds invalidation-scoped
  caches keyed on the effect/event generation.

## Layer projection rewrite (2026-08-31)

Both columns were measured on the same machine in the same session: "before"
is commit `67b1815` with the *current* bench file copied in, so the two runs
measure the same work.

| Path | Before | After | Change |
|---|---|---|---|
| `setup/from_preset` | 13.65 µs | 13.06 µs | −4 % |
| `state/clone` | 8.88 µs | 7.80 µs | −12 % |
| `state/snapshot_hash` | 5.28 µs | 6.25 µs | **+18 %** |
| `engine/priority_pass_x4` | 3.03 µs | 2.78 µs | −8 % |
| `layers/refresh_x1` | 4.05 µs | 4.68 µs | +15 % |
| `layers/refresh_x8` | 15.66 µs | 6.18 µs | **2.5× faster** |
| `layers/refresh_x32` | 116.6 µs | 13.67 µs | **8.5× faster** |

`layers/refresh_xN` is a new bench: a ~60-permanent battlefield under N
anthems, forced to recompute. It exists because nothing else in the file
grows with the number of continuous effects, so the change this table is
about was invisible before.

What the numbers say:

- **Scaling is the point.** Going from 1 to 32 effects cost 28.8× before and
  costs 2.9× now. The old projection sorted every effect from scratch for
  every object it touched (`objects · layers · effects²`); the plan is now
  built once per refresh and each object walks only the effects that can
  reach it (`layers · effects² + objects · effects`). A board under a handful
  of anthems is where real games live, and that is the 2.5× column.
- **The fixed cost went up slightly.** At a single effect the plan build is
  pure overhead (+15 %). That is the trade, and it is the right way round.
- **Clone got 12 % cheaper** because `GameObject` went 768 → 512 B (the
  projection cache became a lazy 24-byte slot). `tests/footprint.rs` keeps it
  there. Since raised to **528 B**: a token now carries the `TokenDef` it was
  made from, which is what gives it its printed abilities (a Treasure that
  can actually be cracked) and the handle the client keys its art on. One
  pointer, ~3 % of the object, taken deliberately against the 33 % the
  cache rewrite bought.
- **`snapshot_hash` regressed 18 % and the cause is the object layout, not
  the added `deathtouched` field** — removing that field from the hash
  entirely measures the same 6.3 µs. It is not on a budgeted path (resync and
  loop-free replay comparison), so it is recorded rather than chased.

## The stack stops being walked (2026-08-31, later)

An Ally deck can put six figures of triggered abilities on the stack. The
layer refresh runs once per engine step and every counter placed invalidates
it, so walking those abilities made the cost of one step proportional to the
whole stack — and an ability on the stack has no characteristic a layer can
change, so all of it was waste. `Zones` now keeps the projectable subset
(spells only) and the refresh reads that instead.

Same machine, same session, one line apart — the bench builds a 20 000-deep
stack of abilities and times one full refresh:

| Path | Before | After | Change |
|---|---|---|---|
| `layers/refresh_over_20k_stack` | 129.6 µs | 8.65 ns | **~15 000×** |

It is a constant now, not a factor, which is the point: extrapolated to the
million-ability stack the rules actually permit, the old path cost ~6.5 ms
per engine step, and there is one step per resolution.

Measured, and *not* fixed here — recorded so the next person does not have
to rediscover it:

- `state/clone` now measures **11.4 µs**, up from the 7.80 µs above. The 16
  bytes `GameObject` gained for the token pointer are far too few to explain
  it, and the cache-line theory was tested and disproved: forcing
  `#[repr(align(64))]` (stride 640, exactly ten lines per slot instead of
  8.5) made it *slower*, 12.37 µs. Clone cost tracks bytes copied linearly,
  so the likeliest explanation is that the 7.80 µs reference is not
  comparable. Worth re-establishing on a quiet machine.
- `Counters` holds four kinds inline, so thousands of tokens with +1/+1
  counters allocate nothing — but the amount is a `u16` with
  `saturating_add` and caps silently at 65 535.

## The printed face moves out of the object (2026-08-31, later still)

`GameObject` inlined 256 bytes of *printed* characteristics — name, mana
cost, the 512-bit subtype bitmap, types, P/T. Every object carried its own
copy even though a 60-card deck prints a dozen faces, a board of three
thousand Zombie tokens prints one, and a stack of a million triggered
abilities prints a handful. The face is now an `Arc<Characteristics>` handed
out by `GameState`'s base cache, and the three places in the engine that
write one go through `GameObject::base_mut`, which splits the sharing first.

Both halves matter. The `Arc` alone shrinks the object; without the cache it
would trade 256 inlined bytes for a `malloc` per object and a cache miss per
read, which is worse at exactly the scale this is for. `create_card`,
`create_bare` and the token factory all take their face from the cache.

Same machine, minutes apart: HEAD in a throwaway worktree against the change,
both with the benches below.

| Bench | Before | After | Change |
|---|---|---|---|
| `state/clone_3k_tokens` | 258.4 µs | 163.2 µs | **−37 %** |
| `state/clone` | 11.37 µs | 8.66 µs | −24 % |
| `setup/from_preset` | 17.86 µs | 13.54 µs | −24 % |
| `engine/priority_pass_x4` | 2.32 µs | 1.89 µs | −19 % |
| `layers/refresh_x32` | 15.23 µs | 13.67 µs | −10 % |
| `layers/refresh_3k_tokens` | 249.4 µs | 244.1 µs | −2 % |
| `layers/refresh_x1` | 6.44 µs | 6.01 µs | −7 % |
| `state/snapshot_hash` | 6.23 µs | 6.29 µs | +1 % |

`GameObject` is **528 → 272 B**; `tests/footprint.rs` holds it there.

Two things the table does not say:

- **The layer refresh barely moved**, and that is the honest result. It reads
  every base once per object, so it trades an inline read for a pointer
  chase into an allocation the whole board shares — a hot line, not a cold
  one, but still a dependent load. What it buys back is the halved arena it
  walks. Net: a few percent, in the right direction.
- **The clone win grows with the board.** At 120 objects it is 24 %; at 3 000
  it is 37 %, because that is where the per-object 256 bytes stopped being
  noise. The AI clones once per ply, so this is the number that compounds.

`state/clone` at **11.37 µs** here also settles the open question from the
section above: the 7.80 µs reference was not comparable, and 11.4 µs was the
real cost of the old layout. Measured fresh, in a worktree with no criterion
history, minutes before the 8.66 µs.

## `SubtypeSet` widened to 1024 bits (2026-09-19, #43)

507 of the old 512 bits were assigned, so the map had to grow before a set
forced it. Both columns are `cargo bench -p baylee-engine --bench basics --
--quick` on this machine minutes apart, the same tree with only
`SUBTYPE_WORDS` flipped, so they measure the width and nothing else.

| Bench | 8 words | 16 words | Change |
|---|---|---|---|
| `setup/from_preset` | 9.39 µs | 9.41 µs | +0.2 % |
| `state/clone` | 5.47 µs | 5.43 µs | −0.8 % |
| `state/clone_3k_tokens` | 124.1 µs | 124.0 µs | −0.1 % |
| `state/snapshot_hash` | 6.39 µs | 7.10 µs | **+11 %** |
| `engine/priority_pass_x4` | 2.17 µs | 2.06 µs | −5 % |
| `layers/refresh_x1` | 5.59 µs | 5.73 µs | +2.5 % |
| `layers/refresh_x8` | 7.10 µs | 7.75 µs | +9 % |
| `layers/refresh_x32` | 13.17 µs | 13.85 µs | +5 % |
| `layers/refresh_3k_tokens` | 207.1 µs | 249.0 µs | **+20 %** |

Sizes, measured the same way: `Characteristics` 256 → 320 B (the budget in
`tests/footprint.rs` was raised to match, deliberately), `PublicObject`
304 → 368 B, and a 25-object view's serialized payload 10 531 → 10 851
bytes — 16 JSON bytes per object that carries a set. **`GameObject` did not
move** (272 B), because it holds its characteristics behind an `Arc`, which
is why `state/clone` is flat in both columns including at 3 000 tokens.

What the numbers say:

- **The cost is proportional to the width and lands on whatever copies or
  reads a whole set**: the snapshot hash walks every word per object, and the
  layer refresh writes a projected `Characteristics` per object. Clone does
  not, because it copies a pointer.
- **It is paid once.** Nine words would have cost a fraction of this and
  bought 69 ids, and then a second widening — which is a second
  `VIEW_VERSION` break. The break is the expensive part, not the bytes.
- **Where to look if it ever bites**: not a narrower set, but the projection
  copying a whole `Characteristics` per object per refresh. The bitmap is its
  largest field, and the base is already shared behind an `Arc` until
  something writes to it.


## Ordered zone removal (2026-09-21)

Stack resolution and drawing both remove the last entry of an ordered zone.
Previously `Zones::remove` searched from the beginning even in that case,
making a complete stack drain quadratic. It now checks the last entry first;
removals elsewhere still use an order-preserving search and removal. The
spell-only projection subset uses the same operation.

Measured on the M1 Max in the same session, using the new benchmark on
`16d98a95` and after the change (20 samples, 1 s warmup, 2 s measurement):

| Benchmark | Before | After |
|---|---|---|
| `zones/drain_stack_100` | 2.437 µs | 240.6 ns |
| `zones/drain_stack_20000` | 63.76 ms | 45.26 µs |

These numbers cover zone removal only, not full ability resolution or whole
games. Zone cloning is outside the timed body. The mixed-removal regression
test checks all eight zones against an independent ordered-list model,
including top, bottom and middle removals, repeated removals, and the stack's
spell subset.

Reproduce with `cargo bench -p baylee-engine --bench basics --
zones/drain_stack --sample-size 20 --measurement-time 2 --warm-up-time 1`;
use Criterion's `--save-baseline before` / `--baseline before` for comparison.

## A second instance of "target" (23.09.2026)

`GameObject` **272 → 280 B**. A fight names two creatures through two
instances of the word "target" (CR 115.3), and the second instance's list and
requirement were first written inline — 32 bytes on every object in every
library, which `tests/footprint.rs` refused at 304 B. They are one
`Option<Box<SecondInstance>>` now: null everywhere but a spell or ability on
the stack that says "target" twice, so `GameState::clone` pays eight bytes per
object and one allocation per such stack object. The budget was raised to 280
deliberately. `state/clone` was **not** re-benched for it; eight bytes on 272
is under 3 % of the object and the arena is not the whole state.

## Where an ability list is printed (24.09.2026)

`GameObject` **280 → 288 B**. A copy's abilities are printed on the copied
card and an ability on the stack keeps its source's, so the object carries
which card and face its own list is (`GameObject::own_face`) — a client draws
that card's sentence, and the list cannot say where it came from: identical
lists share one address, 31 of them in a debug build and 162 in release. A
plain `Option<{ card, face }>` was 12 bytes and measured 296 B; the face is
packed into one `NonZeroU32` instead, so the `Option` is four bytes and the
object grows by the eight its alignment rounds them to. The budget was raised
to 288 deliberately. `state/clone` was not re-benched, on the argument the
entry above makes for the same eight bytes.

## What was paid for a spell (29.09.2026)

`GameObject` **288 → 296 B**. "The sacrificed creature's mana value"
(Eldritch Evolution, Neoform, Birthing Pod) and "the amount of mana spent to
cast this spell" are read back from the stack object as it resolves, and by
then the sacrificed creature is a card in a graveyard. The payment writes a
`PaidRecord` onto the stack object, behind one `Option<Box<…>>` for the reason
`second` is: null on every object that is not a paid-for spell or ability on
the stack, and dropped at every zone change. The eight bytes of the pointer
are the whole cost in a clone (plus one small allocation per spell cast for
mana); the budget was raised to 296 deliberately.
`state/clone` was not re-benched, on the argument the two entries above make
for the same eight bytes.

## "That much" damage an event dealt (29.09.2026)

`GameObject` **296 → 304 B**. Questing Beast deals "that much damage" as the
combat damage that triggered it, so the amount rides from the event onto the
triggered ability as it is put on the stack (`GameObject::event_amount`). It
is an `Option<NonZeroU16>` (damage of 0 is never dealt, CR 120.8), two
bytes; 296 had no padding left, so the object grew by the eight its alignment
rounds to, and a `Box` would have cost the same pointer. The budget was
raised to 304 deliberately. Folding `event_object` and `event_amount` into one
`Option<Box<…>>`, null on every object that is not a triggered ability,
would take the object back to 296 at the cost of touching every reader of
`event_object`. `state/clone` was not re-benched, on the argument the entries
above make for the same eight bytes.

## A chosen card name (29.09.2026)

`GameObject` **296 → 304 B**. "As this artifact enters, choose a card name"
(Pithing Needle) is kept on the permanent as the card and face it names
(`GameObject::chosen_name`), beside the chosen subtype and colour, because the
lock reads it on every offer and the view shows it. It is a `PrintedFace`, so
the `Option` is four bytes; the object had no four-byte hole left and grows by
the eight its alignment rounds them to. The budget was raised to 304
deliberately, and `state/clone` was not re-benched, on the argument the
entries above make for the same eight bytes.

These two entries were made on two branches, each from 296. Merged, the
two fields share the one eight-byte step, and `GameObject` measured 304 B
with both (`tests/footprint.rs`).

## A chosen card type (01.11.2026)

`GameObject` **296 → 304 B**. Serra's Emissary chooses a card type as it
enters, which protection reads while the permanent remains on the battlefield
(`GameObject::chosen_card_type`). The `Option<TypeSet>` occupies four bytes;
there was no four-byte hole, so object alignment rounds the increase to eight
bytes, exactly what a boxed record would cost. The footprint budget was raised
to 304 deliberately. `state/clone` was not re-benched for this field.

Back to **296 B** the same day, in the review: the choice is a rider
(`Rider::ChosenCardType`, beside `Rider::SecondChosenSubtype`), read through
`GameObject::chosen_card_type()`. One card in the pool chooses a card type, so
the eight bytes every object in every cloned state paid for it bought nothing
for the others; the rider costs the Emissary one rider entry.

## What a spell may target is boxed (23.12.2026)

`GameObject` **296 → 280 B**. A number of targets that is itself a count
("up to X target creatures", `TargetConstraint::CountBetween`) carries two
references, and `GameObject::target_req` held the whole requirement inline on
every object: 312 B, over the budget. It is one `Option<Box<…>>` now, null on
everything but a spell or ability with a target on the stack, like the second
target group beside it, and read through `GameObject::target_req()`. That
costs one small allocation per targeted spell or ability; the state hash reads
the same value. The budget was lowered to 280. `state/clone` was not
re-benched.

## The snapshot hash names every field (24.09.2026, #122)

`GameState::snapshot_hash` now takes every struct it walks apart by name, so
it reads about forty fields it used to skip: X, kicker, the chosen mode, the
land drop, the delayed triggers, the queued extra turns, what was used this
turn, the cards outside the game and more. Both columns are on this machine,
under the cargo lock, in two interleaved rounds (old, new, old, new).
`state/snapshot_hash_3k_tokens` is new: the token board from
`layers/refresh_3k_tokens`, where every token carries its definition and has
one entry in `ability_fires`.

| Bench | Before | After | Change |
|---|---|---|---|
| `state/snapshot_hash` | 7.37 / 7.28 µs | 8.41 / 8.25 µs | +14 % |
| `state/snapshot_hash_3k_tokens` | 233 / 232 µs | 259 / 260 µs | +12 % |

The two maps (`ability_fires`, `restriction_info`) are summed entry by entry,
so the order they iterate in cannot reach the hash. The variants below were
measured in an earlier series, on the 3k board with the start-of-game bench in
brackets, where the kept version measured 271 µs (8.25 µs):

- Sorting the entries into a `Vec` first: 328 µs (8.27 µs). It allocates on
  every call and gains nothing.
- A streaming xxh3 state set up per entry: 320 µs. That setup costs more
  than a thirteen-byte entry, so `ability_fires` entries go to the one-shot
  `xxh3_64` instead, which is the kept version.
- A 64-byte write buffer in front of `Xxh3`: 616 µs (15.6 µs), twice as slow.
  `Xxh3::update` already buffers, and a copy of runtime length per write costs
  more than it saves. Not kept.

A token's definition is hashed by its content, never by its address, and on
the 3k board that was about 40 µs in the same series (13 ns a token).
Counters no longer go through a `Vec` per object; what that saves was not
measured on its own.

## A token army's combat stops being quadratic (29.09.2026)

Self-play games where an Ally deck attacks with tens of thousands of tokens
took seconds per answer, and the time was not in the payment search. Four
walks cost permanents × attackers (or permanents × effects): `Filter::Attacking`
scanned the attacker list for every object a filter walk asked about (Kor
Haven's "target attacking creature" is probed at every priority grant); the
blockers offer, and `menace_satisfiable`, asked `can_block` of every
permanent against every attacker; the duplicate checks in the two
declarations were a `contains` per entry; and `compute_legal` asked the whole
effect table per permanent for granted abilities and searched
`mana_abilities` with `contains`. `CombatState` now keeps a sorted index
beside its (private) attacker list, the offer walks `combat::ready_blockers`,
the checks are sets, and the grants are collected once
(`effects::grants`). No legal move changes; `CombatState`'s hash is the one
the derived impl gave, and replays of r001 records reach the same snapshot
hash after every input before and after.

`combat/attack_to_blocks_{100,900}` is new: seat 0 declares 100 or 900
vanilla attackers into a defender with Kor Haven and two creatures, and the
timed body runs from the declaration to the blockers offer. Both columns are
`--quick` runs on the M1 Max in one session, `66a83dd9` with the current
bench file copied in and then this change, under a load average of about
30 from other work; differences under ~10 % on unchanged paths are noise.

| Bench | Before | After | Change |
|---|---|---|---|
| `combat/attack_to_blocks_100` | 61.5 µs | 31.0 µs | −50 % |
| `combat/attack_to_blocks_900` | 2.52 ms | 297.6 µs | **8.5× faster** |
| `engine/priority_pass_x4` | 4.67 µs | 3.42 µs | −27 % |
| `setup/from_preset` | 10.92 µs | 11.04 µs | +1 % |
| `state/clone` | 7.28 µs | 6.35 µs | noise |
| `state/snapshot_hash` | 9.03 µs | 9.10 µs | +1 % |
| `state/snapshot_hash_3k_tokens` | 373.4 µs | 306.2 µs | noise |
| `layers/refresh_x1` | 7.80 µs | 7.37 µs | −6 % |
| `layers/refresh_x8` | 8.91 µs | 9.04 µs | +1 % |
| `layers/refresh_x32` | 15.55 µs | 16.50 µs | +6 % |
| `layers/refresh_over_20k_stack` | 10.29 ns | 10.30 ns | 0 % |
| `state/clone_3k_tokens` | 154.7 µs | 154.5 µs | 0 % |
| `layers/refresh_3k_tokens` | 264.5 µs | 269.1 µs | +2 % |
| `zones/drain_stack_100` | 251.4 ns | 253.4 ns | +1 % |
| `zones/drain_stack_20000` | 46.5 µs | 47.0 µs | +1 % |

From 100 to 900 attackers the step cost 41× before and 9.6× now.
`priority_pass_x4` is the one unchanged path that moved: a land's
`{T}: Add …` has no mana symbol in its cost, and `can_pay_mana` now answers
that without merging pools or walking the effect table.

`compute_legal` alone, in a local probe (not committed) on the shared
testkit, `ci-release`, µs per call:

| Permanents | Granted mana board, before | after | Attack into Kor Haven, before | after |
|---|---|---|---|---|
| 20 | 5.9 | 3.5 | 2.0 | 2.8 |
| 80 | 22.4 | 12.5 | 5.3 | 3.9 |
| 320 | 113.7 | 44.9 | 35.6 | 12.2 |
| 700 | 327.2 | 96.5 | 131.7 | 25.5 |
| 950 | 528.5 | 129.3 | 240.5 | 34.9 |

The granted mana board is n Forests under Great Divide Guide; the attack
board is n vanilla attackers against a defender holding Kor Haven.

Whole games, engine only (a record replayed through `Engine::apply`, nothing
else): r001 game 431 (168,000 permanents by turn 40, one declaration of
33,600 attackers) **54.6 s → 1.3 s**, of which one blockers offer alone was
18–29 s; game 685 **56.0 s → 3.2 s**. Played through `Session` with the
house AI the same games are still slow, and now for another reason: in 431
the AI's `PlayerView::object`, a linear scan over the view, called per
attacker and per blocker option, is 90 % of the main thread's samples,
where `Engine::apply` is 4 % and building the agent's view 2 %.

## What a departing permanent held (29.09.2026)

A permanent leaving the battlefield now asks the exile zones whether a card
there was held "until it leaves the battlefield" (CR 610.3,
`GameState::return_what_departed_hosts_held`): a walk over every exiled card,
once per departure. Nothing in the suite moved a permanent off the
battlefield, so `zones/wrath_60_exile_{0,800}` is new: sixty creatures moved
to the graveyard one after another, with no card or 800 cards in exile. 800
is every card at a table of eight Commander decks; a token in exile ceases to
exist (CR 704.5d), so the exile zone never holds more than the cards.

Scan off (`move_object` skips the call) and on, the whole suite `--quick`,
same machine, back to back, two rounds. The machine was not idle: other
worktrees were compiling, load average 19 to 86 over the four runs.

| Bench | Off | On |
|---|---|---|
| `zones/wrath_60_exile_0` | 11.93 / 12.62 µs | 11.79 / 12.77 µs |
| `zones/wrath_60_exile_800` | 12.33 / 12.85 µs | 106.6 / 83.4 µs |

About 2 ns per exiled card per departure: at the 800-card ceiling a
departure costs about 1.5 µs and a sixty-permanent wrath about 90 µs, once.
At a real table, a few dozen cards in exile, it is well under a tenth of a
microsecond a departure. The other benches move nothing off the battlefield,
and their spread between runs, up to three times and in both directions
between off and on, is the load. No early exit was added: a flag, a count
of live links or a mark on the host is more state to keep in step with the
riders, for a cost no game can see.

## The refresh projects its counters again (29.09.2026)

A projection that counts the board (Ashaya, Soul of the Wild: as big as the
lands you control) read every object the walk had not reached yet as the last
refresh left it, and came out short. The refresh now projects the counting
objects again once the board is done, repeating while one of them moved
(`GameState::refresh_characteristics`). `layers/refresh_x8_counting` is new:
`layers/refresh_x8` with every creature counting the creatures you control,
the repeat at its widest.

Both columns are this M1 Max under a shared load (load average 15 to 50),
"before" being `9dbd6e56` with the current bench file. The two bench binaries
ran alternately, six `--quick` rounds each, and each cell is the smallest
median of the six: a single round's median moved several times over on rows
neither commit touches. The rows below were run six rounds more; both series
are given.

| Bench | Before | After | Change |
|---|---|---|---|
| `layers/refresh_x8_counting` | 13.64 / 12.81 µs | 22.14 / 22.05 µs | **+62 / +72 %** |
| `layers/refresh_over_20k_stack` | 10.27 / 10.18 ns | 11.64 / 11.32 ns | +13 / +11 % |
| `layers/refresh_x1` | 6.29 / 6.01 µs | 6.43 / 6.26 µs | +2 / +4 % |
| `layers/refresh_x8` | 7.73 / 7.50 µs | 8.37 / 7.50 µs | +8 / 0 % |
| `layers/refresh_x32` | 14.51 / 15.18 µs | 15.22 / 14.69 µs | +5 / −3 % |
| `layers/refresh_3k_tokens` | 269.5 / 266.4 µs | 281.4 / 276.7 µs | +4 / +4 % |
| `engine/priority_pass_x4` | 3.09 / 2.82 µs | 3.36 / 2.88 µs | +9 / +2 % |

- **A board where something counts pays one more projection per counter.**
  With every creature a counter that is 1.6 to 1.7 times the refresh; a real
  board has one or two, and every other board has none and projects nothing
  twice.
- **The fixed cost is about a nanosecond.** `refresh_over_20k_stack` projects
  nothing at all, so its 1.1 to 1.4 ns is the new bookkeeping (a list that
  stays empty and never allocates) on every refresh.
- The other rows moved within what the same code moves between rounds here
  (`state/clone`, which neither commit touches: +2 %).


2026-10-02: captured token ability provenance uses `AbilityOrigin` in the
existing four-byte provenance slot (card face or token id). The footprint test
still measures `GameObject = 312 B`, `GameState = 1912 B`; neither budget was
raised. A separate two-byte field would round the object to 320 B and was
replaced with the packed representation before committing.

## 2026-10-03 — atomic decision checkpoints (Alpha integration)

`Engine::apply` now restores the entire last published decision when a numeric
capacity failure occurs after costs or automatic effects have run. The snapshot
includes the driver, journal, random state and nested mana obligations. This has
an observable cost; it is not covered by the older priority-pass timings above.

Same-machine `--quick` measurements of `engine/priority_pass_x4`:

| Current integration variant | Estimate |
|---|---:|
| Eager arena and journal snapshot | 47.65 µs |
| Copy-on-write arena | 28.51 µs |
| Copy-on-write arena and journal (retained implementation) | 27.52 µs |
| Same code with checkpoint temporarily disabled, measurement only | 5.98 µs |

The disabled-checkpoint control was restored immediately after the measurement;
it does **not** satisfy atomic refusal and is not an alternative production path.
The retained version still costs about 21.5 µs more across four passes in this
fixture. These short runs identify the tradeoff, not a statistically established
performance bound. `state/clone` with shared arena/journal measured 4.97 µs.

Arena and journal clones share immutable vectors. Their first actual mutation
copies the vector; subsequent writes within the same decision do not. Failed
lookups and no-op journal truncation do not force a copy. Hashes and serialized
journal contents remain structural; allocation identity is never rules state.
The clone-isolation, journal round-trip and numeric-refusal regressions cover
append, removal, rollback and replay. Larger mutable boards and long journals
still require measurement before claiming this overhead is acceptable there.


A later controlled follow-up tried retaining one checkpoint and refreshing its
buffers with field-complete `clone_from` implementations. All atomic-refusal,
nested target-batch and replay checks passed, but the actual priority path was
**32.50 µs**, versus **30.46 µs** for fresh complete snapshots measured immediately
afterward in the same client-running environment. The attempt was removed; it
is not a retained optimization. The earlier 27.52 µs run is not a simultaneous
control for this comparison.

The diagnostic state-only measurements were 5.20 µs for a fresh clone and
4.25 µs for the experimental refresh; names and zones alone were 0.27 µs and
0.32 µs. Reusing some allocations did not improve the measured engine path.
`basics` now exposes separate clone-from, names and zones measurements for
further investigation. The production path still takes and restores a complete
checkpoint, with the retained arena/journal copy-on-write storage above; no
numeric-capacity threshold or rollback omission was introduced.


## Server and tooling (2026-10-06, 0.1.0-beta.6)

Everything outside the rules kernel: the gateway, the engine process's
transport, the catalog, the database, xtask and the build. Same M1 Max, but
**shared**: other sessions were compiling throughout, at load averages of 10
to 150 on ten cores, and each figure below carries what the machine was doing
only as far as "busy". Read the ratios, which were taken minutes apart in one
session, rather than the absolute times. Every figure is reproducible with the
command beside it.

### How to measure

| What | Command |
|---|---|
| Gateway under load | `DATABASE_URL=… cargo test --release -p baylee-gateway --test e2e load:: -- --ignored --nocapture` (knobs `LOAD_GAMES`, `LOAD_LOBBY`, `LOAD_CHURN`, `LOAD_ECHOES`, `LOAD_ECHO_HZ`, `LOAD_BLAST`, `LOAD_BYTES`) |
| One frame in the engine process | `cargo bench -p baylee-engine-server --bench frames` |
| Catalog search | `EXPLAIN (ANALYZE, BUFFERS)` of `search_sql()` (`crates/baylee-catalog/src/sql.rs`) against an ingested catalog |
| Engine-server start | spawn the dev harness with `PORT=0 BAYLEE_PORT_FILE=…` and time the port file |

The load bench runs a real gateway (own port, own schema) and a stand-in
engine that answers in-band, so the bytes it routes carry their own send time
and the gateway's own CPU (`ps`) is read beside the wall clock. Its seats and
engines share one test process with four runtime threads, so the round-trip
times include that process's own scheduling; the gateway's CPU per frame is
the cleaner number.

### The gateway (200 lobby feeds, 50 games of two, release)

| | Before | After | What changed |
|---|---|---|---|
| Gateway CPU per lobby change | 12.6 ms | 2.2–2.8 ms | names read once per account, not once per feed per change |
| … per listing pushed | 63 µs | 13 µs | (the rest is the listing's JSON, rendered per feed) |
| Open + leave a room, p50 / p99 | 30 / 80 ms | 2.4 / 8.2 ms | the feeds' 400 queries a change no longer hold the pool |
| … while 100 seats send, p50 | 142 ms | 2.9 ms | |
| 50 games opened with the feeds open | 23.3 s | 6.5 s | |
| Seat → engine → seat, p50 / p99, quiet | 2.3 / 7.1 ms | 2.0 / 3.0 ms | no lobby lock per frame |
| … beside lobby churn, p50 / p99 | 3.4 / 15.7 ms | 1.3 / 3.4 ms | |
| Fan-out, gateway CPU per 16 KiB frame | 23 µs | 16 µs | `Bytes` end to end, one channel per seat |
| Resident memory per game (two seats, engine link) | 672 KiB | 344 KiB | 8 KiB / 32 KiB read buffers instead of 128 KiB |
| Peak after a 100-frame burst to every seat | 169 MB | 84 MB | no copy per listener |
| Idle | 21.5 MB | 21.5 MB | |
| Per lobby feed | 26 KiB | 26 KiB | |

Seat round trips forwarded about 10 000 frames a second at 19–27 µs of
gateway CPU each, before and after: what a forwarded frame costs is the
socket's syscalls and the runtime's wake-ups, not the copies. The fan-out
delivered 110–145 000 frames a second (2 GB/s) bound by the bench's own
client.

Found while measuring: tungstenite zeroes its whole read buffer before every
read (`FrameCodec::read_in`), 128 KiB by default, which a sample of the
forwarding gateway showed as `bzero` beside `recvfrom`. Every websocket the
client and the seat bridge open still uses the default.

### The engine process (`frames` bench)

| Path | Time |
|---|---|
| `setup` (preset JSON to a built game) | 350–480 µs |
| `attach` (a seat's whole state: static, view, log) | 60–110 µs |
| `resync` | 28–34 µs |
| `answer_keep` (a mulligan answer that moves the game, two seats' frames) | 165–230 µs |
| Start to serving (dev harness, release) | 20 ms median (9 ms min), 8.8 MB resident |

The frames weigh 23.6 KB (attach, four envelopes), 13.8 KB (resync) and
7.7 KB (an answer). Protobuf around them is noise: 0.4 µs to encode a resync's
four envelopes, 0.4 µs to decode them, and the gateway's unwrap of a seat
frame went from 485 ns to 102 ns once the payload stayed a slice of the frame.
A sample of `answer_keep` puts about a fifth of it in
`GameState::snapshot_hash` and most of the rest in serializing the views to
JSON, both in the engine and gamehost lanes. Records are already gzipped
(`flate2`, level 6) in 32 KiB pieces at most every 30 s.

### Catalog search (542 177 printings, 41 991 search rows, warm)

| Query | Time |
|---|---|
| A name (`bolt`, `sol ring`, `goblin guide` in German) | 1–3 ms |
| A common word (`dragon`) | 6.6 ms |
| Rules text (`draw a card`, 3 753 hits) | 18 ms |
| One letter (`e`, no bigram: every row) | 262 ms |
| Cold cache | 10–110 ms, 338 ms for one letter |

No client calls `/catalog/search` today (the deck builder searches the
pool), so this was measured and left alone. The one-letter case and the text
tier's join back to `card_search` per hit are where a change would go.

Rules text moved to `card_search_text` on 4.11.2026, one vector per face and
language, on 547 958 printings and a machine building at the same time: 550 863
rows, 230 MB with a 54 MB index, and `card_search` down from 232 MB to 67 MB;
`creature` 146 ms, `flying` 25 ms, `ziehe eine karte` 25 ms, `稲妻` 7 ms, a whole
rebuild 44 s. The figures above were not taken again beside them.

### The database

`session_token` was the one table following an account away without an index
on the account. The guest purge (`DELETE … WHERE guest AND NOT EXISTS (live
session)`) cascades into it once per guest: 2 000 lapsed guests among 50 000
with two sessions each took **9.1 s** holding the rows, **76 ms** with the
index (migration 14); deleting one account 7.5 → 3.3 ms. The other hot reads
(a session by its token, decks by account, uploads, records) were already
indexed.

### xtask and the build

| | Before | After |
|---|---|---|
| `codegen --check` (release) | 63.7 s | 4.9 s |
| `codegen --tables` | 1.0 s | |
| `validate` | 0.5 s | |
| `cargo build --workspace`, nothing changed, in a worktree | 23.7 s | 0.8 s |
| … after touching the gateway | | 4.4 s |
| … after touching `baylee-protocol` | | 24.9 s (21 units; `baylee-client` 8 s + its binary 14 s) |
| … from clean (debug) | 3 min 46 s | |

Codegen spent all but a second spawning rustfmt once per machine-owned card,
one after another; it now runs one rustfmt per core over a share of them
(`format_rust_many`, held to formatting each alone by a test). The no-change
build was `baylee-build`'s script watching `../../.git/HEAD`, which in a
linked worktree does not exist, and cargo calls a missing watched path
changed on every build, so every agent's worktree rebuilt the gateway, the
engine-server, the client and xtask each time.

## The engine profiled and cleaned up (2026-10-06, task E for 0.1.0-beta.6)

All numbers are this M1 Max (10 cores) while other worktrees compiled: load
average 10 to 130 over the session. Whole workloads are compared by
**instructions retired** (`/usr/bin/time -l`), which moved by under 0.1 %
between repeated runs where wall time moved by tens of percent; wall time is
given beside them as the minimum of the runs. Criterion rows are the minimum
of three alternating rounds' medians, "before" being `a27c5139`'s bench
binary run in the same rounds.

### The workloads, before and after

| Workload | Before | After | Change |
|---|---:|---:|---:|
| `ai_match sharp sharp 1..30` (120 acceptance-deck games, 116 562 answers), instructions | 120.3 G | 58.4 G | **−51 %** |
| same, wall (min of two) | 9.09 s | 4.65 s | −49 % |
| same, peak RSS | 18.5 MiB | 16.5 MiB | −11 % |
| `selfplay --games 100 --threads 1 --name cmp` (records, views, agents), instructions | 101.0 G | 50.3 G | **−50 %** |
| same, wall | 7.76 s | 4.39 s (user) | −43 % |
| same, peak RSS | 37.9 MB | 42.0 MB | **+11 %** |

The games are the same games: `ai_match`'s whole JSON output (outcomes,
answer counts, the last answers of every game) is byte-identical, all 100
`selfplay` games have the same answers, turns and outcomes, and the 200
games `selfplay` recorded with the build before this work replay through
`convert` built after it with every one of their 169 623 snapshot hashes
equal (`refused {}`). Self-play's RSS grew by what the snapshot memo keeps
(the bytes of every arena chunk and a reference to it, so a superseded chunk
lives until the next hash).

Where the time went before (`sample`, `ai_match`, 5 132 samples):
`snapshot_hash` 35 % (the harness, and `Session` for the record, hash after
every answer), the decision checkpoint 29 % (`GameState::clone` 9 %, the
arena's copy-on-write copying the *whole* slot vector on the answer's first
write 11 %, dropping the checkpoint 9 %), gamehost's `player_view` 8 %. The
same split held in `selfplay`.

### What changed, in the order it was measured

Instructions retired; each step on top of the one before.

| Step | `ai_match` | `selfplay` |
|---|---:|---:|
| `a27c5139` | 120.3 G | 101.0 G |
| arena copied a 16-slot chunk at a time; checkpoint keeps the journal's length; refresh writes only what moved | 111.4 G | |
| 8-slot chunks | 108.8 G | |
| retained damage sources `Arc`'d | 108.2 G | |
| buffered hasher, subtype set and mana cost as fixed-size writes | 101.2 G | 85.2 G |
| snapshot memo, hasher writers `#[inline]` | 86.6 G | 72.8 G |
| name interner shared by a clone | | 57.8 G |
| memo keeps retained damage sources too | | 56.9 G |
| 2-slot chunks | | 50.1 G |
| source capture walks the exile lists | | 49.0 G |
| the file splits, clippy (final) | 58.4 G | 50.3 G |

The last row is a pure move plus clippy's spellings; it cost 1.3 G in
`selfplay`, which three single-change rebuilds (`put` inlined always, the old
subtype-word loop, the capture before it became two methods) did not explain
— code layout, as far as could be told.

- **Decision checkpoint.** `Engine::apply` clones the whole state per answer
  (`docs/engine-internals.md` §"Object model"). The arena was one
  `Arc<Vec<Slot>>`, so the first write after the clone copied every object:
  copy-on-write in name only. It is chunked now, and the journal is no
  longer in the checkpoint at all (only its length; it only grows). The
  journal's clone had made the answer's first event copy the whole journal,
  once per answer: quadratic over a game.
- **`CachedChar` lost its generation stamp**, written on every refresh and
  read by nothing: `CachedChar` 16 → 8 B, `GameObject` 304 → 296 B (budget
  312 → 296; before this change it measured 304 B, not the 312 B the
  2026-10-02 entry gives). The refresh now asks before it writes
  (`CachedChar::holds`), so an untouched object's chunk stays shared.
  `GameState` itself is 2 656 B.
- **Clone of a start-of-game state**, release probe: 5.9 → 1.4 µs once the
  retained damage sources were shared, and the name interner (`Names`, two
  copies of every name string per clone) went behind an `Arc` later.
- **Snapshot hash**, byte for byte the same: a 256-byte write buffer in front
  of xxh3 (`hasher.rs`), and a memo of each arena chunk's and retained damage
  source's bytes, reused while the chunk is the same allocation
  (`state::hash::SnapshotMemo`). The `state/snapshot_hash*` benches hash one
  state over and over, so they measure the memo's hit path: 19.6 → 7.0 µs
  and 320 → 112 µs at 3 000 tokens.
- **Source capture** (`GameState::capture_source_references`, on every zone
  change) walked the whole arena for exiled cards; it walks the exile lists,
  which debug builds check hold exactly the exiled objects on every capture.

### The arena is copied a chunk at a time

Chunk size against 100 self-play games (instructions) and the 3 000-token
board's clone (criterion, same session):

| Slots per chunk | `selfplay` | `state/clone_3k_tokens` |
|---:|---:|---:|
| 1 | 50.4 G | — |
| 2 (kept) | 50.1 G | 7.96 µs |
| 4 | 52.1 G | 5.44 µs |
| 8 | 56.9 G | 4.48 µs |

Smaller chunks copy less per answer and let the memo keep more of the
board; they cost one reference count per chunk per clone, which is what the
token board pays — microseconds beside the ~1 ms an answer on such a board
takes (`combat/attack_to_blocks_900`).

### Criterion, before and after

| Bench | Before | After | Change |
|---|---:|---:|---:|
| `setup/from_preset` | 32.62 µs | 33.28 µs | +2 % |
| `state/clone` | 5.16 µs | 1.37 µs | −74 % |
| `state/names_clone` | 190.65 ns | 9.81 ns | −95 % |
| `state/zones_clone` | 208.97 ns | 207.07 ns | −1 % |
| `state/snapshot_hash` (memo hit) | 19.57 µs | 7.02 µs | −64 % |
| `state/snapshot_hash_3k_tokens` (memo hit) | 319.55 µs | 111.55 µs | −65 % |
| `engine/priority_pass_x4` | 30.12 µs | 13.80 µs | −54 % |
| `layers/refresh_x1` | 11.12 µs | 8.04 µs | −28 % |
| `layers/refresh_x8` | 14.96 µs | 12.26 µs | −18 % |
| `layers/refresh_x32` | 29.64 µs | 28.36 µs | −4 % |
| `layers/refresh_x8_counting` | 36.56 µs | 35.19 µs | −4 % |
| `layers/refresh_over_20k_stack` | 13.28 ns | 13.14 ns | −1 % |
| `state/clone_3k_tokens` | 5.26 µs | 7.73 µs | **+47 %** |
| `layers/refresh_3k_tokens` | 465.96 µs | 516.53 µs | +11 % (spread ±72 %) |
| `zones/wrath_60_exile_0` | 58.07 µs | 43.67 µs | −25 % |
| `zones/wrath_60_exile_800` | 251.75 µs | 272.44 µs | +8 % (spread ±79 %) |
| `zones/drain_stack_20000` | 45.13 µs | 45.79 µs | +1 % |
| `combat/attack_to_blocks_100` | 131.53 µs | 99.19 µs | −25 % |
| `combat/attack_to_blocks_900` | 995.43 µs | 965.25 µs | −3 % |

`priority_pass_x4`, the checkpoint's own bench (27.5 µs on 2026-10-03,
5.98 µs with the checkpoint switched off), is at 13.8 µs. `clone_3k_tokens`
is the chunk size's price, above. The 900-attacker blocks offer and the
800-card exile walk are unmoved: their time is in combat legality and in the
exile list, which this work did not touch.

No `unsafe`, intrinsics or SIMD were added: xxh3 already vectorises, and the
profile's hashing cost was serialisation and call overhead, which the buffer
and the memo removed. Every remaining step was allocation and copying.

### Left for others, measured

- **The record hash is defined over the raw byte stream**, and is still
  28 % of self-play: xxh3 over every chunk's bytes, after every answer.
  Defining it over per-chunk digests would make it a few percent, and would
  make every stored record (the gateway's, the feedback service's, the
  training runs') fail to replay. That is the owner's and the training
  lane's decision, not an optimisation.
- **gamehost**: `Session::agent_view` / `player_view` are 15–18 % of
  self-play, and the harness's loop key formats every `Pending` with
  `format!("{pending:?}")` (`harness::pending_fingerprint`, 2 %).

### The card tests split, and compile time

`card_tests/{creatures,lands,instants,sorceries,enchantments,artifacts}.rs`
(273 000 lines) are one module per card now, at the card's own path; the
engine's four largest files are directory modules (`state/`, `resolve/`,
`engine/progress/`, `casting/`). `cargo build -p baylee-engine --tests`,
under load averages of 15 to 45:

| | Before | After |
|---|---:|---:|
| clean engine build (wall / user) | 46.8 s / 79.6 s, 47.0 s / 78.0 s | 52.5 s / 83.9 s, 83.6 s / 96.8 s |
| one test edited (four edits) | 21.9, 16.5, 17.1, 17.2 s | 16.7, 17.8, 15.6, 15.4 s |

No measurable effect under this load: the test binary is one crate either
way, and a one-line edit still rebuilds and links it.

## The client at rest, second round (2026-10-08)

The owner's report after the table work (07.10.): the MacBook stutters and its
fans get loud. Same M1 Max, built-in display at 2× (1708×1028 logical,
3416×2056 px, and the phone frame 844×386), `dist` builds (`release` + line
tables) with `dev-control`; before is `8973728ac`, after is
`c41/client-perf-2`. Every row is two interleaved passes (before, after,
before, after) on fresh tables against the house AI, the client on a copied
config with the music muted; ranges are the two passes. CPU is the process's
CPU time over wall time (all threads), energy is `top`'s energy impact over
the same 8 s, GPU is Metal System Trace ms per wall second. Raw rows, the
method and every A/B: `.claude/ux-table/mocks/real/perf2-measures.md`.

| Table | Frame | State | Frames/s | CPU | Energy | GPU ms/s | Allocations a frame | RSS |
|---|---|---|---|---|---|---|---|---|
| 6 seats | 1708 | rest | 60 → **30** | 57–58 % → **34 %** | 54 → **33** | 521–575 → **313–375** | 4.1–4.2 k, 1.9 MB → 3.3–3.6 k, 1.0 MB | 540 → 495 MB |
| 6 seats | 1708 | play | 60 → 59–60 | 57–61 % → **46 %** | 54–57 → **43–44** | 504–594 → 484–536 | 4.1–5.0 k, 1.9–2.2 MB → 4.3 k, 1.3 MB | 504–543 → 499–503 MB |
| 6 seats | 844 | rest | 60 → 30 | 54–57 % → **33 %** | 51–54 → **32** | 298–311 → **102–105** | 3.7 k, 1.6 MB → 2.9–3.0 k, 0.8 MB | 508–546 → 565 MB |
| 6 seats | 844 | play | 60 | 53–57 % → **45–47 %** | 50–54 → **43–45** | 302–317 → **204–212** | 3.7–4.2 k → 3.4–3.6 k | 510–549 → 570 MB |
| duel | 1708 | rest | 60 → 30 | 57 % → **32–34 %** | 53–54 → **32–34** | 543–547 → **329–360** | 3.5 k, 1.7 MB → 2.7–2.8 k, 0.8 MB | 520–524 → 505–514 MB |
| duel | 1708 | play | 60 | 56–58 % → **45–47 %** | 53–55 → **43–45** | 539–583 → 520–548 | 3.9–4.0 k → 3.3–3.4 k, 1.0 MB | 529 → 459–471 MB |
| duel | 844 | rest | 60 → 30 | 51–55 % → **31–33 %** | 49–52 → **31–32** | 336–353 → **131–145** | 3.4–3.7 k → 3.1–3.2 k | 534–554 → 481–497 MB |

Frame time at rest is the pacing's (p50 16.7 → 33.4 ms, p99 17.5–21 → 36–37
ms); in play p50 16.7 ms both, p95 17.2–18.6 → 18.2–19.3 ms. Main-schedule
time per frame in play is unchanged (p50 1.09–1.33 → 1.15–1.34 ms); at rest it
reads 1.1–1.3 → 1.8–2.5 ms a frame at half the frames (the scheduler puts a
lightly loaded main thread on the efficiency cores), 65–76 ms a second either
way. Startup to the harness answering: 1.19–1.43 s → 1.24–1.39 s, unchanged.
Six visits in the Spotlight (each a tear) from full rate: worst frame 18.5–20.2
ms before, 19.1–20.8 ms after, main schedule at most 4.4 ms; the 48 ms first
frame the arrangements round saw did not appear in either build. GPU ms/s in
play is the least comparable column: two different games, and a GPU that is
less busy clocks down, so the same work reads longer (`docs/perf-client.md`).

What changed, and what each measured on its own (`perf2-measures.md` has the
pairs):

- **A table at rest draws 30 frames** (`graphics::RestLimit`, a per-device
  setting since, "Bildrate in Ruhe" 30 or 60, 60 = no easing under a cap of 60): two seconds
  after the last input and the last thing the game did. The largest single
  item: every shader and every system at half the rate.
- **The cloth's slow fields are baked** once per cut (`client-core::feltwarp`):
  403 → 328 GPU ms/s at six seats, the same rate (ceiling 418 → 303); the
  picture moves by RMSE 0.21 levels. Native builds only: the browser has one
  thread to bake on and computes the fields per pixel, as before. Resizing a
  six-seat table between the two frames five times holds RSS flat (518 MB).
- **No light work**: bevy's light-visibility checks run only with a light, and
  the table camera clusters nothing on the CPU — the four GPU clustering passes
  and the bin unpacking (~10 ms/s) are gone, and a fifth of the main thread's
  allocations with the visibility checks.
- **Extraction on one thread**: process CPU 39 → 35 % at a duel at rest (one
  binary, an environment switch since removed), and the per-system tasks the
  multi-threaded executor allocated every frame.
- **A muted orchestra is paused**: the audio thread was 11 % of the process's
  samples rendering a score at volume 0, 1.5 % after; the bank is read in place
  (17 MB of heap gone, +6 % to render an audible second).
- **What has not changed is not written**: the keyboard system, the life flash,
  the decision clock, the Scryfall door, the seat bars, the preview's flip,
  the granted-actions sheet and the action shelf touched the duel, the
  settings, the texts or eleven `Node`s on every frame (found with bevy's
  `track_location`); each is guarded and tested at rest.

Allocations: what is left at rest is mostly bevy's and wgpu's own — bind
groups and staging buffers made every frame on the render thread and the
compute pool, bevy_winit building a `SystemState` every redraw, taffy and
picking on the main thread. `/allocs` (`devctl::perf`) names the sites;
`/perf` now reports `main_allocs_per_frame`, the part the app's own systems
own (600–1 000 at rest after this round).

Left, measured: the wasm bundle is 62.9 MB (15.6 MB brotli), of which the
orchestra's PCM bank is 8.9 MB (5.6 MB brotli, 36 % of the download) —
fetching it after the first frame is the next startup win for the browser. A
render scale needs the table camera on an offscreen target and picking mapped
into it (bevy 0.19's `MainPassResolutionOverride` only shrinks the viewport
and wants an upscaler). The vein distances are the felt's next cost (418 →
349 GPU ms/s with them taken out), but they are the sharp part and stay per
pixel.

## The client's final round before beta.6 (2026-10-09)

Everything that landed after the second round (arrangements and the
Spotlight tear, the plates and their top-edge lines, the decision sheets,
cancel-cast, dial v2, table packing, the clock pills, the phone's stack,
the Windows startup, music v2) measured once more, and what crept back
fixed. Same M1 Max, built-in display at 2× (1708×1028 logical and the phone
frame 844×386), `dist` builds with `dev-control`; before is `9f7337609`
(main with music v2), after is `7c1c5fed7` (`c41/client-final` before its
file moves). Two interleaved passes on fresh tables against the house AI,
the client on a copied config with the music muted unless said; other
sessions held the machine at load 4–10 throughout. The 08.10 column is the
second round's after (`perf2-measures.md`). Raw rows, the switches, tears,
`/changed` and `/allocs` before and after:
`.claude/ux-table/mocks/real/perf3-measures.md`.

At rest (30 frames a second in every row; frame p50/p95/p99 ≈ 33.4/35–36/36–38 ms in both builds):

| Table | Frame | 08.10 CPU / energy / GPU ms/s | Before CPU | After CPU | Energy before → after | GPU ms/s before → after | Main-thread allocations a frame | Main schedule p50 |
|---|---|---|---|---|---|---|---|---|
| 8 seats | 1708 | — | 31.2–32.7 % | 32.0–32.1 % | 31.0–32.4 → 31.7–31.9 | 258–260 → 254–262 | 700–734 → **548–601** | 2.16 → 2.12 ms |
| 8 seats | 844 | — | 31.6–32.1 % | **30.9–31.0 %** | 31.7–32.0 → 30.7–30.9 | 88–94 → 90–94 | 851–853 → **537–615** | 2.35 → 2.03 ms |
| 6 seats | 1708 | 34 % / 33 / 313–375 | 29.7–31.1 % | 30.1–31.3 % | 29.2–30.8 → 29.9–31.1 | 257–271 → 258–261 | 624–693 → 623–648 | 1.89 → 1.78 ms |
| 6 seats | 844 | 33 % / 32 / 102–105 | 31.8–32.3 % | 31.7 % | 31.8–32.3 → 31.6–31.7 | 87–90 → 88 | 757–770 → **640–652** | 2.26 → 2.06 ms |
| duel | 1708 | 32–34 % / 32–34 / 329–360 | 31.8–32.1 % | 31.7–32.0 % | 31.7–32.0 → 31.5–32.0 | 258–267 → 253–271 | 605–658 → 552–622 | 1.77 → 1.65 ms |
| duel | 844 | 31–33 % / 31–32 / 131–145 | 30.4–31.3 % | 32.7–32.8 % | 29.9–31.2 → 32.5–32.8 | 102–109 → 95–108 | 652–729 → 621–637 | 2.01 → 1.91 ms |
| front door, settled | 1708 | — | 25.4–25.5 % | 24.1–24.9 % | 25.5–25.6 → 24.0–24.9 | 263–274 → 276–277 | 357–359 both | — |
| front door, resting (1 fps) | 1708 | — | 2.0–2.1 % | 2.0–2.1 % | 2.0 → 1.9–2.0 | 11–14 → 13 | 357–358 both | — |

At rest a table's CPU is the renderer's (Metal, bevy's extraction and its
per-frame bind groups and staging buffers, the compute pool's tasks), and it
did not move beyond the noise between two passes: what this round removed is
main-thread work, which reads as the main schedule's p50 (5–14 % lower) and
its allocations (up to a third fewer at eight seats). Nothing regressed
since 08.10: the GPU at a six-seat table at rest is 257–271 ms/s against
313–375 then, so the dial v2, the tear and the packing added no idle shader
cost. RSS 470–580 MB at a table and 340–390 MB at the front door in both
builds. Startup to the harness answering: 0.60–0.73 s in both (1.2–1.4 s on
08.10). Play rows are in the raw file and are two different games; they are
not compared here.

The music (v2, four themes), what it costs where it is heard, Time Profiler
6 s on each build: the audio thread is 4.3–5.1 % of a core at a duel at rest
with the music playing (0.6–1.1 % muted: the paused orchestra) and 2.3–2.4 %
at the resting front door (0.7–0.8 % muted); the process at a duel at rest
36–37 % of a core playing against 31–34 % muted, at the resting front door
3.3–3.5 % against 1.8–2.1 %. Inside the audio thread the orchestra's inner
loop (`render` 33 %, one interpolated PCM read per voice per sample `pair`
27 %, rodio's resampler 3 %) is all there is, and it was left as designed.

Arrangement switches (Ring → Upright ring and back, three each, at six and
eight seats) and six Spotlight tears per table: a switch's worst frame is
the rest pace's 35–37 ms and its worst main schedule 2.6–3.9 ms in both
builds, one 47 ms frame in the after build's 24; a tear's worst frame is
18.4–24.7 ms and its main schedule at most 4.1 ms in both. The upright
ring's own layout, which every rebuild pays, went from 1.05 ms to 0.40 ms
at eight seats (criterion, below), under the frame's noise.

What changed, and what each measured:

- **A table at rest is no longer written.** `/changed` (new, below) found
  nine systems that marked the duel changed on every frame through a
  mutable borrow (`mem::take`, `as_mut`, `&mut duel`, an assignment of the
  value it held) and two that relaid the interface (a hand card's shade and
  `Node.top`; a chosen-type label's `Node` handed to a helper as `&mut`).
  With the duel changed every frame every `duel.is_changed()` guard ran as if
  the game had moved. Each has a test that runs its system twice and is red
  with the old code (eleven in all); at a six-seat table at rest `/changed`
  now shows no `Duel`, no `Node` and no material written, only the waiting
  chip's breath and the clocks' seconds.
- **The hand's cloth is not re-uploaded every frame.** `frontal::hang` wrote
  the virtual clock into every cloth material each frame — the only material
  modified at rest, prepared again with a new bind group and uniform buffer
  each time; the shader reads `globals.time` now, as the ambience does.
- **The players' strip skips a resting table again.** It keyed on the
  window's change tick, which bevy's winit glue bumps every frame, and rebuilt
  every seat's facts, names and numbers: the main thread's largest site of
  our own in `/allocs` before.
- **The upright ring** lays its ellipse once and searches its shape on a
  table of plain numbers: 254 → 87 µs at four seats, 760 → 258 µs at six,
  1.05 → 0.40 ms at eight; 41,552 arranged tables printed before and after
  are identical.
- **`Prompt::Priority`** no longer copies the legal actions on every call.

`/changed` is dev-control's: `{"frames":N}` arms it, `{}` answers what was
marked changed per component and resource and, in a build with
`bevy/track_location`, by which line; `/allocs` now ranks by our innermost
source line, which a line-tables build could not name before.


### Linked choices without a per-object size increase (2026-10-11)

Batch 43 needs full-width acquisition identities for copied rules, plus names
and numbers belonging to those acquisitions. Keeping two enlarged riders inline
made `GameObject` measure 328 B and failed the existing 296 B budget.
`RiderSet` now uses a vector: empty lists allocate nothing and object size is
**288 B**, 8 B below the previous budget and 40 B below the rejected layout.
The budget itself is unchanged. Nonempty rider lists now allocate; this is a
measured object-size result, not a claim that every rider-heavy workload runs
faster. The subsequent engine performance pass should include those workloads.

Measured on aarch64 macOS with the footprint integration test: `Characteristics`
288 B, `CachedChar` 8 B, `GameObject` 288 B, `GameState` 3056 B. All 5,781 engine
unit tests and both footprint tests passed after the storage change. The new
minimum-power creature choice uses one scan over the battlefield, including
negative power and tied or indestructible creatures. No unsafe code is involved.


## SBA: bereits gelöschte Deathtouch-Marken erhalten die COW-Chunks (2026-10-14)

Der Reset liest jetzt zuerst `object.deathtouched` und ruft `object_mut`
nur für gesetzte Marken auf. Die bisherige Schleife kopierte dabei auch
unveränderte Arena-Chunks, solange ein Checkpoint oder Hash-Memo sie hielt.
Die Reihenfolge, das Zurücksetzen ausgephaster Überlebender und alle
Regel-/API-/Wire-Daten bleiben unverändert. Es wurde nur dieser Guard geändert;
der Benchmark-Code erhielt ausschließlich die Korrektur seiner alten Aussage
über angebliche CI-Zeitbudgets.

Die beiden fokussierten A/B/A-Runden zeigen **12,17–12,40 % kürzere Zeiten
bei 100 Angreifern** und **9,21–9,46 % bei 900**. Die größte A-Rückkehrabweichung
ist 0,52 %. Das ist kein allgemeiner Gewinn für jeden Pfad: Die gezielte
Kontrollwiederholung zeigt weiterhin **+1,72 %** bei
`state/snapshot_hash_3k_tokens` und **+0,93 %** bei `rally/refresh/1000`,
jeweils mit getrennten 95-%-Medianintervallen gegenüber beiden As. Die Ursache
dieser kleinen Nachteile ist nicht isoliert; sie wird nicht als Rauschen
weginterpretiert und in diesem Paket nicht durch weitere Optimierungen verfolgt.

### Aufbau und Identität

MacBook M1 Max, 64 GB, macOS 26.6.2; Rust 1.99.0
(`b940084d7eb6a299eb4bfeb8e34901bc051e7ac4`, LLVM 23.1.1),
`aarch64-apple-darwin`. Ausgangs-HEAD für beide Builds:
`354e2d7ae7f5787a14037b9bcf1a0505ca0344e6`.
A enthält die neue Test-Fixture, aber die unveränderte Produktionsschleife;
B unterscheidet sich im Engine-Quellstand ausschließlich durch den Guard.
Die Benchmark-Quellen, Manifeste, Lockdatei, Toolchain und Cargo-Konfiguration
wurden zwischen A und B per Prüfsumme verglichen.

Beide Programme wurden vor dem jeweils nächsten Build in getrennte,
schreibgeschützte Verzeichnisse kopiert, inklusive dSYM. Bench-Profil:
`lto=thin`, `codegen-units=1`, `debug=line-tables-only`,
`split-debuginfo=packed`, `CARGO_INCREMENTAL=0`. Kein veränderliches
Baylee-Dylib hängt an den versiegelten Programmen; `otool -L` nennt nur
Systembibliotheken. SHA-256:

| Artefakt | SHA-256 |
|---|---|
| A `basics` | `a18b9b1287fc979426716b1f550084d37d8345ebbbfbb79d11e3f80472d53bac` |
| B `basics` | `5443073497d25d5e86db1a4a07919ff869f36c3b1bf00f63e1f775f371de58da` |
| Pool vor dem Refactor, A und B | `dcd164559a4e1b32f68d9a40b1b0d930e1792dc5d7772d67acc844ce2cce9cb3` |

Alle drei Pool-Dumps sind per `cmp` bytegleich: **3.318 Karten,
9.879.151 Bytes**. Der aufbewahrte Dateiname endet zwar auf `.json`, der
Inhalt ist formatiertes Rust-`Debug`. Pool-Identität belegt unveränderte
Kartendefinitionen, nicht allein vollständige Engine-/Replay-Äquivalenz.

Rotnachweis, Builds, Guard, gezielte Tests, Messungen und Profiling liefen
seriell unter einem äußeren Cargo-Lock (`engine-sba-reset`).
Alle zwölf Messläufe starteten bei Load <4 (2,14–3,48); ab 10 verweigert der
Driver die Messung. Kein Client, Server oder Modell wurde dafür gestartet.
Jeder Lauf besitzt ein eigenes Criterion-Verzeichnis; die Programme wurden
vor und nach jedem Lauf auf unveränderte SHA-256 geprüft.

### Fokussierte A/B/A-Runden

Unveränderte `combat/attack_to_blocks_100` und `_900`: Angriffserklärung
und Prioritätspässe bis zur Blockerfrage, mit bestehenden Verhaltensassertions.
Der Fixture-Aufbau und die abschließende Engine-Zerstörung liegen außerhalb
der gemessenen Routine; Checkpoints innerhalb von `Engine::apply` gehören dazu.
Je Lauf 30 Samples, 1 s Aufwärmen, 3 s Zielmessdauer. Alle Zellen sind
Median **µs/op [95-%-KI]**; Δ ist B gegenüber dem arithmetischen Mittelpunkt
der beiden A-Mediane. Samples und Intervalle verschiedener Läufe werden
weder gepoolt noch gemittelt.

| Runde / Angreifer | A1 | B | A2 | B / A-Mitte | B / A1 | B / A2 | A2 / A1 |
|---|---|---|---|---|---|---|---|
| 1 / 100 | 109.572 [109.389–109.981] | 96.288 [96.163–96.569] | 109.681 [109.626–110.364] | -12.17 % | -12.12 % | -12.21 % | +0.10 % |
| 1 / 900 | 1211.916 [1205.822–1217.697] | 1102.227 [1100.418–1109.250] | 1216.054 [1211.032–1220.987] | -9.21 % | -9.05 % | -9.36 % | +0.34 % |
| 2 / 100 | 110.001 [109.739–110.689] | 96.615 [96.512–96.749] | 110.577 [110.463–111.002] | -12.40 % | -12.17 % | -12.63 % | +0.52 % |
| 2 / 900 | 1212.094 [1209.451–1220.005] | 1100.117 [1096.676–1104.737] | 1217.930 [1212.053–1220.870] | -9.46 % | -9.24 % | -9.67 % | +0.48 % |

### Kurzer Survey und gezielte Kontrollwiederholung

Der Survey umfasst alle 24 `basics`-Einträge: je 10 Samples, 0,5 s Aufwärmen,
1 s Zielmessdauer. Rohmediane in **ns/op**; vollständige Einzelintervalle und
Samples stehen in den verlinkten Messdaten. Diese kurzen Läufe sind eine
Kontrolle und keine eigenständige Behauptung hoher Messgenauigkeit.

| Benchmark | A1 | B | A2 | B / A-Mitte | A2 / A1 |
|---|---|---|---|---|---|
| `combat/attack_to_blocks_100` | 109771.885 | 96545.794 | 109703.118 | -12.02 % | -0.06 % |
| `combat/attack_to_blocks_900` | 1216133.889 | 1117343.061 | 1206813.675 | -7.77 % | -0.77 % |
| `engine/priority_pass_x4` | 13783.870 | 13880.032 | 13501.445 | +1.74 % | -2.05 % |
| `layers/refresh_3k_tokens` | 580732.632 | 569135.188 | 582685.334 | -2.16 % | +0.34 % |
| `layers/refresh_over_20k_stack` | 14.338 | 14.351 | 14.336 | +0.09 % | -0.01 % |
| `layers/refresh_x1` | 9571.595 | 9473.422 | 9559.837 | -0.96 % | -0.12 % |
| `layers/refresh_x32` | 31050.585 | 30695.532 | 31394.311 | -1.69 % | +1.11 % |
| `layers/refresh_x8` | 14333.213 | 14063.681 | 14481.820 | -2.39 % | +1.04 % |
| `layers/refresh_x8_counting` | 37771.424 | 37265.846 | 37459.466 | -0.93 % | -0.83 % |
| `rally/refresh/100` | 30876.215 | 30871.291 | 29982.850 | +1.45 % | -2.89 % |
| `rally/refresh/1000` | 504195.266 | 511401.042 | 504092.504 | +1.44 % | -0.02 % |
| `rally/refresh/3000` | 1508417.813 | 1522782.292 | 1510189.887 | +0.89 % | +0.12 % |
| `setup/from_preset` | 35983.638 | 35983.934 | 35990.545 | -0.01 % | +0.02 % |
| `state/clone` | 1590.935 | 1639.497 | 1605.944 | +2.57 % | +0.94 % |
| `state/clone_3k_tokens` | 7506.657 | 7446.099 | 7548.033 | -1.08 % | +0.55 % |
| `state/clone_from` | 1610.314 | 1630.484 | 1592.305 | +1.82 % | -1.12 % |
| `state/names_clone` | 9.516 | 9.512 | 9.535 | -0.14 % | +0.20 % |
| `state/snapshot_hash` | 7147.093 | 7200.938 | 7111.951 | +1.00 % | -0.49 % |
| `state/snapshot_hash_3k_tokens` | 97483.177 | 102744.504 | 98536.350 | +4.83 % | +1.08 % |
| `state/zones_clone` | 201.152 | 201.402 | 201.203 | +0.11 % | +0.02 % |
| `zones/drain_stack_100` | 234.871 | 234.851 | 234.343 | +0.10 % | -0.22 % |
| `zones/drain_stack_20000` | 43874.087 | 43812.736 | 43897.447 | -0.17 % | +0.05 % |
| `zones/wrath_60_exile_0` | 43432.334 | 42371.784 | 42728.908 | -1.65 % | -1.62 % |
| `zones/wrath_60_exile_800` | 248042.278 | 247883.250 | 247920.447 | -0.04 % | -0.05 % |

Jeder Survey-Pfad, dessen B-Median über beiden As lag, wurde nochmals mit
30 Samples / 1 s / 3 s in einer eigenen A/B/A-Runde gemessen, auch bei
Abweichungen unter einem Prozent. Keine Quellen oder Programme wurden dafür
geändert. Mediane **ns/op [95-%-KI]**:

| Benchmark | A1 | B | A2 | B / A-Mitte | A2 / A1 |
|---|---|---|---|---|---|
| `engine/priority_pass_x4` | 13397.372 [12907.803–13697.139] | 13473.388 [13117.199–13962.604] | 13528.586 [13070.526–13934.975] | +0.08 % | +0.98 % |
| `layers/refresh_over_20k_stack` | 14.383 [14.338–14.414] | 14.429 [14.395–14.446] | 14.366 [14.335–14.410] | +0.38 % | -0.12 % |
| `rally/refresh/1000` | 504839.246 [504319.318–505396.146] | 509411.791 [508443.729–510470.047] | 504589.782 [503407.861–505940.708] | +0.93 % | -0.05 % |
| `rally/refresh/3000` | 1510693.887 [1508587.508–1513244.725] | 1512776.825 [1512219.456–1514343.719] | 1509632.644 [1507746.586–1514953.829] | +0.17 % | -0.07 % |
| `state/clone` | 1613.714 [1610.309–1619.036] | 1583.431 [1581.980–1584.597] | 1587.023 [1585.652–1590.117] | -1.06 % | -1.65 % |
| `state/clone_from` | 1579.256 [1576.482–1580.986] | 1573.773 [1570.913–1575.462] | 1576.288 [1573.441–1579.589] | -0.25 % | -0.19 % |
| `state/snapshot_hash` | 7071.376 [7056.236–7081.652] | 7167.462 [7153.291–7185.070] | 7159.545 [7148.090–7170.094] | +0.73 % | +1.25 % |
| `state/snapshot_hash_3k_tokens` | 104344.304 [103968.931–105019.085] | 105896.164 [105579.263–106214.286] | 103874.357 [103321.672–104991.631] | +1.72 % | -0.45 % |
| `state/zones_clone` | 201.339 [201.141–201.667] | 201.286 [201.238–201.401] | 201.673 [201.280–202.974] | -0.11 % | +0.17 % |

`priority_pass_x4` liegt danach innerhalb der A-Spanne, die ursprünglichen
Clone-Nachteile bestätigen sich nicht. Beim großen Snapshot-Hash sinkt der
Nachteil von +4,83 % im Survey auf die oben genannten +1,72 %; er verschwindet
also nicht. Rohe Prozess-Instruktionen, CPU-Zeit und RSS aus `time -l` sind
nur Diagnostik: Criterion passt Iterationszahlen an, und der Prozess enthält
auch ungemessenen Aufbau. Daraus werden keine Allokationen pro Antwort oder
arbeitsspezifischen Instruktionsersparnisse berechnet.

### Separates Profiling und Verhaltensnachweis

Nach 30 s Abkühlung und erneutem Quiet-Check (Load 2,21) liefen A und B
nacheinander mit `--profile-time 30 --exact combat/attack_to_blocks_900`.
`sample` beobachtete jeweils die genaue PID für 10 s mit 1-ms-Intervall.
Die Line-Tables lösen den SBA-Aufrufer `run_machine` an `progress.rs:534`
(`run_state_based_actions`) sowie `Arc<[Slot<GameObject>]>::make_mut` und
`GameObject::clone` auf. Innere SBA-Funktionen sind teilweise inlined.

Die Auswertung trennt Criterion-Aufbau (`bencher.rs:247/262`) und gemessene
Routine (`:250/266`) und zählt verschachtelte inklusive Arc-Samples nicht
doppelt. Innerhalb der gemessenen Routine erscheinen bei A **136 inklusive
Stack-Samples** unter SBA → Arena-`make_mut`, bei B **keines**. Insgesamt
wurden dort 2.127 bzw. 2.144 Samples zugeordnet; zusätzliche 5.115 bzw. 5.094
entfallen auf Aufbau. Das stützt die COW-Zuordnung auch außerhalb des Aufbaus.
Es sind statistische Stack-Samples, keine Allokationszählung und kein Nachweis,
dass B insgesamt nicht mehr allokiert. Andere echte Arena-Schreibzugriffe
bleiben sichtbar. Profile und Auswertungsmethode: `docs/perf-data/p3-sba-reset-2026-10-14/profile-summary.json` (seit 2df0b7fe8 nur noch in der Git-Geschichte: `git show 2df0b7fe8^:docs/perf-data/p3-sba-reset-2026-10-14/profile-summary.json`).

Der neue Sharing-Test scheitert auf A tatsächlich an
`untouched arena chunk 60 was copied`, während der Survivor-Test bereits dort
besteht. Auf B bestehen beide. Der Sharing-Test hält einen Checkpoint und
prüft über zwei unveränderte SBA-Pässe Chunk-Identität, Fingerprint und
Snapshot-Hash. Der Survivor-Test schützt Schaden, Indestructible, Phasing,
Checkpoint-Isolation und die Wiederholung nach dem Löschen gesetzter Marken.
Ein anfänglicher Fixture-Compilefehler (`KeywordSet::insert` existiert nicht)
wurde vor diesem Rotnachweis durch die tatsächliche Zuweisungs-API behoben.
Ein hart codierter Chunkindex im Logprüfer wurde durch die Prüfung der
konkreten Kopier-Assertion mit numerischem Index ersetzt; die Rust-Assertions
wurden dafür nicht abgeschwächt.

Gezielte Tests auf B: `sba::tests` **25**, `deathtouch` **13**, `phas` **65**,
`state::tests` **38** (einschließlich Hash-Memo-Referenz), `arena::tests` **10**,
alle grün; diese Filter überlappen. Formatcheck der drei Rust-Dateien und
`cargo clippy --locked --offline -p baylee-engine --lib --tests --bench basics
-- -D warnings` sind grün. Die vollständigen P3-Gates auf `743ec35c8`
(cargo-deny, Hauptgate, Feature-Gate, WASM-Gate) sind ebenfalls grün;
14.351 Tests bestanden, 21 unverändert übersprungen. Details und Zeiten
stehen im Abschnitt „Manafarben ohne kurzlebige Planner-Quellen“ in
[perf-client.md](../perf-client.md). Dieser spätere Stand ergänzt den Guard
um die dort separat beschriebene Client-Optimierung; die Engine-Quelle
des Guards blieb seit den Benchmarks unverändert.

Rohdaten und Belege, seit 2df0b7fe8 nur in der Git-Geschichte (`git show 2df0b7fe8^:docs/perf-data/p3-sba-reset-2026-10-14/<Datei>`): 111 Einzelmessungen (`measurements.json`),
A/B/A-Auswertung (`summary.json`), Build-/Pool-Provenienz (`provenance.json`),
Validierungslogs (`validation/`), aufgezeichnete Driver-Skripte (`scripts/`),
SHA-256-Dateiliste (`files.sha256.json`). Die öffentlichen Exporte sind redigierte Archivbelege (`REDACTION.md`):
Home-Pfade, temporäre Pfade, Sessionname und Image-UUIDs wurden neutralisiert.
Die Skripte sind keine unmittelbar ausführbare Anleitung. Originale,
versiegelte Programme, dSYMs und Dumps bleiben im privaten temporären Speicher.
Binary-/Pool-Hashes und sämtliche Messwerte sind unverändert; die Dateiliste
enthält die nach der Redaktion neu berechneten SHA-256-Werte.

## The engine counted over three shapes (2026-11-06)

Every figure is instructions, counted by `valgrind --tool=callgrind` on the
`selfplay` profile, from the start of `engine_perf::play_all` to its end, so the
card registry and the deck files are left out. Instruction counts do not move
with the load the machine was under; wall time did, and none is claimed here.

`crates/baylee-perf/src/bin/engine_perf.rs` is the workload: sixteen seeded
games over every house deck, in three shapes.

| Shape | What it plays | Games | Answers |
|---|---|---:|---:|
| `house` | recorded house games, the self-play runner's path | 16 | 14 142 |
| `decide` | both chairs driven the way `eval4` drives a net's chair: every seat observes, the asked seat is given its view, the game is hashed | 16 | 11 791 |
| `search` | one chair driven, four worlds forked at every fourth of its priorities, each rolled out 24 actions | 16 | 10 458 (1 152 forks, 27 022 rollout steps) |

```text
cargo build --profile selfplay -p baylee-perf --features simulation
valgrind --tool=callgrind --toggle-collect='engine_perf::play_all' \
    target/selfplay/engine_perf house
target/selfplay/engine_perf house --verify
```

Each step on top of the one before, in billions of instructions:

| Step | `house` | `decide` | `search` |
|---|---:|---:|---:|
| `c42/shared` at `03b2223e8` | 10.608 | 31.535 | 21.854 |
| the arena hashed as a digest per chunk | 8.910 | | |
| a mana provenance digested once; frames nobody reads not made | 8.229 | 16.190 | 19.446 |
| a view reads the grants and the lands' production once | 8.175 | 13.367 | 19.199 |
| a zone sized before it is built, a seat set walked by its bits, a grant's wording read once a view | 7.778 | 12.161 | 17.617 |
| a card nothing grants escape is not priced for it | 7.555 | 12.074 | 17.463 |
| a land's basic-type colours stay on the stack | 7.537 | 12.062 | 17.431 |
| all of it against `03b2223e8` | −28.9 % | −61.7 % | −20.2 % |

Where the time went before: in `house`, `snapshot_hash` 28 %, the house agent's
view 22 %, `Engine::apply` 31 %; in `decide`, the frames 41 %; in `search`,
`player_view` 43 %, `Engine::apply` 28 %.

- **The hash takes a chunk's digest, not its bytes.** The memo of 2026-10-06
  kept each chunk's bytes and fed them through xxh3 again after every answer,
  which that entry left as a decision for the owner because it would stop every
  stored record replaying. Until the first release candidate that contract does
  not bind, so the arena goes in as eight bytes a chunk: arena hashing is 0.7 %
  of `house` now. This moves every hash; the fixture was refreshed, and the
  refresh checks every public `seen` digest and the finish on the way.
- **A mana provenance is digested once.** Every entry of `restriction_info` was
  digested again through a streaming hasher on every hash, about fifty a hash
  and 5 % of `house`. An entry is never written after `deposit`, so it keeps its
  digest; a debug assertion in the hash recomputes it, which holds the whole
  test suite to that. The hash does not move.
- **A driven chair counted as a socket.** Every answer built and serialized a
  whole view for every driven seat, and `eval4`, `arena`, `league` and `fuzz`
  dropped the result. `Session::discard_frames` stops that; `eval4` keeps its
  frames when a shadow's watching model reads them.
- **A view reads the board once.** It asked the whole effect table for granted
  abilities per permanent, twice, and solved what every land makes per land that
  asks. `ViewBoard` holds both for one view; it borrows the state, so it cannot
  outlive the board it read. The engine's own offer did this already.
- **`realloc` was moving `PublicObject`s.** A `filter_map` promises no length, so
  each zone grew by doubling and moved every object built so far, 4.6 % of
  `decide`. A zone is sized first now.
- **`SeatSet::iter` tested all sixteen seats**, twice per object on the table,
  for sets that are nearly always empty. It walks the set bits, held to the plain
  reading over all 65 536 sets.

Callgrind's inclusive figures mislead around recursion and around functions
split by inlining: `colors_of` read 2 400 instructions a call on a line
annotation and 340 in the callee tree. Exclusive costs and the tree are what
these steps were chosen from.

The games are the same games. `--verify` digests every action with its seat,
every view and question as JSON, and every hash; all 48 games give the same
`actions` and `views` as the baseline, and only the first step moved `hashes`.

### What a build for one CPU gains (2026-11-06)

Measurement only: no shipped build setting changed. One source (`610302291`), one
change per build, set through `RUSTFLAGS` or `CARGO_PROFILE_SELFPLAY_LTO` for that
build alone, each with its own target directory, on the `selfplay` profile.

Measured on the notebook: Ryzen 7 PRO 7840U (Zen 4, AVX-512), `performance`
governor, otherwise idle, pinned to one core. Seconds are the user CPU time of the
whole process, startup included, median of seven rounds with the builds alternating
inside each round, and the range of the seven in brackets. Instructions are
callgrind's from `play_all`, as above. These seconds are this notebook's and say
nothing exact about the training machine.

| Build | `house` s | `decide` s | `search` s | `house` G | `decide` G | `search` G |
|---|---:|---:|---:|---:|---:|---:|
| generic (reference) | 0.76 [0.75–0.76] | 1.04 [1.03–1.05] | 1.63 [1.61–1.64] | 7.778 | 12.154 | 17.622 |
| `target-cpu=x86-64-v3` | 0.73 [0.72–0.73] | 0.99 [0.99–1.00] | 1.61 [1.59–1.61] | 7.616 | 11.856 | 17.219 |
| `target-cpu=znver2` | 0.73 [0.73–0.74] | 1.00 [0.99–1.01] | 1.60 [1.59–1.61] | 7.581 ¹ | 11.806 ¹ | 17.136 ¹ |
| `target-cpu=native` (upper limit, cannot ship) | 0.73 [0.73–0.74] | 1.00 [0.99–1.01] | 1.60 [1.59–1.61] | ² | ² | ² |
| fat LTO | 0.73 [0.72–0.73] | 1.01 [1.00–1.01] | 1.58 [1.56–1.59] | 7.852 | 12.557 | 17.756 |
| PGO, trained on `house` | 0.52 [0.52–0.53] | 0.75 [0.75–0.75] | 1.24 [1.24–1.25] | 6.663 | 10.259 | 15.003 |

¹ Counted on a build with `-C target-feature=-sse4a` as well: `znver2` emits
`insertq` (SSE4a, AMD only), which valgrind does not implement, so the real build
stops under it at once. It runs natively, and the seconds beside it are the real
build's. ² `native` here means AVX-512 (41 492 `zmm` instructions), which valgrind
does not implement either. Seconds only.

Against the generic build:

| Build | Seconds | Instructions |
|---|---|---|
| `x86-64-v3` | −4 %, −5 %, −1 % | −2.1 %, −2.5 %, −2.3 % |
| `znver2` | −4 %, −4 %, −2 % | −2.5 %, −2.9 %, −2.8 % |
| `native` | −4 %, −4 %, −2 % | not countable |
| fat LTO | −4 %, −3 %, −3 % | +0.9 %, +3.3 %, +0.8 % |
| PGO | **−32 %, −28 %, −24 %** | −14.3 %, −15.6 %, −14.9 % |

- **PGO is the lever, and it carries over.** It was trained on `house` alone and
  gains −28 % on `decide` and −24 % on `search`, which it never saw. Seconds fall
  about twice as far as instructions, so most of the gain is not fewer instructions.
  Code layout and branch placement are the likely reason; no hardware counter was
  available to confirm it (`perf_event_paranoid` is 4 on both machines). A profile
  belongs to its source, so a build that uses it has to be trained again as the
  engine changes.
- **A CPU target buys a few percent.** The wider target adds little over `v3`, and
  `native` with AVX-512 nothing over `znver2`: this workload moves small structs
  and follows pointers, it does not stream numbers.
- **Fat LTO lowers seconds while raising instructions**, the case that makes
  counting alone mislead. Why was not measured.

Where the CPU target's gain comes from, from the disassembly:

| Instruction | generic | `x86-64-v3` | `znver2` | `native` |
|---|---:|---:|---:|---:|
| `popcnt` | 0 | 789 | 763 | 844 |
| `lzcnt` | 0 | 583 | 583 | 594 |
| `bsr` | 602 | 11 | 11 | 0 |
| `tzcnt` | 308 | 313 | 309 | 326 |
| lines using `ymm` | 255 | 50 784 | 45 851 | 10 456 |
| lines using `zmm` | 0 | 0 | 0 | 41 492 |
| FMA | 0 | 0 | 0 | 0 |

`count_ones` and `leading_zeros` become one instruction. `trailing_zeros` gains
nothing: the generic build already emits `rep bsf`, which a CPU with BMI runs as
`tzcnt`. 82 % of the `ymm` lines in the `znver2` build are plain moves (`vmovups`,
`vmovdqu`, `vmovaps`, `vmovdqa`): wider copies, not wider arithmetic. xxh3 takes its
AVX2 path at compile time under `target_feature`, and its digest is defined to be
the same.

**The hand-written SSE2 stays 128-bit.** In the `znver2` build the code attributed
to `core_arch/x86/sse2.rs` and to `baylee-core/src/types/bitmap.rs` uses no `ymm`
at all. `baylee-core/src/ids.rs` shows 53 `ymm` lines, at lines 12, 206, 240, 262,
263, 450 and 589: `derive` expansions and small accessors, none inside the search
at lines 353 to 385. Nothing was rewritten to AVX2.

**Every build plays the same games.** `--verify`, hashes included, gives byte-equal
files for all three shapes in all six builds and the `-sse4a` variant, and `house`
matches the same file written on the Ryzen 9 3900X.

**No float path can change.** The rules crates hold no float arithmetic outside
tests: no `f32` or `f64` in `baylee-core`, `baylee-cards-dsl`, `baylee-view`,
`baylee-gamehost` or `baylee-ai`, and in `baylee-engine` only in `rng.rs` under
`#[cfg(test)]`. `baylee-train` does compute `f32` features, and `mul_add` is written
nowhere. Rust does not contract `a * b + c` into an FMA and LLVM does not reassociate
float additions without being told, so wider vectors cannot change a sum: `convert4`,
`selfplay` and `fuzz` built for `znver2` hold hundreds of float multiplies and adds
and no FMA instruction. ONNX Runtime is a prebuilt library and `RUSTFLAGS` does not
reach it.

A `znver2` binary runs only on AMD: `insertq` does not exist on Intel. That alone
keeps it out of anything shipped.

#### On the machine `znver2` is for

Ryzen 9 3900X (Zen 2), at a later commit with the escape step, user CPU seconds
of the whole process, pinned to one core, seven rounds with the builds alternating.
The machine was not idle: load average 4 to 5 on 24 threads, one `eval4` on two
cores. The `--verify` files of the two builds are byte-equal, hashes included.

| Build | `house` s | `decide` s | `search` s |
|---|---:|---:|---:|
| generic | 1.21 [1.19–1.31] | 1.71 [1.68–1.71] | 2.70 [2.70–2.73] |
| `target-cpu=znver2` | 1.20 [1.19–1.22] | 1.67 [1.63–1.69] | 2.73 [2.71–3.05] |
| change | −1 % | −2 % | +1 % |

**It does not pay on the machine it was for.** The 2.5 to 2.9 % fewer instructions
do not become seconds there, and `search` is a little slower. So the recipe was not
written into `docs/trained-ai.md`: a separate build and target directory to keep
in step for a difference inside the spread is not a gain. This is the case counting
instructions alone would have got wrong.

PGO on the same machine, trained there on `house` and measured the same way, load
average 4 to 6. The `--verify` files are byte-equal to the generic build's, hashes
included.

| Build | `house` s | `decide` s | `search` s |
|---|---:|---:|---:|
| generic | 1.20 [1.17–1.30] | 1.70 [1.68–1.80] | 2.75 [2.69–2.83] |
| PGO, trained on `house` | 0.82 [0.80–0.84] | 1.24 [1.21–1.29] | 1.97 [1.95–1.98] |
| change | **−32 %** | **−27 %** | **−28 %** |

So PGO holds on two CPU generations, and the two shapes it did not see gain as
much as the one it did. The recipe for training and evaluation binaries is in
`docs/trained-ai.md` §"A profile-guided build"; what it gains there, net included,
was not measured here.

Unlike `target-cpu`, PGO is not tied to a CPU: a profile changes how code is laid
out, not which instructions may run. The owner decided the same day that it goes
into what ships: `docs/releasing.md` §"Profile-guided builds".

#### A whole `eval4` run, the net included

What the 27 to 33 % does not say: those seconds leave the net out. `eval4` at
`322d1eb30`, 256 deals against `sharp`, 64 threads, inference batch 96,
CUDA, on the Ryzen 9 3900X under the GPU lock, generic against a build trained on 64
deals of the same run. Other work shared the CPU (load average 9 to 30), so read the
spread. CPU seconds are user time, from four alternating rounds.

| Build | Wall seconds | CPU seconds |
|---|---|---|
| generic | 135.1, 136.2, 130.0, 137.0 (median 135.7) | 269, 271, 245, 279 (median 270) |
| PGO | 137.2, 132.5, 132.3, 132.1 (median 132.4) | 267, 247, 246, 253 (median 250) |
| change | −2.4 %, inside the spread | −7.4 %, a wide spread |

An earlier three rounds on a busier machine gave no gain at all: generic 150.0,
136.2, 134.6 s, PGO 131.2, 144.6, 139.9 s.

**This run is not limited by the engine.** It burns about 270 CPU seconds in 135 wall
seconds, two cores of twenty-four with 64 threads asked for, and two deals alone take
43 s of startup. So PGO barely shortens it; what it frees is CPU, for whatever else
runs beside it. A run that spends more of its time in the rules (house games, or a
search with many rollouts) gains nearer the engine's figures; that was not measured.

The games are the same. All 256 outcomes and record hashes are equal over all fourteen
runs, seven of each build.

#### Energy

Does a build for one CPU at least save power? The notebook, joules per run, five
rounds of twenty seconds each with the builds alternating, median and range.

The energy counters could not be read: `power/energy-pkg` exists, but
`perf_event_paranoid` is 4, and `intel-rapl:0/energy_uj` is readable by root alone.
Neither was opened. These figures come from what a normal account may read, the
APU's `PPT` sensor (`hwmon/power1_input`, microwatts), sampled ten times a second by
`power_meter` (`crates/baylee-perf`): a firmware estimate of the package's power
times the run's seconds, whole process included, and not a count of energy. They are
good for comparing builds measured alike, not as absolute joules.

| Build | `house` J | `decide` J | `search` J |
|---|---:|---:|---:|
| generic | 16.91 [16.84–17.00] | 23.11 [22.99–23.36] | 36.27 [35.87–36.36] |
| `target-cpu=x86-64-v3` | 16.47 [16.44–16.73] | 22.29 [22.05–25.48] | 35.56 [35.36–35.59] |
| `target-cpu=native` | 16.52 [16.41–16.68] | 22.14 [22.05–22.40] | 35.69 [35.41–35.90] |
| PGO, trained on `house` | 11.84 [11.73–11.92] | 16.70 [16.56–16.82] | 27.59 [27.30–27.81] |

| Build | Against generic |
|---|---|
| `x86-64-v3` | −2.6 %, −3.5 %, −2.0 % |
| `native` | −2.3 %, −4.2 %, −1.6 % |
| PGO | **−30.0 %, −27.7 %, −23.9 %** |

**A build for one CPU saves no power of its own.** Every build draws the same, 21.5
to 22.1 W with one core busy against 4.0 to 4.4 W at rest, wider instructions or not.
Energy here is time, so a build saves what it saves in seconds. The one reading off
that line, 25.48 J at 24.35 W for `decide` under `v3`, is a single round of five and
its cause was not found; the median does not rest on it.

## The view asks less (2026-11-06)

Counted as above, billions of instructions over `play_all`, from `86638cb18`. A fresh
callgrind profile put `public_object` at the top of every shape, ahead of the leads
left by the round before: 23 % of `house`, 40 % of `decide`, 34 % of `search`, about
2 700 instructions an object at 632 269 objects in `house`. `compute_legal` was 14 %.

| Step | `house` | `decide` | `search` |
|---|---:|---:|---:|
| `86638cb18` | 7.534 | 12.061 | 17.440 |
| a name shared, a commander found without a list, targets and grants read once | 7.220 | 11.028 | 16.352 |
| a card with no list of its own builds none, a modifier before a filter, unchanged text copies no filter, a land's wording once | 6.936 | 10.619 | 15.607 |
| a land's solve asks "tapped for mana" only where a replacement can read it, and lists no colours a card states outright | 6.904 | 10.541 | 15.474 |
| all of it | −8.4 % | −12.6 % | −11.3 % |

The last step gained 0.5 to 0.9 %, which is where this round stopped.

- **`PublicObject::name` shares the table's string.** It was a `String` per object per
  view: 2.75 million allocations in `search`, a third of them all. It is a `SharedName`
  now, an `Arc<str>` from `Names`, and the same string on the wire. It reached 22 files,
  not the 39 expected: a type that derefs to `str` leaves most readers alone.
- **`merged_commanders` built a list to ask whether it was empty**, per object.
  `holds_commander` asks.
- **A permanent's grants were walked twice**, once for `granted_mana` and once for
  `grants`. The first is read off the second now, which already held it.
- **`abilities::sources` built a whole ability list to learn it was not shared.**
  An object with no abilities of its own and no circled colours returns at once.
- **`graveyard_cast_permissions` asked every effect its filter before its modifier**:
  666 080 filter walks in `house` to find two kinds of effect. Both tests are pure, so
  the order is free, and 1.9 % of `house` went with it.

All 64 games play the same: `actions`, `views` and `hashes` of all four shapes are equal to
the run at `86638cb18`, so the JSON a seat receives did not move by a byte. `VIEW_VERSION`
stays; `wire_shape` reads the source, so its fingerprint was recorded again.

What is left of `public_object` in `house` is 1 900 instructions an object and no single
item above 3.6 % of the shape. That one is `LandProduction::of`, solved per view where a
land asks what other lands make; it is 30 000 instructions a solve and cannot be kept
between views, because a condition in a mana ability can read anything.

`compute_legal` has no such item: 90 000 instructions a call, `can_cast_paying` 4.5 % and
the rest at 1 % or less. Layer refresh is 12 %, of which `layers::applies` is 5 %, and it
tests about 15 candidates an object for 2 hits. Neither gave a cheap step.

## What a whole `eval4` run waits on (2026-11-06)

**The GPU, running the net.** Not the rules, not batching, and not one serial CPU
thread. Read off Phase D's own runs of `v6d-rules/eval4` on the RTX 4070 Ti (1 024 deals,
64 threads, inference batch 96, K = 2), sampled from outside and from the reports they
wrote. None of this took the GPU lock or touched those runs.

| What was read | Reading |
|---|---|
| Threads asleep in `futex_do_wait` | 64 of 64 game threads, at every sample |
| CPU of one game thread | 1.5 to 2 %, so about one core for all the rules |
| CPU of the two `netplay4-k*` lanes | 55 to 65 % each |
| `nvidia-smi dmon` | SM 82 %, memory 35 % |
| `nvidia-smi` utilization | 91 to 94 % |

So the two busy cores `eval4` shows are one core of rules plus the two lanes feeding the
card, and the other 22 have nothing to do. Every game is waiting for its row to come back.

Batching is not what limits it. Phase D's filtered reruns give the same net at very
different batch sizes, and the rate of rows does not move with them:

| Run | Wall s | Calls | Rows | Rows a call | Rows a second | ms a call |
|---|---:|---:|---:|---:|---:|---:|
| `r-trip-dev` | 31 | 3 078 | 8 894 | 2.8 | 1 480 | 1.9 |
| `r-side-dev` | 86 | 13 011 | 120 156 | 9.2 | 1 970 | 4.7 |
| `r-land-dev` | 155 | 16 686 | 215 962 | 12.9 | 1 660 | 7.8 |
| `r-curve-dev` | 177 | 17 971 | 249 799 | 13.9 | 1 640 | 8.5 |
| `shadow-fresh` | 559 | 43 495 | 840 649 | 19.3 | 1 570 | 12.3 |
| `shadow-dev` | 664 | 45 259 | 862 516 | 19.1 | 1 350 | 14.1 |

The last two columns take off about 25 s of startup, an estimate from fitting wall time to
rows over these runs, so the short run's figure is the rough one. Between 1 350 and 2 000
rows a second, about 0.6 ms a row, with **no rise as calls grow**: the two largest batches
are the slowest here. A call costs about what its rows cost. A fixed cost per call would show
as rows a second climbing with rows a call, and it does not, so this is the net's arithmetic
and not the launch overhead of small calls.

That is why PGO gains 2 % there, and why no engine change will gain more: the rules are
about one core of a run paced by the card. What would move it is less arithmetic a row. The
session keeps TF32 off so that rollout probabilities agree with the FP32 behaviour audit
(`netplay4/mod.rs`), which is a decision about numbers and not a performance bug, so it was
left for the owner: an evaluation that does not feed PPO may not need it.

Left open: a direct test of 64 against 128 threads, which needs the GPU to itself. The table
above says more rows in flight should not help, but that is an inference from filtered runs
whose games end at different times. Also seen and not chased: both lanes were in
`do_mprotect_pkey` at one sample, which is glibc growing a heap for the per-call buffers of
`run_rows`. With the card at 82 % that cannot be the limit.

**The GPU lock is not a safe try-lock for a bystander.** `train_ops` takes it with
`try_lock` (`files::lock`), so a stage that finds it held fails instead of waiting, and even
`flock -n <lock> true` can abort a plan at the wrong moment. Read who holds it from
`/proc/locks` by the file's inode, which takes nothing.

## What goes on top of PGO (2026-11-06)

PGO stays, so these are measured against it, not against the generic build. Notebook,
Ryzen 7 PRO 7840U, trained on `house`, all from the same tree (the second step of §"The view
asks less"). User CPU seconds of the whole process, pinned to one core, nine rounds with the
builds alternating, median and [lowest]. **The notebook was not quiet:** a MediaVault
`ffmpeg` held about nine of its sixteen threads throughout, load average 12, so trust the
ratios and the lowest figures over the absolute times, and differences of a few percent not
at all. Every build gives `--verify` digests equal to the generic build on all four shapes,
hashes included.

| Build | `house` s | `decide` s | `search` s | `frames` s |
|---|---:|---:|---:|---:|
| generic | 1.28 [1.20] | 1.79 [1.42] | 2.78 [2.59] | 1.09 [1.04] |
| PGO, thin LTO | 0.86 [0.80] | 1.28 [1.19] | 2.22 [2.07] | 0.86 [0.79] |
| PGO + mimalloc 0.1.52 | 0.85 [0.73] | 1.11 [1.03] | 1.96 [1.84] | 0.80 [0.73] |
| PGO + mimalloc, `secure` | 0.95 [0.82] | 1.33 [1.21] | 2.26 [2.14] | 0.93 [0.75] |
| PGO + BOLT 22, instrumented on `house` | 0.90 [0.76] | 1.23 [1.17] | 2.08 [1.95] | 0.84 [0.72] |
| ~~PGO + fat LTO~~, not a fair test | 1.18 [1.08] | 1.51 [1.37] | 2.60 [2.37] | 1.01 [0.92] |

- **mimalloc gains 7 to 13 % on `decide`, `search` and `frames`, and little on `house`
  (−1 % median, −9 % lowest).** Its `secure` mode gives all of that back and more: guard pages
  and encrypted free lists leave it 2 to 10 % slower than glibc here. So the only form worth
  having is the unhardened one, and it is C. For the engine server that counts against it:
  a C allocator under code that handles what players send, without the hardening, for 7 % of
  a process that is not short of CPU. **Not for the server path.** For an offline CPU-bound
  job it is a fair trade if one appears; `eval4` is not one (§"What a whole `eval4` run waits
  on"). How it behaves with 64 threads allocating at once was not measured.
- **BOLT after PGO is −2 to −6 % on three shapes and +5 % on `house`, inside this noise.**
  The toolchain has no `llvm-bolt`; Ubuntu's `bolt-22` is a 40 MB download, 334 MB unpacked,
  plus `libz3`, and worked unpacked without root. It needs `--emit-relocs` and a second
  instrumented run in every deploy. **Not worth adding on this evidence.**
- **Fat LTO on top of PGO is unanswered.** The row above gave a profile from a thin-LTO build
  to a fat-LTO one, and landing next to the generic build looks like the profile that matched
  nothing that `docs/releasing.md` §"Profile-guided builds" warns of. That was not confirmed
  from the compiler's report. It says nothing about fat LTO: the fair test instruments with
  fat LTO too. It was not run before the owner closed this round.

None of this changed a shipped build setting. mimalloc lived in a scratch copy on the
notebook and is in no `Cargo.toml` of this repository.

## What the gateway costs a frame (2026-11-06)

`tests/load.rs` now keeps one frame in flight and stamps it at the far end, so the two
directions come apart, beside a bare websocket on loopback as the hop to subtract. The gateway
under test is a release build at `faab6e469`, its PostgreSQL a private cluster on the same
notebook, every seat a guest with a local session. 50 games and 200 lobby feeds open
throughout. The same MediaVault load as above; two runs of each build, alternating.

The second build skipped `authorization.valid` for a frame, to find what that check costs. It
was a measurement, was never committed, and the source was restored.

| One frame, p50 | Bare hop | Gateway | Gateway, check skipped |
|---|---:|---:|---:|
| seat → engine, quiet | 49–65 µs | 274–290 µs | 104–119 µs |
| engine → seat, quiet | 34–38 µs | 61–62 µs | 61–65 µs |
| seat → engine, 100 seats echoing | | 316–329 µs | 118–127 µs |
| engine → seat, 100 seats echoing | | 54–55 µs | 50–52 µs |

| 100 seats at 100 Hz | Gateway | Check skipped |
|---|---:|---:|
| Gateway CPU per forwarded frame | 58.8 µs | 28.5–30.6 µs |
| … beside lobby churn | 97–100 µs | 60–67 µs |
| Seat → engine → seat, p50 | 2.3–2.5 ms | 1.2–1.5 ms |
| … p99 | 9.5–18.5 ms | 4.6–5.8 ms |

**Forwarding a frame costs microseconds, and that part needs nothing:** about 60 µs on the way
in over a bare hop, about 25 µs on the way out, about 30 µs of CPU, against any network a player
is on. **The per-frame authorization check is the rest:** about 170 µs a frame in, half the
gateway's CPU per frame, and twice the round trip under load, before counting the database's own
CPU. It was left alone: the owner's rule forbids weakening an authentication check for speed, and
`docs/proposals/central-session-tokens.md` is replacing it with a look in memory, which is what the
right-hand column shows that design can gain for a local session.

These figures are for a guest. A Central session adds a blocking HTTP exchange with Central to
every frame, through four workers and sixty-four queue places (`central.rs`), and a refusal there
closes the seat socket. That was read in the code and **not measured**: it needs a Central.

Lobby and fan-out, same runs: 1.8 to 2.6 ms of gateway CPU per lobby change at 200 feeds, 30 to 34 µs
a listing pushed, and 27 to 33 µs of CPU per 16 KiB frame fanned out at 125 000 to 220 000 frames
a second. The October figures in §"The gateway" are from an M1 Max, so this is no regression
by itself. Memory read higher than they did, 58 MB idle, 145 KiB a feed and 600 KiB a game against
21.5 MB, 26 KiB and 344 KiB; whether that is Linux and glibc or something since was not chased.

A first quiet run, with nothing else on the notebook, read higher in every column (bare 178 and
67 µs, gateway 618 and 117 µs): an idle laptop's cores sleep between frames paced 5 ms apart.
The difference between the columns, not the absolute value, is what these tables are for.

**Presence held the lobby lock.** `presence::publish` asked every game about every online account
under the lobby lock, once a second and on every lobby change. With 2 000 accounts online at 1 000
games that was 155.5 ms under the lock that every seat frame takes, and is 0.66 ms now (one walk of
the lobby, tested equal to the old reading; `presence_pass_under_the_lobby_lock`, on a busy machine,
so read the ratio). The load bench opens no social sockets and does not show this.

Also corrected: Linux's `ps` reports CPU in whole seconds, so the bench's gateway CPU read 0, 2 or
3 s on Linux. It reads `/proc` to the clock tick now.

## What the gateway costs a frame now (2026-11-07)

The same bench as §"What the gateway costs a frame", at `ca0d34170`, on the same notebook, this
time quiet: load 0.2 at the start, Pulse the only thing running. A private PostgreSQL 18 cluster
beside it, every seat a guest. The second build skipped `Live::stands` and `same_chair` for a frame
in both directions; it was a measurement, was never committed, and five runs of the first and three
of the second were taken alternating.

| One seat, quiet, p50 [p99] µs | Bare hop | 6.11., quiet | Gateway | Check skipped |
|---|---:|---:|---:|---:|
| seat → engine | 177 [220] | 618 | 276–292 [346–360] | 274–278 [343–347] |
| engine → seat | 67 [113] | 117 | 104–124 [177–194] | 87–118 [172–186] |

| 100 seats at 100 Hz | 6.11., beside `ffmpeg` | Gateway | Check skipped |
|---|---:|---:|---:|
| Gateway CPU per forwarded frame | 58.8 µs | 24.0–24.5 µs | 23.7–24.2 µs |
| … beside lobby churn | 97–100 µs | 44.5–45.7 µs | 44.7–45.5 µs |
| Seat → engine → seat, p50 | 2.3–2.5 ms | 470–537 µs | 488–538 µs |
| … p99 | 9.5–18.5 ms | 1.14–1.27 ms | 1.15–1.18 ms |
| … beside lobby churn, p50 [p99] | | 546–878 µs [1.19–1.74 ms] | 569–799 µs [1.31–1.66 ms] |
| One seat among them, in, p50 [p99] | 316–329 µs | 177–207 [407–454] µs | 205–224 [446–489] µs |
| One seat among them, out, p50 [p99] | 54–55 µs | 53–68 [286–537] µs | 61–69 [463–540] µs |

**The check is a memory read now.** Against the quiet run of 6.11. a frame in lost 330 µs, and what
is left is not the check: skipping it moves the median p50 by about 10 µs either way, inside the runs'
own spread, and the gateway's CPU by at most 0.5 µs a frame, where the check was 170 µs and half the
CPU. The bare hop read
what it read that day (177 and 67 µs against 178 and 67), so the two quiet runs compare. The right-hand
columns of the earlier table had predicted this: 28.5 to 30.6 µs of CPU with the check skipped, on a
loaded machine, and 24 µs now with it in.

The database proves it from the other side. One run with `log_statement = all`: between the last game
opened and the first room of the churn phase, 15 seconds with 2 000 probes and 19 800 echoes through
the gateway, not one statement. A Central session stands on the same `Live`, so what was read in the
code on 6.11. as a blocking exchange with Central per frame is gone with it; no Central was run here.

What is left of a frame in is the gateway being a second hop. The stand-in engine is reached over
another loopback socket, so one frame wakes two tasks on an idle core where the bare hop wakes one, and
110 µs of difference for that is less than the bare hop itself. Under load, with no core asleep, a
frame in takes what the bare hop takes idle.

**What costs more than expected is the lobby, not the frame.** Run with `LOAD_LOBBY=0`, the churn phase
reads 26.2 µs of CPU a frame, not 45: the 200 feeds are 0.8 s of gateway CPU over 100 changes, 8 ms a
change, against 1.1 ms a change in the same run before any game was open. Whether that is fifty listed
tables making each page longer or fewer changes being folded into one push was not separated: the bench
does not count that phase's listings. Every feed renders the page for itself (`serve_listing`), through
a `serde_json::Value` before it becomes a string, and takes the lobby lock every seat frame takes twice
on its way in and once on its way out. No contention shows at 100 seats: the p99 beside churn moves by
half a millisecond at most. It is the first place to look when feeds grow, and it was left alone in this
round. Memory read as on 6.11. (58 MB idle, 142 KiB a feed, 593 KiB a game), still not chased.

## A seat is written what it was sent (2026-11-07)

`Vec<PublicObject>` was 22.8 % of `frames`, about 6 800 instructions an object, half of them in
`format_escaped_str`, which every field name goes through. A view goes whole and nearly every object in it is the
one the seat had a frame ago, so the JSON was the same bytes made again. `WrittenObjects`
(`crates/baylee-view/src/written.rs`) keeps, per seat, each object beside the JSON it came to, and
writes those bytes again while the object is equal to the one they came from.

| `selfplay`, counted as above | `frames`, billions of instructions |
|---|---:|
| `ca0d34170` | 6.233 |
| a table per seat | 5.033 (−19.3 %) |

On the build that ships, profile-guided, it is −15.9 % in instructions and 0.40 to 0.36 s
(§"mimalloc under the engine server, asked again").

207 981 objects went through the tables and 8 692 were written, so 95.8 % were hits. Finding an
object's bytes costs 820 instructions on average now, against the 6 800 of writing it: about 480 for a
hit, the look-up and the comparison, and 8 400 for a miss, with the copy into the frame on top of both.
`house`, `decide` and `search` build no frames: the first two read the same to a thousandth, and
`search` was checked for its digests and not counted.

- **A hit is a proof, not a guess.** An object is taken from the table only when it is equal, field by
  field, to the object those bytes were written from, and no type in `PublicObject` writes its own
  `PartialEq`. There is no revision to keep up and no digest to collide. `--verify` is equal to
  `ca0d34170` on all four shapes, `hashes` included, so the bytes a seat receives did not move.
- **A table belongs to one seat.** What an object shows depends on who looks, so `Session` holds one
  per seat and only `seat_envelopes` reads it. `snapshot` and spectators stay on the plain path. A test
  gives two seats the same object id showing different things and looks for one's text in the other's
  bytes; `docs/architecture.md` §"Hidden information and seats" states the rule.
- **The way in is a thread-local, for the length of one write.** The derived `Serialize` of `PlayerView`
  has no other door: `serialize_with` on its seven zones reaches a table placed there by
  `WrittenObjects::write`, and a guard takes it back, also on unwinding and on a refused write. The
  alternatives were a hand-kept twin of fifty fields or a wrapper around every method of a serializer.
- **It is checked where it runs.** A debug build compares every view of every test with the plain
  one (`seat_view_json`), 421 tests in `baylee-gamehost` alone, and a test holds a release build to
  it at a real four-seat table, where the assertion is compiled out.
- **It costs no memory to speak of.** The longest game of the set, `weltenbaum-victory-11`, 1 229
  answers, ends at 51.8 MiB resident with and without it (`engine_perf frames --rss --game …`). A table
  holds what is in the seat's view and nothing after that, so it follows the board. That is one socket
  seat; four hold four tables.

`VIEW_VERSION` stays, since the wire did not move; `wire_shape` reads the source, so its fingerprint
was recorded again. `baylee-view` depends on `serde_json` now, for `RawValue`.

## mimalloc under the engine server, asked again (2026-11-07)

The owner allows an inner safety net to give way to speed behind a named outer check, and asked
again whether the engine server qualifies: it takes no inbound connection and receives only what the
gateway passed. The answer below is **no**, and the reason is the check, not the speed.

Every build came from `cargo tools pgo engine-server`, the steps a deploy runs, from empty target
directories, trained on `frames` and `house`, so the release profile and not `selfplay`. mimalloc 0.1.52
was a `#[global_allocator]` in `engine_perf` and the server in scratch copies, instrumented with it as
well, so each profile belongs to its build. `ca0d34170` below means that commit with `--rss` in
`engine_perf`, which a run without the flag does not reach. Quiet notebook, pinned to one core, nine rounds with the
four builds alternating, user seconds as median [lowest], read to the 10 ms tick. Every build's
`--verify` output is byte-equal to the plain build's on `house`, `frames` and `decide`, hashes
included. `search` is left out: `simulation` must not reach a hosting build, and these are hosting
builds.

| Build | `frames` | `decide` | `house` |
|---|---:|---:|---:|
| PGO at `ca0d34170`, billions of instructions | 4.900 | 8.694 | 5.839 |
| … + mimalloc | 4.667 | 8.283 | 5.551 |
| PGO with the tables of the section above | 4.120 | 8.695 | 5.838 |
| … + mimalloc | 3.880 | 8.281 | 5.550 |
| mimalloc on the last two | −5.8 % | −4.8 % | −4.9 % |

| Build, seconds | `frames` | `decide` | `house` |
|---|---:|---:|---:|
| PGO at `ca0d34170` | 0.40 [0.40] | 0.64 [0.62] | 0.46 [0.46] |
| … + mimalloc | 0.37 [0.36] | 0.59 [0.58] | 0.43 [0.42] |
| PGO with the tables | 0.36 [0.35] | 0.64 [0.63] | 0.46 [0.46] |
| … + mimalloc | 0.33 [0.33] | 0.58 [0.58] | 0.43 [0.42] |
| mimalloc on the last two | −8 % | −9 % | −7 % |

Quiet, these runs agree with each other to a tick or two. The times do not compare with §"What goes on
top of PGO", which ran beside `ffmpeg` on the `selfplay` profile; the ratio does, and the earlier 7 to
13 % holds at its low end.

| Resident set, MiB (`--rss`) | glibc | mimalloc | mimalloc, `MIMALLOC_ARENA_EAGER_COMMIT=0` |
|---|---:|---:|---:|
| The longest game alone, first answer → last | 46.5 → 50.2 | 54.2 → 70.4 | 47.3 → 52.0 |
| All sixteen in one process, at the end | 51.5 | 68.7 | 54.1 |

mimalloc as it comes costs a game 20 MiB, +40 %, climbing in steps through the game. There is one
process per game, so that would be the bigger bill. It is a default and not the allocator:
`MIMALLOC_ARENA_EAGER_COMMIT=0` leaves it 2 to 3 MiB over glibc at the same 0.33 s, and with
`MIMALLOC_PURGE_DELAY=0` alone the peak of all sixteen read 60.9 MiB. All of it is `engine_perf`, one
thread; the server's own tokio workers and buffers were not measured.

**Not recommended, and the gateway is not the check that would carry it.** It decides who may send and
how much: a standing session, the chair's capability, 64 KiB a frame, 240 frames and 256 KiB a second.
It never decides what. `SeatFrame.envelope` is forwarded unread, by design (`docs/architecture.md`), so
every byte a seat sends reaches `Envelope::decode` and `serde_json::from_slice::<PlayerAction>` inside
the engine process, a guest's included. Taking no inbound connection changes the route, not the input.

What does stand between a frame and the heap is safe Rust. From the socket to the rules the only
`unsafe` in this workspace is the SIMD in `baylee-core` (`ids.rs`, `types/bitmap.rs`), fifteen sites,
each with its `SAFETY` argument. That is why the risk is low. It is an inner check all the same, and
only half enforced: `deny(unsafe_code)` holds in `baylee-protocol`, `baylee-view` and
`baylee-engine-server`, while `baylee-engine`, `baylee-gamehost` and `baylee-ai` simply have none, and
`prost`, `serde_json`, `tungstenite` and `tokio` have their own. What the allocator adds is the second
chance behind it: glibc checks its free lists and aborts on much of what corrupts them, plain mimalloc
leaves that to its `secure` mode, and `secure` gives the gain back (§"What goes on top of PGO").

The check that could carry it is confinement. The agent starts an engine with a bare `Command`: same
user, no limits, no seccomp or Landlock in the code. Its unit is on the server and not in this
repository, so what that adds was not seen. An engine process held to its own game, with no file and
no network but its gateway link, plus `#![forbid(unsafe_code)]` on those three crates, would be a named
check: a heap exploit then reaches one table's hidden cards and nothing else. Under the owner's rule
mimalloc is a fair trade behind that, with lazy commit set.

It would still buy little. `frames` is 34 µs an answer and mimalloc makes it 32: at a thousand tables
answering once a second, 3.4 % of one core becomes 3.2 %. No shipped setting changed. mimalloc lived in
scratch copies on the notebook, since deleted, and is in no `Cargo.toml` of this repository.

## What a table sends, before patches (2026-11-07)

`docs/proposals/view-patches.md` is about bytes on a socket, and nothing measured them per seat
and message kind. `engine_perf` now does (`wire.rs`), reading frames as a socket receives them,
decoded, never what a session could have told it:

```text
cargo build --profile tools -p baylee-perf
target/tools/engine_perf wire             # one chair on a socket, the house the other
target/tools/engine_perf table            # every chair on a socket
target/tools/engine_perf table --four     # four seats, each table's decks twice round it
target/tools/engine_perf record <file>…   # recorded games, played again, every seat
```

`wire` and `table` drive a session as a live engine does: `pump_slice`/`act_slice` at the
`ATTACHED_PUMP_SLICE` of 128 and the opening payload first, the clock running at 1.5 s an answer. A
seat "on a socket" here answers what the house would, so these are tables of diligent players
passing by hand; a real player's priority holds would send fewer frames. `baylee-gamehost` at
`65d852f62`, `tools` profile. KB are 1 000 bytes.

### Bytes and frames per seat and game

| Table | Seats told | Frames | KB | `StateDelta` | `ChoiceRequest` | `GameStatic` | Mean view |
|---|---:|---:|---:|---:|---:|---:|---:|
| `wire`, 2 seats | 16 | 667 | 4 531 | 95.3 % | 1.3 % | 3.5 % | 13.2 KB |
| `wire --four` | 16 | 1 316 | 16 506 | 97.2 % | 0.7 % | 2.1 % | 24.9 KB |
| `table`, 2 seats | 32 | 1 125 | 12 809 | 98.1 % | 0.5 % | 1.4 % | 17.0 KB |
| `table --four` | 64 | 3 432 | 65 720 | 99.2 % | 0.2 % | 0.6 % | 24.0 KB |
| Recorded, 14 hosted games | 36 | 738 | 11 216 | 97.6 % | 0.0 % | 2.4 % | 15.3 KB |
| Recorded, game 000035 alone | 2 | 2 260 | 568 019 | 100.0 % | 0.0 % | 0.0 % | 253 KB |

Percentages are of the bytes. Within `StateDelta` the log is 0.2 to 1.3 % of everything. No frame
in any of these repeated a view for a long log, so that case costs nothing today in ordinary play.

The recorded games are `~/baylee-data/server-replays/2026-10-28`, played by `beta.6`, read through
`baylee_gamehost::replay` on today's build, each seat in turn, checked by `seen`. **15 of the 42
replay**; 27 diverge at the opening deal and say nothing. Of the 15, several stop early where
today's engine refuses an input. Their question counts mean nothing: a projection tells a seat's
frames and asks it nothing, so the question columns come from `wire` and `table`.

Game 000035 is set apart because it would otherwise be three quarters of the bytes: 405 objects a
view, one seat sent **568 MB** over 2 266 inputs. It is a real game, and what a view-per-step
protocol does on a board like that is the strongest number in this section.

### Between two questions to a seat

| Table | View frames between two questions, mean | p50 | p90 | p99 | One frame | More |
|---|---:|---:|---:|---:|---:|---:|
| `wire` | 1.00 | 1 | 1 | 1 | 100 % | 0 % |
| `wire --four` | 1.00 | 1 | 1 | 1 | 100 % | 0 % |
| `table` | 1.99 | 2 | 3 | 9 | 37.5 % | 62.5 % |
| `table --four` | 3.95 | 4 | 6 | 13 | 19.5 % | 80.5 % |

Against the house there is nothing to merge: one view per question, because 128 house steps go in a
slice and a slice ends in one set of frames. Only tables of players see more, about one frame per
other seat's answer, and the worst stretch at `table --four` was 1 118 frames. Nearly
all of them say something: 2 to 5 % of views differ in nothing but `seq`, and 1.4 to 5.2 % of
questions have no such view before them.

### What a question weighs

| Table | Question, mean bytes | `LegalActions`, mean bytes | Its share of question bytes | Of all bytes | Equal to the seat's last |
|---|---:|---:|---:|---:|---:|
| `wire` | 177 | 147 | 69.1 % | 0.9 % | 63.8 % |
| `wire --four` | 181 | 145 | 72.5 % | 0.5 % | 79.0 % |
| `table` | 185 | 159 | 70.4 % | 0.4 % | 58.0 % |
| `table --four` | 178 | 143 | 71.5 % | 0.1 % | 77.2 % |

### How much really changes

| Table | Objects a view | Same as the seat's last | Changed | New to their zone | Views with no zone changed |
|---|---:|---:|---:|---:|---:|
| `wire` | 34.6 | 94.95 % | 1.47 % | 3.57 % | 49.9 % |
| `wire --four` | 65.0 | 97.46 % | 1.02 % | 1.52 % | 48.6 % |
| `table` | 41.4 | 97.75 % | 0.73 % | 1.52 % | 65.3 % |
| `table --four` | 63.2 | 99.32 % | 0.28 % | 0.40 % | 80.1 % |
| Recorded, 14 games | 37.4 | 98.05 % | 0.60 % | 1.36 % | 76.7 % |
| Game 000035 | 405.2 | 99.51 % | 0.22 % | 0.28 % | 13.7 % |

A card that moves zones counts as new to the one it reached: its id leaves one list and joins
another, and a new object goes whole.

## The same views as patches (2026-11-07)

`baylee_view::diff` and `apply` (`crates/baylee-view/src/patch/`). Nothing on the wire moved yet:
`wire.rs` diffs the views a seat was sent, and these are what those patches come to as JSON.

| Table | Whole views, mean | Patch, mean | Fewer | Of the view bytes |
|---|---:|---:|---:|---:|
| `wire` | 13 085 | 963 | 13.6× | 7.4 % |
| `wire --four` | 24 732 | 985 | 25.1× | 4.0 % |
| `table` | 16 927 | 682 | 24.8× | 4.0 % |
| `table --four` | 23 942 | 420 | 57.1× | 1.8 % |
| Recorded, 14 games | 15 261 | 559 | 27.3× | 3.7 % |
| Game 000035 | 253 141 | 1 648 | 153.6× | 0.7 % |

**The proposal's "an order of magnitude" holds and is low**: 14× against the house on a small
table, 25× to 57× among players, in JSON and before anything is binary.

Whole frames fall less, because what is not a view stays. Adding questions, log and `GameStatic`
to the patches:

| Table | Bytes today | With patches | Fewer | `GameStatic`'s share of what is left |
|---|---:|---:|---:|---:|
| `wire` | 72.5 MB | 9.4 MB | 7.7× | 26.7 % |
| `wire --four` | 264.1 MB | 19.9 MB | 13.3× | 27.5 % |
| `table` | 409.9 MB | 26.5 MB | 15.5× | 21.4 % |
| `table --four` | 4 206 MB | 114.7 MB | 36.7× | 20.9 % |

**`GameStatic` is the next thing to fix, and the proposal does not name it.** It goes whole, about
11 KB, each time a seat is first shown a printing: 15 to 33 frames a game, a fifth to over a quarter of
what is left once views are patches. Sending only the entries that are new is the same idea again.

### Where a patch's bytes go

| Table | New objects | Changed objects | Ids and orders | Seat lines | Other fields |
|---|---:|---:|---:|---:|---:|
| `wire` | 45.1 % | 19.9 % | 0.9 % | 15.7 % | 4.6 % |
| `table` | 33.6 % | 20.3 % | 0.8 % | 12.7 % | 15.0 % |
| `table --four` | 21.9 % | 15.6 % | 0.6 % | 16.5 % | 19.7 % |
| Recorded, 14 games | 33.6 % | 18.1 % | 0.7 % | 11.8 % | 16.0 % |
| Game 000035 | 36.1 % | 36.8 % | 0.8 % | 1.2 % | 14.4 % |

The rest is the frame of the patch itself.

- **"The other fields one by one" was not enough, and the first measurement said so.** On the
  recorded games `target_objects` was 43.9 % of all patch bytes, 7.5 KB each time it changed, and
  `policy_acts` 9.3 %, 2 KB: lists that went whole for one entry more. A `ListEdit` (keep a slice,
  add what is new, keep the tail) took both to 3.2 % and 2.2 %, and took the recorded saving from
  34.8× to 70.2× with game 000035 in it.
- **Fields instead of objects would cut a changed object to 7 to 15 % of its bytes,** so about a
  sixth to a third of a patch. Worth its place last in the proposal's list, and not before binary has been
  measured, which changes the sum.
- **`Clocks` is the heaviest field left at tables of players**, 3 to 7 %: it moves on every view there.

### Costs

| µs a view, wall, with other work on the machine | `wire` (13 KB) | `table --four` (24 KB) |
|---|---:|---:|
| Write the whole view | 55.6 | 92.9 |
| Read the whole view | 83.0 | 128.9 |
| `diff` | 12.4 | 16.6 |
| `digest` | 7.7 | 11.3 |
| Write a patch | 4.7 | 2.1 |
| Read a patch | 7.8 | 3.5 |
| `apply`, its digest included | 12.8 | 18.3 |

`diff` includes the `digest` of the new view. Wall time on a busy machine, so read the ratios:
writing goes from 56 to 17 µs and reading from 83 to 21 µs, and neither has been counted in
instructions yet. A `digest` is a seventh of writing the same view as JSON because it allocates
nothing and folds a word at a time; it walks `Serialize`, so it covers what the wire carries.

### What proves it

- `engine_perf <shape> --verify --patches` rebuilds every seat's view from patches, each one out
  through JSON and back, and stops at the first that is not the whole view byte for byte (`rebuild.rs`):
  **132 163 views over all four shapes** (`house` 28 252, `frames` 12 126, `decide` 35 341, `search`
  56 444, the last across forked worlds, which no game plays), and `record … --patches`.
- `crates/baylee-gamehost/tests/view_patches.rs` does the same on a recorded game for every seat,
  and holds patches to the seat: each object in one is in that seat's new view, and a card in the other
  seat's hand that this view does not show is in no byte of the patch.
- `crates/baylee-view/src/patch/tests.rs`: `apply(old, diff(old, new)) == new` over generated views,
  related or not, with ids repeated and seats changing; a stream of patches applied to what the last
  left; damaged and made-up patches, which are refused or leave what their digest says and never
  panic; twenty thousand objects reversed, so quadratic work would show.

## Views go as patches (2026-11-07)

Patches are in the game path, still as JSON (`docs/protocol.md` §"Views as patches"): `Session` holds a
`ViewSender` per seat and one for the spectators, and the client, the language-model seats and the
net's seat read through a `ViewReader`. `WrittenObjects` is gone, since a view is no longer written
whole. The tables above were whole views; this is what the same games now send.

| Per seat and game | Before | Now | Fewer |
|---|---:|---:|---:|
| `wire` | 4 531 KB | 599 KB | 7.6× |
| `wire --four` | 16 506 KB | 1 264 KB | 13.1× |
| `table` | 12 809 KB | 851 KB | 15.1× |
| `table --four` | 65 720 KB | 1 873 KB | 35.1× |

The frame counts did not move. What is left at `table --four`: view frames 63.8 %, `GameStatic` 20.0 %,
log 8.3 %, questions 6.5 %.

**Every view is the view it was.** `--verify` now digests what a frame means and not its bytes: for a
`StateDelta` the view a reader is left with and its log, for a question the question, for `GameStatic`
its payload less the version, each as JSON with its default entries left out, so a build that encodes
the wire differently still compares. Against the commit before patches, built with those same digests,
all of `house`, `frames`, `decide`, `search`, `table` and `table --four` print the same line for every
game: `actions`, `views` and `hashes`. In `frames` and both `table`s those views came through real
patches and real readers.

**What is proved where:**

- `ViewSender::next` applies every patch it makes and compares the result with the view, in every debug
  build, so a debug client or test proves its stream as it runs.
- A unit test in `baylee-gamehost` or `baylee-engine-server` reads one frame at a time, so its session
  is told whole views (`Session::tell_views_whole`, which a replay uses too). The patch is still built
  and proved beside each of those frames. What reads real streams: `tests/view_patches.rs`, the stream
  tests in `session/tests/frames.rs` (four seats, a snapshot mid-stream, a new socket, spectators arriving),
  `engine-server/tests/e2e.rs` and the gateway's end-to-end suites.

**The server's CPU did not move, and that is the honest number so far.** `frames` is 1.41 s before and 1.44 s
now, user time over three alternating runs on a quiet machine (`tools` profile; `valgrind` is not
installed here and `perf` is refused). `WrittenObjects` had already taken most of what writing cost, and
a `diff`, a `digest` and a clone of the view to keep take about what it took. The gain so far is on the
wire and in the client, whose read goes from 83 µs to 21 µs a view (§"Costs" above). What a server does
per view now is build it, and that is follow-up 1 of the proposal.

## A game goes in binary (2026-11-07)

Every frame of a game is `postcard` now, through `baylee_core::wire` and nothing else: views and actions
first (view 88, protocol 40), then the question, the log, the opening payload and a seat's setting (view
89, protocol 41). JSON stays what it was, byte for byte, for what is not a frame.

| Per seat and game | Whole JSON | Patches, JSON | View in binary | All in binary | Fewer |
|---|---:|---:|---:|---:|---:|
| `wire` | 4 531 KB | 599 KB | 343 KB | 165 KB | 27× |
| `wire --four` | 16 506 KB | 1 264 KB | 744 KB | 344 KB | 48× |
| `table` | 12 809 KB | 851 KB | 429 KB | 217 KB | 59× |
| `table --four` | 65 720 KB | 1 873 KB | 890 KB | 466 KB | 141× |

The frame counts did not move: 667, 1 316, 1 125 and 3 432 a seat and game.

### postcard or bitcode

On the hosted games, every view and patch through both, with no bad round trip:

| Mean bytes, µs | JSON | postcard | bitcode |
|---|---:|---:|---:|
| Whole view, bytes | 19 170 | 4 120 | 3 186 |
| Patch, bytes | 634 | 119 | 118 |
| Patch, write | 1.7 | 0.8 | 5.5 |
| Patch, read | 4.1 | 1.1 | 5.7 |
| Whole view, write | 43.6 | 15.2 | 63.3 |
| Whole view, read | 103.5 | 25.4 | 74.5 |

`postcard`: a patch is what goes, at 119 bytes against 118, and it reads five times faster. bitcode's
smaller whole view is a view a seat is sent once.

### Stored bytes did not move

Both formats refused `skip_serializing_if`: a reader by position cannot tell a field was left out. The
agreed fix was to remove the attribute, and that would have changed the JSON of every view. Stored labels
are hashes of that JSON (`view_hash_fnv1a64` and `pending_sha256`, compared in
`convert4/shadow_bc/validation.rs`), so instead the attribute stays and points at `wire::left_out`, which
leaves a default out only while no frame is being written. JSON, and so every stored digest, tape, record
and fixture, is what it was: `--verify` compares against a build from before patches, and the fixtures
did not change.

### Hostile frames

A guest's bytes reach the engine unread, so the decoders were tried, not read:

- **Depth.** A recursive type read by `postcard` is a stack overflow in the decoder, which is no panic but an
  abort. Shown on a stand-in: 32 768 levels in a 64 KiB frame on a 2 MiB stack ends in `stack overflow, aborting`,
  exit 134. `PlayerAction::PayWindow` held a list of `PlayerAction`, the one such type a client can send, though
  no step ever nests. Steps are `PaymentStep` now, which cannot hold a window, so depth has no name in the
  type: `hostile_actions.rs` runs the real decoder over a frame nested to the 64 KiB limit on a 64 KiB stack, and
  `engine-runner/src/tests/hostile.rs` puts it through `EngineRunner::handle`. The other types a client sends are
  flat: `Arrange` is two lists deep, and `SeatSetting`, `PriorityHold` and `StandingAnswer` hold no list of
  themselves. `prost` has its own recursion limit, and social JSON has `serde_json`'s.
- **Claimed lengths.** `postcard` takes a claimed length to `serde`'s capped size hint, and a string or bytes
  must be present before they are read. `hostile_frames.rs` holds that with a counting allocator: a frame that
  claims more than it has allocates nothing near what it claims.
- **Every cut, every flipped byte, a million made-up frames** in `hostile_frames.rs`, on a real view.
- **`engine_perf fuzz`** damages real frames of real games from a seeded stream (a bit, a byte, a cut, a
  huge length, another frame's bytes, a repeat) and reads each with every decoder a socket reaches: `ViewFrame`,
  `ViewPatch` applied to a real view past its two first checks, `ViewReader`, `PlayerAction`, `Pending`, `LogTail`,
  `GameStatic`, `SeatSetting`, the protobuf `Envelope`. Two seeds of 150 million rounds each, 300 million in
  all at 205 000 a second per core, on the `tools` profile: no panic. Of those, 4.4 million read as a frame, 2.4 million
  as a patch (41 000 of which then applied to a real view), 2.2 million as an action, 1.8 million as a question,
  3.0 million as a log, 2.6 million as a payload, 0.8 million as a setting and 14.9 million as an envelope, so the
  damage reached past the first tag. With `MorePrints` and `StaticReader` added, two more seeds of 60 million: no panic,
  1.1 million reading as printings.

### A printing goes alone

After binary, `GameStatic` was 38 to 47 % of what was left, each new printing repeating the whole print table. It
goes whole once now, and after that only what is new (`GameStaticMsg.more`, protocol 42). The frame counts did not move.

| Per seat and game | Whole JSON | All in binary | Printings alone | Fewer than whole JSON |
|---|---:|---:|---:|---:|
| `wire` | 4 531 KB | 165 KB | 96 KB | 47× |
| `wire --four` | 16 506 KB | 344 KB | 189 KB | 87× |
| `table` | 12 809 KB | 217 KB | 139 KB | 92× |
| `table --four` | 65 720 KB | 466 KB | 295 KB | 223× |

The payload is 2.5 to 6.2 % of the bytes now, questions 7 to 13 %, and view frames 69 to 73 %.

### What an outside read found

A review that had not seen the fuzz results read the decoders while they ran. It found what 300 million rounds did
not, because a hole in a sum of lengths needs a frame built for it:

- **A list could be doubled.** `ListEdit::applied` held `dropped + kept` and `tail` to the length apart and never
  together, so `kept = len, tail = len` left twice the list. A field of a dozen bytes said thirty-odd times asked for
  tens of gigabytes before any digest was read: about 430 bytes to abort a client, from a hostile server. They are
  held together now, and a list grows only by what a patch pays for. No guest can send a patch.
- **Saying a zone or a list again** cost a few bytes and a walk of all of it, which made `apply` quadratic in a frame.
  `diff` never does, so `apply` refuses it (`PatchError::Repeated`).

A second finding came from the payload itself: `ResumeGame { last_seq: 0 }` sent the whole view and not the payload, so
a reader that had lost printings could never have got them back. It sends both now.

## Grants that ended, kept until the triggers are read (2026-12-29)

From rules revision 8 on a grant that a departure ends is kept until the triggers of that
departure are collected (`trigger/ended_grants.rs`). `cargo bench -p baylee-engine --bench
basics`, before and after, on a shared Linux machine of 24 threads under a load of 22 to
59. For this run `rules_revision: 8` was written into the bench's preset by hand on both
sides; the bench in the repository plays revision 0, which keeps grants the old way.
Twelve rounds in changing order, pinned to one core, median of the rounds. "Same" is the
program from before against a copy of itself: what the machine alone makes of nothing.

| Path | Before | After | Change | Same |
|---|---|---|---|---|
| `engine/priority_pass_x4` | 90.8 µs | 92.8 µs | +2.1 % | +1.9 % |
| `layers/refresh_x8` | 34.8 µs | 34.7 µs | −0.4 % | +0.6 % |
| `layers/refresh_x32` | 91.1 µs | 90.2 µs | −1.1 % | +2.3 % |
| `zones/wrath_60_exile_0` | 123.0 µs | 121.1 µs | −1.5 % | −1.3 % |
| `zones/wrath_60_exile_800` | 453.7 µs | 423.4 µs | −6.7 % | −6.2 % |
| `combat/attack_to_blocks_100` | 374.8 µs | 368.5 µs | −1.7 % | −0.6 % |
| `state/clone` | 4.68 µs | 4.43 µs | −5.2 % | −1.5 % |
| `state/snapshot_hash` | 4.76 µs | 4.52 µs | −5.0 % | −4.0 % |

No path got slower by more than the machine's own spread, and no gain is claimed: a
difference below about 6 % does not show in this run. No bench in it has a board whose
grants end, and the `fork` bench was not run.

The fastest round is the wrong number under load. Taken from it, the program differed from
its own copy by up to 30 %, and a first run without the copy showed the change 36 % faster
at a layer refresh it does not touch.

### A creature that gives every other a trigger (2026-12-30)

Since then each instruction of a resolution asks which grants have ended.
`benches/basics/grants.rs` has the board for it: sixty creatures, and in the second row of
each pair one more that gives all of them "When this creature dies, you gain 1 life". One
ability with three instructions resolves, or one that destroys all creatures. "Before" is
the engine without any of this (43036db7ce), "after" the finished change (b3893ec534), both
at revision 8. Twelve rounds as above, on another shared machine, of 16 threads, under a
load of 7 to 15.

| Path | Before | After | Change | Same |
|---|---|---|---|---|
| `grants/three_instructions/no_lord` | 312.7 µs | 325.1 µs | +4.0 % | −4.6 % |
| `grants/three_instructions/a_lord` | 366.6 µs | 374.5 µs | +2.2 % | ±0.0 % |
| `grants/wrath_60/no_lord` | 490.1 µs | 494.3 µs | +0.8 % | +5.8 % |
| `grants/wrath_60/a_lord` | 1253 µs | 1201 µs | −4.2 % | −5.3 % |

The question costs nothing that shows here. A cost below about 6 % would not show: the
program differs from its own copy by that much in these rows, and by up to 11 % in the
other paths of the same run.

### A separate grant on each creature (2026-12-30)

`grants/wrath_60/individual` gives each creature its own death trigger. Each
grant used to walk the journal for every creature before checking which one it
was given to. With twelve creatures the test counted 2,016 visits to departures.
Checking the recipient first brings that down to at most 144.

Both builds already kept grants as they stood before a departure at revision 8.
Only the check before walking the journal changed between them. The figures
are medians of six paired rounds in alternating order on a shared Mac, 20
Criterion samples apiece, dev profile with the engine at opt-level 1 and
debug information off. The small differences in the first two rows are
within the spread of the rounds.

| Path | Before | After |
|---|---:|---:|
| `grants/wrath_60/no_lord` | 568 µs | 555 µs |
| `grants/wrath_60/a_lord` | 1120 µs | 1088 µs |
| `grants/wrath_60/individual` | 2378 µs | 1180 µs |
