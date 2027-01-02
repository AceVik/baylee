# Card DSL Cookbook (frozen at M2.S8)

**This is the authoring contract for card implementations — humans and LLMs
alike.** If a mechanic is not expressible with the vocabulary here, the card
gets `Coverage::Partial("exact reason")` and a `// NOT SUPPORTED:` comment.
Never hack around the DSL; extend the DSL instead (in a new milestone).

## File standard (one file per card)

Location: under `crates/cards/sets/`, in the group and set folder of the
card's first printing — `1993/src/lea/swords_to_plowshares.rs`. The next
section is the whole rule; `cargo xtask codegen` computes it, so never place
or move a card file by hand. Header is mandatory and must be kept truthful (it's the
human-verification surface):

```rust
//! Lightning Bolt — {R} — Instant
//! Oracle: Lightning Bolt deals 3 damage to any target.
//! Set: M11 #149 — Magic 2011 | Scryfall ID: <uuid> | Oracle ID: <uuid>
// IMPLEMENTED — one-line summary of the implementation.

use baylee_cards_dsl::prelude::*;
```

The first line's three segments are all checked, so none of them is prose.
The name and the cost must be some face's, and the type segment is
`pool::type_line` for each face the *file* has, joined with `" // "` — the
card's spelling and not the constants' (`Land — Swamp Mountain`, never
`Land — SWAMP MOUNTAIN`), supertypes included (`Legendary Land`). `xtask
refresh-oracle` writes the `//! Oracle:` block and the `//! Set:` line and
never this one, so it is the one line of the header a person keeps true.

One import, and it is the only one most cards need — the prelude carries the
whole vocabulary plus the macros below. Add a second `use` line only for
something outside it: a subtype module
(`use baylee_core::generated::subtypes::creature;`), a token
(`use crate::tokens::…`), or a shared filter (`use crate::filters::…`).

A *generated* card reaches a token through `use crate::generated_tokens;`
instead, which is the whole ledger under one name — the hand-written half is
re-exported from there. Either spelling reaches the same `TokenDef`, and a
hand-written card keeps naming `crate::tokens` because that is where it can
read the comment saying which printing lent the token its art.

A token the pool lacks is written into `crate::tokens` (with the Scryfall id
of a printed token card for its art) and filed in the ledger by `cargo run -p
xtask -- codegen --tables`: that half of the ledger reads only `tokens.rs`
and appends, so it needs no corpus. Never add the row to
`generated_tokens.rs` by hand (Fable of the Mirror-Breaker's Goblin Shaman
was the first filed this way).

Do **not** add `#![allow(unused_imports, missing_docs)]`. It used to be on
every card file because the generated import list was identical for every
card whether the card used it or not; it is gone, and with it the two dozen
genuinely dead imports it had been hiding.

Rules:

1. **Every oracle sentence maps to an ability/effect** or to an explicit
   `// NOT SUPPORTED: <reason>` comment near the affected ability.
2. Keep `index`/`oracle_id`/`scryfall_id`/`faces` data from the generated
   stub untouched. Only edit `coverage`, `keywords`, `abilities`. State only
   what the card prints — see *Only state what the card prints* below.
3. Declare layers + durations explicitly for continuous effects. The engine
   deregisters effects structurally — never hand-roll removal.
4. Card behaviour is tested in `crates/cards/testkit/card_tests/`, where a
   card can be *played*. A card file carries no `#[cfg(test)]` module
   and none in the pool has ever had one — a test beside a `CardDef` literal
   can only re-read the literal.

## Where a card's file lives

A card lies with the cards first printed when it was, in the folder of the
set it was first printed in:

```text
crates/cards/sets/<group>/src/<set>/<slug>.rs
```

```text
1993/src/lea/swords_to_plowshares.rs     Limited Edition Alpha, August 1993
1994/src/drk/brainwash.rs                The Dark, 1994
2002/src/ons/flooded_strand.rs           Onslaught, October 2002
2018/src/c18/aminatou_the_fateshifter.rs Commander 2018
2021-q1/src/khm/…                        from 2021 a group is a quarter
```

Everything in the path is frozen data, and `cargo xtask codegen` computes it
(`baylee-cards-codegen/src/layout.rs`), so never place or move a card file by
hand:

- **`<set>`** is the set the `CardIndex` ledger froze for the card when it
  was assigned (`Row::set`): its first appearance over the whole corpus. A
  reprint never moves it, and nor does a printing codegen happens to read.
- **`<group>`** is that set's release year, and from 2021 on its quarter
  (`2021-q1`), read from `baylee_cards_index::SETS`. Up to 2020 Wizards
  printed at most 1,276 new cards a year; since 2021 about two thousand, so a
  year would be one slow crate. The rule reads no count: a group never splits
  after the fact, and a card never moves because others were added.
- **`<slug>`** is the front face's name (`stubgen::slug`), whatever the
  layout.
- A `<set>` or `<slug>` that Windows reserves for a device (`CON`, `PRN`,
  `AUX`, `NUL`, `COM1`–`9`, `LPT1`–`9`, any case) gains a trailing `_`
  (`layout::windows_safe`): Conflux's cards lie in `2009/src/con_/`. Git for
  Windows refuses to check out a path with such a name, so one of them kept
  every Windows runner from cloning the repository (10.–13.11.2026).

A set with no release day in `SETS` stops codegen with `UnknownSet`. Run
`cargo xtask sets` (it reads Scryfall's set list, cached under
`data/scryfall-cache`) and commit the table it writes; the ledger's own test
`every_ledger_set_has_a_release_day` asks the same question.

Each group is a crate, `baylee-cards-<group>`, and three things keep the tree
honest, all of them `codegen`'s:

- **The group's `src/lib.rs` is generated.** It declares every card with
  `#[path = "<set>/<slug>.rs"]`, so `baylee_cards_1993::lightning_bolt`
  resolves whichever set folder the file is in, and it re-exports what a card
  file names as `crate::…` (`filters`, `generated_tokens`, `tokens`). A new
  group gets its `Cargo.toml` and its line in the pool's manifest from the
  same run; a group no card lies in any more is removed.
- **Placement is a reconciliation, not a write.** `codegen` finds every card
  file wherever it is, **fails on any `.rs` under `crates/cards/sets` that no
  card in the registry claims**, and only then moves the misplaced ones. The
  refusal comes first because the slug a card claims is known without
  fetching anything, and a bail halfway through a re-filing would leave every
  card moved and a `lib.rs` still naming the old paths — a tree that does not
  build, over a stray file someone could have deleted in a second. It is
  checked again after the moves, against the slugs the reader actually
  produced. An orphan left behind by a move would still compile nowhere, be
  declared by nothing and be read by nobody — which is exactly how an empty
  `lightning_bolt.rs` once sat in the tree unnoticed. Two files claiming one
  slug fails for the same reason: a `lib.rs` could only declare one of them,
  and which one would depend on directory order.
- **A card's test is found by its slug.** The card tests did not move with
  the cards: they stay filed by subject under
  `crates/cards/testkit/card_tests/` (`instants/mv_1/lightning_bolt.rs`), and
  a card read in full is `Implemented` once a file named after it exists
  anywhere there (`layout::tested_slugs`; a module root such as `lands/pain.rs`
  beside `lands/pain/` counts only when it holds a `#[test]` itself) or a test
  names its oracle id.

Until 10.11.2026 the cards were filed by type line instead
(`creatures/artifacts/mv_2/baleful_strix.rs`, lands by a semantic level and
the hand-kept `data/land-cycles.tsv`). That tree browsed well and compiled as
one crate of twelve thousand files; `docs/cards/cards.md` §"Where a card
compiles" has the measurements that retired it.

## Only state what the card prints

`CardDef` and `FaceDef` both carry a `DEFAULT` associated const, and every
card file ends its literals with a struct-update tail:

```rust
card!(
    index = index::ONDU_CLERIC,
    oracle_id = "f4232466-dd6a-49bf-be6c-95905c3ded17",
    scryfall_id = "ced43447-fefc-482a-b8fa-33b9616aa532",
    faces = &[face!(
        name = "Ondu Cleric",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[creature::KOR, creature::CLERIC, creature::ALLY],
        power = Some(1),
        toughness = Some(1),
    )],
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    abilities = &[/* … */],
);
```

`card!` and `face!` *are* those literals — they expand to `CardDef { … ,
..CardDef::DEFAULT }` and `FaceDef { … , ..FaceDef::DEFAULT }`. Two things
come with them: the tail can no longer be forgotten, and `card!` writes the
doc comment on the `pub static CARD` it defines. The three identity fields
are mandatory and come first, in the order codegen writes them.

**Parentheses and `=`, never braces and `:`** — in every macro in this
document, and it is rustfmt's rule rather than a house style.
rustfmt leaves a macro invoked with braces alone entirely, and `field: value`
is not an expression, so it could not format the body even if it entered it.
One knob written the old way therefore switches formatting off for the whole
call: `coverage: Coverage::Implemented` in a generator emit is what left 384
card files unformatted while `cargo fmt --check` stayed green. Written
`card!(field = value)`, every card in the pool is ordinary rustfmt output.

Never write a field back just to restate its default (`loyalty = None`,
`delve = false`, `partner = PartnerKind::None`, …) — a reviewer should be able
to read the literal as the card's printed face. Adding a field to `FaceDef`
then costs one line in `baylee-cards-dsl` instead of one line in ~200 card
files.

**What few cards print stands beside the face.** A cost is 112 bytes, and a
face can print some thirty of them besides its mana cost: flashback, morph,
foretell, squad. Those fields, and the few others as wide, are in `FaceRare`
(`baylee_cards_dsl::rare`), which a face holds by reference; a face that
prints none shares one empty `FaceRare`. A card file does not see it:
`face!(flashback = …)` sorts the field where it belongs, and
`face.flashback` reads it there. Only a face written out as a struct
literal, which is a test's way, says
`rare: &FaceRare { flashback: …, ..FaceRare::NONE }`. Before this a face
took 3.7 kB, nearly all zeros, and the pool 160 MB in every engine process
and every browser. So a new field goes into `FaceDef` when it is narrow (a
flag, a number, a slice) and into `FaceRare`, with an arm in `__face!`, when
it is a cost or as wide as one; `a_face_stays_small` says when the choice
was wrong. In both cases the trainer's card tree has to be told its place
(`FACE_FIELDS` in `crates/baylee-train/build.rs`).

Two defaults are the *pessimistic* value rather than the common one, and
both are load-bearing:

- `CardDef::DEFAULT.index` is `0`, which collides with card 0. The
  `every_card_sits_at_the_index_it_claims` test in `baylee-cards` turns a
  forgotten index into a build failure instead of a card that silently
  resolves as another one.

  Where the number comes from, who may write it, and what it survives:
  `docs/cards/card-identity.md` is normative on all of it. The short of it
  is that a `CardIndex` is an identity and not a position, assigned over
  every card there is rather than over this pool, so implementing an old
  card inserts nothing and a number is never handed to a second card. A card
  *names* that identity — `index = index::MOX_OPAL`, never `index = 11391` —
  and the macro's fragment specifier is `path`, so a bare number is refused
  by the matcher before the type system is reached
  (`no rules expected 240`). That is the same argument as
  `every_card_sits_at_the_index_it_claims` made one step earlier: a digit
  typed wrong used to be a card that compiled.
- `CardDef::DEFAULT.coverage` is `Coverage::Unimplemented`, so a stub that
  was never finished cannot reach the deckbuilder as playable just because
  a line went missing. An implemented card writes
  `coverage = Coverage::Implemented` by hand.

### Coverage

Four tiers, from most to least (`baylee_cards_dsl::Coverage`):

- `Implemented`: every printed sentence is said, and the card is played in
  its own card test (`card_tests/<type>/<dir>/<slug>.rs`, the card's path
  under `cards/`).
- `Generated`: every printed sentence was read in full by codegen
  (`landgen` or `scriptgen`), but its card tests have not been accepted yet. Playable (the
  deckbuilder offers it, marked "untested"; `is:playable` finds it,
  `is:generated` finds only these), and every pool-wide check of a complete
  card's claims asks it too (`CardDef::is_fully_read`). It is not
  `trustworthy()`: a deck holding one is still told it may not play as
  printed. Only codegen writes it: a card read in full is written
  `Implemented` when its tests exist and no explicit acceptance hold applies,
  and `Generated` otherwise. `codegen --check` asks the same question. A
  hand-owned card never says `Generated`.
- `Partial("reason")`: playable with a gap its author described.
- `Unimplemented`: a stub (the default).

A `Generated` card owes no card test (the `require-card-tests` hook exempts
it), but one whose test already exists without an acceptance hold is one
codegen run behind: the hook and `xtask`'s
`no_generated_card_already_has_its_card_test` name it.

`data/card-test-holds.tsv` records reviewed Oracle IDs and concrete reasons
why useful tests must not yet imply full acceptance, such as an unsupported
engine branch. Codegen validates these identities against machine-owned,
fully read cards; it rejects malformed, duplicate, unexplained and stale
entries. Generation, the source invariant and the test-debt hook share the
same hold policy. Keep tests enabled while held, resolve the documented gap,
verify all printed clauses, then remove the hold and regenerate. A hold does
not fix or disable a missing rule, and it is not permission to claim the
card behaves correctly. Use public card-index constants for unrelated test
fixtures: an Oracle-ID helper can otherwise count as coverage for the fixture.

`FaceDef::DEFAULT.castable_from_hand` is `true`; disturb backs, adventure
backs and the back face of a **transforming** double-faced card opt out. The
last of those is the one that bites, because nothing in a `CardDef` says
which layout a card was printed in: an MDFC's back is a face a player may
cast, a werewolf's back is only ever reached by turning the card over (CR
712.2), and this flag is the whole of the difference. Leave it `true` on a
transformed back and the cast wizard offers that face as a *mode* at the
cost it prints — which is nothing, so Tavern Smasher was a 6/5 for {0} and
Ormendahl, Profane Prince a 9/7.

A **stub writes the line itself**, so this is only ever hand-written on a
card a reader could not finish: `stubgen::render_face` emits
`castable_from_hand = false` for any back face that prints no mana cost and
is not a land, that being what separates the two layouts — an MDFC's back, a
disturb back and an adventure all print one.
`a_back_face_with_no_printed_cost_is_never_castable_from_the_hand` in
`baylee-cards` reads the rule back out of the compiled pool and turns a
missing line into a build failure. Reading *nightbound* instead, which is
where that test started, guards the werewolves and nothing else.

### Two faces that disagree

Three `FaceDef` fields exist for cards whose faces are not the same card,
and all three are hand-written — the Scryfall payload codegen reads carries
none of them per face:

- `keywords`. `CardDef::keywords_for_face` gives face 0 the card-level set
  when the face states none of its own, and gives a back face **only** what
  it prints. So an ordinary card still writes one `keywords =` line, and a
  transforming card writes one per face — including the keyword both faces
  share, which is written twice on purpose. Daybound is printed on a front
  face and nightbound on a back one (CR 702.145a), and a card that stated
  either for the whole card would be a permanent that turns over at night
  and turns back in the same breath.
- `color_indicator` (CR 202.2e). A face with no mana cost has nothing else
  to say what colour it is; Dire-Strain Brawler is green only because of the
  dot printed on it.
- `castable_from_hand`, above.

### Rooms: two doors, one card

A Room (CR 709.5) is a split card with one shared type line: each half is a
face, and each face writes its own `abilities`. The card-level `abilities`
is both halves' lists end to end, the left first, which is what the
permanent has with both doors unlocked; `CardDef::door_abilities(unlocked)`
reads the right list for each door state, and
`lints::a_rooms_card_list_is_its_doors_lists_end_to_end` holds the union
equal to the halves. `CardDef::has_shared_type_line` is how the engine knows
a card is a Room: two faces, both with the `Room` subtype.

"When you unlock this door" is `Trigger::UnlockThisDoor(n)`, written on the
half that prints it with that half's number (0 the left, 1 the right). It
hears the half being unlocked however that happens: the Room entering cast
as that half (CR 709.5d, 709.5h), or its controller paying the half's mana
cost later (CR 709.5e). Nothing else is written for the door mechanic; the
engine does the rest from the faces.

`Modifier::ExileInsteadOfYourGraveyard` is Forgotten Cellar's "if a card
would be put into your graveyard from anywhere this turn, exile it
instead", made by the trigger as
`Effect::continuous(&Filter::Any, Modifier::ExileInsteadOfYourGraveyard,
Duration::UntilEndOfTurn)`. It is its controller's, cards only (a token or a
spell copy dies as usual), and it lasts its duration, not as long as a
source. The same trigger makes the Cellar's first clause, "you may cast
spells from your graveyard this turn", the same way and before it:
`Modifier::CastSpellsFromGraveyard`, one of the graveyard permissions
`casting::graveyard_cast_permission` reads.

## Generated cards, and why they may say `Implemented`

Most card files are hand-written. Two of them are not, and the distinction
matters when you open one:

- **Lands** are read from their printed text by
  `crates/baylee-cards-codegen/src/landgen.rs`.
- **Everything else with a local card-script reference script** is read by
  `crates/baylee-cards-codegen/src/scriptgen/` (the checkout is an
  automated lookup, never copied and never part of the build).

Both write the *same* file standard as this document describes: the macros,
one `use baylee_cards_dsl::prelude::*;`, the `//!` header `xtask validate`
checks, and `Coverage::Generated` (`Implemented` once its card test
exists, §"Coverage") only when the reader consumed **every** clause of the
card. An unknown effect, a parameter no rule claimed, a
computed amount, a keyword that is data rather than a bit — any one and the
whole card is refused and generated as an ordinary stub instead. There is
deliberately no partial path: a card that claims `Implemented` while quietly
dropping "and they can't be regenerated" is worse than no card, because the
deckbuilder offers it as playable.

### Who owns a card file

Two markers, and the file itself says which it is:

- `// GENERATED STUB` — nobody has finished it. **Machine-owned.**
- `// IMPLEMENTED — generated by xtask codegen: …` — a reader wrote it in
  full. **Machine-owned.**
- neither — a person wrote it, or adopted it. **Hand-owned.**

`codegen` reads every machine-owned card again on every run and never touches a
hand-owned one. So **a generated card that is wrong is fixed in the reader,
never in the file**: `landgen` and `scriptgen` each wrote hundreds of cards, so
a rule that got one wrong got every card that rule reached wrong, and patching
the one file in front of you leaves the other ninety-nine broken. After the
fix the next run names every card it now reads differently, and
`codegen --reread "<card>"` writes those the fix is for; a finished definition
never changes unasked (`docs/cards/cards.md` §"What a full run may change").

The way out is `cargo run -p xtask -- adopt --name "<card>"`. It strips the
ownership marker and the file is yours from then on, like any card written
from a stub. Reach for it when the card genuinely needs something the reader
cannot say — not to get past a transcoding bug, which belongs in the reader
where it also fixes the cards you have not looked at.

For an unfinished generated stub, use
`cargo run -p xtask -- codegen --adopt-stub "<card>"` before editing it.
This transfers ownership only: the card stays unimplemented until its rules
and tests are written. It preserves the generated identity and printing data
and refuses finished or already hand-owned cards. Do not remove a generated
marker by hand.

`xtask validate` reports the split (hand-owned, machine-owned, stubs), which
is the number to watch; it moves with every batch, so it is read off the
run, never off this page (`docs/cards/set-progress.md` keeps the dated
counts).

It also holds a card against its **printing**: Scryfall's own payload in
`data/scryfall-cache`, which is not tracked (`.gitignore`); `xtask
scryfall-cache` fills it in one bulk download, and CI does the same before
`validate`, so both check the same payloads. Four comparisons, and each is a mistake a header cannot catch
because a header is the other thing a person wrote: the front face's cost,
P/T and starting loyalty; the card's colour identity (CR 903.4, which counts a
mana symbol in the rules text — a `{4}` artifact that taps for `{U}` is blue);
every keyword **bit** the card claims, which must appear as its own word in
the printed text; and the colours its mana abilities offer to make, which must
appear in an "Add" clause. The last two are read out of the oracle text rather
than out of Scryfall's `keywords` and `produced_mana` arrays, because the
cache holds a trimmed `ScryfallCard` that has neither.

Each comparison skips quietly when the card has nothing to compare, so the
command ends by printing how many it actually made and failing if that falls
below a floor. A checker that has silently stopped checking reports a clean
pool, which is the one failure a card gate must not have.

The reach today is **all 1365**. It was 1263, and the gap was a slug rather
than missing data: a double-faced card is cached under both of its face names
(`agadeem_s_awakening_agadeem_the_undercrypt.json`) while the pool names its
file after the front face alone, so three separate copies of the same four
lines built `{slug}.json` and found nothing for every double-faced card in
the pool. `cached_printing` is the one lookup they now share.

What the other 102 brought with them is the reason to care: five cards where
a Town or a Land is printed in front of a spell, reported as costing nothing
in the printing and `{3}{W}{W}` in the code. The cards were right. A costless
face writes no `mana_cost` line at all — never restate a default — so reading
the file's mana costs as a list of the lines it *writes* handed the front face
the back face's cost, and the list is read per `face!` block now.

If you want more cards generated, the lever is usually **this document's
vocabulary**, not the readers. `cargo run -p xtask -- transcode-report` ranks
what the corpus is waiting on, and the top entries are effects the DSL cannot
express at all yet.

## The vocabulary

### Card faces & costs

- `mana_cost = mana!("{2}{W/U}{W/P}")` — compile-time parsed (generic,
  color, hybrid, 2-or, Phyrexian, hybrid-Phyrexian, snow, X/Y/Z).
- `FaceDef.alternative_costs: &[AlternativeCost { cost, condition }]` —
  pitch/evoke/conditional-free (`AltCondition`: `Always`, `NotYourTurn`,
  `CommanderControlled`, `If(&'static Condition)`). `AltCondition::If` gates
  the alternative cost on any stated `Condition` evaluated for the caster with
  the spell card as its source (CR 118.9, 601.2b; e.g.
  `AltCondition::If(&Condition::ControlCount(&Filter::HasSubtype(subtypes::land::SWAMP), 1))`
  for "If you control a Swamp, you may …"). Its `parts` pay `PayLife`,
  `ExileFromHand`, `Sacrifice`, `ReturnToHand` and `TapN`
  (`cast_wizard::paid_as_an_alternative_cost`), and each is asked about
  before the card is offered: a pitch with nothing in hand to exile is not a
  cast the engine lists. Repeated `ExileFromHand` parts
  require distinct cards, both in the offer and in payment; the desktop planner
  uses the same collective availability check rather than counting one card twice.
  The reader writes this field from the spell's own `S: Mode$ AlternativeCost`
  when every part is one of those and the condition maps one to one (none,
  "not your turn", a commander you control, or `If` over your turn, raid, a
  count of permanents you or an opponent control, threshold, your life, cards
  in your graveyard); any other part or condition stays refused. Named keyword
  constructors `AlternativeCost::spectacle(cost)` (CR 702.137a,
  `Condition::OpponentLostLifeThisTurn`), `AlternativeCost::surge(cost)`
  (CR 702.117a, `Condition::Surge`), and `AlternativeCost::prowl(cost)`
  (CR 702.76a, `Condition::Prowl`) build the corresponding conditional
  alternative costs, and `Condition::AltCostPaid` checks on the spell or the
  permanent it became whether an `AlternativeCost` was paid (CR 601.2b,
  CR 400.7d).
- `FaceDef.additional_costs: &[Cost]` — kicker (optional, yes/no at cast,
  CR 702.33a–b). One element is a single kicker (`YesNoPrompt::Kicker`);
  multiple elements are dual/multi-cost kickers (`Kicker [A] and/or [B]`,
  CR 702.33b), offered one at a time via `YesNoPrompt::KickerOption` in
  printed Oracle order. Kicking both increments `times_kicked` to 2
  (CR 702.33d). A face with a kicked-only target or a target the kicker
  replaces ("if this spell was kicked, each creature target player controls
  phases out instead") carries it in `kicked_targets`; the kicked half is `Effect::IfKicked`
  (any kick) or `Condition::KickedWith(index)` (a specific cost
  `additional_costs[index]`, CR 702.33f), both read on the spell itself and on
  the permanent that spell became as it resolved (CR 400.7d), including its
  `Trigger::ETB` intervening `if` clauses (CR 603.4) and `EnterModifier::IfKicked`.
- `FaceDef.optional_cost: Option<Cost>` — non-kicker optional additional spell
  cost ("As an additional cost to cast this spell, you may …", CR 118.8b).
  Offered as `CastModeKind::OptionalCost` alongside `Normal` (and on top of
  alternative costs per CR 118.9d), stamping `Rider::OptionalCostPaid` (preserved
  on spell copies per CR 707.10) without setting `times_kicked` or triggering any
  kicker checks (`Filter::Kicked`, `Effect::IfKicked`, `Condition::KickedWith`,
  `Amount::TimesKicked`). Read by `Condition::OptionalCostPaid` (both during
  spell resolution via `Effect::IfCondition` / `Amount::IfCondition` and on
  `Trigger::ETB` / LKI of the permanent the spell became, CR 400.7d).
- `FaceDef.optional_cost_grants_flash: bool` — paying `optional_cost` also lets
  the spell be cast as though it had flash (CR 118.8b, CR 702.8a). The ordinary
  route keeps its printed timing and price; only `CastModeKind::OptionalCost`
  adds the optional mana and instant timing. The reader accepts a fixed mana
  cost on the front face's ordinary, nonmodal hand cast, without kicker or
  prototype. This does not give alternative-cost routes instant timing.
  `K:MayFlashCost:<mana>` emits both fields; duplicate, conflicting, non-mana
  and X-cost forms stay refused.
- `waterbend = true` — "you may waterbend {N}": the additional cost above is
  a waterbend cost, so once it is paid, artifacts and creatures may be tapped
  for its generic mana and nothing else (CR 701.67b). It is not
  `convoke = true`, which taps creatures only, for the whole cost, and
  whether or not anything was kicked. `lints::waterbend_fault` holds the
  shape: `{N}` alone, no convoke beside it.
- `replicate = Some(mana!("{U}"))` — "Replicate {U}" (CR 702.56a), Lose
  Focus: an additional cost the caster may pay any number of times. The cast
  asks how many after the kicker and before the targets, and the spell's cast
  trigger copies it once per payment, each copy with the chance of new
  targets. Nothing else is written for it: the trigger is the engine's, not
  an ability on the face. A mana cost only, as every printed replicate cost
  is.
- `buyback = Some(cost!("{3}"))` — "Buyback {3}" (CR 702.27a). Asked after the
  kicker and before the targets; a spell it was paid for goes to its owner's
  hand as it resolves, and nowhere but as it resolves. A cost in parts is
  written in them: `cost!(Sacrifice(&Filter::LAND))`, `cost!(PayLife(4))`,
  `cost!(Discard(&Filter::Any), Discard(&Filter::Any))`,
  `cost!(PayLife(3), DiscardRandom)`. `cast_wizard::paid_as_a_buyback_cost`
  lists the parts it pays, and `offer_tests` holds the pool to that list.
  `Modifier::BuybackCostsLess(n)` takes generic mana off the buyback cost
  alone (Memory Crystal, CR 118.7a).
- `multikicker = Some(mana!("{1}{G}"))` — "Multikicker {1}{G}" (CR 702.33c),
  printed instead of `additional_costs`: asked as a count. A spell paid once
  or more is kicked (CR 702.33d), so `Effect::IfKicked` and `Filter::Kicked`
  read it as they read a kicker. "For each time it was kicked" is
  `Amount::TimesKicked`, for a spell's effect, for
  `EnterModifier::WithCounters`, and for an enters trigger, which
  `Effect::IfKicked` also reads on. A permanent that came from anywhere but
  the stack counts none. A mana cost only, as every printed one is. A target
  count that grows with it (Comet Storm) has no word yet.
- `FaceDef.mandatory_additional_costs: &[CostPart]` — e.g. `PayLifeX`. Pays
  `PayLifeX` and `PayLife`, and is the one cost list nothing gates at all.
  `PayLifeX` is bounded where it is asked instead — the wizard offers X up to
  the caster's life total (CR 119.4) and never up to a constant. A `PayLife(n)`
  written here is bounded by nothing and would be paid past zero.
  `Sacrifice(filter)` here is "as an additional cost to cast this spell,
  sacrifice a …" (Crop Rotation, Natural Order): the cast wizard's
  `Sacrifice` stage asks which one with `ChoicePrompt::CostSacrifice`, the
  spell is not castable while nothing can pay it, and the sacrificed
  permanent's mana value is written on the spell for
  `Amount::SacrificedManaValue`.
- `FaceDef.flashback: Option<ManaCost>` and
  `FaceDef.flashback_parts: &[CostPart]` — a printed "Flashback {…}" (CR
  702.34a), with its mana and non-mana halves kept separately. A non-mana-only
  cost uses `ManaCost::ZERO`, not an omitted flashback cost. From the owner's
  graveyard the cast is offered as `CastModeKind::Flashback` at that combined
  price (beside a grant's `Normal` at the mana cost, when there is one), and
  the spell is exiled afterwards. The parts share alternative-cost payment
  through `cast_wizard::paid_as_an_alternative_cost`; the reader admits only
  supported `PayLife`, `Sacrifice` and `ReturnToHand` parts, and refuses every
  other spelling as an honest stub. `validate` holds the cost against the
  printing. What the cast paid is `Amount::ManaSpentToCast` (Memory Deluge).
- `FaceDef.madness: Option<Cost>` — "Madness [cost]" (CR 702.35). Discarding
  the card exiles it instead and puts a counterable trigger on the stack. Its
  owner may then cast that exact exiled incarnation for this alternative cost;
  declining or failing to complete its cast while it remains exiled puts it
  into its owner's graveyard. The reader accepts mana, X and `PayLife` costs, including
  {0}, and refuses any part the cast wizard cannot pay.
- `FaceDef.foretell: Option<ManaCost>` — a printed "Foretell {…}" (CR
  702.143a), mana only. During its owner's turn, with priority, the fixed {2}
  special action exiles that hand card face down without using the stack; it
  needs neither a main phase nor an empty stack. Only that exiled incarnation
  may be cast by its owner on a later turn as `CastModeKind::Foretell`, at this
  printed cost and with the card's ordinary timing. The desktop offers normal
  casting and the special action as separate choices when both are available.
  `scriptgen` reads `K:Foretell:<cost>` only for a complete mana-only cost;
  every other spelling stays an honest stub.
- `FaceDef.jump_start: bool` — "Jump-start" (CR 702.133a). Offers
  `CastModeKind::JumpStart` from the owner's graveyard for the face's mana cost
  plus an additional `CostPart::Discard`, and exiles the spell whenever it
  leaves the stack.
- `FaceDef.aftermath: bool` — "Aftermath" (CR 702.127a) on the second half of a
  split spell card (`castable_from_hand: false`, included in
  `CardDef::is_split_spell_card`). Castable only from the owner's graveyard as
  `CastModeKind::Face(1)`, and exiled whenever it leaves the stack.
- `FaceDef.morph: Option<ManaCost>`, `FaceDef.megamorph: Option<ManaCost>`,
  `FaceDef.disguise: Option<ManaCost>`, and
  `FaceDef.morph_parts: &[CostPart]` — face-down `{3}` casting (CR 702.37,
  CR 702.168; ward {2} on disguise) and the `TURN_FACE_UP` special action
  paying the face-up mana and non-mana `morph_parts` without using the stack
  (placing a +1/+1 counter on megamorph per CR 702.37b).
- `FaceDef.bestow: Option<Cost>` — "Bestow [cost]" (CR 702.103). Cast as
  `CastModeKind::Bestow` (`SpellForm::Bestow`), projecting an Enchantment — Aura
  with enchant creature; if its target is illegal on resolution (CR 702.103e) or
  it becomes unattached on the battlefield (CR 702.103f–g), it ceases to be
  bestowed and resolves or remains on the battlefield as a creature.
- `FaceDef.bargain: bool` — "Bargain" (CR 702.166a–c). Offers an optional
  additional cost (`YesNoPrompt::Bargain` followed by `ChoicePrompt::CostSacrifice`
  over controlled artifacts, enchantments, or tokens) when casting the spell;
  `Condition::Bargained` holds on the bargained spell (and its copies) and on
  the permanent it becomes, including ETB intervening-if clauses (CR 400.7d),
  without counting as `Condition::Kicked`.
- `FaceDef.emerge: Option<Emerge>` (`Emerge::creature(cost)` for CR 702.119a,
  `Emerge::from(cost, filter)` for CR 702.119b) — "Emerge [from quality] [cost]".
  Cast as `CastModeKind::Emerge`: chooses a matching controlled permanent at
  announcement (CR 702.119c), reduces the spell's total generic mana cost by
  that permanent's mana value (CR 601.2f), and sacrifices that permanent when
  paying the total cost (CR 601.2h). An effect gives a spell emerge at its own
  mana cost with `Modifier::GrantEmergeCardManaCost` on a continuous effect
  whose filter names the spells and `Filter::InZone(ZoneRef::Stack)`, the way
  the other modifiers of a spell being cast are written. It is a way of its
  own beside a printed emerge, so such a spell has two (`CastModeKind::Emerge`
  twice, told apart by their cost), and a card without a mana cost gets none
  (CR 118.6). Printed or given, the way is offered for a card's front face
  only. The reader writes it for `Emerge:CardManaCost`.
- `FaceDef.prototype: Option<Prototype>` (`Prototype::new(cost, power, toughness)`) —
  "Prototype [cost] — [P]/[T]" (CR 702.160, CR 719.3). Cast as
  `CastModeKind::Prototype` (`SpellForm::Prototype`), replacing the spell's and
  resulting permanent's copiable mana cost, color (unless devoid), power, and
  toughness while on the stack or battlefield (`Condition::Prototyped` holds on
  the spell, permanent, and copies per CR 719.3c–d; other zones revert per
  CR 719.4).
- `FaceDef.squad: Option<Cost>` — "Squad [cost]" (CR 702.157a–b). Offers a
  repeatable optional additional cost (`NumberPrompt::Squad`) when casting the
  spell (`Rider::SquadPaid(u8)`); when the permanent enters the battlefield, a
  synthetic ETB triggered ability creates that many token copies of it (using
  last known information if the source leaves before resolution, CR 608.2h).
- `FaceDef.offspring: Option<Cost>` — "Offspring [cost]" (CR 702.175a–b). Offers
  an optional additional cost (`YesNoPrompt::Offspring`) when casting the spell
  (`Rider::OffspringPaid`); when the permanent enters the battlefield, a
  synthetic ETB triggered ability creates a `1/1` token copy of it
  (`CopyMod::SetPT(1, 1)`).
- `FaceDef.plot: Option<ManaCost>` — "Plot [cost]" (CR 702.170a–f, CR 116.2k).
  Offers `PLOT_CARD` as a sorcery-speed special action from hand paying `cost`
  to exile the card face up (`Rider::Plotted`, `Rider::PlottedOnTurn(turn)`,
  emitting `GameEvent::CardPlotted` for `Trigger::Plotted { who, filter }`); on
  any later turn its owner may cast it from exile as a sorcery via
  `CastModeKind::Plot` without paying its mana cost (`X = 0` per CR 107.3b).
  `Effect::Plot { target }` and `Effect::PlotTop { who, count }` exile card(s)
  face up as plotted directly via resolving effects (CR 702.170c).
- `FaceDef.casualty: Option<u8>` — "Casualty N" (CR 702.153a–b). Offers an
  optional additional cost (`YesNoPrompt::Casualty { min_power: N }`) sacrificing
  a creature you control with projected power `N` or greater
  (`casualty_creature_filter(N)`, `Rider::CasualtyPaid`); when cast with
  casualty paid, a cast trigger copies the spell on the stack and lets its
  controller choose new targets for the copy (CR 707.10c).
- `Effect::Backup { count, keywords, grant_abilities }` — "Backup N"
  (CR 702.165a–d) on an ETB triggered ability targeting any creature: puts
  `count` `+1/+1` counters on the targeted creature and, if that creature is
  not the Backup source itself, grants `keywords` and `grant_abilities` until
  end of turn in layer 6 (`Duration::UntilEndOfTurn`).
- `FaceDef.impending: Option<(u8, ManaCost)>` — "Impending N—[cost]"
  (CR 702.176a). Offers `CastModeKind::Impending` (`SpellForm::Impending`,
  `Rider::ImpendingPaid`): enters with `N` `CounterKind::Time` counters, removes
  `TypeSet::CREATURE` (and creature subtypes / P/T) in layer 4 on the battlefield
  while `ImpendingPaid` and `Time >= 1`, and removes one time counter at the
  beginning of each of your end steps.
- `FaceDef.gift: Option<GiftKind>` — "Gift a [something]" (CR 702.174a–m), with
  `GiftKind::{Card, Food, TappedFish, Treasure, Octopus, ExtraTurn}`. Offers an
  optional additional spell cost (`YesNoPrompt::Gift { kind }`, `WizardStage::Gift`)
  choosing an opponent (`Rider::GiftPromisedTo`), exposes `Condition::GiftWasPromised`
  and `PlayerRel::GiftRecipient`, delivers the gift via `Effect::DeliverGift(kind)`
  on instant/sorcery resolution (before other spell effects, CR 702.174j) or
  permanent ETB trigger (CR 702.174b), and emits `GameEvent::GiftGiven` for
  `Trigger::GaveGift(PlayerRel)` (CR 702.174c).
- `CardDef.fuse: bool` — "Fuse" (CR 702.102a–d) on two-face split instant/sorcery
  cards (`CardDef::is_split_spell_card`). When cast from a player's hand, offers
  `CastModeKind::Fused` paying the combined mana cost of both halves
  (CR 702.102c), carrying the combined characteristics of both halves on the
  stack (CR 702.102b, CR 709.4d), choosing targets for the left half then the
  right half, and resolving the left half's instructions followed by the right
  half's instructions (CR 702.102d).
- `CardDef.copies: CopyLimit`: how many copies one deck can have, where the
  card prints it. `CopyLimit::Any` is "A deck can have any number of cards
  named …", `CopyLimit::UpTo(7)` is "up to seven", and the default
  `CopyLimit::Format` leaves it to the format. It is a fact for deck
  construction (`baylee_cards::formats::copy_limit`), not an ability: a game
  never reads it.
- `StaticRule::AlternativeActivationCost { kind, cost, first_each_turn }`: "you
  may pay {0} rather than pay the equip cost of the first equip ability you
  activate each turn" (CR 118.9). `kind` is the keyword (`Equip`, `Crew`,
  `Cycling`, `PowerUp`), `cost` the whole cost paid instead. With `Filter::Any`
  it is said of every such ability its controller activates, with `Filter::This`
  of the card's own. A printed cost of mana alone is replaced without a question;
  one that sacrifices, discards or pays life is offered beside the other.
- `StaticRule::PowerUpOnceMore`: "each power-up ability of permanents you control
  can be activated an additional time". Two of them add up.
- `StaticRule::AttackedByAtMost(n)` is said of the planeswalker or battle that is
  attacked, `StaticRule::YouAreAttackedByAtMost(n)` with `Filter::Any` of the
  player who controls the ability (CR 508.1c). `Modifier::MaxAttackersPerCombat`
  stays the cap on all attackers together.
- `Modifier::GrantReplicate(cost)`: "artifact spells you cast have replicate
  {2}{U}", with a filter that names the stack. `GrantReplicateCardManaCost` is
  the form whose cost is the spell's own.
- `CardDef.deck_rules: &[DeckRule]`: what a deck led by this card can hold that
  its format would refuse ("Rulebreaker"). `DeckRule::AnyIdentity` and
  `OneMoreColor` name cards by `CardPhrase` (types, a subtype, basic lands, a
  least mana value), `NoMaximumSize` stands alone. For deck construction only,
  as `copies` is (`baylee_cards::formats`, `docs/play/banlists-and-formats.md`).
- `Modifier::Rule(StaticRule)` is a static ability that changes one rule of the
  game for what it names and no characteristic (CR 604.1, 613.11): the legend
  rule off, blocking despite shadow or as though with reach against some
  attackers, what an Equipment can't be attached to, more lands or no search
  for the players named, abilities as though with haste, "can't be beamed up".
  The static ability's filter says which permanents, `Filter::Any` stands
  where the rule names players itself. `StaticRule` holds the list and
  `baylee-engine/src/static_rules.rs` one question per rule, asked by the code
  that applies the ordinary rule. A new one is a variant at the end with a bit
  of its own, its question, and its arm in `scriptgen/lane_static_rules.rs`.
- `StaticRule::SacrificedAfterFlash` beside a `GrantFlash` for the card itself:
  "You may cast this spell as though it had flash. If you cast it any time a
  sorcery couldn't have been cast, the controller of the permanent it becomes
  sacrifices it at the beginning of the next cleanup step."
- `Modifier::Harmonize(cost)`: "Harmonize {cost}" (CR 702.180a), said by the
  card with `zone = ZoneRef::Graveyard(PlayerRel::You)`. `GrantsHarmonizeManaCost`
  is the form whose cost is the mana cost.
- `Condition::EventManaSpentAboveStats`: "if the amount of mana spent to cast that
  spell is greater than this creature's power or this creature's toughness" (Increment,
  CR 702.191a), under `Trigger::YouCast`.
- `Effect::ExileSourceHaunting` with `Filter::HauntedBySource` and
  `Filter::LastResolved`: haunt (CR 702.55). The effect exiles the source, or
  the card of the resolving spell, haunting the target; the trigger "when the
  creature it haunts dies" watches `HauntedBySource` from exile.
- `SpellMode.escalate: bool`: `additional_cost` is an escalate cost
  (CR 702.120a), paid for each chosen mode beyond the first.
- `Effect::Ascend`: ascend on an instant or sorcery (CR 702.131a), the first of
  its effects, so that `Condition::CitysBlessing` later in the spell sees it.
- `Filter::SameNameAsSource`: objects with the source's own name, the source
  among them (CR 201.2a). Compose with `Filter::Not(&Filter::This)` for "other".
- `Modifier::SetColorToChosen`: "this is the chosen color", with
  `EnterModifier::ChooseColor` on the same card.
- `Modifier::SpendManaOn { filter, spells, abilities, from, any_type }`: "you
  may spend mana as though it were mana of any color to cast planeswalker
  spells" or "to activate abilities of creatures you control" (CR 609.4b).
  `from` is the one color said to be spent so, `any_type` pays colorless too.
  `SpendManaAsAnyColor` is the form said of everything.
- `Modifier::LoseAllOtherAbilities`: "has [ability] and loses all other
  abilities". What the same source grants stands (CR 613.7).
  `Modifier::BecomeOnly { types, subtypes }`: "is a colorless land and loses all
  other card types" (CR 205.1a): subtypes of a card type it still has stay.
  `Modifier::LoseLandTypes`: "loses all land types and abilities", its first half.
- `StaticRule::LoyaltyTwice`: "the loyalty abilities of planeswalkers you control
  twice each turn rather than only once" (CR 606.3); two of them are still twice.
- `StaticRule::CantBeCopied` with `zone = ZoneRef::Stack`: "This spell can't be
  copied." The copying effect does nothing and the spell stays.
- `StaticRule::EquipsAsAnInstant` with `Filter::Any`: "you may activate equip
  abilities any time you could cast an instant".
- `StaticRule::CantPlayLands { who, cards }`: "you can't play lands from your
  hand" with `cards: &Filter::InZone(ZoneRef::Hand)`; with `PlayerRel::Chosen` it
  is what an effect says of its target. `Modifier::PlayersCantPlay` is the form
  said of every player.
- `StaticRule::CantActivate { who, sources, which }`: "players can't cycle cards",
  "players can't activate planeswalkers' loyalty abilities". `Activations` says
  which abilities, `sources` whose, in every zone unless it names one.
  `Modifier::CantActivate` is the form said of permanents.
- `StaticRule::CantCrew`: "can't crew Vehicles". It can still saddle.
- `StaticRule::Compleated`: compleated (CR 702.150a), said by a planeswalker of
  itself. Two loyalty counters fewer as it enters for each Phyrexian mana symbol
  of its cost that was paid with life. Where other effects change the number too,
  the engine takes the order that costs its controller least: after what adds and
  doubles, before what halves (CR 616.1).
- `Effect::Paradigm`: paradigm (CR 702.192a), behind the spell's other
  instructions and followed by `Effect::ExileSource`. The first time a spell of
  that name resolves for a player, they get to cast a copy of it at the beginning
  of each of their first main phases for the rest of the game, whatever becomes
  of the card. `Effect::CastParadigmCopy` is what that ability does; no card
  prints it.
- Gravestorm (CR 702.69a) is a `Trigger::SpellCast(&Filter::This)` that copies the
  spell `Amount::EnteredThisTurn` times, counted from the battlefield to any
  graveyard.
- `PlayerRel::NonactivePlayers`: each player whose turn it is not. "Players can
  cast spells only during their own turns" is `PlayersCantCast` of them.
- `FaceDef.beam_me_up: Option<ManaCost>` is a printed "Beam me up {cost}": the
  card may be cast from its owner's graveyard for that mana and a creature
  returned to hand, and the spell is exiled when it leaves the stack.
- `AbilityDef::Unearth { cost }` (`unearth!`), `AbilityDef::Encore { cost }`
  (`encore!`), `embalm!`, and `eternalize!` — sorcery-speed graveyard activated
  abilities (CR 702.84a, CR 702.141a, CR 702.128a, CR 702.129a).
- `Amount::TargetsPutIntoGraveyard` — "the number of Mountains put into a
  graveyard this way" (Volcanic Eruption): the resolving ability's targets
  that a graveyard holds as new objects since the resolution began, so a
  regenerated target, one exiled instead, or one dropped as illegal is not
  counted. Written after the effect that moves them.
- `Amount::CreaturesDiedThisTurn` — "for each creature that died this turn"
  (Scavenging Ghoul): every player's creatures put into a graveyard from the
  battlefield this turn (CR 700.4), each counted if it was a creature as it
  left, read as the effect applies (CR 608.2h). The reader writes it for
  `Count$ThisTurnEntered_Graveyard_from_Battlefield_Creature` wherever it
  reads an amount, an `etbCounter` included.
- `Amount::UntappedLandsAtTurnStart` — the untapped lands controlled by the
  current active player at the turn boundary, before untapping or phasing.
  It reads a saved count, so later taps, arrivals and control changes do not
  change it. The engine records it even without a source in play and when
  the untap step is skipped. Power Surge needs this vocabulary; its card
  implementation and reader mapping remain pending.
- `Amount::DamageDealtToYouThisTurn` — "the damage dealt to you this turn"
  (Simulacrum): every point dealt to the ability's controller since the turn
  began, combat or not, counted where the damage is dealt
  (`GameState::damage_player`). Damage, not life lost: a payment is not in
  it, a gain does not take it back, and a player whose life can't change is
  still dealt it; prevented damage never was. The reader writes it for
  `PlayerCountPropertyYou$DamageThisTurn`.
- `cost!("{1}{G}", TapSelf, SacrificeSelf)` — a cost, read left to right the
  way the card prints it: the mana string first (omitted when there is none),
  then the parts. A part is named without its `CostPart::` prefix, which on a
  fetchland was the same word three times.

  The parts: `TapSelf`, `UntapSelf`, `ExertSelf` (see below),
  `SacrificeSelf`, `SacrificeGrantor` (the exact permanent whose continuous
  effect granted this ability, not necessarily the ability's source as with
  `SacrificeSelf`; this pays an activation cost, whereas
  `Effect::SacrificeGrantor` sacrifices it during resolution), `Sacrifice(filter)`,
  `SacrificeX(filter)` (X chosen permanents), `SacrificeAll(filter)` (every
  matching permanent you control, including the source when it matches),
  `DiscardHand` (the entire hand, payable even when empty),
  `DiscardLastDrawnThisTurn` (Jandor's Ring: the last card the payer drew this
  turn, while still in hand),
  `Discard(filter)`, `DiscardSelf` (cycling), `DiscardRandom` (one random
  hand card, activation costs only), `PayLife(n)`, `PayLifeX`,
  `PayCommanderColors` (one life per distinct color among all commanders;
  a colorless commander costs zero, but no commander makes it unpayable),
  `ExileSelf`, `ExileFromHand(filter)`, `ExilePermanent(filter)` (City of
  Shadows' "Exile a creature you control"), `ReturnSelfToHand`,
  `TapOther(filter)` (the convoke lands, Earthcraft),
  `UntapOther(filter)` (Halo Fountain: a tapped permanent you control, one
  part for each),
  `TapX(filter)` (X untapped matching permanents you control),
  `TapN { filter, count }` (exactly N distinct untapped matching permanents you control, simultaneously),
  `Saddle(n)` (written by `saddle!(n)`, the same power payment at sorcery speed),
  `Crew(n)` (written only by `crew!(n)`: one question answered with any
  number of other untapped creatures the payer controls, refused when their
  total power is short of `n`),
  `ReturnToHand(filter)` (Quirion Ranger's Forest — one permanent, and
  nothing in it says "untapped": tapping the land for mana and *then*
  returning it is the play, and the mana stays in the pool),
  `ExileFromGraveyard(filter)` (Moorland Haunt's creature card — one card out
  of **your own** graveyard, the zone saying whose, so the filter says only
  what kind of card; Mines of Moria's "three cards" is the part written three
  times, one question each, the way Time Sieve writes five sacrifices),
  `ExileFromSingleGraveyard { filter, count }` (Night Soil's "Exile two
  creature cards from a single graveyard": `count` distinct matching cards
  chosen from one graveyard),
  `RemoveCounterSelf { kind, n }` (the Vivid lands, Tendo Ice Bridge,
  Scavenging Ghoul's `counters::CORPSE`; the reader writes it for
  `SubCounter<n/KIND>` with a fixed `n`, never for a loyalty cost or one
  that names where the counters come from),
  `RemoveCounterSelfX { kind }` (the storage lands: a number the player
  chooses as the ability is activated, bounded by the counters on the source
  and allowed to be zero, which the effects read back as `Amount::X`),
  `PutCounterSelf { kind, n }` (Devoted Druid: a counter put *on* the source,
  never refused — a permanent can always take one — and never doubled,
  because CR 614.16 gives a counter-doubling replacement the effects of
  resolving spells and abilities and not costs),
  `PutCounterOnOther { filter, kind, n }` (Ebon Praetor's "put a -2/-1 counter
  on a creature you control": `n` counters of `kind` put onto one chosen
  matching permanent as an activation cost),
  `PayAttachedManaCost` ( Merseine's "Pay enchanted creature's mana cost":
  adds the attached permanent's printed mana cost to the activation's mana
  cost),
  `ExileTopOfLibrary(n)` (Arc-Slogger's "Exile the top ten cards of your
  library": exiles the top `n` cards of the payer's library; requires at least
  `n` cards in library),
  `ReturnUnblockedAttacker` (ninjutsu's "Return an unblocked attacking creature
  you control to its owner's hand", CR 702.49a: records what that creature was
  attacking onto the stack ability for `Effect::PutNinjutsuOntoBattlefield`),
  `DealDamageToYou(n)` ("~ deals N damage to you" as a cost, CR 118.3, CR 120.3:
  always payable even under `CantLoseLife` or at low life, routed through damage
  replacement and prevention),
  `DiscardX(filter)` (announce X and discard X matching cards from your hand,
  binding `Amount::X`),
  `ExileFromGraveyardX(filter)` (announce X and exile X matching cards from your
  graveyard, binding `Amount::X`),
  `Forage` (CR 701.61a: "Exile three cards from your graveyard or sacrifice a
  Food"),
  `PutSelfOnLibraryBottom` ("Put this card from your graveyard on the bottom of
  your library"),
  `MoveCard(&MoveCost { from, to, filter })` (one card of your choice from one
  zone into another: "Put a card an opponent owns from exile into that player's
  graveyard" is `CostFrom::Exile` to `CostTo::Graveyard`, "Put a card from your
  hand on top of your library" `CostFrom::YourHand` to `CostTo::LibraryTop`; a
  price of several cards is several parts),
  `Do(CostDeed)` (what a cost does without asking anything: `CostDeed::Mill(n)`,
  `UnattachSelf` and `UnattachGrantor` for "Unattach this Equipment" on the
  Equipment's own and on a granted ability, `OthersGainLife(n)`),
  `CraftMaterials { filter, min, max }` (craft's "Exile [materials] from among
  other permanents you control and/or cards from your graveyard", CR 702.167a–c:
  records exiled card materials on the stack ability for
  `Effect::ReturnCraftedTransformed`),
  `Either(&cost_a, &cost_b)` (disjunctive cost choice, CR 118.8: "As an
  additional cost to cast this spell, [cost A] or [cost B]" or an activated
  ability's "[cost A] or [cost B]: …"; prompts `YesNoPrompt::ChooseFirstCostBranch`
  when both branches are payable and auto-selects the sole payable branch when
  only one can be paid; a cast off the pool counts a mana branch payable when
  the pool and the mana abilities still on offer reach it, since its payment
  window follows, CR 601.2g),
  `RemoveAnyCounter { count, kind, filter }` (remove `count` counters of `kind`
  or of any kind when `kind == None` from among permanents you control matching
  `filter`, including `Filter::This`; prompts `ChoicePrompt::CostRemoveCounter`
  and `CastModeKind::Counter` when ambiguous),
  `RemoveAnyCounterX { kind, filter }` (announce X and remove X counters of
  `kind` or any kind from among permanents you control matching `filter`,
  binding `Amount::X`),
  `Behold(filter)` (CR 701.4a: choose a permanent you control matching `filter`
  or reveal a card matching `filter` from your hand via `ChoicePrompt::Behold`),
  `BeholdAndExile(filter)` (CR 701.4a, CR 607.2a: choose a permanent you control
  matching `filter` or a card matching `filter` from your hand, exile it, and
  link it to the resolving permanent via `Rider::SpellCostExile`),
  `CollectEvidence(n)` (CR 701.59a: exile cards with total mana value `n` or
  greater from your graveyard via `ChoicePrompt::CollectEvidence`),
  `ExileForSymbols { filter, color, least }` (exile any number of matching
  cards from your graveyard with `least` or more mana symbols of `color` among
  their mana costs; a short answer is kept and the rest asked for;
  `PlaySource::ExiledForCost` names those cards; *Baron Helmut Zemo*),
  `Waterbend(n)` / `WaterbendX` (CR 701.67a: pay `{n}` or `{X}` where tapping
  each untapped artifact or creature you control pays `{1}` of the generic
  waterbend cost),
  `RevealChosenPlayer` (CR 118.3, CR 701.20a: reveal the opponent secretly
  chosen as this permanent entered; *Guardian Archon*, *Emissary of Grudges*,
  *Stalking Leonin*),
  `RevealFromHand(filter)` (CR 701.20a: reveal a card matching `filter` from
  your hand other than the spell or source card itself),
  `RevealFromHandX(filter)` (CR 107.3a, CR 701.20a: announce X and reveal X
  distinct cards matching `filter` from your hand, binding `Amount::X`),
  `RevealSelfFromHand` (CR 702.57b: reveal this card from your hand as an
  `ActivationZone::Hand` cost such as Forecast, keeping it revealed until the
  current step or phase ends).

  `CostPart::ExertSelf` exerts the source as an activation cost. It does not
  tap the permanent, require it to be untapped, or impose summoning sickness;
  write `TapSelf` separately when the printed cost includes `{T}`. It may be
  paid again while the permanent is already exerted. The same incarnation
  does not untap during the paying player's next actual untap step. Another
  player's untap step is unaffected if control changes, and a skipped untap
  step does not consume the suppression. Arena of Glory writes
  `cost!("{R}", TapSelf, ExertSelf)`.

  A part with **named fields** keeps its braces —
  `cost!(TapSelf, RemoveCounterSelf { kind: CounterKind::Charge, n: 1 })` —
  which is the third shape the macro reads after "a word" and "a word with
  parentheses". The order of the parts is the printed order and is
  load-bearing: `docs/engine/cost-model.md` has the rule and the lint that
  holds it.

  Activation X is announced before targets (CR 602.2b, 601.2b). Mana,
  energy, counter and counted-object costs share that value, and payment
  validates every occurrence. `x_value = ActivationX::AtLeast(1)` expresses
  Lair of the Hydra's minimum; `ActivationX::Defined(amount)` freezes a
  card-defined value at announcement, as on Voodoo Doll. The default `Any`
  permits zero. Resource bounds reserve fixed payments and account for
  repeated X parts. The mana pool bounds X only when no further mana ability
  can be used; otherwise the normal payment window determines affordability.
  A source can pay mana toward its own non-tap activation, as on Lair of the
  Hydra. `TapSelf` and `UntapSelf` reserve it for their respective costs.

  `TapX` and `SacrificeX` gather a complete, distinct, non-targeted selection
  before payment. Pages of 255 are a UI boundary, never a rules limit; earlier
  pages do not tap or sacrifice anything. Zero needs no selection. These two
  parts, `SacrificeAll` and `PayCommanderColors` are activation-only vocabulary.
  The existing card-pool lint still rejects a mana X combined with a counter X
  until a card using that combination is introduced with a behavioral test.

  A **Phyrexian symbol** in an activation cost needs nothing written beside
  it either: `cost!("{1}{G/P}", …)` (Birthing Pod) is offered when some way
  of paying each symbol — its colour or 2 life (CR 107.4f) — covers the
  cost, and the engine asks `YesNoPrompt::PayLife { amount: 2 }` per symbol
  only where both ways pay, after the X and before the targets (CR 601.2b
  through CR 602.2b). A spell's Phyrexian symbols are asked about the same
  way while it is cast (`Engine::ask_phyrexian`).

  **Which counter** is a `CounterKind`, and there are three ways to name one.
  Rules-aware counters have dedicated variants: `Loyalty`, `Lore`, `Time`,
  `Charge`, `Poison`, `Energy`, `Rad`, `Level`, `Hone`, `Stun`, `Finality`, `Shield`, and the CR 122.1b keyword
  counters `Lifelink`, `Flying`, `Shadow`, `Indestructible`, `Deathtouch`,
  `FirstStrike`, `DoubleStrike`, `Haste`, `Hexproof`, `Menace`, `Reach`,
  `Trample`, `Vigilance` (`Effect::PutCounterChoice { target, choices, amount }`
  offers a runtime choice among `choices` via `Pending::ChooseCounterKind`). Every counter that changes power and toughness is
  `Plus { power, toughness }` or `Minus { power, toughness }`, one variant
  for each of CR 122.1a's two forms, because the rule is one rule over an
  open-ended set of pairs — Magic prints eleven of them and a name apiece
  would go silent on the twelfth. `CounterKind::P1P1` and
  `CounterKind::M1M1` are **constants** for the two Magic prints everywhere:
  the same value, spelled the way a player says it, so a card writes
  `CounterKind::P1P1` and never `Plus { power: 1, toughness: 1 }`. Only
  those two are annihilated against each other (CR 704.5q); a -0/-1 and a
  +1/+1 both stay.
  Every other counter Magic prints is a word and a
  number the rules have never heard of, and those are `CounterKind::Custom`
  ids **assigned in `baylee_cards_dsl::counters`**: a card writes
  `counters::DEPLETION`, never a bare `CounterKind::Custom(2)`. Adding one is
  a constant with a doc comment naming the printed word; a bare number is the
  collision the module exists to prevent, and the prelude carries `counters`
  the way it carries `index`. Two lints hold the pool to it:
  `every_custom_counter_in_the_pool_is_an_assigned_id` (the compiled pool
  carries no id the registry does not name) and
  `no_card_file_spells_a_counter_id_as_a_number` (no card writes one).

  `Amount::CountersOnYou(kind)` reads the paying/resolving player's counter
  total, including energy, poison and radiation. `CostReduction::PerCount`
  fixes that amount when the activation cost is determined.
  `EnterModifier::TappedForPlayerCounters { kind, amount }` offers a tapped
  entry with player counters even if another instruction already requires
  tapped entry. Declining preserves other entry replacements.
  Radiation's inherent, source-free trigger (CR 729.1) remembers the active
  player, checks its condition again on resolution, and mills using the current
  rad total. Nonland cards in a public replacement destination still count
  (CR 701.17c); short libraries supply only the available cards. The loss is
  journaled as `Cause::Radiation`, separately from ordinary damage or life loss.

  Stun counters replace each attempted untap of a tapped permanent with
  removing one counter (CR 122.1d), including untapping as a cost. An untap
  symbol still requires a tapped permanent; a replacement-modified payment
  pays the cost (CR 107.6, 118.11). Reversing a cancelled mana payment restores
  its original state without performing a game untap.

  `TapAndPayEnergyForCounters { who, filter, kind }` taps a non-targeted set,
  offers any affordable energy payment (including zero or overpayment), and
  selects up to that many exact objects that actually became tapped. Selection
  pages do not cap the total; counters are placed after every page is answered.

  Keyword counters use the ordinary ability layer, including their own
  timestamps: putting another counter of the same kind refreshes all of that
  kind, removing one does not. A later ability-removal effect overrides them.
  Hone counters modify the equipped creature's power in layer 7c, even when
  the Equipment has lost its printed abilities. They matter only while the
  source is Equipment and attached to that creature.

  `ChangeAttachedCounters` and `ModifyAttached` address an Aura's host,
  retaining its last attachment if the Aura leaves during resolution.
  `CounterMaximum { kind, maximum }` limits placements after replacements;
  state-based actions also remove excess if the restriction returns after
  ability loss. `Condition::SourceStartedTurnUntapped` reads the turn boundary
  before untapping, and does not carry over through a zone change.
  `DestroyAllWithManaValue` computes one common value at resolution, including
  source last-known information after sacrificing Blast Zone as a cost.

  `Cost::FREE` is the empty cost and `Cost::TAP` a bare `{T}` — the two the
  macro would spell with no argument and one, and between them what two
  thirds of the pool's activated abilities cost (444 of 644 today, 432 of
  them written as the one-argument `mana_ability!`). `Cost { mana, parts }`
  is still the struct underneath and is what a *reader* in
  `baylee-cards-codegen` builds; card files say `cost!`.

**Two** of those may not appear on an **activated** ability, and one that
carries them fails the build rather than shipping. `ExileFromHand(filter)` and
`PayLifeX` are paid in the cast wizard, which an activation never enters, so
the ability *is* offered and the part is silently skipped — a pitch cost that
exiles nothing, and an activation that succeeds, which is why no test of an
action can fail on it. `nothing_in_the_pool_carries_an_activated_cost_the_engine_would_skip`
in `baylee-engine/src/engine/offer_tests.rs` is the pool-wide guard.

There is no way out of that one and `Coverage::Partial` is not it: a partial
card is offered as playable and dealt into real decks, so the label would ship
the pitch cost that exiles nothing rather than excuse it. The ability comes
**off** the card, leaving a `// NOT SUPPORTED:` line to say what was dropped.

`Sacrifice(filter)`, `Discard(filter)` and `TapOther(filter)` used to be on
that list and are not any more, and `ReturnToHand(filter)` and
`ExileFromGraveyard(filter)` were written after it was already gone. They name something to choose, an activation
had nowhere to ask, and `can_afford` refused them outright — so the two guards
that stood beside the one above (`no_implemented_card_hides_an_ability_the_engine_will_never_offer`
and its token twin) were about a *limitation* rather than a rule. `cost_wizard`
is the limitation's end: the engine suspends the activation on a
`Pending::ChooseCards`, the player answers, and `can_afford` asks the same
`cost_wizard::options` the player is about to be shown — so the cost is
refused only on a board that really has nothing to pay it with. Those two
guards are gone with it, and Viscera Seer, Krark-Clan Ironworks, Survival of
the Fittest and Recurring Nightmare are all `Coverage::Implemented`.

On a **spell** the parts are not interchangeable either, because a spell has
three cost lists and no two of them are paid by the same code. Each pays
exactly what its bullet above says and walks past the rest, so a part written
on the wrong list is a spell cast without paying it —
`offer_tests::no_spell_cost_list_carries_a_part_its_payment_walks_past` is the
build failure, and `cast_wizard`'s two predicates are what it reads, so the
guard and the payment cannot drift. `Sacrifice(filter)`, `Discard(filter)`,
`TapOther(filter)`, `ReturnToHand(filter)` and `ExileFromGraveyard(filter)` are paid on **no** list at all: an alternative cost is the
one list `can_afford` gates, so writing one there is refused rather than
skipped — a dead offer instead of a free spell, which is not an improvement
worth having either. `cost_wizard` does not reach here, and that is the line
between the two halves: an *activation* can suspend on a question, a **cast**
already has a wizard of its own and a second one inside it is a stage nobody
has built.

### Spending mana as another color

`static_ability!(Filter::Any, Modifier::SpendManaAs { from, to })` gives the
source's controller an additional payment permission. Sunglasses of Urza uses
`ManaColor::White` to `ManaColor::Red`. It neither produces mana nor changes
the pool, spell cost, or colors actually spent (CR 609.4b). White can still
pay white requirements, and red cannot pay white merely because this effect
exists. Multiple copies add no mana. Leaving the battlefield, phasing out or
losing the ability removes the permission; changing control transfers it.

`Modifier::ManaIsAnyColor` is the global Mycosynth Lattice permission. “Any
color” does not include a colorless requirement or waive snow provenance.
Both permissions use the same actual-mana assignment path, preserving spending
restrictions and riders. The player's `ManaPoolView.spending` carries the
permission to automatic mana planning; missing data defaults to exact colors.

### Ability kinds

- `AbilityDef::Spell { effects, targets: Option<TargetReq> }`
- `AbilityDef::Activated { cost, effects, targets: Option<TargetReq>, timing, mana_ability, zone }`
- `AbilityDef::Triggered { trigger, zone, effects, targets, second_targets, once_per_turn, condition, resolves_if_targets_illegal }`
- `AbilityDef::Static(StaticAbility { layer, filter, modifier })` — written
  `static_ability!(filter, modifier)`, which takes no layer: CR 613.1 makes it
  a function of the modifier and `Modifier::layer` is that function
- `AbilityDef::Replacement(ReplacementRule)` — trigger multipliers/suppressors,
  token/counter doubling, pre-game opening-hand actions (`OpeningHandOnBattlefield`,
  `OpeningHandRevealAtFirstUpkeep(&[Effect])`)
- `AbilityDef::PerExtraTargetCost(ManaCost)` (`AbilityDef::strive(cost)`) —
  Strive (`CR 207.2c` / `CR 601.2f`): this spell costs `cost` more to cast for
  each target beyond the first, supporting colored and hybrid mana symbols
- `AbilityDef::Loyalty { cost: i8, effects, targets }`
- `AbilityDef::CopyOnEnter { target, mods: &[CopyMod] }` — the `mods` are the
  card's "except …" clauses (CR 707.9). Types, supertypes, subtypes, keywords
  and entry counters are all sayable. A counter that depends on what the copy
  is ("…an additional +1/+1 counter on it if it's a creature") is
  `CopyMod::AddCounterIf(TypeSet::CREATURE, CounterKind::P1P1, 1)`, asked of
  what the permanent became (the copied values with the clause list's own
  type changes, CR 707.2, 707.9b) and never of the copier's printed types;
  a plain `AddCounter` would put it on every copy. "Except it has its
  **other** abilities" is sayable too (`CopyMod::KeepOtherAbilities`, CR
  707.9a), with one limit worth
  knowing before writing a card on it: the kept abilities are registered as
  the copy's own continuous effects, so a **static** survives and a triggered
  or activated one does not. A card that needs the second keeps a
  `Coverage::Partial`, and the test
  `combo_tests::every_copy_that_keeps_its_own_abilities_keeps_only_statics`
  will say so rather than letting it through. "Except it has '[quoted
  ability]'" is `CopyMod::Grant(&Modifier::GrantActivated { … })` or
  `CopyMod::Grant(&Modifier::GrantTriggered { … })`, and the quoted ability
  goes **inside** the clause, never beside it: every ability printed beside
  a copy ability is overwritten when the copy is made (CR 707.2), so a
  sibling written for the quotation is gone exactly when it is needed.
  Machine God's Effigy, Progenitor Mimic and Phantasmal Image all shipped
  that way. A card that also prints the ability as its own (the Effigy's
  `{T}: Add {U}`, for when it enters as itself) writes both. The grant is
  the copy's and is not copiable, so a second clone of it does not inherit
  it
- `AbilityDef::ModalSpell { modes: &[SpellMode] }` — overload & friends
- `AbilityDef::ModalTriggered { trigger, zone, modes, choose, once_per_turn, condition }` — "choose
  one" of a triggered ability, or as many modes as `choose` says (`TriggerModes`)
- `AbilityDef::Ward { mana }` — engine-level synthetic trigger (like
  prowess), supports generic mana ward from {0} through {10}. For a
  variable life payment, use `Trigger::Ward` with `PlayerMayPayLifeOr`,
  `PlayerRel::ControllerOfTarget`, and `CounterTargetSpellOrAbility`.
  The implicit subject is the offending stack object; it is not a chosen
  target. `Amount::SourcePower` is read at resolution, using last known
  power if the source left while the ability waited. See Phyrexian
  Fleshgorger, including its prototype form. Temporary ward uses
  `Modifier::GrantTriggered` with `Trigger::Ward` (Hall of Storm Giants).
  Each instance triggers separately, including on copies and retargeting;
  teammates are not opponents. **Undying** and **persist** are the same
  shape one step further along: they are not an `AbilityDef` at all but two
  bits on `keywords`, and `trigger.rs` reads them the way it reads prowess.
  A card prints one of them by setting the bit and writing no ability —
  `keywords = KeywordSet::UNDYING` is the whole of Young Wolf. Granted instances are
  counted independently at departure, using projected pre-death abilities and
  that incarnation's counters. A printed and a granted undying trigger twice;
  only the first successful return can move the original graveyard card
- `AbilityDef::Toxic { poison }` — toxic N (CR 702.164), a static ability
  with a number, so data like ward and not a bit. The engine reads it where
  combat damage is dealt (`Engine::deal_combat_damage`): each journalled
  combat `DamageDealt` to a player gives that player poison counters equal
  to the source's total toxic value, summed over every `Toxic` it has
  (CR 702.164b). Tyrranax Rex
- `KeywordSet::SPLIT_SECOND` — split second (CR 702.61) is a bit and no
  ability: while a spell whose projected keywords carry it is on the stack,
  `Engine::compute_legal` offers no spell, no suspend and no activation but
  mana abilities and turning a face-down permanent up (CR 702.61b, 116.2b),
  and `casting::may_begin_casting` refuses the casts a trigger makes (madness,
  miracle, cascade). Triggers still trigger. Krosan Grip
- `KeywordSet::BANDING` — banding (CR 702.22) is a bit; the engine asks the
  band as attackers are declared and who divides combat damage where a band
  is involved (`docs/engine-internals/combat.md` §"Bands, and who divides
  combat damage (CR 702.22)"). Benalish Hero; granted like any keyword, Helm of
  Chatzuk's `PumpTarget { keywords: KeywordSet::BANDING, .. }`. "Bands with
  other" (702.22b) names a quality a bit cannot carry: the reader refuses
  `K:Bands with Other`, and such a card stays unread
- `AbilityDef::Suspend { counters }`

#### Write them through the macros

The six shapes that make up most of the pool have a macro that supplies the
fields the rules already imply, so an ability states what the card says and
nothing more:

```rust
mana_ability!(&[Effect::mana(ManaColor::Green, 1)])   // {T}: Add {G}
mana_ability!(SAC_COST, ANY_COLOR_MANA)               // any other cost
activated!(Cost::TAP, EFFECTS)                        // {T}: …
activated!(COST, EFFECTS, target = Some(TargetSpec::Object(&Filter::CREATURE)))  // target creature
activated!(COST, EFFECTS, targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE))))
activated!(EQUIP, EFFECTS, timing = ActivationTiming::SorcerySpeed)
mana_ability!(COST, EFFECTS, limit = ActivationLimit::PerTurn(1))  // "only once each turn"
triggered!(Trigger::ETB, EFFECTS)                     // when this enters
triggered!(Trigger::DiesAfterDamageByThis(&Filter::CREATURE), EFFECTS)
triggered!(UPKEEP, EFFECTS, condition = Some(Condition::SourceMatches(&Filter::Tapped)))
spell!(EFFECTS)
spell!(EFFECTS, targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))))
loyalty!(-3, EFFECTS, targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))))
static_ability!(Filter::YOUR_CREATURE, Modifier::ModifyPT(1, 1))  // an anthem
chapter!(1, EFFECTS)                                  // one chapter of a saga
chapters!(&[1, 2], EFFECTS)                           // shared multi-chapter saga ability
equip!("{2}")                                         // Equip {2}
crew!(2)                                              // Crew 2
modal_triggered!(TRIGGER, &[mode!(SCRY), mode!(LIFE)])  // "choose one" ETB
mode!(DRAW_EFFECTS)                                   // one arm of a modal
```

`TargetReq::one` and `TargetReq::up_to_one` take a `TargetSpec`, never a
`&Filter` — a target is an object, a player, a spell or a card in a
graveyard, and the filter is only how an *object* target is picked.

For "you may destroy target artifact", use `TargetReq::one` and wrap the
destruction in `Effect::MayDo`. Name the target when the trigger goes
on the stack (CR 603.3d). Decide whether to destroy it on resolution
(CR 603.5). Only "up to one target" allows the player to name none.

Use `Filter::HasDealtDamageThisTurn` for "a creature that dealt damage
this turn" and `Filter::DealtDamageThisTurn` for "a creature that was
dealt damage this turn". Both refer to the current incarnation.

`DiesAfterDamageByThis` is a death trigger, not a delayed trigger installed by
each damage event. It reads actual positive damage dealt earlier in the same
turn, including noncombat damage, and applies its filter to the dying object's
last battlefield characteristics. Repeated damage to one object still gives
one trigger for its death. The source must have the ability immediately before
that death; it need not have had it when dealing damage. The history survives
cleanup's removal of marked damage, but not the transition to the next turn.

An activated ability takes its target two ways, and a card writes one of
them. `target = Some(spec)` is the printed singular, "target creature",
which is exactly one (CR 115.1c) and is how nearly every activated ability
in the pool prints it. `targets = Some(TargetReq::…)` is a printed count:
`up_to_one` for "up to one target", `up_to(spec, n)` for "up to n",
`exactly(spec, 2)` for Wintermoon Mesa's "two target lands". Writing both
fails to compile. An "up to" is offered on a board with nothing to name, and
answered with nothing it still resolves (CR 115.6). An effect that reads
the target then reaches nobody, and a counter does not fall back onto the
source the way an untargeted "put a counter on it" does.

The required arguments come first and positionally, because they are the
ones an ability cannot be written without; everything after them is
`field = value` in any order, and anything left out takes its rules default:

| field | default | why that is the rules answer |
| --- | --- | --- |
| `timing` | `InstantSpeed` | CR 117.1b — unless the card restricts it |
| `mana_ability` | `false` | CR 605.1 makes it the exception |
| `zone` | `Battlefield` | CR 113.6 |
| `target` / `targets` | `None` | an ability targets only when it says "target"; `target` is exactly one, `targets` is a printed count |
| `once_per_turn` | `false` | a trigger fires on every occurrence |
| `condition` | `None` | most triggers print no intervening `if` |
| `resolves_if_targets_illegal` | `false` | CR 608.2b: an ability whose every target has become illegal does not resolve. `true` only for a trigger that prints "This ability still resolves if its target becomes illegal" (Gilded Drake); it then resolves with no target |

`mana_ability = false` is the default; the mana-ability macro opts into the
exception. The shared `mana_rule::activated_mana_ability` check also guards
execution and validates that declaration: no targets, possible mana production,
no loyalty ability, and no card moved to or from a library by its own cost or
immediate effects (CR 605.1a, September 2026). A damage rider is allowed;
Chromatic Sphere and the five Eggs use the stack because they draw cards.
Quoted grants and delayed triggers are separate abilities. External replacements
do not change this classification. Scry or shuffling alone does not cross a
library zone boundary, but can still prohibit reversing an action under
CR 734.1; mana classification is not an undo-safety guarantee. Triggered mana
abilities retain their separate CR 605.1b criteria.

Three of them go one step further and drop a field the card never decided.

`static_ability!(filter, modifier)` has **no layer**, because CR 613.1 makes
the layer a function of the modifier: "all permanents are artifacts" is layer
4 whatever a card says. `Modifier::layer` is that function, and it is a
measurement rather than a preference — over the whole compiled pool, 108
`layer`/`modifier` pairings used 25 modifiers and put no modifier on two
different layers. Note that a `StaticAbility` owns its `Filter` **by value**,
where an `Effect::CreateContinuousEffect` borrows one.

`equip!("{2}")` takes **only the cost**, because CR 702.6 supplies the rest:
sorcery speed, "target creature you control", and attaching this permanent to
it. Every Equipment in the pool had written those eight lines by hand, with
that target named twice over a local `static` that was the same filter each
time.
Equip {0} is `equip!(Cost::FREE)` and not `equip!("{0}")` — a cost with no
mana cost is not the same data as a mana cost of zero generic.

`crew!(2)` takes **only the number**, for the same reason (CR 702.122a):
the cost is `CostPart::Crew(2)` alone, and the effect makes the source an
artifact creature until end of turn. The crew question is a
`Pending::ChooseCards` with `ChoicePrompt::CostCrew { power }`, `min: 0` for crew 0 (otherwise 1) and
`max` the offered count, currently capped at 255 by the choice wire type; `apply` refuses an answer whose total power is
short, and `can_afford` offers the ability only when the creatures with a
power above zero reach the number (Unlicensed Hearse).

**An Aura's "enchant …" clause is one `spell!` and has to be**, because the
engine reads the card's continuing legality out of it and out of nowhere
else:

```rust
spell!(
    &[Effect::AttachSelf { target: TargetSpec::Object(&ENCHANTABLE) }],
    targets = Some(TargetReq::one(TargetSpec::Object(&ENCHANTABLE)))
)
```

Enchant is a static ability of the Aura *spell* (CR 702.5b): it says what the
spell targets as it is cast (CR 303.4a), and the Aura arrives already
attached to that permanent. The same sentence is also a standing
restriction — CR 303.4c puts an Aura enchanting an **illegal** object into
its owner's graveyard, and "illegal" is that filter's word rather than
"gone" — so the attachment state-based action reads the filter back off this
effect's `TargetSpec::Object`. Write the clause any other way (an ETB trigger
that attaches, a `TargetSpec::AnyTarget`) and the engine finds no
restriction: the card still plays, and its Aura sits on a host it may not
legally enchant for as long as that host is on the battlefield. An Aura on a
*player* has no shape here at all yet, because `Effect::AttachSelf` reads the
resolution's first target as an object.

An Equipment states nothing of the kind: CR 301.5b attaches it to a creature,
so the same state-based action asks that of the rules rather than of the
card — and answers it differently, because a host that stops being a creature
leaves the Equipment unattached on the battlefield (CR 704.5n) where it
destroys the Aura.

A creature is never attached to anything (CR 704.5p, first sentence): an
Equipment an effect animates comes off its creature and stays on the
battlefield. Reconfigure's reminder text is what keeps its Equipment on:
"While attached, this isn't a creature" (CR 702.151b) is
`static_ability!(Filter::This, Modifier::RemoveType(TypeSet::CREATURE),
condition = Some(Condition::SourceMatches(&Filter::IsAttached)))`, written
beside the `equip!` that is reconfigure's attaching half. Without it the
card attaches and falls off again at the next state-based check.

`activated!` and `mana_ability!` reach `AbilityDef::ActivatedConditional`
through one optional field, `condition = Some(Condition::…)`. That
is the only difference between the twins, which is exactly what makes them
easy to confuse: six readers across the engine, the client and the pool lints
once matched `AbilityDef::Activated` alone and skipped every conditional
ability there was.

`Condition` is the shared vocabulary for "only while this is true" and is
not activation-specific — it was called `ActivationCondition` after its one
reader. `ControlCount(&filter, n)` is metalcraft and the verge lands,
`ControlDistinctNames(&filter, n)` counts names rather than permanents
(Field of the Dead's "seven or more lands with different names"),
`OpponentGraveyardCountAtLeast(n)` is Sheoldred's flip,
`AnyGraveyardCountAtLeast(n)` is Swimmer in Nightmares and checks each
remaining player's graveyard individually, including teammates,
`CountersOnSelf(kind, n)`, `CountersOnSelfExactly(kind, n)` and
`CountersOnSelfBetween(kind, lo, hi)` read the permanent the ability is
printed on. `SourceMatches(&filter)` checks the source of the ability.
For survival, `Filter::Tapped` reads the last tapped state if the source
has left the battlefield. Add `InZone` only when the rule actually
requires the source to be in that zone at resolution (CR 608.2h).
`DuringCombat` is "activate only during combat": the combat phase of any
turn (CR 506.1); the reader writes it for `ActivationPhases$
BeginCombat->EndCombat` and refuses the other phase spellings by name.
`CanSacrifice(&filter)` is whether you control a permanent the filter
matches with the source as its `This` (Lord of the Pit's "sacrifice a
creature other than this creature. If you can't, …", an `IfCondition`
around `SacrificeFilter`; `ControlCount` asks each permanent with itself as
`This`, so `Filter::Another` never matches there), and
`Any(&[..])` holds while **one** of the conditions it names does, and
`Not(&c)` while `c` does not — the printed "unless". One reader answers
all of them, `eval::condition_holds`.

`CitysBlessing` is "you have the city's blessing" (CR 702.131). A permanent
with ascend carries `KeywordSet::ASCEND`, and the engine gives its controller
the blessing whenever they control ten or more permanents
(`GameState::award_citys_blessings`, asked where enduring stories are).
Wayward Swordtooth's "can't attack or block unless you have the city's
blessing" is `static_ability!(Filter::This,
Modifier::AddKeyword(KeywordSet::CANT_ATTACK.union(KeywordSet::CANT_BLOCK)),
condition = Some(Condition::Not(&Condition::CitysBlessing)))`: `CANT_ATTACK`
is the mirror of `CANT_BLOCK`, read by `combat::can_attack`.

`All(&[..])` requires every named condition. It combines restrictions where
an ability has room for one condition, such as a turn and step restriction.
Inside an effect, nested `Effect::IfCondition`s can also express conjunction.

`GraveyardCardsAbove(&filter, n)` requires this source to be a card in its
owner's graveyard with at least `n` matching cards above it. Above means put
there later; cards below it, tokens and spell copies do not count. Nether
Shadow uses `&Filter::CREATURE` and three, as an intervening condition.

Both trigger builders default to `TriggerZone::Battlefield`. For an ability
that functions in the graveyard, write `zone = TriggerZone::Graveyard`.
The owner controls that trigger, regardless of the card's last battlefield
controller. Its source incarnation is retained: leaving and returning to the
graveyard cannot let the old trigger return the new object. Nether Shadow's
optional return is `Effect::MayDo` around `Effect::reanimate(TargetSpec::ThisObject)`;
it does not target and does not cast a spell.

`triggered!` and `modal_triggered!` take the same vocabulary as
`condition = Some(…)`, and there it is the printed **intervening `if`**
(CR 603.4): the `if` that stands between the trigger event and the effect.
Write it there and the rule that comes with it is free — the ability does
not trigger at all while the clause is false, and one that did trigger is
removed from the stack and does nothing if the clause has stopped being
true by the time it would resolve. The two `if`s are easy to confuse and
the difference is where the word sits on the card:

```text
At the beginning of your upkeep, if this land is tapped, put a counter on it.
                                 ^ intervening: condition = Some(…)
When this creature dies, if it had a +1/+1 counter on it, draw a card.
                         ^ intervening: condition = Some(…)
When this enters, choose one — if you control a Forest, …
                               ^ inside the effect: an Effect, not a condition
```

A reference script writes the first kind as `IsPresent$` / `PresentDefined$`
on the `T:` line, and the second as a condition inside the `SVar` chain.

**A station symbol is not an `if`.** `Condition::Station(n)` is `{N+}` on a
station card: "as long as this permanent has N or more charge counters on
it, it has [abilities]" (CR 722.2a), and every ability printed in that
striation carries it (CR 722.2) — on Inspirit, Flagship Vessel both "Flying"
and "Other artifacts you control have hexproof and indestructible" are 8+.
It counts what `CountersOnSelf(CounterKind::Charge, n)` counts and is asked
differently: on an activated ability it gates activation, on a
`static_ability!(filter, modifier, condition = Some(Condition::Station(n)))`
the effect exists only while it holds (the engine registers and removes it),
and on a triggered ability it decides whether the ability triggers and is
**not** asked again on resolution, because the ability on the stack no
longer depends on its source (CR 113.7a).

**Station itself is a cost, not a target.** "Station" is "Tap another
untapped creature you control: Put a number of charge counters on this
permanent equal to the tapped creature's power. Activate only as a sorcery"
(CR 702.184a), and it is spelled that way:
`activated!(cost!(TapOther(&Filter::ANOTHER_CREATURE_YOU_CONTROL)),
&[Effect::AddCounter { kind: CounterKind::Charge, amount:
Amount::TappedPower }], timing = ActivationTiming::SorcerySpeed)` (Evendo,
Waking Haven). The cost wizard asks which creature with
`ChoicePrompt::CostTap`, `pay_cost` writes it on the ability
(`PaidRecord::tapped`), and `Amount::TappedPower` reads its power as the
effect applies, or as it last existed on the battlefield when it has left by
then (CR 608.2h). A station written with a `targets` requirement is wrong
twice: shroud would stop it (CR 702.18a; hexproof would not, since the
creature is your own, CR 702.11b), and a creature killed in response would
fizzle the ability instead of counting. A third time as a `TapTarget` effect
under a free cost, which is how Inspirit and the Enterprise-D were written
until 2026-09-30: a tapped creature was a legal target, where CR 118.3 says a
tapped creature cannot pay. `lints::every_station_is_the_ability_its_keyword_spells`
holds every ability whose printed sentence is a station to the shape above.

**A level symbol** is the same shape with a range. `{LEVEL N1-N2}` is
`CountersOnSelfBetween(CounterKind::Level, n1, n2)` (CR 711.2a) and
`{LEVEL N3+}` is `CountersOnSelf(CounterKind::Level, n3)` (CR 711.2b); each
ability and the P/T box in the striation is its own
`static_ability!(Filter::This, …, condition = Some(…))`, the P/T box as
`Modifier::SetPT` ("base power and toughness"). Level up itself is the
activated ability CR 702.87a spells out. Hexdrinker is the model.

The vocabulary is the five sentences listed above and nothing else. A clause
it cannot say yet is a `Coverage::Partial` with the reason written out, never
a variant invented at the card.

`limit = ActivationLimit::PerTurn(n)` is "activate only once each turn" and
its cousins — the default is `Unlimited`, because CR 602.2 caps an
activation by nothing but its cost. It is a limit per **permanent** and per
turn, not per card and not per *your* turn: two Wall of Roots each get their
own, and a Wall used on your turn is available again on the opponent's.
`ActivationLimit::PerTurnAmount(amount)` uses the same per-ability,
per-incarnation tally, but reevaluates its maximum when an activation is
offered. Losing a counted permanent can close the ability immediately;
gaining one can permit another use without clearing earlier uses. Zero
permits none. A control change or phasing does not reset the tally.
`limit = ActivationLimit::Exhaust` is the separate once-per-ability restriction
(CR 702.177a). Paying consumes that instance even if resolution is countered.
A new turn, control change or phasing does not reset it; leaving the battlefield
and returning creates a new object and restores the ability.
`limit = ActivationLimit::OncePerPermanent` (or builder shorthand
`once_per_permanent = true` on `activated!` / `modal_activated!`) enforces a
general non-Exhaust once-per-incarnation activation limit (`CR 400.7`,
`CR 602.5b`), tracked per ability index via a bitmask cleared on any zone
change and preserved across turn boundaries, control changes, and phasing
(Power-up abilities and similar "Activate only once" abilities).

`limit = ActivationLimit::Boast` tags a boast ability and enforces both parts
of CR 702.142a: the exact source must have attacked this turn, and the ability
can normally be activated once that turn. `Modifier::BoastTwice` allows two
activations for matching creatures during its controller's turns. It does not
waive the attack requirement and multiple instances never allow a third boast.
Announcing and paying consumes a use even if the ability is later countered;
a change of controller never resets the tally (CR 602.5b).

`cost_reduction = Some(CostReduction::PerCount { amount, each })` is "This
ability costs {`each`} less to activate for each …" (Boseiju, Who Endures:
`amount` is an `Amount::CountOf` over the battlefield whose filter says
`ControlledByYou`). The default is `None`. The engine reads it once, as the
total cost is determined (CR 601.2f through CR 602.2b), for the offer and
the activation alike, and it takes generic mana only, never below {0}
(CR 118.7a). `FaceDef::cost_reduction` is the same enum for a spell, so
"this spell costs {1} less to cast for each …" is the same variant there.
`cost_reduction = Some(CostReduction::OwnManaCostIfEnteredThisTurn)` (or
builder shorthand `reduce_by_own_mana_cost_if_entered_this_turn = true` on
`activated!` / `modal_activated!`) reduces an activated ability's mana cost
by the source permanent's printed/copiable mana cost (`CR 118.7a`–`g`, colored
and generic with excess colored reduction spilling into generic) if the
permanent entered the battlefield this turn — combining with
`once_per_permanent = true` to express Power-up abilities.

A raw literal is still legal everywhere, and
`lints::every_layer_in_the_pool_is_the_one_its_modifier_derives` is what
stops one disagreeing with the macro beside it.

A shape without a macro (`Replacement`, `CopyOnEnter`, `Ward`, `Suspend`,
`ModalSpell`, `Echo`, `Prepared`) is written as the plain enum literal —
those have no fields the rules can supply for you.

### As-it-enters modifiers (`FaceDef::enter_modifiers`)

`Tapped`, `TappedUnless(filter)`,
`TappedUnlessCount { filter, at_least }` (the battle lands' "two or more
basic lands" — its own variant because a checkland asks about *a*
permanent and a card never restates a default; the entering permanent
never counts itself),
`TappedUnlessAtMost { filter, at_most }` (the same count bounded from
above — the fast lands' "two or fewer other lands", and the same predicate
the Forgotten Realms manlands print as its complement, "if you control two
or more other lands, this land enters tapped"),
`TappedUnlessOpponents { at_least }` and
`TappedUnlessSomeoneAtOrBelow { life }` (the two cycles whose condition
counts **players** — no filter reaches a seat, and which seats count is a
rule: a teammate is not an opponent and a player who has lost is out),
`TappedOrPayLife(n)`, `ChooseSubtype`
(Roaming Throne, Reflections of Littjara, Cavern of Souls — answer stored
on `obj.chosen_subtype`; creatures also gain the subtype in their base),
`ChooseCardType` (Serra's Emissary — one of the fifteen card types of CR
205.2a, answered through `Pending::ChooseCardType` and stored on
`obj.chosen_card_type`; read back by `Filter::OfSourceChosenCardType`),
`ChooseBasicLandType` (Phantasmal Terrain — the same question and the same
place for the answer, offering the five basic land types of CR 205.3i and
nothing else; read back by `Modifier::SetLandTypeToChosen`; the reader
writes it for `DB$ ChooseType | Type$ Basic Land` behind
`K:ETBReplacement:Other`),
`ChooseColor` and `ChooseColorExcept(c)` (Uncharted Haven, the Thriving
cycle, the Gates — answer stored on `obj.chosen_color` and read back by
`ManaSource::Chosen`), `ChooseCardName` (Pithing Needle — any face of any
card of the pool, CR 201.4; answer stored on `obj.chosen_name` as the card
and face it names, and read back by `Modifier::ChosenNameCantActivate`),
`ChooseCardNameExcept(types)` (Meddling Mage — the same entry question and
remembered answer, restricted to printed faces with none of the excluded
types; `TypeSet::LAND` expresses "nonland card name"),
`Prepared` (Emeritus of Woe),
`TappedUnlessReveal(filter)`,
`WithCounters { kind, amount }`,
`WithCountersIf { kind, count, condition }`,
`IfKicked { index, counters, modifiers }`, and
`Amplify(n)`.

`Amplify(n)` is the Amplify keyword static ability (CR 702.38a, CR 702.38b,
CR 614.1c, CR 614.12, CR 614.12a): before the permanent reaches the battlefield
(so 0/0 creatures like Ghastly Remains survive before state-based actions), its
controller may reveal any number of cards from their hand that share a creature
type with its prospective battlefield characteristics (including Changeling,
CR 702.73a, and excluding the entering card itself and any other cards entering
simultaneously per CR 702.38a). Each revealed card is recorded in the journal
(`GameEvent::Revealed`) and adds `n` +1/+1 counters through the pre-entry
counter replacement pipeline (so doublers apply per CR 614.16). Repeat
`EnterModifier::Amplify(n)` for multiple instances of amplify so each prompts
separately (CR 702.38b).

`IfKicked { index, counters, modifiers }` is the Volver-cycle replacement
effect (CR 614.1c, CR 611.2e, CR 702.33e, CR 702.33f): when entering from the
stack having been kicked (`index: None`) or kicked with
`additional_costs[i]` (`index: Some(i)`), it places `counters` +1/+1 counters
through the counter replacement pipeline (so doublers apply per CR 614.16) and
registers indefinite Layer 6 continuous effects for `modifiers` targeting that
exact permanent incarnation (not copiable per CR 707.2, and dropped on any zone
change per CR 400.7).

`Condition::KickedWith(index)` checks whether the source spell, or the
permanent it became on resolving from the stack (CR 400.7d, CR 702.33f), was
kicked with `additional_costs[index]`. Used in both intervening-`if` clauses
(CR 603.4, the Battlemage cycle) and resolving `Effect::IfCondition` branches
(Illuminate).

`TappedUnlessReveal(filter)` is the reveal lands — "as this land enters, you
may reveal a Faerie card from your **hand**; if you don't, it enters
tapped" — and it is the only modifier here whose filter is read against a
**hidden** zone. Every `TappedUnless…` sibling walks the battlefield, which
is why not one of them could say this sentence and why eighteen lands sat at
`Coverage::Partial` entering untapped unconditionally, which is the half of
the card that is pure upside. Write the filter as the printed words alone —
`Filter::HasSubtype(subtypes::creature::FAERIE)`, with no `Filter::CREATURE`
and no `ControlledByYou`: "a Faerie card" is the subtype (Magic prints tribal
instants that carry a creature type), and the menu is built from the
controller's own hand already. It is a *choice of card* rather than a
yes-or-no because CR 701.20a shows the card to the table; naming nothing
declines it, and a hand with no matching card is not asked at all.

What it cannot say is a **disjunction**. Temple of the Dragon Queen and
Fortified Beachhead print "tapped unless you revealed a Soldier this way *or*
you control a Soldier", and a face carries a *list* of modifiers: every arm
of the entry scan only ever inserts `TAPPED`, so two side by side are an
`and`. Both stay `Coverage::Partial` with the control half written, which is
the stricter of the two readings one modifier can give.

**A modifier that asks a question is applied last**, whatever order the card
prints it in, and that is a property of the engine rather than of the card:
publishing a `Pending` returns from the entry scan, and the arrival is
already off the list it was read from, so anything the loop had not reached
would never be applied at all. Uncharted Haven is `ChooseColor` then
`Tapped` and was entering untapped. `ChooseSubtype` and `TappedOrPayLife`
had the same hole from the day they were written and nobody could see it,
because no card in the pool prints another modifier behind one of them. A
card with *two* questions would lose the second; none prints that either,
and `lints::no_face_asks_two_questions_as_it_enters` is what keeps that a
fact rather than a hope — the day one does, the lint fails with the card's
name and the answer is a second pass rather than a second field.

`WithCounters` takes an **`Amount`**, so "this enters with X +1/+1 counters
on it" is expressible and Walking Ballista is an ordinary card. CR 107.3m is
what makes that a rule rather than a convenience: a replacement effect on a
permanent that refers to X uses the value of X chosen for *the spell that
became that object as it resolved*, and the value of X for the permanent
itself is 0. So the engine reads the announced X off the entering object —
the same card reanimated, blinked or put onto the battlefield by an effect
arrives with nothing (CR 107.3g).

That second half is **one normalisation at the arrival** rather than a
question each reader asks. `apply_enter_modifiers` walks every permanent
that entered and knows which zone it came from, so an entry from anywhere
but the stack puts `x_value` back to 0 there, and every reader of CR 107.3m
downstream is a plain read. It is written that way because there are two
readers and only one of them could have asked: `WithCounters` is a
replacement effect and has the arrival in its hands, while an
enters-the-battlefield **triggered** ability is stacked a step later by
`collect_triggers` with nothing left to ask. The Meathook Massacre is the
card that proves it — `{X}{B}{B}`, "when this enters, each creature gets
-X/-X" — and it read X as 0 for as long as the guard sat on the reader
instead of on the field, which is a `Coverage::Implemented` sweeper that
swept nothing. Only an object's **own** enter trigger takes the number
(`Trigger::ETB`), because the rule says *its* enter trigger: a landfall
`EntersBattlefield(&Filter::YOUR_LAND)` is about some other permanent and
announces nothing.

The counters go through `replacement::put_counters` like every other
replacement effect, so a counter doubler has its say (CR 614.16): a Vivid
land under a Doubling Season enters with four charge counters.

`DiscardAnyThenDraw` gathers optional discards before moving any of them and draws
that many cards. Follow it with `Draw { amount: 1, .. }` for Brass's additional
card. Hands larger than the wire selection limit use multiple choice pages;
previous answers remain part of the deterministic resolution state.

`DiscoverAmount { mana_value: Amount::EventManaValue }` uses the triggering
spell's captured mana value, including announced X. That value belongs to the
trigger and survives countering the spell or copying the ability. Bore counters
have their own `CounterKind::Bore` rather than a custom numbered alias.

`GraveyardToBattlefieldLinked` and a printed `LinkedCreatureLeaves` observer
form one acquired rules family. The return records an exact battlefield
incarnation only after entry succeeds. The observer is a normal counterable
trigger, respects ability loss and controller changes, and cannot follow a
blinked source or creature. Departing observers read their actual predeparture
face and projected abilities. This family is not a generic delayed trigger.

### Triggers

`StepKind::FirstMain` means the first main phase actually begun during the turn;
`StepKind::SecondMain` means the second main phase actually begun during the turn
(`CR 505.1a`, `Phase.PhaseCount$ 2`, including under extra combat/main phases — a
third main phase triggers neither). `StepKind::PostcombatMain` covers each
main phase after the first (Forge `Phase$ Main2`). All three work with
`Trigger::StepBegin`, `Condition::DuringStep`, and `Condition::BeforeStep`.
`Condition::SacrificedSubtypeThisTurn` counts actual sacrifice events with the
subtype and controller captured at departure, even if the graveyard destination
was replaced. `Condition::DescendedThisTurn` instead records a permanent **card**
actually entering its owner's graveyard. Both histories reset at turn start;
neither inspects the current graveyard to reconstruct past events.


`EntersBattlefield(filter)`, `LeavesBattlefield(filter)`, `LeavesGraveyard(filter)`,
`PutIntoGraveyard { origin, filter }`, `Dies(filter)`,
`SpellCast(filter)`, `Draws(rel)`, `DrawsExceptFirst(rel)`,
`FirstNoncreatureSpellCast(rel)`, `Attacks(filter)`, `BecomesTarget`,
`EntersBattlefieldEvoked`, `StepBegin { step, whose }`,
`CountersReach { kind, n }`, `PlaysLand(rel)`, `TappedForMana { by, filter }`,
`State(&condition)` (a state trigger, CR 603.8; see the Alpha pieces).

`LeavesGraveyard(filter)` is "Whenever a [filter] card leaves your graveyard"
(*Murktide Regent*), once per card, wherever it goes; "your" is
`Filter::OwnedByYou` in the filter (CR 400.3). Collected from the battlefield,
so a spell whose delve exiles the cards does not see them. The codegen reader
lowers `T:Mode$ ChangesZone | Origin$ Graveyard | Destination$ Any` on a card
valid-string (`Card.Self` leaving the graveyard is refused).

`PutIntoGraveyard { origin, filter }` is "whenever a [filter] card is put into
a graveyard from anywhere" (`origin: None`) or from one zone
(`Some(ZoneRef::Library)`), once per card; whose graveyard is ownership, said
in the filter (CR 400.3). It is never a leaves-the-battlefield ability, even
for a card that comes from there (CR 603.6c): the card is read as it is in the
graveyard, and the sources asked are those that exist right after the event
(CR 603.10), so a permanent destroyed together with the card does not see it,
and a card with `zone = TriggerZone::Graveyard` sees the cards put there
together with it. "When this is put into a graveyard from anywhere" is
`filter: &Filter::This` with that zone (CR 113.6k). A token is no card and is
seen by its own `Filter::This` alone (CR 111.7). The reader lowers `Mode$
ChangesZone | Origin$ Any` or `Library` `| Destination$ Graveyard` and refuses
a valid-string from anywhere without `!token`, which would mean permanents,
and `TriggeredCardController`, which names somebody else than the owner for a
permanent another player controlled.

Delve and "exiled with it" (CR 607.2q): the cards delve exiles to pay a spell's
cost are marked `Rider::ExiledWith` the spell on the stack and carried by
`Rider::DelvedCard` onto the resolving permanent's incarnation (excluding any
card that left exile in response), so `Amount::CountOf { filter, zone:
ZoneSel::LinkedExile }` in an `EnterModifier::WithCounters` counts them on
entry (*Murktide Regent*) while any later cast of the same card counts none
(CR 400.7).

`TappedForMana { by, filter }` is "whenever [a player] taps [a permanent]
for mana": a player `by` names activated a mana ability of a permanent
matching `filter` with {T} in the cost (CR 106.12), and it resolved and made
mana (CR 106.12a) — once per activation, however many colours. `by` is
`PlayerRel::You` for "whenever you tap" (Badgermole Cub), `EachPlayer` for
"whenever a player taps a land" (Manabarbs) and for "whenever a Mountain is
tapped for mana" (Gauntlet of Might), which names nobody, and `EachOpponent`
for "an opponent". The tapped permanent is the event's object, so
`PlayerRel::ControllerOfEvent` is "that player" and "its controller": only a
permanent's controller can activate its abilities (CR 602.2). Written with
no target and effects that add mana (`AddMana`, or `AddManaFor` for another
player's pool), the ability is itself a mana ability (CR 605.1b,
`AbilityDef::is_triggered_mana_ability`) and resolves as it triggers, off
the stack (CR 605.4a): write it as a plain `triggered!`, with no flag. One
that targets (Forbidden Orchard's) or makes no mana (Manabarbs') is an
ordinary trigger.

`TappedForManaOf { by, filter, mana }` asks for one type of mana besides
("whenever you tap a permanent for {C}", Forsaken Monument: `mana:
TappedMana::Of(ManaColor::Colorless)`; "taps a land for mana of the chosen
color", Gauntlet of Power: `TappedMana::Chosen`, the color chosen for the
source, and nothing while none is chosen). It fires once for an activation
that made some of that type, however much and whatever else it made. In all
else it is `TappedForMana`, the mana ability included.

`PlaysLand(rel)` is "whenever [a player] plays a land" (Fastbond): the
special action (CR 116.2a, 305.1), out of the hand or from wherever a
permission allows (Crucible of Worlds), and never a land an effect puts
onto the battlefield, which a landfall `EntersBattlefield` would also see.
Fastbond's "if it wasn't the first land you played this turn" is the
intervening `condition = Some(Condition::LandsPlayedThisTurnAtLeast(2))`:
the land the trigger is about is already counted when it is collected.

`PlaysLandFrom { who, from }` is the same for a land that was somewhere
particular: `LandOrigin::Exile` for "whenever you play a land from exile"
(with a `SpellCast` trigger of `Filter::CastFromZone(ZoneRef::Exile)` it is
"play a card from exile", Prosper), and `NoHand` together with `AnotherHand`
for "from anywhere other than your hand".

`CountersReach { kind, n }` fires when the source's count of `kind` goes
from below `n` to `n` or more, the window CR 715.2b writes out for a
chapter. A Class uses `Effect::SetClassLevel(n)` with sorcery timing and
`Condition::ClassLevelExactly(n - 1)` for each level bar (CR 717.2a).
`Condition::ClassLevelAtLeast(n)` enables the abilities in that section.
Druid Class's level-three payoff uses `Trigger::ClassLevelGained(3)`. The
player chooses its target after the designation changes, so removing the
target in response leaves Druid Class at level three.

`Trigger::ETB` is `EntersBattlefield(&Filter::This)`, which 99 of the pool's
110 enter-triggers are. It is a constant and not a macro because there is
nothing to parameterise: a trigger pointed at anything other than the source
keeps the variant and its filter.

### Target specs (`TargetSpec`)

`Object(filter)`, `Spell(filter)`, `StackOrBattlefield(filter)`,
`CardInGraveyard(filter, rel)`, `ThisObject`, `EventObject` (implicit —
the object the trigger was about), `AbilityOnStack(filter)`,
`SpellOrAbility(filter)` (Ertai), `Player(rel)`, `AnyPlayer`, `AnyOpponent`,
`AnyTarget`.

"Target cards from a single graveyard" (Unlicensed Hearse) is
`CardInGraveyard(filter, PlayerRel::Chosen)` on an activated ability. When
more than one graveyard holds a match, the activation first asks
`Pending::ChoosePlayer` over those graveyards, and the targets offered are
the named graveyard's cards. With one, nothing is asked. The offer and
CR 608.2b's re-check read every graveyard.

`AnyTarget` is "any target" (CR 115.4) — a creature, a planeswalker, a battle
**or a player**, chosen from one set that spans objects and players. It is its
own variant rather than a `Filter`, because no filter can match a player: a
player has no characteristics to filter on. Every burn spell printed says
this, so it is not a corner: `Pending::ChooseTargets` carries a
`player_options` beside `options`, `min`/`max` count across both, and the
answer is `PlayerAction::ChooseTargets { objects, players }`. The players
picked ride on the spell as a `SeatSet` — a bitmask, because CR 601.2c makes
targets distinct and a game object is copied once per AI ply.

`ThisObject` names the **source** and is not a target: nothing is chosen, no
`Pending::ChooseTargets` opens, and hexproof, shroud and protection have
nothing to answer (CR 115.6). That is what a card printing "return **Oboro**
to its owner's hand" says, as against "return **target** land". It is the one
spec the resolver reads off the effect rather than off the answer, and only
where an arm has been written to — today `Effect::ReturnToHand` and
`Effect::Destroy`, both through `resolve::zones::spec_object`. Any other
effect given a `ThisObject` compiles, claims `Coverage::Implemented`,
resolves, and does **nothing**: three cards sat that way until #147, and
neither `xtask validate` nor the pool lints could see it, because all three
say exactly the right thing. `engine::this_object_tests::every_this_object_in_the_pool_is_one_the_resolver_reads`
is the guard, so a card that reaches for a new one fails the build rather
than a player; the fix is to read the spec in that arm, not to work around
it in the card.

`EventObject` is the **second** implicit spec and has two homes, which is
what makes it easy to get wrong. As a trigger's own *target requirement*
(`targets = Some(TargetReq::one(TargetSpec::EventObject))`) it is filled from
the triggering object when the trigger is stacked, and five cards in the pool
are written that way — Storm of Saruman, Reflections of Littjara, both halves
of Jin-Gitaxias. On an **effect's** field it is the same story as
`ThisObject`: `spec_object` reads it and nothing else does. Journey to
Eternity's "when enchanted creature dies, return **it** to the battlefield"
names no target (CR 115.1), so its `GraveyardToBattlefield` read an empty
answer, left the creature in the graveyard, and returned only its own back
face transformed — `Coverage::Implemented` and half a card. Note which way
the fix went: the effect learned to read the spec, and the card was **not**
given a target requirement, because that would have turned a sentence that
does not target into one that does.

Written as a target requirement it is still no target in the rules: the
engine never re-checks it (`instance_legality`), so no hexproof or
protection stops it. The view lists the bound object in the stack object's
`targets`, as it lists a rule's own trigger's (prowess, undying); the game
log writes no `Aimed` line for it (`baylee_gamehost::log::aim_of`) and the
language-model seat tells it as "about #N (not a target)"
(`narrator::board::names_without_targeting`), since "targets" made models
report exalted, undying and Spirit Shackle as targeting (3 Nov 2026).

The catch-all in `spec_object` is gone with it. It was `_ =>
res.targets.first()`, and a spec that *names* something rather than asking
for it reads there as "nobody chose anything" — which is how the second one
hid behind the fix for the first. Every variant is listed, so a third gets a
compile error instead of a card that quietly does nothing, and
`every_event_object_in_the_pool_is_one_the_engine_reads` counts both homes.

Where an effect exists that acts on the source by name, prefer it:
`SacrificeSelf`, `ExileSource`, `PutSourceOnTopOfLibrary`, `UntapSelf`. And
do **not** reach for `targets = Some(TargetReq::one(TargetSpec::ThisObject))`
to make a `ThisObject` effect work — it does work, and it turns a sentence
that does not target into one that does.

`AnyPlayer` and `AnyOpponent` are targeting *requirements*, not effect
targets: the choice resolves into the spell or ability's `chosen_player`, and
the effect reads it back as `Player(PlayerRel::Chosen)`. Handing the
requirement to the effect instead is silently a card that does nothing —
`DealDamage` would look for an object target and find none. `AnyOpponent` is
the same choice over a smaller set (CR 115.1): in a game of four, "target
opponent" is three seats, and `Player(PlayerRel::Opponent)` — which is every
opponent and no choice at all — is a different card.

### Filters (composable data)

`Any`, `This`, `Another`, `And(&[..])`, `Or(&[..])`, `Not(&..)`,
`HasType`, `LacksType`, `HasSupertype`, `HasSubtype`, `HasColor`,
`IsColorless`, `Monocolored`, `IsToken`, `ControlledByYou`,
`ControlledByOpponent`, `OwnedByYou`, `Tapped`, `Untapped`, `Attacking`,
`HasKeyword`, `CmcAtMost`, `CmcAtLeast`, `ManaCostIs`, `MatchesChosenTypeOfSource`
(Roaming Throne & co.), `Named(&str)`, `EnteredThisTurn`,
`InZone(ZoneRef)` (incl. `NotBattlefield` for cross-zone effects).

`ManaCostIs(&mana!("{1}"))` reads the mana **cost**, not the mana value: a
card that says "mana cost {0} or {1}" (Urza's Saga) finds neither
Walking Ballista (`{X}{X}`) nor a card with no mana cost, though both have
mana value 0 (CR 202.1, 202.3a). `{0}` is a cost; no cost is
`ManaCost::ZERO`.

`EnteredThisTurn` is the one filter that asks about **history** rather than
a characteristic — "target creature that entered this turn" (Drannith
Ruins), "each creature that entered this turn" (Novijen), "activate only if
this land entered this turn" (Mirrex). Every other filter reads the object
in front of it. This one reads `per_turn.entered_battlefield`, the turn's
list of arrivals, which `move_object` and a token's arrival write and every
turn start clears. Two consequences. It costs a search of that list rather
than a field compare, so it belongs in the narrow half of an `And` and not
the wide one. And a `PlayerView` carries no such list, so
`baylee_ai::filter` answers `None` for it and the client's
targeting reader refuses it: a seat cannot pre-compute the legal targets of
an ability that asks this, and takes the engine's enumeration instead.

`Named` is the one filter that carries a **name** rather than a handle, and
it carries a `&'static str` on purpose: CR 201.2 compares what an object is
*called*, so a clone, a face-down permanent turned face up and a card a
text-changing effect has renamed all answer by the name they carry now — a
`CardIndex` would answer by the card they were printed as.
`docs/cards/card-identity.md` is normative on which handle may be stored
where, and a name is the one that may not be.

**Write them with `f!`, adjectives then noun.**

```rust
f!(CREATURE)                              // Filter::CREATURE itself
f!(owned CREATURE)                        // a creature you own
f!(another nontoken CREATURE)
f!(owned Filter::HasSubtype(ally::ALLY))  // an Ally you own
```

The adjective list is closed — `your`, `not_yours`, `opponents`, `owned`,
`another`, `token`, `nontoken`, `tapped`, `untapped`, `attacking`,
`colorless` — and each one is a single nullary `Filter` variant, except
`not_yours`, which is `Not(&ControlledByYou)`. It is the one negation with an
adjective of its own because "you don't control" is not "an opponent
controls": at a table with sides (`dev-table --teams`) a teammate's creature
is one you don't control and no opponent's, so spelling it `opponents` would
be a different card that reads the same in a duel. Anything that takes an
argument stays a variant (`Filter::HasColor(…)`, `Filter::CmcAtMost(1)`),
because `f!` is a shorter spelling of the filters we already have and not a
second filter language: it can say nothing `Filter` cannot.

It is a macro rather than a `const fn` because combining filters means
building a `&'static [Filter]` from parameters, and a slice built from a
parameter inside a `const fn` cannot be promoted to `'static` (E0716). A
macro expands in the caller's `static`, where the slice promotes like any
other literal.

**Compose them inline.** In `static` context a slice promotes to `'static`
automatically, so `f!(owned CREATURE)` needs no named `static` at all. Give a
filter a name only when the same card refers to it **twice** — that is the
whole rule, and 123 of the pool's 159 local filter statics are named for a
filter their card mentions once.

**Reach for the named ones first.** `Filter` carries constants for the
predicates the pool kept reinventing — `CREATURE`, `ARTIFACT`,
`ENCHANTMENT`, `LAND`, `PLANESWALKER`, `INSTANT`, `SORCERY`, `NONLAND`, `NONCREATURE`,
`BASIC_LAND`, `INSTANT_OR_SORCERY`, `ARTIFACT_OR_ENCHANTMENT`,
`ARTIFACT_OR_CREATURE`, `ARTIFACT_CREATURE_OR_ENCHANTMENT`,
`CREATURE_OR_PLANESWALKER`, `NONBASIC_LAND`, `NONTOKEN_CREATURE`,
`ANOTHER_CREATURE`, `LEGENDARY_CREATURE`, `ATTACKING_CREATURE`,
`YOUR_CREATURE`, `OPPONENT_CREATURE`, `YOUR_LAND`, `YOUR_BASIC_LAND`,
`YOUR_ARTIFACT`, `YOUR_COMMANDER`, `COMMANDER_YOU_CONTROL`,
`ANOTHER_CREATURE_YOU_CONTROL`,
`YOUR_CREATURE_WITH_POWER_4_OR_GREATER`, `SOULBOND_PAIR`, `YOUR_RING_BEARER`, `YOUR_MODIFIED_CREATURE`. "A creature" had been
written out as `HasType(TypeSet::CREATURE)` in a differently-named `static`
in twenty-six card files, which is twenty-six chances to type `LacksType` by
accident and no way to grep for the one that did.

That list is checked rather than kept:
`the_authoring_contract_names_every_filter_constant` in `baylee-cards-dsl`
reads this file and fails on a constant it does not name. A hand-kept list of
what exists goes stale the first time something is added, and this one had —
it was six names short of `filter.rs` for exactly as long as nothing compared
the two.

**First** is meant literally, and the composite constants are where it
bites: `f!(your CREATURE)` expands to exactly the bytes
`Filter::YOUR_CREATURE` holds, so the two are one filter with two spellings
and the constant is the one to write.
`the_filter_macro_spells_the_constants_it_replaces` is what keeps the pair
from drifting. `f!` is for the combination no constant carries — which is
most of them, since a constant earns its place by being wanted twice.

A filter that is about *this pool* rather than about Magic goes in
`crates/cards/src/filters.rs` (`YOUR_ALLIES`, `ANOTHER_ALLY`), beside
`crate::tokens`, which draws the same line. It earns a place there by being
written twice; one card's own compound filter stays in that card's file,
where the oracle sentence it encodes is a line above it.

### Effects (ops)

`Effect::ChooseColors { subject, max, duration }` lets the controller choose
one to `max` colors during resolution, then replaces the exact subject's
colors for the duration. `ColorSubject::Source` names the resolving ability's
source incarnation independently of its targets (Shyft); `Target` names the
first target, and `Attached` names the source's host. A source that has left
and returned is a different subject and is not recolored.

**The common ones have a verb**, and the verb is the word the card prints:
`Effect::draw(1)`, `scry(2)`, `gain_life(3)`, `destroy(t)`,
`destroy_no_regen(t)`, `regenerate(t)`, `exile(t)`,
`blink_to_owner(t)`, `blink_to_you(t)`, `bounce(t)`, and
`continuous(filter, modifier, duration)`
with the layer derived. `Effect::mana` is the precedent — 219 uses in the
pool against zero raw `AddMana` literals.

Two rules keep that from growing into a phrasebook. **One verb per variant,
and only where the variant has one answer to give**: `SearchLibrary { filter,
finds, optional }` has two real choices in it, so it stays a literal rather
than becoming a `search` / `may_search` / `search_to_hand` family. And **the
name is the word this pool already says**, which is usually the printed one;
blink and `bounce` are the two that are not. Neither is a coinage: the
engine named `Blink` because "exile it, then return it" has no printed verb,
and `bounce` was in this repository before there was a verb to hang it on —
Cyclonic Rift's comment calls both of its modes a bounce and Aether
Channeler's effect list is `BOUNCE_EFFECTS`. Both are paid for the same way:
neither word appears in any `//! Oracle:` header, so a grep from the printed
sentence to the code stops at these two and nowhere else.

`ReturnAllToHand` is the counter-example that keeps the first rule honest —
Cyclonic Rift's overloaded half, one use, a filter *and* an `opponents_only`
flag — so it stays a literal.

A fixed count is the argument (83 of the pool's 84 draws are fixed);
`{X}` and anything else writes the literal, the way `Effect::mana_dynamic`
sits beside `Effect::mana`.

**Destruction is two verbs and picking the wrong one is silent.**
`Effect::destroy(t)` is a destruction a regeneration shield replaces;
`Effect::destroy_no_regen(t)` is the one that prints "it can't be
regenerated" (CR 701.19c), and `destroy_all` / `destroy_all_no_regen` are the
same pair for a sweep. Write whichever sentence the card prints and nothing
else — the two were the same function for as long as this engine had no
regeneration, so a card written before 23.09.2026 proves nothing about which
one it meant. `Effect::regenerate(t)` is the shield itself: it puts one on
the target, and the *next* destruction this turn is replaced by tapping it,
clearing its marked damage and removing it from combat. A shield does not
survive the cleanup step, and it replaces **destruction** and nothing else: a
creature at zero toughness is put into a graveyard without being destroyed
(CR 704.5f) and dies through a shield, and so does one that is exiled or
sacrificed, because neither of those is a destruction either.

**Reanimation is two verbs for the same reason.** `Effect::reanimate(t)`
returns a card from a graveyard to the battlefield under **your** control
with nothing on it, which is what fifteen cards in this pool print — Sun
Titan, Reanimate, Recurring Nightmare. `Effect::return_to_owner_with(t, kind,
n)` is the other sentence: under its **owner's** control and with a counter
on it, which is what undying (CR 702.93a), persist (CR 702.79a) and Luminous
Broodmoth say. Neither is a flag on the other because the two differ in both
halves at once, and a card printing one of them prints all of it. The counter
goes on through the same door `EnterModifier::WithCounters` uses, so a
doubler has its say (CR 614.16).

`GraveyardToBattlefieldModified { target, owner_control, tapped, counters,
modifiers }` is the general return whose listed modifications apply as the
card enters (CR 611.2e). Each modifier applies indefinitely to exactly the new
object version, not to an older or later incarnation. `tapped` is set before
entry processing, and counters use the ordinary entry-counter door. A blocked
or otherwise unsuccessful return removes the registered modifiers and restores
the original graveyard object's tap status, kind and controller. `Assimilate`
composes this same operation rather than maintaining a second return path.

`Effect::Assimilate { target }` is the complete keyword action: return the
creature card under your control with a +1/+1 counter, as a Borg artifact
creature without other creature types. The type effects apply simultaneously
with entry (CR 611.2e), retain noncreature subtypes, outlive the source, and
stop following the permanent after a later zone change. Ordinary reanimation
also retains the exact death card; a card exiled and returned to the graveyard
in response is a different object. A later `AttachSelf(EventObject)` can follow
the successful return performed by that same resolution, as Nim Deathmantle
requires.

**Blink is two verbs for the same reason, and the difference is who ends
up controlling the card.** `Effect::blink_to_owner(t)` is "exile …, then
return it to the battlefield under its **owner's** control" (Ephemerate,
Soulherder, Emiel the Blessed); `Effect::blink_to_you(t)` is "… under **your**
control" (Restoration Angel, Aminatou's −1, Sword of Hearth and Home). Both
are `Effect::Blink { target, owner_control }`, the field and the question
`GraveyardToBattlefield` already had. Write the one the card prints, even
where a filter such as "you own" makes the two agree: there is no bare
`blink`, because an unmarked default is how Restoration Angel came to hand a
stolen creature back to its owner. What returns is a new object (CR 400.7),
so no control effect over the old one reaches it, and it enters under the
player the sentence names (CR 110.2a). CR 610.3c ("returns under its owner's
control unless otherwise specified") is about a card that comes back after
an "until" event — Palace Jailer's "until an opponent becomes the monarch",
Werefox Bodyguard's "until this creature leaves the battlefield" — and does
not decide an immediate blink. Only control is chosen: the owner never changes
(CR 108.3), so a creature kept this way still dies into its owner's
graveyard and leaves the game with its owner (CR 800.4a).

**A permanent that exiles itself and comes back answers the same
question.** `Effect::ExileSelfReturnAsFace { face, owner_control }` takes
`owner_control: true` exactly where its sentence says "under its **owner's**
control" (Sheoldred's `{4}{B}`, the Ojers' dies triggers). "… under **your**
control" (Fable of the Mirror-Breaker III, Welcome to … III, Journey to
Eternity) is `false`, and so is a sentence that names nobody (The True
Scriptures III: the card enters under the player the effect instructs,
CR 110.2a, the chapter ability's controller, CR 603.3a). A sentence that
only says "transform this" is not this effect but `Effect::TransformSource`:
the same permanent turns over (CR 701.27a) and every effect on it goes on
applying (CR 712.15), where an exile and a return is a new object that
enters and sheds them. Eight cards were written that way until 2026-09-30.
`lints::every_self_return_comes_back_under_the_control_its_sentence_prints`
holds every use in the pool to its printed sentence, and refuses one whose
sentence prints no return.

**A linked exile is two verbs as well, and the difference is when it ends.**
`Effect::exile_linked(t)` exiles with a link and no end of its own: the card
stays until another ability of the same object brings it back (Safe Haven and
Endless Sands, `ReturnLinkedToBattlefield`) or for good (Skyclave Apparition).
`Effect::exile_until(t, ExileUntil::…)` is an "until" sentence (CR 610.3):
`SourceLeavesBattlefield` for Werefox Bodyguard's "until this creature leaves
the battlefield", `OpponentBecomesMonarch` for Palace Jailer's "until an
opponent becomes the monarch" (an opponent of the player who controlled the
exiling ability, whoever controls the Jailer by then). Both are
`Effect::ExileLinked { target, until }`. The return is not a triggered
ability: it happens the moment the event does, uses no stack, and puts the
card back under its owner's control (CR 610.3c). If the event has already
happened when the exile would, nothing is exiled (CR 610.3a, 610.3b): a
Bodyguard sacrificed in response to its own trigger holds nothing. Write
`exile_until` wherever the card prints "until"; an `exile_linked` that stands
for one is a card that never gives its prisoner back. Every way back, a
host's effect, a new monarch or a host leaving, goes through
`GameState::return_linked`. The link ends as well when the card leaves exile
any other way (cast, returned to a hand): exiled again later, it is a new
object and not "exiled with" the old host (CR 400.7). So does everything
else the card was in exile, on an adventure, suspended, castable from exile
(`Rider::ends_as_it_leaves_exile`).

A card that says nothing about a graveyard cannot use either reanimation
verb: the effect checks that its object is still in one (CR 400.7). A
reanimation *spell* is already held to that by target legality (CR 608.2b) —
the guard is there for undying and persist, which target nothing at all.

Life/draw: `GainLife`, `GainLifeFor`, `GainLifeDoubleX`, `LoseLife`,
`DrawCards`, `DrawCardsFor`, `Scry`, `ScryFor`, `Mill`,
`RearrangeTopLibrary`/`ReorderTopLibrary`.
Combat/damage: `DealDamage`, `TargetDealsDamageToController`,
`DealDamageToTargetController`, `DealDamageEach`
(`Effect::damage_each(n, &filter)`), `Fight`, `DamageEqualToPower`,
`DamagePermanentAndController`.

The printed recipient determines the damage effect:

- **"… to target X"** is `DealDamage` with the choice on the ability's
  `targets`/`target`.
- **"this damage can't be prevented"** is
  `DealDamageWithoutPrevention { amount, target }`: prevention effects do
  nothing, but redirection and other replacement effects still apply (CR
  615.12). Do not use `DealDamageWithoutPreventionOrRedirection`, whose
  recipient lock also excludes redirection.
- **"… to each opponent / each player / you"** is
  `DealDamage { target: TargetSpec::Player(rel) }` with *no* `TargetReq`:
  `Player(EachOpponent)` is every opponent and nobody chooses (Mount Doom,
  Shivan Gorge).
- **"… to each creature …"** is `DealDamageEach { amount, filter }`: every
  permanent the filter matches as it resolves, none of them a target, so
  hexproof does not stop it (CR 115.10a).
- **"that creature deals … to its controller"** is
  `TargetDealsDamageToController { amount }`: the first target is both the
  damage source and the object whose controller receives it, so lifelink and
  the target's other damage characteristics apply (Backlash).
- **"… to that permanent and … to its controller"** is
  `DamagePermanentAndController { target, permanent_amount, controller_amount }`.
  It deals both amounts in one event (CR 120.4b, CR 614.9). If a condition
  changes the instruction, branch before the damage, as Kamahl's Sledge
  does for threshold.
- **"… to the player or planeswalker it's attacking"** is
  `DealDamageToAttackedBy { attacker, by_attacker, amount }`: the attacker is
  a `TargetSlot` (`This`, or `EventObject` for "whenever a creature you
  control attacks"), and `by_attacker` says whether that creature deals the
  damage or the ability's source does. What was attacked is read as it was
  declared; a battle, or a planeswalker that is gone, takes nothing.
- **"Excess damage is dealt to that creature's controller instead"** is
  `DealDamageExcessToController { dealer, to, amount, only_with_trample }`:
  one event, split at what is lethal before it (CR 120.10).

A sentence naming both halves — "to you and each creature you control",
"to each creature and each player" — is both effects in one list. Spell the
filter with its **printed noun**: "each creature with flying" is
`Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::FLYING)])`,
never `HasKeyword(FLYING)` alone. The resolver deals damage only to creatures
and planeswalkers whatever the filter says, but that is a backstop and not a
spelling to lean on — a flying planeswalker would be swept by the short one.
Several keywords are one set chained with `.union` (`KeywordSet` has no `|`),
and `HasKeyword` matches *any* bit of it, so `Not(&HasKeyword(set))` is "has
none of them" (Path of Mettle).

`Fight { fighter, foe }` (CR 701.14a) and `DamageEqualToPower { dealer, to }`
name their creatures by `TargetSlot` — `This` (the source, not a target),
`First` (the first instance of "target"), `Second` (the second), `Attached`
("enchanted creature fights …") and `EventObject` ("that creature fights …",
the one the trigger's event named) — because
a fight is the one sentence whose two creatures are two *different* instances
of "target": Khalni Ambush's "target creature you control fights target
creature you don't control" is two requirements, not one requirement for two
objects. The second is written `second_targets = Some(TargetReq::…)` on
`spell!`, `activated!` or `loyalty!` (Oko, Thief of Crowns' −5), or on a
choose-one modal spell's `mode!` (Archdruid's Charm's second mode), beside
`targets`/`target` — never on a mode of a spell that chooses several,
whose chosen modes take one instance each (`lints::modes_fault`), never on
a modal trigger's mode, which is put on the
stack without the cast wizard that asks it
(`no_modal_trigger_mode_prints_a_second_target`), and never on a mana
ability, which may not target at all (CR 605.1a) and which
`lints::mana_ability_fault` refuses through either instance.
It is asked after the first, is its own list at every layer, and is never
appended to `targets`: every reader of that list takes it to be one instance.
Each instance is narrowed on its own at resolution (CR 608.2b), and the spell
fizzles only when *every* instance lost all it named; a fight whose one side
is gone deals no damage at all (CR 701.14b), which the resolver checks on
both sides whatever the narrowing did, because a `This` fighter is never
narrowed. That last case is guarded by `resolve::life::fighting` and proved
by nothing: no card in the pool fights with `This` yet (Golden Guardian is
the one that will), and its first test is owed with it.

Both read **projected** power at the moment they resolve, and the projection
is refreshed before every effect in a list, so Bridgeworks Battle's
`PumpTarget` followed by its `Fight` fights at the pumped power. Negative
power deals 0 (CR 107.1b); damage to a planeswalker removes loyalty
(CR 306.8), which is Stump Stomp's "creature or planeswalker"; each creature
is the source of its own damage, so deathtouch and protection apply; and it
is not combat damage (CR 701.14d), so combat-only lifelink does not fire —
noncombat lifelink (CR 702.15b) is not implemented yet and no card in the
pool that fights has it.
Removal: `Destroy`, `DestroyAll`, `DestroyOthersNamedLike { target }`
(Maelstrom Pulse's "and all other permanents with the same name as that
permanent": it reads the target's name as it resolves, so it is written
*before* the `Destroy` that moves the target; a nameless target sweeps
nothing, CR 201.2a), `Regenerate`, `Exile`, `CounterTargetSpell` and
`CounterTargetSpellOrAbility` (each target of an "up to two target spells"
requirement; one that can't be countered keeps no other from it),
`CounterTargetAbility`,
`TargetSourceLosesAbilities` (Tishana's Tidebinder: it reaches the permanent
whose ability an *earlier* `CounterTargetAbility` in the same effect list
countered, so it has to follow one; `source_filter` is the printed
restriction on which permanents it reaches), `DestroyCounteredAbilitySource`
(destroys that source if an earlier counter effect actually countered an
activated or triggered ability and the source is still on the battlefield;
it does nothing for spells or uncounterable abilities), `SacrificeFilter`, `ReturnToHand`,
`ReturnAllToHand`, `ReturnChosenToHand`, `ChangeTarget { to }` ("change the
target of target spell", CR 115.7a: Misdirection with `Filter::Any`,
Hydroelectric Specimen's "to this creature" with `Filter::This`) and
`ChooseNewTargets` ("you may choose new targets for target spell or ability",
CR 115.7d: Deflecting Swat). The two are different sentences: the first must
move every target to another legal one or none, the second may leave any.

The three returns are three different sentences and picking by destination
gets them wrong. `ReturnToHand` **targets** one permanent, so the caster
chooses and hexproof answers; `ReturnAllToHand` sweeps every match with
nobody choosing at all; `ReturnChosenToHand { who, filter }` is the bounce
land's "return a land you control to its owner's hand" — each player in
`who` picks one of the permanents **they** control, on resolution, and the
card prints no "target", so CR 115.1 never applies. It is mandatory, because
the printed sentence is: "you may return …" is the same effect wrapped in
`MayDo`. `SacrificeFilter` and `DestroyChosenForPlayers` are its two
siblings, identical but for where the permanent ends up.
Zones: `SearchLibrary`, `SearchLibraryOf` (the search `SearchLibrary`
cannot say: another player's library — `library: ControllerOfTarget` with
`owner_searches: true`, inside a `MayDoFor` of the same player, is "that
player may search their library", `library:
Chosen` with `owner_searches: false` is Bribery's "search target opponent's
library … under your control" — or a `mana_value: Some(ManaValueBound { cmp,
amount })` the resolution computes, such as `Amount::Plus { base:
&Amount::SacrificedManaValue, offset: 2 }` for Eldritch Evolution; the
library searched is the one shuffled; a search begins whatever its player
wants, so a printed "may search" is a `MayDo` or `MayDoFor` around it, with
`optional: false` inside: who declines has not searched, sees nothing and
shuffles nothing), `SearchLibraryUpTo { filter, count,
find }` ("search your library for up to X … cards": the count an `Amount`
read as the search begins, every card found going where `&Find` says; X = 0
shuffles and asks nobody — Nylea's Intervention), `SearchOpponentSplits {
filter, up_to, chosen }` (Realms Uncharted: up to four cards of different
names — one card per name is offered — revealed; an opponent sends `chosen`
of them to the graveyard, prompt `PutIntoGraveyard`, and the rest go to the
hand; at a table the caster names that opponent with a `ChoosePlayer`, and
`chosen` or fewer found are all chosen), `Find::…with_counter(kind, n)` for a
find that enters with counters (Neoform), `Find::…when_matching(filter,
&then)` for a find that forks on the card found (Archdruid's Charm: "onto
the battlefield tapped if it's a land card. Otherwise, into your hand" is
`Find::HAND.when_matching(&Filter::LAND, &Find::BATTLEFIELD_TAPPED)`, asked
of the card as it is in the library), `Find::…any_number()` for "any number
of" cards, the last find repeating for every card found, so the search may
take as many as match (The World Tree's Gods, in an optional search),
`PutFromHandOntoBattlefield {
filter, mana_value, optional }` (Aether Vial, with `Amount::CountersOnSource`
as its bound; not a cast and no land drop), `OptionalBasicLandSearchFor`,
`GraveyardToTop`,
`GraveyardToHand`, `GraveyardToBattlefield`, `YourGraveyardToBattlefield {
filter, tapped }` (every matching card in your graveyard, untargeted, read
before any moves and tapped as it arrives: World Shaper's and Lumra's
"return all land cards from your graveyard to the battlefield tapped"; from
rules revision 6 `GraveyardToBattlefield` with several targets moves them as one
event too),
`Earthbend(n)` (CR 701.66a, on the ability's first
target, `TargetReq::one(TargetSpec::Object(&Filter::YOUR_LAND))`: the land
becomes a 0/0 land creature with haste, gets `n` +1/+1 counters, and a
delayed trigger returns it tapped under your control when it dies or is
exiled — Badgermole Cub, Ba Sing Se; never spell the three continuous
effects out), `ReturnToBattlefieldTapped { target }` (that delayed trigger's
own effect, on the `EventObject`; no card writes it), `ExileGraveyard`, `Blink`
(through its two verbs), `ExileLinked` (through its two verbs),
`ExileTargetsWithSource` (every target, each exiled with the
source for good, CR 406.6: Unlicensed Hearse; `Rider::ExiledWith`, never
`Linked`, which "until" exiles and the monarchy release), `LinkRemembered`
(the same bond for whatever a `CaptureAffected` saw go to exile: a whole
graveyard),
`ReturnLinkedToBattlefield`, `PutFromHandOnTop`,
`PutSourceOnTopOfLibrary`, `ExileAndReturnAtEndStep` (Venser +2, Eerie
Interlude), `BottomCardFromHand`, `WishToHand` (Karn's −2: a card you own
from outside the game or face-up in your exile), `WishFromOutside { filter,
may, reveal }` (the Wishes: only from outside the game, so nothing in
Commander, CR 903.11; the text says whether taking none is allowed and
whether the others see the card), `RevealTwoFromOutside { filter }` (two
cards with different names or none; they stay outside, remembered for the
choice of another player), `NameOf { card }` and `ExileNamed { whose, most,
all, from_hand }` ("search its controller's graveyard, hand, and library for
any number of cards with the same name as that creature and exile them": the
name is read before the creature moves, and one question covers the three
zones).
Playing from elsewhere: "you may play that card this turn" is a permission
for one object (`PlayPermission` in the engine's `PerTurn`, keyed on the
object's version, so it ends with the turn or as the card moves): a land is
the turn's land drop, a spell is cast by its timing, and `free: true` is
"without paying its mana cost" (X is 0). `ChooseExiledToPlay { owner,
counter, free }` chooses the card from any exile (Dauthi Voidwalker:
`owner: Opponent, counter: Some(counters::VOID), free: true`);
`LookAtTopKeepBottomPlay { count }` is Expressive Iteration's one to the
hand, one to the bottom, the rest exiled and playable.
`LookAtTopPick { count: Amount, pick, random }` is "look at the top X, put N
into your hand and the rest on the bottom", in any order (the player
arranges them) or, with `random: true`, "in a random order" (nobody is
asked).
The reader (`scriptgen/dig.rs`) writes a reference `Dig` line as one of these
library effects, reading its defaults as the reference does (one card, to the
hand, the rest on the bottom in the player's order, seen only by the player
digging): `LookAtTopPick` (no filter, rest on the bottom),
`LookAtTopPickThenReorder` (rest back on top), `LookAtTopFind` (look, may take
one matching card), `RevealTopAllMatching` (reveal, every matching card, rest
on the bottom in any order), `RevealTopAllNamed` (reveal, every card with the
name chosen earlier in the same resolution to `matched`, the rest to
`otherwise`; Desperate Research), `RevealTopAndSort` (reveal one card, matching
here and otherwise there), `RevealTopFind` (reveal, may take one matching card,
rest to the graveyard or exile) and `ExileTop` (every card exiled). Only a dig
in its controller's own library is read, except the exile. A pick whose rest
goes to the graveyard or exile (Ancestral Memories, Browse), a revealed or
optional pick without a filter, another chooser except the exact named-card
form above, and a dig that remembers or imprints what it moved stay refused,
each by name.

Two continuous player permissions describe Gwenom's attack trigger:
`Modifier::LookAtLibraryTop` privately shows the effect controller their
current top card, and `Modifier::PlayFromLibraryTopForManaValueLife` permits
playing that exact current top until the effect expires. A top land uses the
ordinary land drop. A nonland cast replaces its mana cost with life equal to
the prospective spell face's mana value (`CastModeKind::LibraryTopLife`), not
with {0} mana and not with a cost paid from a remembered card beneath the top.
X in the replaced cost contributes zero; the spell's mana value is unchanged.
Additional costs, taxes and reductions still apply, and only the remaining
mana appears in `CastModeDesc::cost`. Printed alternative costs and prototype
do not combine with this route. Face, mode and kicker enumeration is shared
with escape by `casting::face_options`, so timing and target legality are not
reimplemented per zone. The effect survives its source leaving play when its
duration says so, while a static permission still needs its source present.

Continuous: `CreateContinuousEffect` (any layer+filter+modifier+duration),
`PumpFilter` (a filter, where `Filter::This` is the *source*, plus
`controlled_by: Option<PlayerRel>` for a sentence that names a player rather
than the board — "creatures **target player** controls get -2/-2", where the
seat is a choice no `Filter` can be told about), `PumpTarget`
(the spell's or ability's targets, all of them — Giant Growth), and
`PumpEventObject` (the exact triggering incarnation, without targeting —
Battle Cry's "it gets +0/+1"), all of which carry a `KeywordSet` so
"+2/+2 and gains trample" is one effect,
`SetPTFilter`, `ChangeController`, `AllCreaturesToOwner`,
`ExchangeControlOrSacrifice` (Gilded Drake), `ExchangeControl` (the first
target's controller and the second's swap them, whether the second is a group
of its own or the other of one group of two, CR 701.12a–b: all or
nothing, and nothing between two permanents of one player),
`ExchangeControlOfSourceAndTarget` (the resolving source and first target,
indefinitely, under the same all-or-nothing rule), `PhaseOut`,
`AttachSelf`, `UntapChosen { filter, count }` ("untap up to N lands" with no
"target": chosen as it resolves, Treachery), `Populate` (CR 701.36: a choice
on resolution, never a target, Nesting Dovehawk).
"For each opponent, … up to one target [filter] that player controls" is
`TargetReq::up_to(TargetSpec::ObjectOfEachOpponent(&FILTER), u8::MAX)` (The
True Scriptures I): the controller is asked once per opponent, in turn order,
each question offering only that player's permanents. A spell, an activated
and a loyalty ability ask so from rules revision 6 on (`eval::asks_player_by_player`,
`docs/protocol/rules-revision.md` §"Rules revision"); a trigger always has.
A spell "with a single target" is `TargetSpec::Spell(&Filter::WithSingleTarget)`
(CR 115.9a: every instance of "target" and every player counted, Misdirection).
A spell or ability "that targets a [matching] permanent you control" uses
`Filter::TargetsYouControl(&FILTER)`: at least one current target incarnation
must still be a permanent on the battlefield under your control and match the
nested filter (CR 115.1, CR 608.2b).
"Target permanent or suspended card" is `TargetSpec::PermanentOrSuspended`: the
battlefield, and the cards in exile that are suspended (CR 702.62b). The filter
is asked of both.
A target player of whom more is said is `TargetSpec::PlayerWho(test)`:
"another target player" is `PlayerTest::OtherThan(PlayerRel::You)`, "a player
other than its owner" `OtherThan(PlayerRel::OwnerOfSource)`, and "who lost life
this turn" and "dealt damage by this creature this turn" have words of their
own. The test is asked again as the spell or ability resolves (CR 608.2b).
"If this would be put into a graveyard from anywhere, exile it instead" (every
disturb back) is `AbilityDef::Replacement(ReplacementRule::ExileSelfInsteadOfGraveyard)`
on that face: registered on the battlefield, carried on the stack by the cast.
Tokens/copy: `CreateToken`, `CreateTokenN`, `CreateTokenForTargetController`,
`CreateTokenFromLinked`, `CreateTokenCopyOf`, `CreateTokenCopyOfEquipped`,
`CreateTokenCopyOfFirstToken`, `CopyTargetSpell`, `CopyTargetAbility`,
`Amass`. `CopyTargetAbility` is "copy target activated or triggered ability
you control. You may choose new targets for the copy" (Vantress Visions),
over `TargetSpec::AbilityOnStack(&Filter::ControlledByYou)`: the copy keeps
every decision made for the original, mode, targets, X and what paid its
costs (CR 707.10), and the same source (CR 707.10b); it is neither activated
nor triggered, so nothing watching for either sees it; and its controller is
then asked CR 115.7d's question target by target, naming nothing to keep one
(CR 707.10c). `CopyTargetSpell` copies a spell the same way, through the one
constructor `resolve::copy_spell`: mode, X, the face cast, a kicker, and its
object and player targets (CR 707.10). `CopyThisSpell` is the engine's and
never a card's: it is the replicate trigger's effect, one per payment, and
copies the spell the trigger came from, by last known information once that
spell has left the stack (CR 608.2h).
Costs/taxes: `PlayerMayPayOr` and `PlayerMayPayCostOr` — the two halves of
"… unless you <pay>", split by what the price is. The first charges *generic*
mana in an `Amount`, because Esper Sentinel's tax is its own power and a
number only resolution knows cannot live in a `ManaCost`. The second charges
one `CostPart` the player pays by **naming an object**, which is the Karoo
sentence: "sacrifice it unless you return an untapped Plains you control to
its owner's hand". There is no yes-or-no question on the second — the player
is shown what may pay and naming nothing is how they decline, so a price
nobody can pay asks nothing at all and the fallback simply runs. Its price
has to be one of the five parts a player answers with an object
(`Sacrifice`, `Discard`, `TapOther`, `ReturnToHand`, `ExileFromGraveyard`);
a `PayLife(2)` there
would put up an empty menu and decline itself on every board, which
`vocabulary_tests::every_price_paid_by_naming_an_object_puts_a_menu_up`
refuses over the compiled pool.
Prevention is a shield the effect leaves behind (CR 615.7):
`PreventNextDamage { target, amount }` is "prevent the next N damage that
would be dealt to <target> this turn", its `target` naming recipients as
`DealDamage`'s does (Samite Healer's any target, Conservator's
`Player(PlayerRel::You)`), and `PreventAllCombatDamageThisTurn` is Fog.
`PreventNextAmountWithThen { target, amount, then }` is that shield with a
sentence about what it prevented ("you gain life equal to the damage prevented
this way", Candles' Glow; "for each 1 damage prevented this way, put a +1/+1
counter on that creature", Temper): `then` is a `DamageRider` that runs each
time the shield has prevented damage, `ThisWay::DamagePrevented` is what it
prevented just then, and `AddCounterDamagedObject` names "that creature".
`PreventNextFromChosenSource { sources, combat_only, all_but, gain_life }`
is "the next time a <sources> of your choice would deal damage to you this
turn, prevent that damage" (the Circles of Protection): the source is chosen
as it resolves, `combat_only` and `all_but: 1` make Forcefield's "combat
damage … all but 1 of that damage", and `gain_life` is Reverse Damage's
"you gain life equal to the damage prevented this way". `sources` is both
what may be chosen and what the source must still be when it deals the
damage. All of them last until the turn's cleanup;
`docs/engine-internals/damage.md` §"Prevention shields" says how they are spent.
Source decisions use `Pending::ChooseDamageSource` and
`PlayerAction::ChooseDamageSource`, with a fresh `SourceChoiceId` and exact
`DamageSourceRef { object, version }` pairs. A plain object selection cannot
answer this question. The source list follows CR 609.7a: current permanents,
stack spells, face-up command-zone objects, and exact objects referred to by
live stack objects, waiting prevention/replacement effects, or delayed
triggers. Stack references include both target groups, event objects actually
read by the instructions, sacrificed/tapped cost objects and the linked cards
that the ability's instructions name. Remembering an event internally does
not itself make the resulting card a source choice: Omnath's death trigger
refers to its departed battlefield source, while undying's return instruction
also refers to the new graveyard card. Ordinary and granted triggers capture
the source's event-time incarnation, separately from the event object;
look-back triggers use that source's own departure, including simultaneous
deaths. `DealDamage` acts as this source, whereas
`EventObjectDealsDamageEqualToPower` explicitly acts as the event object even
when the two incarnations share an arena handle. Copies retain these references
and the original incarnation's divided-damage announcement; changed targets receive new
references, and retained targets carry theirs when object slots compact.
Historical snapshots survive cleanup while such a
reference remains live, including ceased tokens. A selected permanent spell
extends to its resulting permanent only through a recorded successful
resolution, never merely because the same handle moved to the battlefield.

`PlayerView.damage_sources` describes the exact offered incarnations. A
historical row uses that incarnation's visibility and printed rules, so a
later hidden or face-down incarnation cannot reveal or erase its identity.
Concession by another player refreshes a surviving chooser's offer and nonce;
stale answers leave state unchanged. The engine's separate substitute-chooser
gap for a departed chooser (CR 800.4g) is not closed by this source API.

Target announcement also binds each object slot to an exact incarnation
(CR 400.7, 601.2c and 608.2b), before casting or activation costs can move it.
The two target groups remain independent. Resolution filters an instruction
image without rewriting the original announcement, so copies keep illegal
original targets unless explicitly retargeted. Retargeting compares exact
pairs: an old and a returned incarnation sharing one arena handle are distinct
objects. Divided damage stays attached to the exact target's announced share;
an illegal share is never transferred to a returned creature. New-target and
ward events likewise distinguish those incarnations.

`TargetRef::Object(DamageSourceRef)` is shared by Core, Engine and View.
`PublicObject.targets` and `TargetPrompt::Retarget.current` use these pairs;
`PlayerView.target_objects` supplies the exact historical name, print and rules
with the same privacy rules as source choices. It is separate from the offered
`damage_sources` list. New target answers still select currently offered object
IDs; retaining an old target is the explicit empty retarget answer.

`RedirectNextDamage { target, amount, to }` creates finite redirection until
cleanup. `target` binds the recipient's exact incarnation; `to` resolves once
to the destination player. Its capacity is spent only by redirected damage,
including damage that cannot be prevented (CR 614.9). The damage procedure
splits redirected parts while retaining their source, keywords and replacement
history. When simultaneous sources exceed its capacity, the affected player
or permanent's controller allocates the redirected amount through the existing
`AllocatePrevention` decision, labeled by `DamageEffectKind::RedirectNext`.

`ActivationZone::BattlefieldOwner` restricts activation to the permanent's
owner regardless of its controller (CR 602.2). Both the legal offer and the
activation check enforce it. `PlayerRel::OwnerOfSource` reads the exact source's
owner, including last known information after departure. `LoseHalfLife { player }`
reads each indicated player's life on resolution, loses half rounded up for a
positive total, and loses zero for a nonpositive total. Together these express
Personal Incarnation without a card-specific engine branch.

Its redirection sibling is `RedirectNextFromChosenSource { target }`, Jade
Monolith's "the next time a source of your choice would deal damage to
target creature this turn, that source deals that damage to you instead":
any source may be chosen as it resolves, and `target` names the creature as
`DealDamage`'s target does (the ability's own `target` makes the choice).
The standing kind is `Modifier::RedirectDamageToYou(&from)`, Veteran
Bodyguard's "all damage that would be dealt to you by unblocked creatures is
dealt to this creature instead": `from` is what the source must be, the
affected filter is what takes the damage, and a condition on that ("as long
as this creature is untapped") goes into the affected filter,
`Filter::And(&[Filter::This, Filter::Untapped])`, so that it is read as the
damage is dealt. `docs/engine-internals/damage.md` §"Redirection" says how both
apply.
`Modifier::CountersPreventDamage(kind)` on `Filter::This` is Rock Hydra's
"for each 1 damage that would be dealt to this creature, if it has a +1/+1
counter on it, remove a +1/+1 counter from it and prevent that 1 damage".
The mirror of the first is `PlayerMayPayThen { player, mana, effects }`:
"you may pay {1}. If you do, you gain 1 life" (Crystal Rod, Soul Net). The
same question and payment, with the effects on a yes; the price *is* the
"may", so it is never wrapped in a `MayDo` as well, which would ask twice.
"That player" in a cast trigger's tax is `PlayerRel::ControllerOfEvent`
— the one who cast the spell. `PlayerRel::Opponent` is the first living
opponent, which is the same seat heads-up and the wrong one at a table of
three (Mystic Remora).
Cumulative upkeep (CR 702.24a) is no keyword of its own but the triggered
ability it means: `Trigger::StepBegin { Upkeep, You }` with the printed
intervening `if` as `Condition::SourceMatches(&Filter::InZone(
ZoneRef::Battlefield))`, an `AddCounter` of `counters::AGE`, then
`PlayerMayPayOr { player: You, mana: Amount::CountersOnSource(counters::AGE),
effect: &Effect::SacrificeSelf }`. `Amount::CountersOnSource(kind)` reads
the source's counters as it resolves, after the counter above went on.
`Amount::TotalCountersOnSource` sums every kind on that same incarnation
at the instruction that asks (CR 608.2c, 608.2h). If it left, use its last
known counters. A new object after a blink and other targets are irrelevant.
This differs from counting distinct kinds and from the subject of a combat tax.
Fading (CR 702.32a) uses `counters::FADE`: `EnterModifier::WithCounters`
adds the printed number of fade counters, and a `StepBegin { Upkeep, You }`
trigger uses `IfCondition { condition: Condition::CountersOnSelf(counters::FADE,
1), then: &[RemoveCounterSelf { kind: counters::FADE, n: 1 }], otherwise:
&[SacrificeSelf] }`. Removing the last counter does not sacrifice the permanent;
the upkeep trigger sacrifices it only when no fade counter can be removed.
Also `AddCounter`, `AddCounterFilter` (with `Filter::And` of the kind and
`Filter::ControlledBy(PlayerRel::Chosen)`: "each creature target player
controls", read as the counters are put, CR 608.2h),
`DrainAllCountersIntoSelf` (Thief of Blood), `AddMana`,
`DelayedManaAtNextMain` (Mana Drain), `SacrificeSelf`,
`AtNextUpkeepPrinted { ability }` (the delayed triggered ability its card lists
as a sentence of its own, Pact of Negation), `PayManaOrLose { cost }`,
`ExileTargetsCreateTokens`.
Conditional: `IfKicked { then, otherwise }`, `IfEventPowerAtLeast { n, then,
otherwise }` (Tribute to the World Tree), and four that run `then` or nothing
— `IfCreaturesDiedAtLeast { n, then }`, `IfNotLostLifeThisTurn { then }`
(Luminarch Ascension), `IfControlGreatestCmc { filter, then }` (Padeem) and
`IfNoCountersOnSelf { kind, then }`. The last is the sentence the six
counter-sacrifice lands end with — "If there are no depletion counters on
this land, sacrifice it" — and it is an ordinary effect in the same list as
the mana, because that is how the card prints it: `mana_ability!(cost!(TapSelf,
RemoveCounterSelf { kind: counters::DEPLETION, n: 1 }), &[Effect::mana(ManaColor::Black, 2),
Effect::IfNoCountersOnSelf { kind: counters::DEPLETION, then: &[Effect::SacrificeSelf] }])`.
Magic prints the comparison against zero and no other, which is why there is
no threshold field.
Optional: `MayDo { effects }` — the printed "you may", wrapping the whole
clause the word covers. It asks the controller and runs `effects` only on a
yes, so it is the right variant **only** when the card prints the word and
the choice is not already offered somewhere else: "you may have *target*
player lose life" is a `TargetReq` with a minimum of zero, "you may pay 2
life" as a land enters is an `EnterModifier`, and "you may play those cards"
is a permission with nothing to ask. `xtask validate` holds every card
printing "you may" against that list and says which construct it accepted.
"You may [pay]. If you do, [effect]" makes the action a cost paid as the
ability resolves (CR 118.12): write the action as the **head** of the list
and what it buys after it — `MayDo { effects: &[SacrificeSelf, …] }` (Safe
Haven), `MayDo { effects: &[RemoveCounterSelf { kind, n }, …] }` (Living
Artifact). The engine reads the head and does not ask while the payment is
impossible (CR 608.2d): the source gone, or too few counters on it. A head
it has no rule for is asked unconditionally, so check `may_clause_possible`
before writing a new one.
Reflexive: `Reflexive { when, effects, target }` — "When you do, …"
(CR 603.12). It is written as the **last** op of the list, directly after
the action it waits for:
`&[Effect::SacrificeSelf, Effect::Reflexive { when: ReflexiveEvent::SacrificedThis, effects: &[…], target: None }]`
for a New Capenna fetch land, and `&[Mill, MayDo { effects: &[SacrificeSelf] }, Reflexive { … }]`
for Eden. It creates a triggered ability of its own, and only if the action
happened: a land bounced in response to its own enter trigger fetches
nothing. The ability goes on the stack after the resolution that created it,
so players can respond to it, and `target` is chosen at that point. That is
why Eden's return may take a card its own mill has just put into the
graveyard. It is not a `Trigger`, because a trigger fires on the event
whoever caused it (Brokers Hideout was once `LeavesBattlefield(&This)`, and
it fetched on a bounce), and it is not the rest of the same list, because
that list resolves with no stack object and no priority window.
`lints::every_reflexive_sits_where_it_can_trigger` holds the placement:
- the list is not a mana ability;
- the reflexive is last, and nested in nothing;
- the op before it is the action;
- nothing before the action is off a short allow-list, which today is
  `Mill` alone.

The engine counts any departure of the source by effect as the sacrifice,
and that count is exact only in this shape. `ReflexiveEvent` uses
`SacrificedThis` for the source, `Sacrificed(&Filter)` for Grist's −2,
`SacrificedGrantor` for a granted ability that sacrifices the exact Equipment
which granted it (Spare Dagger), and `Exiled(&Filter)` for Agatha's Soul
Cauldron. The last two pair with `Effect::SacrificeGrantor` and the ordinary
sacrifice-filter effect respectively. A granted trigger retains its donor's
object version on the stack, so two identical Equipments cannot pay with or
observe one another's incarnation.
Utility: `UntapTarget`, `UntapSelf` (the source, with no target and no
question — CR 115.1c makes an activated ability targeted only when it says
the word, so "untap this creature" is the second variant and not the first
pointed at itself), `NegXFixed` (amount), `CreateTokenCopyOfFirstToken`,
`BecomeMonarch(PlayerRel)` (`You` on a card), `Sequence(&[..])`.
Modal/sequence: `Sequence(&[..])`.

### Modifiers (layer effects)

`AddType`, `RemoveType`, `AddSubtype`, `AllCreatureTypes`,
`ReplaceCreatureTypes(subtype)`, `AllBasicLandTypes`, `SetLandType(subtype)`,
`SetLandTypeToChosen`,
`BecomeType { types, subtype }`, `AnimateNoncreatureArtifact`, `CreatureWithManaValuePT`, `AddColor`, `SetColor`,
`AddKeyword`, `RemoveKeyword`, `LoseKeywords`, `LoseAllAbilities`, `ModifyPT`, `SetPT`, `SwitchPT`, `LegendRuleOff`,
`CantActivateArtifacts`, `ChosenNameCantActivate`, `OpponentsCastAsSorcery`,
`PlayersCantLose`,
`CantLoseLife`, `PreventDamageToIt`, `PreventDamageFromIt`, `RedirectDamageToYou(&from)`,
`CountersPreventDamage(kind)`,
`OpponentsCantSearch` (Ashiok: only an opponent's own search of their own
library; "players can't search libraries" is
`Rule(StaticRule::CantSearchLibraries { who })`),
`NoMaxHandSize`, `GainControl`, `DoesNotUntap`,
`MayChooseNotToUntap`, `SkipUntapStep { who }`, `UntapAtMost { who, of, count }`,
`AttacksDespiteDefender`, `AttacksAsThoughHaste`,
`PlayLandsFromGraveyard`, `ExtraLandDrops`,
`DrawLimitPerTurn`, `CastPermanentSpellsFromGraveyard`,
`PermanentOfEachTypeFromGraveyard`, `CantBeTargetedBy`, `SetPTToCount`,
`ModifyPTHalfCount(count)`,
`ExileInsteadOfYourGraveyard`, `CastSpellsFromGraveyard`.

`Modifier::CantBeRegenerated` is "[these permanents] can't be regenerated"
(CR 701.19c). It changes the rules of destruction rather than an object's
abilities, so it is a rule effect. Destruction checks the modifier's current
filter before offering or spending a regeneration shield; the shield remains
on the object. With `Filter::DealtDamageBySourceThisTurn`, the prohibition
applies to the exact current objects that source damaged this turn and
continues only while the continuous effect applies.

`Modifier::AddSupertype(SupertypeSet)` and
`Modifier::RemoveSupertype(SupertypeSet)` add or remove only the named
supertypes in layer 4. Card types, subtypes and other supertypes stay.
Arcum's Weathervane uses these to add or remove `SupertypeSet::SNOW`; these
are characteristic changes, so a resolving effect locks its affected set.
Do not use them to implement gaining or regaining `SupertypeSet::WORLD`:
the world rule does not yet track how long a permanent has continuously had
that supertype. Existing printed World permanents use their entry timestamps.

`Filter::NamedBySource` reads a name chosen during the current resolution
first. `ChooseCardName` supplies that local choice whether or not `remember`
is set and whether or not the source remains on the battlefield (CR 113.7a,
608.2d). Its `excluded_supertypes` refuses a printed face with any of those
supertypes; `SupertypeSet::BASIC` expresses "other than a basic land card
name" without excluding nonbasic lands. Without a local choice, the filter
reads names remembered by the source's current rules acquisition. `remember`
controls persistence for later abilities, not whether this resolution can use
its choice. A delayed trigger that asks for the name is made with it, the
source's own if none was chosen in this resolution, so it still hears the name
after the source has left (Medomai's Prophecy).

`ChosenNameCantActivate` is Pithing Needle's "activated abilities of sources
with the chosen name can't be activated unless they're mana abilities",
written `static_ability!(Filter::Any, Modifier::ChosenNameCantActivate)`
beside `EnterModifier::ChooseCardName`, which writes the name it reads. It
stops every activated ability the name reaches, every player's and in hand
as well (cycling), a loyalty ability included, and spares a mana ability
(CR 605.1a), turning a permanent face up and a prepared cast. A name chosen
by a *trigger* ("when this land enters, choose a land card name", Petrified
Hamlet) has no DSL yet.

Meddling Mage instead pairs `EnterModifier::ChooseCardNameExcept(TypeSet::LAND)`
with `static_ability!(Filter::Any, Modifier::PlayersCantCast { who:
PlayerRel::EachPlayer, filter: &Filter::NamedBySource })`. This is a cast
prohibition, not `PlayersCantPlay`: it stops the named spell for its controller
and every opponent, but neither a land play nor a differently named spell. A
spell cast as one half has that half's name alone, so naming Fire leaves Ice.

`AnimateNoncreatureArtifact` implements Animate Artifact's conditional animation.
Write it with `Filter::AttachedToBySource`. The effect checks for a noncreature
in layer 4 and adds artifact and creature while retaining the other types,
colors and abilities. The same effect continues in layer 7b, setting both base
values to the affected object's current mana value. Do not split this into two
independently filtered statics: its own animation would invalidate the later
noncreature check. Already-creature artifacts retain their existing P/T.
The continuation follows CR 613.6; other type changes participate in dependency
ordering in layer 4, while competing P/T setters use layer 7b order.

`CreatureWithManaValuePT` is "[these permanents are] creatures in addition to
their other types and have base power and base toughness each equal to their
mana value" (Opalescence, with `Filter::And(&[Filter::ENCHANTMENT,
Filter::Not(&Filter::HasSubtype(subtypes::enchantment::AURA)),
Filter::Another])`). Layer 4 adds the creature type and nothing else (CR
205.1b): no artifact, which is the difference from
`AnimateNoncreatureArtifact`, and no noncreature question, so an enchantment
that is already a creature has its printed power and toughness replaced too.
The same effect sets both base values to the object's mana value in layer 7b
(CR 613.4b), on the objects it took in layer 4 even where its filter would no
longer match there (CR 613.6), and competes with other 7b setters by its
timestamp. An effect whose filter reads creature waits for it in layer 4 (CR
613.8a). Never write it as `AddType(TypeSet::CREATURE)` beside a second
static: there is no 7b modifier that reads each object's own mana value.

`SetPTToCount(count)` is "this creature's power and toughness are each equal
to [count]" **granted** by an effect (Druid Class's animated land), with
`count` a `PtCount` and "you" in it the affected object's controller. CR
604.3a makes only a printed (or token-creating, or copied) ability
characteristic-defining, so the granted sentence sets power and toughness in
layer 7b; the printed one is `CharacteristicPT` in 7a (Ashaya, Soul of the
Wild). Write a printed `*/*` with `CharacteristicPT`, never as
`ModifyPTPerCount` over a 0/0 body: that is layer 7c and survives a 7b
"becomes 1/1" it should lose to.

`CantBeTargetedBy(&filter)` is "[this] can't be the target of [spells] or
abilities from [sources]" — protection's targeting half alone (CR 702.16b),
read at `eval::target_options` beside it. The filter is asked of the spell
or of the ability's source, with the static's controller as "you", so
Thrun, Breaker of Silence's "nongreen spells your opponents control or
abilities from nongreen sources your opponents control" is one filter.

`BecomeType` is "becomes a [subtype] [type]" with nothing retained (CR
205.1a): the card types and subtypes are replaced, supertypes stay, so
Oko's Elk is still legendary and no longer an artifact. `BecomeTypes` accepts
any number of subtypes. Either modifier also applies CR 305.7 when it makes
the permanent a land with a basic land type, as on Song of the Dryads.
A sentence that says "in addition to its other types" or "still a …" (CR 205.1b) is
`AddType`/`AddSubtype` instead. "Becomes a [creature type] artifact
creature" (CR 205.1b's last sentence, Jade Statue's "3/6 Golem artifact
creature") keeps every card type and subtype except the creature types,
which `ReplaceCreatureTypes(subtype)` replaces; the card types it gains are
`AddType` beside it. The reader writes it for `Animate`'s
`RemoveCreatureTypes$ True`, and reads `Duration$ UntilEndOfCombat` as
`Duration::UntilEndOfCombat`. `LoseAllAbilities` (CR 613.1f) takes
keywords and printed abilities alike; a static of the object keeps only its
parts in layers 1, 2, 4 and 5 (CR 613.6), and a grant with a later
timestamp still lands (CR 613.7).

`SetLandType(subtype)` is "enchanted land is a Swamp" (Evil Presence), "all
Mountains are Plains" (Conversion) and "target land becomes a Forest"
(Gaea's Liege): an effect that sets a land's subtype to one basic land type
(CR 305.7). In layer 4 the land's other land types go and the new one comes,
and the land loses every ability its rules text gives it — its printed
keywords there, the rest through `Characteristics::rules_text_lost`, which
`GameObject::abilities` answers with nothing and which ends the land's own
statics except their layer-1 and layer-2 parts (the effect is layer 4, so a
layer-4 static of the land depends on it and never applies, CR 613.8a). It
makes the new type's mana through CR 305.6 alone. It is not
`LoseAllAbilities`: a keyword or ability another effect grants the land
stays, whatever its timestamp, and its card types and supertypes stay (a
basic Mountain made a Plains is still basic). "In addition to its other
types" is `AddSubtype`. The reader writes it for `RemoveLandTypes$ True`
beside one basic land type, on `S: Mode$ Continuous`'s `AddType$` and on
`Animate`'s `Types$`, and reads `Animate`'s `Duration$ UntilHostLeavesPlay`
as `Duration::WhileSourceOnBattlefield`. `SetLandTypeToChosen` is "enchanted
land is the chosen type" (Phantasmal Terrain): the same, for the basic land
type the effect's source was given as it entered
(`EnterModifier::ChooseBasicLandType`), and nothing while none was chosen;
the reader writes it for `AddType$ ChosenType` only on a card that asks that
question.

`DrawLimitPerTurn { who, limit }` is "each player can't draw more than one
card each turn" (Spirit of the Labyrinth) and its opponents-only twin
(Leovold). `who` is an ordinary `PlayerRel` read from the **effect's**
controller, so `EachPlayer` includes whoever played the card and
`EachOpponent` does not — a card written from the wrong sentence stops its
own draws or fails to stop them.

`CantLoseLife { who }` is "players can't lose life this turn" (Everybody
Lives!, `EachPlayer`), and its `who` is read the same way. The engine checks
it at the two doors every life total goes through. `GameState::change_life`
refuses the loss whatever caused it: damage, an effect, anything else. The
damage itself is still dealt. `GameState::can_pay_life` refuses a payment
before it is made (CR 119.8), which also caps a pay-X-life cost at X = 0.
Either `who` may only name a relation the game state can answer on its own
(`lints::a_continuous_player_relation_is_one_the_state_can_answer`):
`Chosen`, `ControllerOfTarget` and `ControllerOfEvent` need a
resolution, and a continuous effect has none.

What makes it a variant rather than a replacement effect is the second
sentence of CR 121.2b: the limit "applies to individual card draws", so an
instruction to draw three under a limit of one is **partially carried out** —
one card arrives and the other two do not. The engine enforces it inside
`GameState::draw_cards`'s own loop for exactly that reason. Two such effects
do not add up and the newest does not win: the lowest limit holds, which is
what "can't" means (CR 101.2). CR 121.2b also says that a player under the
limit cannot *choose* to draw more than it leaves. From rules revision 6 on a
`MayDo` that begins with the asked player's own draw is not asked then,
`ChooseNumberEx` for the number of cards to draw goes no higher, and
`AskNeeds::Draw(n)` leaves that player out. A cost that draws more cannot be
paid either; no cost here draws.

`DoesNotUntap` is Basalt Monolith's whole special clause and needs neither a
filter beyond `Filter::This` nor a duration. It changes a **rule** and not a
characteristic — CR 502.3 lets an effect keep a permanent from untapping,
CR 613.11 puts such an effect outside the layer order — so it sits in the
`Layer::Text` bucket with the other rules-modifiers and `progress::untap_step`
reads it. Whose untap step is not a field: CR 502.3 only untaps the active
player's permanents, which is the same player every printing of the sentence
names. It is **not** the way to say "doesn't untap during your *next* untap
step" — that is a created effect with `Duration::UntilYourNextUntapStep`
(`Effect::continuous(&Filter::This, Modifier::DoesNotUntap, …)`).
That duration also binds the restriction to the resolving ability's
controller: another player who gains control of the permanent untaps it
normally. For the ability's source independently of its targets, use
`ModifySource { modifier: DoesNotUntap, duration: UntilYourNextUntapStep }`.
`SuppressUntap` instead follows the affected permanent's current controller
and counts that player's actual untap steps; it does not mean "your next
untap step" after a control change.

`MayChooseNotToUntap` is the other half of the same rule and the storage
lands' clause: CR 502.3 has the active player *determine* which of their
permanents untap, and this variant is what gives that determination a second
answer. The engine then suspends inside the untap step with a
`Pending::ChooseCards` whose answer names what stays tapped — no priority is
granted, which CR 502.4 forbids and this is not. It takes `Filter::This` and
no duration like its neighbour, and the two compose: a permanent an effect
already keeps from untapping is left off the menu, because both answers to
that question would do the same thing.

`SkipUntapStep { who }` is Stasis's "players skip their untap steps". A
skip is a replacement effect that replaces the step with nothing (CR 614.1b,
614.10), but it is written as a static ability because nothing is put in the
step's place: `progress::untap_step` asks it first and goes straight on to
the upkeep, so no permanent phases (502.1), the day/night check does not run
(502.2) and nothing untaps (502.3). `who` is read from the effect's
controller like `CantLoseLife`'s. An effect lasting "until your next untap
step" is not spent by a skipped one (CR 614.10a): it waits for the first
untap step that happens, which is why the skip does not pass through
`finish_untap_step`. The reader writes it from `R:Event$ BeginPhase |
Phase$ Untap | Skip$ True` on the battlefield with no player named.

`UntapAtMost { who, of, count }` is "players can't untap more than one
creature during their untap steps" (Smoke; Winter Orb's lands, with the
Orb's "as long as this is untapped" as the static's `condition`). It limits
CR 502.3's determination and nothing else: everything still untaps by
default, so the active player names *which* permanents counted by `of`
untap (`ChoicePrompt::Untap`, at least one per answer), and the question is
asked again until no limit has room for anything left. Limits add up and do
not merge: a permanent counts against every limit it matches (the Smoke and
Winter Moon rulings), and two copies of one limit still let `count` through.
The "may choose not to untap" question (`LeaveTapped`) is asked first, so a
permanent kept tapped by choice takes no room. Nothing is asked when every
limit can take everything still tapped. The reader writes it from
`Affected$ <player> | AddKeyword$ UntapAdjust:<valid>:<n>`.

`AttacksDespiteDefender` and `AttacksAsThoughHaste` are "can attack as
though it didn't have defender" (Animate Wall) and "…as though it had
haste" (Instill Energy), on the creatures the static's filter names. An "as
though" effect applies only to what it states (CR 609.4), so
`combat::can_attack` reads them only where defender (CR 702.3b) or summoning
sickness (CR 302.6) would stop the attack: a "can't attack" from anything
else still holds, and the creature's {T} abilities still wait (CR 702.10c is
not part of it). The reader writes them from `S:Mode$ CanAttackDefender` and
`S:Mode$ CanAttackIfHaste` with `ValidCard$`.

`GainControl` is layer 2 and must be paired with `Layer::Control` — any
other layer applies it out of order with respect to the effects that read
the controller. With `Filter::This` and `Duration::UntilEndOfTurn` it is
Act of Treason; with `WhileSourceOnBattlefield` it is Mind Control. Use it
rather than `Effect::ChangeController` whenever the control comes back:
the one-shot effect never returns the permanent.

`PlayLandsFromGraveyard` and `ExtraLandDrops` are the two halves of a land
drop and are deliberately not one variant. CR 305.1 says where a land may be
played from and CR 305.2 says how many, and a card prints one without the
other: Crucible of Worlds and Ramunap Excavator grant the zone and no extra
drop, Exploration grants the drop and no zone. Merging them would make
Crucible a second land drop, which CR 305.2b forbids in those words — "a
player can't play a land, for any reason, if the number of lands the player
can play this turn is equal to or less than the number they have already
played." `ExtraLandDrops` carries a `u8` because the rule is written to be
modified, and two of them add up (Exploration beside Azusa) rather than the
larger winning. `ExtraLandDrops` takes `Filter::Any`; `PlayLandsFromGraveyard`
uses `Filter::Any` for any land and honors a narrower `Filter` (such as a land
subtype or supertype) to restrict which graveyard lands may be played.

Note that `PlayLandsFromGraveyard` is **not** `GrantsFlashback` with a wider
filter. Flashback grants *casting* a card from a graveyard; playing a land is
not casting anything at all (CR 305.1), and the two sentences share no code —
one goes through `casting::can_cast` and the stack, the other through
`casting::play_land` and no stack.

New `Modifier` variants must be added to FIVE places, and the compiler names
four of them because those matches are exhaustive on purpose: `Modifier::layer`
in `baylee-cards-dsl`, `effects::locks_its_set`, the "handled elsewhere" arm
in `layers.rs`, and the modifier hash in `state.rs`. The fifth is the one
nothing will ask for — whatever system enforces the rule (SBAs, combat,
casting) — and a variant with no enforcer is a static ability that compiles,
hashes, layers and does nothing. This paragraph said THREE until
`PlayLandsFromGraveyard` was added and the compiler named two more.

### Pieces added for Maik's European Highlander (29.09.2026)

- **Transform.** `Effect::TransformSource` turns the source over now, and
  `Effect::TransformSourceAtNextUpkeep` does it at the beginning of the next
  upkeep (Archangel Avacyn). Either is ignored once the permanent has
  transformed since the ability was put on the stack or created
  (CR 701.27g). The face that turns away takes its statics and replacement
  effects with it (`GameState::transform`, CR 604.2). `Trigger::TransformsIntoThis` is "whenever this
  creature transforms into [this face]" (Huntmaster of the Fells). The
  conditions `NoSpellsCastLastTurn` and `APlayerCastLastTurnAtLeast(n)` are
  the werewolf upkeep checks.
- **`PlayerRel::ControllerOfEvent`** is the controller of the event's object
  (Massacre Wurm: "its controller loses 2 life").
- **`Effect::CreateTokenCopyOfTarget { mods, sacrifice_at_next_end_step }`**
  (Kiki-Jiki) copies the first target's copiable values (CR 707.2), applies
  `mods` (for example `CopyMod::AddKeyword(HASTE)`), and can register a
  delayed "sacrifice it at the beginning of the next end step". That delayed
  sacrifice is `DelayedAction::Sacrifice { card, version }`. It does nothing
  if the token has left the battlefield or changed controller.
- **`Effect::RevealTopAndSort { filter, matched, otherwise }`** (Coiling
  Oracle, CR 701.20a) reveals the top card of your library. It puts the card
  where `matched` says if it matches `filter`, and where `otherwise` says if
  it doesn't. The `SearchDest` values are the ones a library search uses.
- **`Effect::LookAtTopMayPut { filter, matched, otherwise }`** (Risen Reef)
  is its "look" and "you may" sibling: nothing is revealed, and a matching
  top card is a `ChooseCards` of that one card with `min: 0` (prompt
  `PutOntoBattlefield` for a battlefield `matched`), so only the asked
  player sees it. Named, it goes where the `Find` says (tapped if the find
  is); not named, or not matching, it goes `otherwise`.
- **`Effect::DiscardUpToThenDraw { count }`** (Fable of the Mirror-Breaker's
  chapter II): "You may discard up to `count` cards. If you do, draw that
  many cards." One `ChooseCards` over the hand, `min: 0`, prompt `Discard`;
  each named card still in hand is discarded (`GameEvent::Discarded`), and
  the draw is the number actually discarded. An empty hand asks nothing.
- **`Effect::SearchLibraryOrGraveyard { filter, find }`** (Finale of
  Devastation): "search your library and/or graveyard for a [filter] card and
  put it [where `find` says]. If you search your library this way, shuffle."
  `YesNoPrompt::SearchLibrary` comes before any private inspection.
  Declining searches only the graveyard, requiring one match when available,
  without shuffling. Accepting offers a single pick from both zones using
  `ChoicePrompt::SearchLibraryOrGraveyard`. An empty answer to a search for a
  stated quality represents searching only the hidden zone and failing to
  find. The library shuffles even when the player takes a graveyard card or
  finds nothing.
- **`Effect::SearchLibraryAndGraveyard { filter, find }`** (Verdant
  Crescendo) searches both zones, with no consent question, and shuffles
  after placement. A matching graveyard card makes the find mandatory
  (CR 701.23b). Immediately after `SearchLibraryBeforeShuffle`, it shares
  that step's inspected library segment and logs one search (CR 701.23h).
- **`Condition::XAtLeast(n)`** is "if X is `n` or more", read off the
  announced X on the source, where `Filter::CmcAtMostX` reads it. A source
  that is gone or announced no X counts as X = 0. Finale of Devastation puts
  its +X/+X and haste behind it in an `Effect::IfCondition`.
- **`Effect::RevealUntil { filter, found }`** (Nissa, Resurgent Animist):
  "reveal cards from the top of your library until you reveal a [filter]
  card. Put that card [`found`] and the rest on the bottom of your library in
  a random order." Nobody is asked anything. Every card turned over is in one
  `GameEvent::Revealed`, the match goes where `found` says, and the table's
  generator orders the rest on the bottom. A library with no match reveals
  every card and puts all of them on the bottom.
- **`Effect::IfResolvedTimesThisTurn { times, then }`** is "if this is the
  `times`th time this ability has resolved this turn". The engine counts each
  resolution of each ability of an object (`PerTurn::resolved`, keyed on the
  source's id and version, CR 400.7) as the ability begins to resolve, so the
  resolution asking is counted. The branch runs at exactly `times`; a third
  resolution is not the second.
- **"When you cast this spell"** is `Trigger::SpellCast(&Filter::This)`. A
  trigger that cannot fire from the battlefield works from the stack
  (CR 113.6k), so `trigger::collect` asks each spell cast in the batch for
  these abilities, and only these. Its other abilities do not work there.
- **Storm and magecraft:** `KeywordSet::STORM` creates a cast trigger whose
  event amount counts all earlier spells cast that turn, including opponents'
  spells (CR 702.40a). Copies emit `GameEvent::SpellCopied`, never `SpellCast`,
  and do not increment the turn's cast count. `Trigger::SpellCastOrCopied`
  observes either event for magecraft; ordinary cast triggers see only casts.
  Storm and replicate use one counted `CopyThisSpell` instruction across
  target-choice suspensions, retaining the exact source spell and its
  announced decisions even after that card leaves the stack (707.10).
- **`Effect::Cascade`** is cascade's effect (CR 702.85a), the body of such a
  trigger. "Cascade, cascade" is two of them (CR 702.85c). It exiles from the
  top until a nonland card whose mana value is less than the spell's (X
  included while the spell is on the stack). Then it asks
  `YesNoPrompt::CastWithoutPaying`.
  - A yes is a `DelayedWhen::AsResolutionEnds` entry, which
    `finish_resolution` hands to the engine ahead of everything queued. The
    engine casts the card through `start_permitted_free_cast`, which asks for
    modes and targets and ignores timing.
  - A card with nothing to target goes to the bottom instead.
  - Every card not cast goes to the bottom in a random order.
- **`Effect::MayCastTarget { then_no_more_spells }`** is "you may cast that
  card" about the ability's first target, paying its costs (Conduit of
  Worlds, CR 608.2g). It asks `YesNoPrompt::CastPaying`.
  - A yes is a `DelayedAction::CastPaying` at
    `DelayedWhen::AsResolutionEnds`, which opens a CR 605.3a payment window
    for the card's mana cost. Passing it starts `start_paid_cast`: the
    card's own cost, paid out of the pool, timing ignored, X, targets and
    modes asked as usual. A pool that cannot pay casts nothing.
  - `then_no_more_spells` is "If you do, you can't cast additional spells
    this turn": the finished cast sets `PerTurn::no_more_spells`, and
    `casting::may_begin_casting` refuses every door a cast comes through
    after it (the offer, free casts, miracle, a prepared copy).
  - "If you haven't cast a spell this turn" is
    `Condition::YouCastNoSpellThisTurn`, wrapped around it in an
    `Effect::IfCondition`.
- **`Modifier::CastPermanentSpellsFromGraveyard`** is "you may cast permanent
  spells from your graveyard" (Wrenn and Realmbreaker's emblem), uncounted
  and at the card's own price. `casting::graveyard_cast_permission` is the
  one reader: the offer, `can_cast_form` and the cast wizard all ask it.
- **`Modifier::CastSpellsFromGraveyard`** is the same permission without the
  word "permanent": Forgotten Cellar's "you may cast spells from your
  graveyard this turn", written `Effect::continuous(&Filter::Any,
  Modifier::CastSpellsFromGraveyard, Duration::UntilEndOfTurn)`. The same
  reader asks it first, before the permanent-only permissions. It is not
  flashback (CR 702.34a): an instant cast under it is not exiled by it, and a
  card with printed flashback is offered at its mana cost beside its
  flashback cost. A land card is played, never cast (CR 305.9).
- **`Modifier::PermanentOfEachTypeFromGraveyard`** is Muldrotha's "during
  each of your turns, you may play a land and cast a permanent spell of each
  permanent type from your graveyard". The engine writes each play under it
  down (`PerTurn::graveyard_plays`, per source and version) and allows a
  cast while the spells cast so far and this one can each be given a type of
  their own. So an artifact creature takes whichever type is still open, and
  the choice the rules make as it is cast (Muldrotha's ruling) is left open
  until a later spell needs it. Land is a play of its own, once a turn.
- **Emblem statics** register from the command zone (CR 114.4), once, with
  `Duration::Indefinitely` (`progress::emblem_statics`). Before this, an
  emblem's static ability compiled and did nothing.
- **An emblem for somebody else** ("target opponent gets an emblem with …",
  "each opponent gets …") is `Effect::CreateEmblemFor { who, abilities }`: that
  player owns and controls it, and "you" in it is them (CR 114.2).
  `Effect::CreateEmblem` is the controller's own.
- **`ActivationZone::Graveyard`** is an ability activated from its owner's
  graveyard (eternalize, embalm). The offer walks the graveyard beside the
  hand, with the same arms, and `ExileSelf` pays "exile this card from your
  graveyard".
- **`ActivationZone::Exile`** and **`ActivationZone::GraveyardOrExile`** are
  abilities a card's owner activates while it is face up in exile ("put this
  card from exile onto the battlefield", "return this card from your graveyard
  or from exile"). The effect moves the card with `MoveSubject::Target` of
  `TargetSpec::ThisObject` and does nothing once the card has left.
- **`Effect::CreateTokenCopyOfSource { mods }`** is "create a token that's a
  copy of it, except …" where "it" is the source card, wherever the cost put
  it (CR 707.2). The new `CopyMod`s are `SetPT(p, t)`, `SetColor(colors)`
  (replaces the colors) and `NoManaCost` (mana value 0), all copiable values
  of the token (CR 707.9b). Fanatic of Rhonas writes eternalize with them.
- **`Effect::MillMayTakeOne { amount, filter }`** is "mill `amount` cards. You
  may put a [filter] card from among the milled cards into your hand" (Wrenn's
  −2). `amount` is an `Amount`, so it can be fixed or captured from the
  triggering event (Barrowgoyf). A `ChooseCards` with `min: 0`, `max: 1`,
  prompt `PutIntoHand`, offers the milled cards that match, found in the public
  zone they moved to (CR 701.17c): the graveyard, or wherever a replacement
  sent them.
- **`Effect::RevealAndSeparate { count }`** is "reveal the top `count` cards
  of your library. An opponent separates those cards into two piles. Put one
  pile into your hand and the other into your graveyard" (Fact or Fiction).
  The opponent answers a `ChooseCards` (prompt `FirstPile`, `min: 0`, any
  number: the named cards are the first pile, the rest the second), and the
  controller a `Pending::ChoosePile`, answered with `ChooseMode(position)`.
  A pile may be empty (CR 700.3d); the cards stay in the library until the
  choice (CR 700.3c). At a table with several opponents the controller first
  names the one who separates (`ChoosePlayer`). The client draws the piles
  as rows naming their cards, and the reveal's sheet stays open under the
  question.
- **`Modifier::CharacteristicPT { count, toughness_plus }`** is a
  characteristic-defining P/T (layer 7a, CR 613.4a). `count` is a `PtCount`:
  - `YouControl(filter)`
  - `InAllGraveyards(filter)`: matching cards in every player's graveyard,
    excluding tokens (Lhurgoyf). This counts cards, while
    `CardTypesInAllGraveyards` counts distinct card types.
  - `ChosenPlayerControls(filter)`: matching battlefield permanents the
    opponent chosen for this incarnation controls (Lost Order of Jarkeld).
    It is zero without a choice, and updates as that player's board changes.
  - `CardTypesInAllGraveyards`
  - `CardTypesInOpponentsGraveyards`: the same distinct card types, but only
    among cards in the ability controller's opponents' graveyards. The
    controller's own graveyard and repeated types add nothing.
  - `ExiledWithThis`: the cards in exile exiled with this object as it is now
    (`ExileTargetsWithSource`; a Hearse that left and came back counts none).
  - `CountersOnThis(kind)`: counters of the named kind on the effect's source
    (Rusting Golem's fade counters or Banshee's Blade's charge counters).

  Power is the count, and toughness is the count plus `toughness_plus`
  (Pyrogoyf: `+1`). A characteristic-defining ability works in every zone
  (CR 604.3), so this one does too: written on the card itself
  (`Filter::This`, no condition, front face), it is read at setup into
  `GameState::printed_pt_cda`, and the projection applies it to the card in
  a library, a hand, a graveyard, exile or on the stack. On the battlefield
  it is an ordinary registered static, so an effect that removes abilities
  removes it. Recruiter of the Guard's "toughness 2 or less" and
  Reveillark's "power 2 or less" read the real number. A graveyard or exile
  change, and every move of such a card, invalidates the projection.
  `SetPTToCount` is granted, so it is never characteristic-defining (see
  above) and stays a battlefield static.
- **`Effect::EventObjectDealsDamageEqualToPower { target }`**: "that creature
  deals damage equal to its power to any target". The dealer is the event's
  object, and its power is read now, or as it last existed on the
  battlefield (`GameState::ltb_powers`).
- **`Modifier::CantBeBlockedBy(filter)`** is "can't be blocked by [filter]".
  Examples: Questing Beast (`PowerAtMost(2)`) and Delney (`PowerAtLeast(3)`).
  `combat::can_block` enforces it.
- **`Modifier::MinimumBlockers(n)`** is "can't be blocked except by `n` or
  more creatures" (Gorilla Berserkers uses `3`). It restricts the whole
  declaration under CR 509.1b, so zero blockers is still legal. Menace and
  multiple minimums combine by taking the greatest; `combat::block_bound`
  publishes that minimum in `Pending::ChooseBlockers::bounds` and the
  declaration validator enforces it.
- **`Filter::PowerLessThanSourcePower`** and
  **`Filter::ToughnessLessThanSourcePower`** compare with the source's
  projected power, strictly: Stone Giant's "target creature you control
  with toughness less than this creature's power". A source with no power
  bounds nothing in. The reader writes them from `powerLTX` and
  `toughnessLTX` only where `X` is `Count$CardPower`.
- **`Effect::AtNextEndStep { effects }`** is "[effects] at the beginning of
  the next end step", a delayed trigger (CR 603.7) with this ability's
  source and controller that uses the stack. "That creature" in `effects`
  is `TargetSpec::EventObject`, the first target as the object it was when
  this resolved; one that has left its zone since is a new object and is
  not affected (CR 603.7c, 400.7). Stone Giant: `AtNextEndStep { effects:
  &[Effect::destroy(TargetSpec::EventObject)] }` after its pump. The reader
  reads `AtEOT$ Destroy` on a targeted `Pump` only. An ability that never
  said "target" has its **source** there instead, as the object it is as
  this resolves: Dragon Whelp's "sacrifice this creature at the beginning
  of the next end step" is `AtNextEndStep { effects:
  &[Effect::SacrificeObject { target: TargetSpec::EventObject }] }`, and a
  Whelp that left and came back is not sacrificed. A source's own departure
  trigger can instead retain its exact public-zone successor (CR 400.7e),
  such as its card in the graveyard after dying. Leaving that zone and
  returning before or after the delay is created does not renew the link.
- **`Effect::AtEndOfCombat { about, effects }`** is "[effects] at end of
  combat", a delayed trigger (CR 603.7) with this ability's source and
  controller that triggers as the next end of combat step begins
  (CR 511.2) and uses the stack. `about` **names** the object it
  remembers, read as this resolves (`EventObject`, `ThisObject`, or a
  target spec for the first target), and "that creature" in `effects` is
  `TargetSpec::EventObject`, that object as it was then (CR 603.7c).
  Named rather than derived, as `AtNextEndStep` derives it, because one
  triggered ability can have a target, an event object and a source.
  Cockatrice: `AtEndOfCombat { about: TargetSpec::EventObject, effects:
  &[Effect::destroy(TargetSpec::EventObject)] }`.
- **`Trigger::BlocksOrBecomesBlockedBy(filter)`** is "whenever this
  creature blocks or becomes blocked by a [filter] creature": once per
  blocker–attacker pair (CR 509.3b, 509.3d), so blocked by two it
  triggers twice. The filter is the **other** creature, as it is when the
  block is declared (CR 509.3f), and that creature is the event object —
  whichever side of the block this creature is on. The reader reads the
  reference's two-line spelling (`AttackerBlockedByCreature`, one line
  per side, the second `Secondary$ True`) as one ability, and only whole:
  either half alone is another sentence and is refused.
- **`Effect::SacrificeObject { target }`** is "sacrifice that creature": the
  ability's controller sacrifices the object the spec names, only if they
  control it, it is on the battlefield and phased in (CR 701.21a).
  `SacrificeSelf` is the source by id and cannot tell a source that came
  back from the one the delayed trigger was about.
- **`Effect::IfActivatedThisTurnAtLeast { n, then }`** is "if this ability
  has been activated `n` or more times this turn" (Dragon Whelp). It counts
  **activations** (CR 602.2), taken as each is put on the stack and paid
  for, in `GameState::ability_fires` — only for an ability whose effects
  carry this branch, the way "activate only once each turn" is counted — so
  four stacked activations all count before the first resolves. A source
  that left the battlefield has a fresh count (CR 400.7).
- **`Modifier::CombatDamageCantBePrevented`** makes combat damage dealt by the
  matching creatures unpreventable. It overrides prevention effects and
  protection's prevention (CR 615.12, 702.16e).
- **`Effect::ProtectionFromChosenColor { duration }`** (Sejiri Steppe) asks
  the controller for a color as it resolves (`Pending::ChooseColor`). It then
  grants layer-6 protection from that color to the first target for
  `duration`.

### Pieces added for Maik's deck, second round (29.09.2026)

Choosing modes:

- **`AbilityDef::ModalSpell { modes, choose }`.** `choose` is a `ModeCount`
  saying how many modes are chosen (CR 700.2):
  - `ModeCount::ONE` is "Choose one —". Every modal spell before Farewell
    has it.
  - `ModeCount::TWO` is "Choose two —".
  - `ModeCount::ONE_OR_MORE` is "Choose one or more —", and also what spree
    means (CR 702.172a).

  A spell that chooses several is cast as one set of modes
  (`CastModeKind::Modes(bits)`, bit `i` for mode `i`, no mode twice,
  CR 700.2d). The chosen modes happen in printed order (CR 608.2c),
  whatever order they were picked in. At most two chosen modes may say
  "target": the first takes the spell's first instance of the word, the
  second its second (CR 700.2c, 115.3). The second may name objects only,
  and no mode of such a spell may print `second_targets` of its own.
  `lints::modes_fault` holds all of this.
- **`SpellMode::additional_cost`** is the cost printed before a mode:
  spree's "+ {1} —" (CR 700.2h). It is added to the card's cost when the
  mode is chosen. It is not an alternative cost, so a spell cast without
  paying its mana cost still pays it (CR 118.9d). It never goes with
  `cost_override` (overload), and only on a spell that chooses several.
  Codegen reads the "+ {cost} —" lines as that card's list of modes, the way
  it reads bullets.

Effects:

- **`Effect::ExileAll { filter }`** is "Exile all [permanents]" (Farewell).
  Nothing is targeted.
- **`Effect::ExileMostVotedNotControlledByYou { filter }`** gathers one legal
  vote per player in turn order, starting with the resolving controller. These
  are choices during resolution, not targets. Every matching permanent tied for
  the most votes is exiled, including all first places in a tie; a player with
  no legal ballot is skipped. Each voter is asked `ChoicePrompt::Vote`, and
  each ballot is announced as it is cast (CR 608.2d): journaled as
  `GameEvent::Voted`, told in every seat's log, and carried in every view's
  `ballots` while the next player decides (`Engine::ballots`).
- **`Effect::ExileAttackingForThenMaySearchBasicLands { player }`** exiles all
  attacking creatures the chosen player controls, then offers that player up to
  one basic land per creature that actually reached exile. The finds enter
  tapped together and that player shuffles after an accepted search, including
  a search for zero. Declining searches and shuffles nothing. Other attackers,
  nonattackers and the caster's creatures are untouched.
- **`Effect::ChooseYoursThen { filter, then }`** is "Choose a creature you
  control. It …" (Final Showdown). The choice is made as the effect
  resolves (CR 608.2d), is not a target, and must be made if it can be.
  Inside `then`, `Filter::This` is the chosen permanent. With nothing to
  choose, nothing happens (CR 609.3). `then` holds only effects that ask
  nothing, which is `lints::chosen_then_fault`; today that means
  `CreateContinuousEffect`.
- **`Effect::DealDamageDivided { amount }`** announces a distribution before
  a spell's costs are paid (CR 601.2d), or as a triggered ability is put on
  the stack (603.3d). `DivisionAmount::Fixed(n)` supplies a printed total;
  `DivisionAmount::XPlus(offset)` supplies X plus the fixed offset, saturating
  on overflow; `XDoubleFrom(threshold)` supplies X, doubled when the announced X reaches
  the threshold; `Counted(&amount)` is a total the game counts as the targets
  are chosen ("damage equal to its power", "X, where X is the number of lands
  you control"), read off the source as it last was if it is gone, and never
  again after that. Only an amount known then may stand there
  (`Amount::known_when_damage_is_divided`), and its requirement is "any number
  of targets", since the count may be none. "8 damage divided as you choose
  among X target creatures" is `Fixed(8)` with `TargetReq::x_targets`: the
  engine offers no X above the damage. Each chosen target gets at least one; target-count offers
  respect the available total, including X = 0. Zero targets ask no question.
  `NumberPrompt::DivideDamage` identifies an exact object or a player. The
  last target takes the remainder. Illegal targets lose their shares without
  redistribution (608.2b); copies preserve all shares, including when a new
  player target replaces an object or vice versa (707.10, 115.7f).
  A trigger divides among permanents first and then players, in seat order,
  as a spell and an activation do. One ability divides once; a trigger's total
  is printed or counted, never an announced X. The division stands at the top
  of the list, or behind what is settled or left open when it is announced
  (`Effect::announces`): in a branch of `Effect::IfKicked` ("if this spell was
  kicked, it deals 10 damage divided … instead", with `kicked_targets` where
  the kicked spell has other targets, and a different total with the same
  targets otherwise), behind a "you may" or behind a price paid on resolution
  ("you may sacrifice an artifact. If you do, …"). The targets and shares are
  announced all the same, and lost where the price is not paid. A reader of an
  effect list finds the division with `Effect::announced_division`; the lint
  refuses it anywhere else.
  A delayed or reflexive trigger ("when you do, it deals 5 damage divided …")
  is asked the same way as it goes on the stack. A triggered ability may
  instead divide among its *second* group of targets, inside
  `Effect::WithSecondTarget` ("and distribute two +1/+1 counters among up to
  two other target creatures"); its first requirement then has at most one
  target, and only one of the two groups divides.
- **`Effect::PreventDamageDivided { amount }`** is "prevent the next 5 damage
  that would be dealt this turn to any number of targets, divided as you
  choose" (Remedy): announced as `DealDamageDivided` is, and on resolution one
  shield of its share on each target that is still legal (CR 615.7). It is
  asked with `NumberPrompt::DivideDamage`, which does not say that the damage
  is prevented; the client and the seats read that off the card
  (`baylee_client_core::division`).
- **`Effect::Discover { mana_value }`** is discover N (Trumpeting
  Carnosaur, CR 701.57a). The cast is offered after the resolution, before
  anyone gets priority. A modal spell cast this way picks its mode, and a
  spree spell pays its mode costs.
- **`Effect::RevealTopOnePerType { count }`** (Atraxa, Grand Unifier) asks
  one question per card type among the revealed cards (CR 205.2a).
- **`Effect::MayDoOnceEachTurn { effects }`** is "You may …. Do this only
  once each turn." (The Reaper, King No More). Only a yes uses the turn's
  go, and once it is used the ability doesn't trigger again that turn under
  the same controller (CR 603.2h, from rules revision 6). Write it as an
  instruction of the ability itself, never inside another one.
- **`Effect::NthResolutionThisTurn { effects }`** runs the nth effect on
  the ability's nth resolution this turn (Omnath, Locus of Creation).
- **`Effect::IfTargetMatches { filter, then }`** is "… target … if it's
  [filter]" (Prismatic Ending). It is not a targeting restriction.
- **`Effect::OwnerPutsOnTopOrBottom { target }`** (Subtlety): the owner,
  not the controller, picks the end of the library.
  `OwnerPutsSecondFromTopOrBottom` (Temporal Cleansing) is the same with one
  card left above it. It asks the same question; the client and the
  language-model seat take the other words from the resolving object
  (`interaction::puts_second_from_the_top`).
- **`Effect::ExileIfDiesThisTurn { target }`** (Mawloc) is a replacement
  effect on that object for the rest of the turn. The reader writes it from
  `ReplaceDyingDefined$ Targeted` on any line with an object target
  ("if that creature would die this turn, exile it instead"), and
  `ThisTargetedCard.Creature` inside `IfTargetMatches { CREATURE }`
  (Disintegrate's "if it's a creature"). `Remembered` ("a creature dealt
  damage this way") is refused: it asks whether damage was dealt.
- **`Effect::CantBeRegeneratedThisTurn { target }`** (Disintegrate) is "it
  can't be regenerated this turn" (CR 701.19c): a shield on that object
  still stands and saves nothing, for the rest of the turn and that object
  only. "Destroy … It can't be regenerated" is `destroy_no_regen`, not
  this. The reader writes it from an `Effect` whose one static is
  `CantRegenerate` on what it remembers, the line's target.
- **`Effect::DamagedThisWayCantBeRegenerated`** is "creatures dealt damage
  this way can't be regenerated this turn". It marks the exact creature
  recipients of positive damage actually dealt by the resolving source in
  this resolution, after prevention and redirection. It does not mark a
  prevented target, another source's damage, or a later incarnation of a
  recipient, and its prohibition expires at cleanup.
- **`Effect::GraveyardAllToHand { filter }`** (Garna, the Bloodflame)
  returns every matching card in your graveyard. Nothing is targeted.

Triggers, reflexive events and amounts:

- **`Effect::BecomeCopyUntilYourNextTurn { subject, original, .. }`** is
  `Effect::BecomeCopy` with the other length cards print. It ends as the next
  turn of the ability's controller begins, whoever controls the permanent. A
  copy "until end of turn" over it uncovers it again; a copy for good ends it.
  `CopyMod::SetSubtypes` is for "and he's a legendary Human creature", which
  leaves no other subtype (CR 205.1a).
- **`Effect::BecomeCopyWhile { subject, original, original_is_second_target,
  tie, mods }`** is a copy that lasts as long as something else goes on
  (CR 611.2b): until this leaves the battlefield (Secret Invasion), while this
  remains attached to it (Blade of Shared Souls), while the creature copied
  remains tapped (Zygon Infiltrator). If that is already over as the effect
  begins, nothing becomes a copy. `BecomeCopy` is for turns.
- **`Effect::SkipNext { player, part }`** skips a part of a turn once
  (CR 614.10): the next untap or draw step, every combat phase of the next
  turn, or the next combat phase this turn. Two of them skip two steps. A step
  that a static ability skips anyway uses none of them up.
  `Effect::SkipNextCombatPhase` keeps its own count.
- **`Trigger::BecomesAttached { what, to }`** is "whenever this Equipment
  becomes attached to a creature", "whenever an Aura becomes attached to this
  creature": by moving there or by entering attached (CR 701.3), never by
  being attached again to what it is on. "That creature" is `EventObject`.
- **`Trigger::LifeFirstTimeEachTurn { who, loses }`** is "whenever you gain
  life for the first time each turn", or lose some. It asks the turn's own
  record, so a permanent that came later does not take the second gain for the
  first; of two gains at once, one is the first.
- **`ThisWay::GreatestRevealedManaValue`** is the greatest mana value among
  the cards this resolution revealed, whoever revealed them, and zero if none
  was ("X is the greatest mana value among cards revealed this way").
- **`Amount::EventCountersTotal`** counts all counters on the event's object, as it
  last was: "draw a card for each counter on it" of a creature that died.
- **`Amount::TotalToughnessAmong(&filter)`** adds up toughness, as
  `TotalPowerAmong` does power, and is never below 0 (CR 107.1b).
- **"Exile all … until this leaves the battlefield"** is no instruction of its own:
  `RepeatEachObject` over what the filter names, with `ExileLinked` and
  `ExileUntil::SourceLeavesBattlefield` for each of them.
- **`Amount::EventCounters(kind)`** counts the counters of one kind on the
  event's object, which inside `Effect::ForEachTarget` is that target: "target
  planeswalker you control deals damage equal to its loyalty to …".
  One that has left is read as it last was (CR 608.2h).
- **`Amount::EventLastToughness`** reads a departed permanent's last battlefield
  toughness from the triggering event, clamped at zero. Creature Bond pairs it
  with `Trigger::Dies(&Filter::AttachedToBySource)` and untargeted
  `TargetSpec::Player(PlayerRel::ControllerOfEvent)`. Departure events retain
  controller, toughness and attachments before any later move can erase them;
  the queued trigger and stack ability carry their own copy. The controller
  relation prefers this captured controller over the object's current owner or
  controller. Damage still goes through ordinary prevention and is sourced by
  the Aura, not the dead creature.

- **`Trigger::CycledThis`** is "When you cycle this card" (CR 702.29c).
  What counts as cycling is `AbilityDef::is_cycling`: instant-speed
  activations from the hand whose cost discards the card itself and whose
  effect draws one card (CR 702.29a) or searches the library for one card into
  hand (typecycling, CR 702.29e-f).
  Sorcery-speed transmute (CR 702.53a) is excluded.
  Where the cycling cost has an {X}, `Amount::EventAmount` is that X
  (CR 107.3e): in the effects, in a target's filter and in the number of
  targets.
- **`Trigger::Cycled { by, filter }`** is "Whenever [a player | you | an
  opponent] cycles a [matching] card" (CR 702.29a, CR 702.29f), evaluated on
  the battlefield against `by` (`PlayerRel`) and the cycled card's
  characteristics (`filter`).
- **`Trigger::DealsCombatDamageToOpponent(filter)`** (Questing Beast)
  carries the player and the amount on the trigger. **`Amount::EventAmount`**
  is "that much".
- **`Trigger::DealsDamageToOpponent(filter)`** is the same with any damage,
  combat or not (Hypnotic Specter: "whenever this creature deals damage to
  an opponent, that player discards a card at random", `PlayerRel::DamagedPlayer`).
- **`Trigger::DealsDamageToObject { source, recipient }`** is "whenever a
  [source] deals damage to a [recipient permanent]", combat or noncombat.
  Both filters are checked at the event, positive actual damage is required,
  and `TargetSpec::EventObject` names the damaged permanent. Separate source /
  recipient damage happenings trigger separately, including in one combat step.
- **`Trigger::DealtDamage(filter)`** is "whenever [a permanent] is dealt
  damage" (Fungusaur). All combat damage in a step is dealt at once
  (CR 510.2), so a creature blocked by three triggers it once (CR 603.2c);
  every other damage event triggers it once, and prevented damage never.
  `TargetSpec::EventObject` is the damaged permanent's event incarnation;
  `Amount::EventAmount` is the damage it received, summed across sources
  for simultaneous combat damage and retained even when that damage kills it.
- **`Trigger::DealtDamageFirstTimeEachTurn(filter)`** is `DealtDamage` "for
  the first time each turn" (Hercules, Olympian Hero): not when that permanent
  was dealt damage earlier in the turn, whether or not this ability was there
  to see it.
- **`Trigger::GroupDealsCombatDamageToPlayer(filter)`** is
  `OneOrMoreDealCombatDamageToPlayer` for an ability that goes on about "each
  of those creatures" (Heroes in a Half Shell): the matching creatures that
  dealt that player damage in the event are the found objects, read with
  `RepeatEachObject { zone: ZoneSel::Battlefield, filter: &Filter::Any,
  only_found: true, then }`.
- **`Trigger::DealtCombatDamage(filter)`** is the combat-only form of
  `DealtDamage` (Pious Warrior). It fires once per damaged permanent for a
  step's combat damage, with the same event object and summed
  `Amount::EventAmount`; noncombat and fully prevented damage do not trigger it.
- **`Trigger::PlayerDealtDamage(rel)`** is "whenever you're dealt damage"
  (Living Artifact, Lich), the player's side of `DealtDamage`: once for a
  step's combat damage to that player and once for every other damage
  event. "That many" is `Amount::EventAmount`, which for combat is the
  step's whole total to that player, not the first attacker's share.
- **`Trigger::DealsNoncombatDamageToPlayer { source, player }`** is
  "whenever a source you control deals noncombat damage to an opponent"
  (Chandra's Incinerator), and with `Filter::Any` "whenever an opponent is
  dealt noncombat damage" (Chandra's Spitfire). Only the combat damage step
  deals combat damage (CR 120.2a), so an attacker's own ability is heard.
  `TargetSpec::EventObject` is the source, a spell included,
  `PlayerRel::DamagedPlayer` the player and `Amount::EventAmount` the amount.
  It triggers once for each source and each player it damages.
- **`Trigger::PlayerDealtNoncombatDamage(rel)`** is the same half of
  `PlayerDealtDamage` (Wildfire Elemental), for a sentence that names no
  source.
- **`Trigger::DealsCombatDamageToPlayerOrBattle(filter)`** is "whenever
  [a creature] deals combat damage to a player or battle" (Deeproot
  Wayfinder). Damage to a planeswalker is not heard; that is
  `DealsCombatDamageToPlayerOrPlaneswalker`.
- **`Trigger::SpellCast`** with **`Filter::FirstMatchingSpellThisTurn(&spell)`**
  beside the same `spell` filter is "whenever you cast your first enchantment
  spell each turn" (Tuvasa the Sunlit). Both filters name the caster
  (`ControlledByYou`); a spell cast before the permanent arrived counts, and
  one that does not match uses nothing up. "Your first spell" and "your first
  noncreature spell" keep `NthSpellCast` and `FirstNoncreatureSpellCast`.
- **`ReflexiveEvent::ExiledThis`** is "You may exile it. When you do, …"
  (The Balrog of Moria). The action is `Effect::ExileSource`.

Targets:

- **`TargetSpec::OpponentOrObject(filter)`** is "target opponent or
  [filter]" (Ravager of the Fells).
- **`TargetSpec::ObjectOfFirstTargetsPlayer(filter)`** is a second instance
  of "target" limited to the player the first instance named. It is
  written only as `second_targets`, which triggered abilities now have too.
- **`TargetSpec::ObjectOfEventPlayer(filter)`** is "target [filter] that
  player controls", where that player is the one the event dealt damage to
  (Questing Beast).
- `TargetSpec::ObjectControlledBy(filter, player)` is what the engine binds
  those two to. It is never written on a card.

Filters, conditions, modifiers and durations:

- **`Filter::PutIntoGraveyardThisTurn`** (Garna).
- **`Filter::HasCounter(kind)`** (The Reaper). For a permanent that just
  left the battlefield it reads the counters it had as it left
  (CR 603.10a).
- **`Filter::CmcAtMostColorsSpent`** is converge's count (Prismatic
  Ending).
- **`Condition::XAtLeast(n)`** is "if X is N or more", read off the
  source's announced X.
- **`Modifier::ModifyPTPerGraveyardCard { filter, p, t }`** (Fiend
  Artisan) is layer 7c.
- **`Duration::WhileYouControlSource`** is "for as long as you control this
  creature" (Extraction Specialist, CR 611.2b).

### Pieces added for the friends' decks, last round (29.09.2026)

- **`Effect::TapAll { filter }`** is "Tap all [permanents]" (Cryptic
  Command's "Tap all creatures your opponents control", with
  `Filter::OPPONENT_CREATURE`). Nothing is targeted, so hexproof does not
  stop it; a permanent already tapped stays as it is (CR 701.26a). Cryptic
  Command is `ModeCount::TWO`: a pair of its four modes, each pair at the
  card's own cost.
- **`Effect::ExileTopMayCast { who }`** is "exile the top card of [who]'s
  library. Until end of turn, you may cast that card" (Ragavan, Nimble
  Pilferer). The card goes to its owner's exile face up, and the controller
  holds a cast-only `PlayPermission` for it: a spell is cast at its own
  price and timing, and a land is neither played nor cast (CR 601.1a,
  305.9). Nothing is targeted.
- **`PlayerRel::DamagedPlayer`** is "that player" of a trigger on damage
  dealt to a player (`Trigger::DealsCombatDamageToPlayer` and its
  siblings): the seat the damage went to, read off the triggered ability.
  At a table of three it is the one Ragavan hit, not "an opponent".
- **`PlayerRel::EventPlayer`** is "that player" and "they" of a trigger on a
  player's event (07.10.2026): who drew (Sheoldred, the Apocalypse's
  "whenever an opponent draws a card, they lose 2 life"), who cast the spell
  (Rhystic Study's "unless that player pays {1}"), who played the land,
  cycled, discarded, whose life changed, whose pool the mana went to, or who
  was dealt the damage (there it is the same seat as `DamagedPlayer`). The
  trigger's relation says whose events count; this names the one whose
  event it was. Never write `PlayerRel::Opponent` or `EachOpponent` for
  "they": heads-up it is the same seat, at a table of four it drains or asks
  every opponent (Sheoldred) or the first in seat order (Rhystic Study).
  `PlayerRel::ControllerOfEvent` stays "that player" for an event about an
  *object*: the controller of the creature that died (Massacre Wurm) or of
  the land tapped for mana (Manabarbs).
- **`FaceDef.dash: Option<ManaCost>`** is "Dash [cost]" (CR 702.109a). The
  cast offers `CastModeKind::Dash` beside the mana cost, from wherever the
  card may be cast. The engine writes the rest: the permanent the spell
  becomes has haste, and a delayed trigger returns it to its owner's hand at
  the beginning of the next end step, if it is still that permanent (a
  blinked or bounced one is a new object, CR 400.7). No card writes the
  haste or the return. `Condition::DashCostPaid` is what that trigger asks;
  no card prints it.
- **`FaceDef.blitz: Option<Cost>`** is "Blitz [cost]" (CR 702.152a), including
  both mana and non-mana cost parts (e.g. `PayLife`). Cast as
  `CastModeKind::Blitz`, the permanent the spell becomes has haste, gains
  "When this permanent dies, draw a card", and is sacrificed at the beginning
  of the next end step if it is still that permanent (`Condition::BlitzCostPaid`).
- **`FaceDef.escape: Option<Escape>`** is "Escape—[mana], Exile [N] other
  cards from your graveyard" (CR 702.138a): `Escape { cost, exile }`, the
  shape every printed escape cost has. From its owner's graveyard the cast
  offers `CastModeKind::Escape` once the mana is affordable and at least
  `exile` other cards lie there; the cast then asks which, as
  `ChoicePrompt::CostExile` with `min == max == exile`, and exiles them after
  the mana is paid. Beside a graveyard permission (Muldrotha) the mana cost is
  offered too, as `Normal`. From a hand nothing changes.
- **`Condition::Escaped`** is "unless it escaped" and "if it escaped"
  (CR 702.138b): the source is the spell cast with escape or the permanent
  it became. A blinked or bounced one is a new object (CR 400.7) and did not
  escape. Uro's "sacrifice it unless it escaped" is
  `IfCondition { condition: Escaped, then: &[], otherwise: &[SacrificeSelf] }`
  on an enters trigger. "Escapes with" counters (CR 702.138c) are not
  written yet.

### Pieces added for Limited Edition Alpha (30.09.2026)

- **`PtCount::OnBattlefield(&filter)`** counts every permanent on the
  battlefield the filter matches, whoever controls it: Plague Rats' "the
  number of creatures named Plague Rats on the battlefield", beside
  `YouControl`'s one side of the table.
- **`Effect::UntapAll { filter }`** and **`Effect::RegenerateAll { filter }`**
  are `TapAll`'s mirror and a regeneration shield (CR 701.19a) on every
  permanent the filter matches as the effect resolves, targeting nothing.
  An Aura's "untap enchanted creature" (Instill Energy) and "regenerate
  enchanted creature" (Regeneration) name the host through
  `Filter::AttachedToBySource`.
- **`Condition::BattlefieldCount(&filter, n)`** and
  **`BattlefieldCountAtMost(&filter, n)`** are `ControlCount` and
  `ControlCountAtMost` over the whole battlefield: Pestilence's "if no
  creatures are on the battlefield" is `BattlefieldCountAtMost(&CREATURE, 0)`.
- **`Filter::ControlledByActivePlayer`** matches what the player whose turn
  it is controls (CR 102.1): Karma's "the number of Swamps they control", at
  the beginning of each player's upkeep. It is not a relation to "you".
- **`Filter::CmcExactlyX`** is "mana value X" read off the source's
  announced X, where `CmcAtMostX` reads "X or less" (Spell Blast). X is
  announced before targets are chosen (CR 601.2b, 601.2c), so the target
  menu is the objects of the X just announced; the cast is offered while
  any X would find one.
- **`Effect::PlayerMayPayManaOr { player, cost, effect }`** and
  **`PlayerMayPayManaThen { player, cost, effects }`** are `PlayerMayPayOr`
  and `PlayerMayPayThen` with a printed price that has colour in it:
  Phantasmal Forces' "sacrifice it unless you pay {U}" (`cost: mana!("{U}")`),
  Force of Nature's `{G}{G}{G}{G}`, Farmstead's "you may pay {W}{W}. If you
  do, …". "Unless" means "may pay; if they don't" (CR 118.12a), and the
  question is put and paid exactly as the generic tax's, CR 605.3a window
  included; only the pool that can pay differs, since two red do not pay
  `{U}`. Generic prices stay on the `Amount` pair: that price may be known
  only as the ability resolves (Esper Sentinel), a printed colour never is.
- **`Effect::TapAllOf { who, filter }`** is `TapAll` over the permanents the
  players in `who` control as it resolves: Mana Short's "tap all lands target
  player controls" is `TapAllOf { who: PlayerRel::Chosen, filter:
  &Filter::LAND }` beside `targets = Some(TargetReq::one(TargetSpec::AnyPlayer))`.
  The player may be targeted; the permanents are not.
- **`Effect::LoseUnspentMana { who }`** empties each named player's mana pool
  (CR 106.4: "the player is said to lose this mana"), all of it, including
  mana an effect lets stay as steps end: the effect empties the pool, not
  the end of a step.
- **`Effect::AddManaFor { who, color, amount }`** is fixed mana in the pool
  of each player `who` names, who need not be the ability's controller:
  Gauntlet of Might's and Wild Growth's "its controller adds an additional
  {R}" (`who: PlayerRel::ControllerOfEvent` under `TappedForMana`). It is
  mana like `AddMana`'s otherwise, so a trigger that makes it with no target
  is a mana ability.
- **`Trigger::BecomesTapped(filter)`** is any permanent the filter matches
  becoming tapped, for any reason: City of Brass's `Filter::This`, Lifetap's
  "a Forest an opponent controls", Psychic Venom's enchanted land. The
  tapped permanent is the event's object: `PlayerRel::ControllerOfEvent` is
  "that land's controller".
- **`Trigger::BecomesTappedFirstTimeEachTurn(filter)`** is the same event,
  but only the first time in a turn that this one permanent becomes tapped
  (Captain America, Living Legend). Each permanent is counted for itself,
  whoever taps it and whether or not the trigger's source was there; one
  that left and came back is a new object (CR 400.7) and starts again.
- **`Trigger::ExiledFromLibraryBy { by, whose }`** is "whenever a spell or
  ability `by` controls causes one or more cards to be exiled from `whose`
  library": once for each player whose cards were exiled together, with exactly
  those cards found, one that the same resolution moved on from exile among
  them. Two instructions in a row in one resolution count as together, as for
  every "one or more" trigger. A cost is nothing an ability causes as it
  resolves. "You may play those cards" is
  **`Effect::GrantFoundExilePermission(permission)`**, on each of them that is
  still the same object in exile (The Madcap Jester).
- **`Effect::ToggleTapTarget`** taps each untapped target and untaps each
  tapped one. "Tap or untap target permanent" is `MayDo { effects:
  &[Effect::ToggleTapTarget] }` (Twiddle), with or without a printed "may":
  only an untapped permanent can be tapped and only a tapped one untapped
  (CR 701.26a, 701.26b), so one of the two choices always does nothing and
  choosing it is declining. The yes or no is asked as the effect resolves,
  which is when the printed choice is made; a pair of modes would ask it on
  casting.
- **`Effect::ToggleTapAll { filter }`** is the untargeted, simultaneous whole-
  battlefield form: capture every matching permanent and its old tapped state
  once, then untap the tapped ones and tap the untapped ones. An object newly
  untapped by this effect is not considered again by its tapping half.
- **`Effect::DiscardHand { who }`** is "each player discards their hand"
  (Wheel of Fortune): every card of each named hand, nobody choosing, each
  journaled as a discard of its own.
- **`Effect::ShuffleIntoLibrary { who, hand, graveyard }`** moves each named
  player's hand and/or graveyard into their own library, then each of them
  shuffles (Timetwister's "each player shuffles their hand and graveyard
  into their library"; "target player shuffles their graveyard into their
  library" is `who: PlayerRel::Chosen, hand: false, graveyard: true`). A
  commander among the cards is asked about first (CR 903.9b).
  `ShuffleGraveyardIntoLibrary` is yours alone and older.
- **`Effect::ShuffleLibrary { who }`** shuffles each named library: Natural
  Selection's "you may have that player shuffle" is `MayDo { effects:
  &[Effect::ShuffleLibrary { who: PlayerRel::Chosen }] }`.
- **`Effect::ReorderTopLibraryOf { who, count }`** is `ReorderTopLibrary`
  on another player's library: the ability's controller looks at the top
  `count` cards of the first player `who` names and orders them (Natural
  Selection). Seeing them is the question's entitlement, as for a scry of
  another library.
- **`Modifier::AttacksEachCombat`** is "attacks each combat if able" (CR
  508.1d): `static_ability!(Filter::This, Modifier::AttacksEachCombat)` on
  Juggernaut, and the same modifier in an until-end-of-turn
  `CreateContinuousEffect` for a grant. It is a modifier and not a keyword
  bit, so a creature that loses its abilities keeps what another permanent
  gave it. The engine refuses a declaration that leaves out a creature that
  must attack and could.
- **Blocks** (CR 509.1a, 509.1c) are four rules modifiers.
  `Modifier::CanBlockAdditional(n)` is "can block `n` additional creatures
  each combat" (Two-Headed Giant of Foriys, `n = 1`; two such effects add
  up), `Modifier::CanBlockAnyNumber` is "can block any number of
  creatures". `Modifier::MustBeBlockedByAllAble` is Lure's "all creatures
  able to block enchanted creature do so", on the attacker:
  `static_ability!(Filter::And(&[Filter::CREATURE,
  Filter::AttachedToBySource]), Modifier::MustBeBlockedByAllAble)`.
  `Modifier::BlocksEachAttackerIfAble` is "blocks each attacking creature if
  able", on the blocker. Blaze of Glory grants the last two to its target
  until end of turn, as two `Effect::continuous(&Filter::This, …)`.
- **`Filter::ControlledByDefendingPlayer`** is "[a creature] defending player
  controls": during combat, an opponent of the active player's (CR 506.2,
  802.2); outside combat nothing matches. The client's target preview reads
  it in a duel only, as it does `ControlledByOpponent`.
- **`Modifier::CantAttackUnlessDefenderControls(&filter)`** is "can't attack
  unless defending player controls [filter]" (CR 508.1c): Sea Serpent's and
  Pirate Ship's Island. The filter is asked of the permanents of the player
  the creature would attack, so an Island of your own does nothing.
- **`Modifier::CantAttackUnlessYouControlMoreCreaturesThanDefender`** and
  **`Modifier::CantBlockUnlessYouControlMoreCreaturesThanAttacker`** are
  Goblin Goon's and Mogg Toady's two comparative restrictions (CR 508.1c,
  509.1b). The effect's controller must control strictly more creatures than
  the chosen defending player or the particular attacker's current controller;
  a tie is illegal. Every controlled creature counts, including one not being
  declared, and a planeswalker's controller is its defending player.
- **`Trigger::State(&condition)`** is a state trigger (CR 603.8): "When you
  control no Islands, sacrifice this creature" is
  `triggered!(Trigger::State(&NO_ISLANDS), &[Effect::SacrificeSelf])` with
  `static NO_ISLANDS: Condition = Condition::ControlCountAtMost(&ISLAND, 0);`
  above the literal (a named static, because the condition borrows a filter
  static and a promoted temporary may not). The condition is the trigger's,
  never `condition = Some(…)`: that is an intervening "if" (CR 603.4), asked
  again as the ability resolves, and a state trigger is not. It triggers
  whenever the condition holds for its controller and the ability is neither
  waiting to go on the stack nor on it.
- **Windows in the turn** (CR 506.8) are `Condition`s. On an activated
  ability, `condition = Some(…)` as always; on a spell,
  `spell!(effects, condition = Some(…))` is "cast this spell only [when]".
  `Condition::BeforeStep(StepKind::CombatDamage)` is "only before the combat
  damage step" (Berserk); "only during an opponent's turn, before attackers
  are declared" is `Condition::All(&[Condition::OpponentsTurn,
  Condition::BeforeStep(StepKind::DeclareAttackers)])` (Siren's Call,
  Nettling Imp); "only during your upkeep" is `Condition::All(&[
  Condition::YourTurn, Condition::DuringStep(StepKind::Upkeep)])`. `StepKind`
  names the steps a card can name: `Upkeep`, `Draw`, `CombatBegin`,
  `DeclareAttackers`, `DeclareBlockers`, `CombatDamage`, `End`. "Only during
  combat before blockers are declared" is `Condition::All(&[
  Condition::DuringCombat, Condition::BeforeStep(StepKind::DeclareBlockers)])`
  (Blaze of Glory).
- **`Filter::AttackedThisTurn`** is "attacked this turn": declared as an
  attacker this turn, as the object it is now (one put onto the battlefield
  attacking never attacked, CR 508.4). **`Filter::ControlledSinceTurnBegan`**
  is "its controller has controlled it continuously since the beginning of
  the turn" (CR 302.6's measure, asked of any permanent); beside
  `Filter::ControlledByActivePlayer` it is Nettling Imp's target. Both are
  history, so the house AI and the client's target preview refuse them.
- **`Effect::IfEventObjectMatches { filter, then }`** runs `then` when a
  delayed trigger's "that creature" ([`TargetSpec::EventObject`]) still is
  that object and matches `filter`: Berserk's `Effect::AtNextEndStep {
  effects: &[Effect::IfEventObjectMatches { filter:
  &Filter::AttackedThisTurn, then: &[Effect::destroy(TargetSpec::EventObject)]
  }] }`. It is `IfTargetMatches` for the event object.
- **`Modifier::ModifyPTHalfCount(count)`** is "+X/+Y, where X is half
  [count], rounded down, and Y is half [count], rounded up" (Aspect of
  Wolf), layer 7c like `ModifyPTPerCount`. "You" in the count is the
  static's controller: an Aura's "Forests you control" are the Aura's
  controller's, whoever controls the creature.
- **`PtCount::DefendingPlayerControls(&filter)`** counts what the defending
  player controls, for a creature that is attacking (CR 508.5): the player
  it attacks, or the controller of the planeswalker it attacks, also after
  that planeswalker has left (CR 506.4c keeps the creature attacking). It
  is 0 while the creature is not attacking. Declaring attackers and the end
  of combat re-project a permanent whose count this is
  (`GameState::board_state_changed`), so the count needs no condition to
  stay current. Keep the filter free of `ControlledByYou`: the count
  already names whose permanents it reads.
- **A P/T sentence that holds only "as long as" something is not
  characteristic-defining** (CR 604.3a's fifth criterion), even printed on
  the card: it is a layer 7b `SetPTToCount` static with a `condition`, and
  off the battlefield the card is its printed `*/*`, 0/0. Gaea's Liege is
  two of them, `SetPTToCount(YouControl(&FORESTS))` under
  `Condition::SourceMatches(&NOT_ATTACKING)` and
  `SetPTToCount(DefendingPlayerControls(&FORESTS))` under
  `SourceMatches(&Filter::Attacking)`: their conditions exclude each other,
  so their order never matters. `CharacteristicPT` stays for the
  unconditional printed `*/*`.

## Worked examples

A land with two basic land types must print its own mana ability. CR 305.6
grants one ability *per* basic type, and the engine's intrinsic shortcut
(`casting::intrinsic_mana`) can only return a single colour with no way to
ask which — so it declines any land with more than one, and such a land taps
for nothing at all unless the card supplies the choice itself:

```rust
abilities = &[mana_ability!(&[Effect::mana_choice(&[
    ManaColor::White,
    ManaColor::Black,
])])],
```

`baylee-cards`'s `a_land_with_two_basic_types_prints_its_own_mana_ability`
turns that into a build failure. A land with exactly one basic type (a plain
Swamp) may rely on the shortcut, though every basic in the pool prints the
ability anyway.

Ordinary mana production uses `Effect::AddMana`, which answers three independent
questions — which colors (`ManaSource`), how much (`Amount`), and what the
mana may be spent on (`ManaRestriction`). Card files say it through the
constructors, which read like the printed line:

```rust
Effect::mana(ManaColor::Green, 1)                      // Add {G}.
Effect::mana(ManaColor::Colorless, 2)                  // Add {C}{C}.
Effect::mana_choice(&[ManaColor::White, ManaColor::Black])  // Add {W} or {B}.
Effect::mana_of_any_color()                            // Add one mana of any color.
Effect::mana_combination(COLORS, Amount::Fixed(2))     // …in any combination of colors.
Effect::mana_commander_identity()                      // …in your commander's color identity.
Effect::mana_land_color(false)                         // …any color that a land an opponent controls could produce.
Effect::mana_land_type(true)                           // …any type that a land you control could produce.
Effect::mana_dynamic(ManaColor::Black, Amount::CountOf { .. })
Effect::mana_of_any_color().restricted(&FILTER, SpendRider::Uncounterable)
Effect::mana(ManaColor::Colorless, 1).when_spent(&FILTER, SpendRider::Uncounterable)
```

`restricted` is "Spend this mana only …": the mana pays for nothing its
filter does not match. `when_spent` is "When that mana is spent to cast …" /
"If that mana is spent on …" with no "only" before it (Path of Ancestry,
Boseiju, Who Shelters All): the mana is ordinary mana and pays for anything,
and only a spell the filter matches sets its rider off, once per unit spent
(CR 106.6, 106.6a; #232). A card printing a rider without "only" never uses
`restricted`: that is the defect #232 fixed, where Path of Ancestry paid for
almost nothing.

`SpendRider::Effects(&[…])` is "When you spend this mana to cast …, draw a
card": the effects are a delayed trigger of the player who made the mana, one
for each unit spent, and resolve above the spell. They name no target and say
nothing about the spell.

`SpendRider::HasteUntilEndOfTurn` gives the matching creature spell haste
through cleanup and follows that exact spell onto the battlefield. Use
`.when_spent(&Filter::CREATURE, SpendRider::HasteUntilEndOfTurn)` for Arena of
Glory: the mana can pay other costs, but those payments grant no haste. The
existing `SpendRider::Haste` grants haste indefinitely; choose the variant
that matches the printed duration.

`Effect::AddCombatMana { color, amount }` produces fixed-color ordinary mana
which survives step boundaries until the combat phase ends. Only the unspent
units from that instruction persist; they empty before the postcombat main
phase. Fire Nation Palace grants `Modifier::GrantTriggered` with
`Trigger::Attacks(&Filter::This)` and
`AddCombatMana { color: ManaColor::Red, amount: 4 }`,
using `Duration::UntilEndOfTurn` for the granted ability. The attack trigger
uses the stack; multiple granted instances trigger separately.

`Effect::mana(...).mana_until_end_of_turn()` keeps only that produced mana as
steps and phases end, until cleanup removes its retention flag (Birgi). It
preserves existing restrictions and spend riders, including when chained before
`restricted` or `when_spent`. Departure of the producer does not end retention.

`mana_land_color` and `mana_land_type` differ by one printed word, and the
word is a rule: colorless mana is a type of mana and not a color (CR 106.1a,
106.1b), so "any color that a land … could produce" never makes `{C}` and
"any type" does. Exotic Orchard and Fellwar Stone offered `{C}` across a
Wastes while the two were one constructor.

`mana_combination` is not decoration: "in any combination of colors" is one
color pick *per mana*, while a plain choice picks one color for the whole
amount. Harabaz Druid was written with the wrong one and paid X² mana. Its
`Amount` is the ordinary one and carries `Amount::X` as readily as a number:
the Time Spiral storage lands print "Add X mana in any combination of {W}
and/or {U}", where X is what their own `RemoveCounterSelfX` announced, and
`resolve::mana::add_mana` splits whatever the amount evaluates to into that
many picks of one.

`Effect::NoteActivationMana` notes the actual mana types paid for this
activation on the source's current permanent incarnation, keyed by the linked
abilities' rules acquisition. A later activation replaces only that acquisition's
mana mixture. Declining its optional exile deliberately preserves the previous
last-exile reference. `ManaSource::NotedActivationMana` then supplies the whole
noted mixture, including repeated types and colorless mana, without a color
choice; unlike ordinary sources, it supplies its own amount and distribution.

For Ice Cauldron, `ExileChosenFromHandWithSourceAndCast(&Filter::NONLAND)`
exiles the card with the source and grants `PlayLifetime::WhileExiled`: the
permission belongs to that exact exiled incarnation and lasts independently of
turn boundaries, but ends when it leaves exile. `ManaUse::LastLinkedExile`
restricts the noted mana to casting the source's last exiled card incarnation.
A same-named card, another exile incarnation, an activated ability, or any other
payment does not qualify. The cast permission and the mana restriction are
separate: leaving and re-entering exile does not revive either for the new
incarnation, while a new source permanent forgets its own note but does not
cancel the old exile's independent cast permission.

An amount with a **constant in front of it** is `Amount::Plus`, wrapping the
amount it offsets — Muscle Burst's "3 plus the number of cards named Muscle
Burst in all graveyards":

```rust
static COPIES: Amount = Amount::Plus {
    base: &Amount::CountOf {
        filter: &Filter::Named("Muscle Burst"),
        zone: ZoneSel::GraveyardAll,
    },
    offset: 3,
};
```

It saturates rather than wraps, because a count is a count. It is a wrapper
for the same reason the next one is: the offset is said once instead of
doubling every counting amount there is.

An amount that counts **downwards** is `Amount::Negated`, wrapping the amount
it negates:

```rust
Effect::PumpTarget {
    power: Amount::Negated(&Amount::CountOf {
        filter: &Filter::YOUR_ARTIFACT,
        zone: ZoneSel::Battlefield,
    }),
    // …and the same for `toughness`.
}
```

`Amount::NegX` and `Amount::NegXFixed` are the two negatives that came before
it, and each is a variant of its own magnitude; there is one `CountOf`, so a
card wanting its negative had nothing to write and Irradiate stayed a stub.
The wrapper says the sign once instead of doubling every amount there is.

Two things follow that a card file has to respect. **The sign is not in the
number**: `eval::amount` answers a magnitude, because the engine consumes one
at eighteen sites and seventeen of them are counting cards to draw or tokens
to make, where a negative has nothing to mean. Whatever reads a signed amount asks
`Amount::is_negative`, and never `matches!` on the negative variants — three
places did, and each would have read `Negated` as a bonus. **And it only
means anything where something asks.** Six of `Effect`'s twenty-two `Amount`
fields carry a sign anything reads — `SetPTFilter`, `PumpFilter` and
`PumpTarget`, through `power` and `toughness` — all three through
`resolve::counters::signed`. A
`Negated` in `DrawCards`, `GainLife` or `PlayerMayPayOr` compiles, claims
`Coverage::Implemented`, resolves, and does the *positive* thing:
`amount_sign_tests::every_negated_amount_in_the_pool_sits_in_a_field_that_reads_the_sign`
is what turns that into a build failure.

Fetchland (activated with composite cost + filtered search):

```rust
abilities = &[activated!(
    cost!(TapSelf, SacrificeSelf, PayLife(1)),
    &[Effect::SearchLibrary {
        filter: &LAND_TYPE_PAIR,
        finds: &[Find::BATTLEFIELD],
        optional: false,
    }]
)],
```

Note what is *not* written: this ability uses the stack, is activatable at
instant speed and functions on the battlefield, and all three are what the
rules already say. Only the cost and the effect are the card.

And note the one word that *is* the card. `Find::BATTLEFIELD` against
`Find::BATTLEFIELD_TAPPED` is the whole difference between the two families
of land that this example otherwise fits both of: a fetchland pays a life and
puts its dual in untapped, Evolving Wilds pays nothing but itself and puts a
basic in tapped. This snippet said `BATTLEFIELD_TAPPED` under the heading
"Fetchland" until four of the ten fetchlands in the pool had copied it
(`docs/history/2026-12-30-observed-faults.md` §54). `xtask validate` now
reads every `finds:` list against the printed "onto the battlefield tapped",
so the next one fails the gate rather than the game.

A search says *what* it looks for and *where* each find goes; the two rules
every printed search also obeys are derived, not declared, so a card cannot
get them wrong:

- **The library is always shuffled afterwards.** Of the 1015 printed
  searches in the scripts reference, three do not say "then shuffle", and all
  three empty the library instead.
- **A find is revealed** when the search is narrower than "a card"
  (`Filter::Any`) *and* at least one destination is hidden (hand, top of
  library). Mystical Tutor reveals; Demonic Tutor does not; a fetchland does
  not, because the battlefield is public anyway. The reveal is journalled as
  `GameEvent::Revealed` — it is what holds the searcher to the filter.

Rally trigger (filter "self or another Ally you control"):

```rust
use crate::filters::YOUR_ALLIES;

abilities = &[triggered!(
    Trigger::EntersBattlefield(&YOUR_ALLIES),
    &[Effect::gain_life(1)]
)],
```

The filter is shared rather than restated: the rally wording is "this
creature **or another** Ally", so the source is part of the match, and six
card files had each written that out. A seventh writing `Another` instead
would have been a silent rules bug in a card that still compiled.

Static anthem via layers (deregisters itself when the source leaves):

```rust
abilities = &[static_ability!(Filter::YOUR_CREATURE, Modifier::ModifyPT(1, 1))],
```

There is no layer here and no `cross_zone` either. The layer is derived
(CR 613.1 — see below), and the flag is gone: an effect that reaches past the
battlefield says so with a `Filter::InZone`, which is the only statement the
engine reads.

## Explicitly not supported yet (M3+)

This list is hand-kept, and it has a **measured counterpart**.
`data/card-refusals.tsv` carries 121 rows from the card batch of 4.–5.09.2026,
115 of them genuine refusals: each names the printed sentence, what the DSL
cannot express *in the DSL's own vocabulary*, and the nearest variant that
does exist. The batch tooling that wrote it (removed 20.10.2026) asked for those
two columns in that shape, and the shape of the answers is worth knowing
before reading them — `Effect` and `Filter` account for most of it, which is
the usual case rather than a surprise: what is missing is normally a variant
that cannot be *said*, not a subsystem that is absent.

It is a **snapshot with a date on it**, and the date is the point: the batch
read a DSL that has moved since. `EnterModifier::TappedUnlessCount` landed at
7b989538 on 10.09, five days after the batch, and **eight** rows here still
say "`EnterModifier` has no variant for count-based entry conditions" — which
was true when it was written and names a variant that exists today. Three of
the eight are the ones it reaches ("two or more basic lands", "two or more
other lands"); the other five are a *different* gap the row does not
distinguish, because `at_least` has no counterpart — three fastlands print
"two or **fewer** other lands" and two invert the sentence entirely ("*if* you
control two or more, this land enters tapped"). So a row is a lead and never a
worklist item: check that the variant it names is still absent, and read the
printed sentence rather than the row's summary of it. The list below is where
a blocker goes once it has been re-read.

The other half of the same question is measured continuously and needs no such
care. `cargo run -p xtask -- transcode-report` ranks what the *whole* script
corpus is refused for — 4619 of 33 826 read in full as of 18.09, with
`AlternateMode:` (887), `Charm` (619) and an unreadable value in `Pump` at the
top — computed against the DSL as it stands rather than as it stood. The
line under it says the same of the reference's **token** scripts (627 of 852,
and 41 of the 184 that print a rules line), because a token's abilities are
read by this same transcoder.

**Add `--stubs` when the goal is a card rather than the DSL.** That ranks the
same question over this pool's own unfinished cards — 640 of the 648 stubs
have a reference script — and it is a different list, not a shorter one:
`Charm` is 619 corpus-wide and 2 here, and the `DamageDone` trigger 443 and 1.
What actually holds this pool's stubs shut is `AlternateMode:` (89), a
`ChangeZone` with neither a target nor a `Defined$` (23) and `Effect` (22).

Three entries have left that list rather than shrunk, and each of them was a
sentence the DSL could nearly say. An unreadable `Mana` value was 29 until the
reader learned a counted amount and a combination — fourteen lands in one
commit, because what the entry stood for was four different sentences.
`Sacrifice` was 24 until the API was read at all: bare it is `SacrificeSelf`,
and with an `UnlessCost$` it is the Karoo sentence, which needed
`Effect::PlayerMayPayCostOr` to have a price a player pays by naming an
object. `cost 'Sac'` (11) and `cost 'tapXType'` (6) fell the same day and for
a smaller reason — `cost_expr` had learnt `Return<1/…>` and none of its three
siblings, though `cost_wizard` had answered all four since activation costs
were written. Twenty-seven lands came out of the three together. `Surveil` was
25 before all of that (22 cards) and `ETBReplacement` 31 before that (15). A
stub is by construction a card no reader could write, so corpus-wide progress
reaches none of them until one of *their* blockers falls.

Read one of those for **order** — whichever matches what the work is for —
and these 115 rows for what a specific sentence cannot say.

The 48 land implementations that same batch produced are **not** in the tree.
They were written against the flat `cards/` layout and the pre-taxonomy
macros, so every one of them collides with the file standing there today.
They are at the tag `archive/gemini-batch`, to be read as a reference when
those cards are taken up — and taking them up is worth doing *after* a DSL
change rather than before, or they are written twice.

Landed since the freeze (no longer blockers): MDFC face casting, miracle,
delve, convoke, flashback grants, protection (damage/target/block),
until-EOT layer-1 copies, extra turns, lifelink counters, search locks,
no-max-hand-size, damage prevention, choose-a-type, ward, monarch,
spell-copy target re-choice, sideboard / outside-the-game access.

**And thirteen more, which is why this list is read against the pool and not
believed.** It carried fourteen entries until 22.09.2026, and each was
checked that day the one way a hand-kept list can be: by opening the card it
names and reading its `coverage` and its `// NOT SUPPORTED:` lines. Thirteen
of the fourteen named a card that is `Coverage::Implemented` today — Mox Opal
carries the metalcraft condition the entry said could not be written, Urza's
Saga its chapters, Mirrorhall Mimic its disturb, Chromatic Lantern its land
grant, Venser his emblem's trigger, Opposition Agent the real search
takeover rather than the lock the entry described, and Path of Ancestry,
Padeem, Reflections of Littjara, Wizard Class, City of Brass, Everybody
Lives! and the daybound villagers the rest of it. Only battles survived, on
the strength of Invasion of Ikoria then being a stub; they have since been
built too, that card among them.

That is not a bookkeeping slip, it is the expensive kind of stale. This file
is handed verbatim to every card lane as its contract, so a sentence here
saying a mechanic cannot be written is a sentence that makes a model write
`Coverage::Partial` — or refuse the card — for a rule the engine has had for
weeks. A list of what the DSL cannot say has to be re-read against the DSL,
and an entry is cheap to check: it names a card, and the card says.

What is genuinely absent today:

- Stickers and attractions.
- Subgames, and ante.

And one thing this list used to call absent that is not absent but is a
footgun: **multiplayer**. `PlayerRel::Opponent` takes the *first* opponent —
the whole answer at a duel, and an unannounced choice at three seats or more,
which `resolve`'s own comment says where it takes `.first()`: "a duel
assumption and is wrong at a bigger table; the fix is a `Pending` and not an
index." A card whose printed sentence is "an opponent" of your choosing
writes `PlayerRel::Chosen`, which asks through `Pending::ChoosePlayer`;
`Opponent` is for a sentence where no choice is announced.

When you hit one of these: implement everything expressible, then
`Coverage::Partial("…")` + `// NOT SUPPORTED:` on the specific line. When
you hit a sentence this file says is impossible and the card it names looks
finished, **believe the card** — and say so, so this list can lose another
entry.


### Private hand inspection

`Effect::LookAtChosenHand` inspects the player selected by the ability's target
requirement (`TargetReq::one(TargetSpec::AnyPlayer)` for Glasses of Urza).
Resolution suspends on `ChoicePrompt::LookAtHand`, offered to the controller with
zero selections required and zero allowed. An empty acknowledgement resumes it.
No public reveal event is emitted and no card changes zones. The host exposes the
hand only through the deciding seat's temporary `looking_at`; acknowledgement
removes that access. Protocol 9 adds the prompt. Clients show the cards without
selection marks, a selection tally or a duplicate Cancel button.


### An opponent chosen on entry

`EnterModifier::ChooseOpponent` asks the controller to choose among their living
opponents. It is an entry choice, not targeting. The answer is retained as the
permanent's `chosen_opponent`, survives a control change and clears when it leaves
the battlefield. `Trigger::StepBeginChosenOpponent { step }` observes only that
seat's step. Black Vise uses the active player for its upkeep effect, so removing
the source after the trigger has stacked does not lose the affected player.

`ZoneSel::HandActivePlayer` counts the current active player's hand.
`Amount::SaturatingSub { base, subtract }` reduces a nonnegative amount by a fixed
constant, with zero as the floor. Counts are evaluated on resolution: Black Vise
uses four as the subtraction and sees cards drawn or discarded in response.
The public `chosen_opponent` view field also distinguishes otherwise identical
permanents for grouping, and the client labels the chosen seat by its table name.


### Mana of a type the triggering land produced

`Effect::AddManaLikeEvent { amount }` belongs under `Trigger::TappedForMana`.
The engine captures the activation's actual mana types, including colorless,
across all production events and color choices. The mana activator receives the
bonus and chooses its type when there is more than one. The amount is per tap,
not per unit produced. Multiple triggered sources make independent bonuses.
This effect copies neither spending restrictions nor riders from the land;
snow provenance comes from the bonus-producing permanent itself. Mana triggers
resolve off-stack, and a suspended choice returns to the original activator.
The event record is in the trigger/resolution context, never in `GameObject`.

### Equalizing permanents and hands (Balance)

`EqualizePermanents { filter }` counts each living player's matching, unphased
permanents and fixes the smallest count for that instruction. In active-player
order each player chooses that many to keep. All choices finish before any
unchosen permanent is sacrificed. These are choices, not targets; protection,
shroud and indestructible do not prevent the sacrifices. Objects go to their
owners' graveyards through normal zone replacements.

`EqualizeHands` uses the same continuation with private hand selections, then
records and performs all discards together. It publishes neither kept identities
nor intermediate discards while another player is choosing. Both instructions
skip forced choices and chunk counts above 255 without reducing the total.

Balance runs land equalization, hand equalization, then creature equalization.
Each instruction takes a fresh count: a land creature sacrificed first no longer
counts later. Trigger placement and state-based actions wait until resolution
finishes. The suspended choices participate in the engine snapshot fingerprint.
See Wizards' 2016-06-08 rulings in the
[Scryfall ruling record](https://api.scryfall.com/cards/ce648aa3-098b-4af0-a433-fd290bc85904/rulings).

### Keeping one permanent of each kind (Cataclysm)

`KeepOneOfEachAndSacrificeRest { filters }` takes a snapshot of every living
player's controlled, unphased permanents.
`KeepOneOfEachAndSacrificeRestMatching { filters, rest }` instead snapshots only
permanents matching `rest`, leaving every other permanent outside the
keep-or-sacrifice set. In active-player order, each player chooses one
still-eligible permanent for each filter in list order. A multi-type permanent
remains eligible after satisfying an earlier filter, so one artifact creature
can cover both choices, or one land with two basic land types can cover both of
those land categories. A permanent matching no filter cannot be kept. Empty
categories and forced one-card choices need no menu.

Every choice finishes before any unchosen permanent in the snapshot is
sacrificed; all such permanents still controlled by their original player are
then sacrificed together. Kept identities are public through `CardsKept`, while
no trigger, state-based action or priority intervenes. Empty and invalid resume
answers never invent a choice: a departed player's group is skipped, and a
category whose options disappeared through a departure advances without a
selection. The complete continuation participates in the engine snapshot
fingerprint.

See Wizards' rulings on multi-type choices, APNAP order and simultaneous
sacrifices in the
[Scryfall ruling record](https://api.scryfall.com/cards/713160be-bcfd-4ef5-9457-c02b926ba06e/rulings).

### Generic cost increases (Gloom)

`Modifier::SpellsCostMore(n)` and `Modifier::AbilitiesCostMore(n)` are rules
modifiers with the static ability's filter. They do not change characteristics
or lock the affected set. Multiple matching effects add their generic increases.
Spell matching projects the announced face/form onto the stack, including color
changes; alternative mana costs do not change a spell's color. Activation matching
uses the actual source, including granted, intrinsic mana and loyalty abilities.
An enchantment filter does not name enchantment cards cycling from a hand.

Normal and alternative casts, flashback/escape/disturb, miracle, effect casts and
waived mana costs include the increase. Printed generic reductions are applied
after increases. Commander tax remains independent and cumulative. The wizard
keeps its announced price through payment; the underlying mana value is unchanged.

The engine also publishes `LegalActions.spell_increases` for visible candidate
cards: `(ObjectId, CastModeKind, generic_increase)`, excluding commander tax.
An explicit form entry overrides Normal, including a zero for a colorless form;
other alternative modes inherit Normal. These are planning hints, not permission
to cast. The client and AI add them before planning taps, then recheck legality.

Wizards' Gloom ruling states: “The extra mana is part of the total cost, so cost
reducers can be applied to this cost.”
[2004-10-04 ruling record](https://api.scryfall.com/cards/0d26c559-ad06-4f78-b7b6-e658be8c7bdb/rulings).

`LegalActions.activation_increases` similarly carries `(ObjectId, u32)` entries
for controlled permanents. The existing simple mana planners omit these taxed
sources, as they already omit printed mana inputs; otherwise they would count a
three-mana payment as free production. Manual mana bubbles remain available
when the engine says the cost can be paid.

### Linked counter land changes

`MarkLandWithCounter { kind, subtype }` places a counter on each legal target,
records the land's and source's incarnations, and registers `SetLandType` for
`WhileCounterRemains(kind)`. Removing the last counter ends that effect
permanently; adding another later does not restart it. The effect survives the
source's departure and does not grant or remove supertypes such as snow.

`ScheduleLinkedCounterCleanup { kind, effects }` registers the given instructions
for every own upkeep, preserving the source incarnation captured by its death
trigger. `CleanLinkedCounters { kind }` chooses one currently eligible land and
removes every counter of that kind from it. A land cleaned by that source is
never eligible again for that source incarnation. The recurring trigger uses the
stack and remains registered if one occurrence is countered. Cyclopean Tomb is
the first card using these operations; its scenarios cover timing, payment,
multiple instances, blinked sources and lands, last-counter expiry, replacement
multipliers and countering the recurring cleanup.

### Consecrate Land: attachment restriction

`Modifier::CantBeEnchantedExceptSource` applies a rules restriction to the
filtered host; only the effect's source Aura is exempt. It does not grant
shroud or change which objects an Aura's enchant ability targets. Existing
forbidden Auras leave through attachment SBAs. A forbidden entering Aura stays
in its previous zone, or goes directly from stack to graveyard; it never enters
and never creates an ETB event. An Aura already on the battlefield stays on its
old host when an effect attempts an illegal move. Equipment is unaffected.
The separate `AddKeyword(INDESTRUCTIBLE)` still allows targeting, sacrifice and
exile and prevents destruction only.

Rules verified in Wizards' September 25, 2026
[Comprehensive Rules](https://media.wizards.com/2026/downloads/MagicCompRules%2020260925.txt),
303.4a/c/i/j and 702.5a. The separation between targeting and attachment follows
those distinct checks; no targeting prohibition is added by this modifier.

### Completing Alpha: copies, mana taxes, counters and restricted X

`Filter::HasManaAbility` asks whether an object has a mana ability, not
whether it can activate one now. It includes intrinsic land-type and granted
abilities and respects ability removal. Combine it with `Filter::LAND` for
Power Sink, whose unpaid branch sequences countering, tapping and emptying
the targeted spell controller's pool. Resolution retains that controller
when the countered spell leaves the stack.

`Filter::HasNonManaActivatedAbility` asks whether an object has at least one
activated ability that is not a mana ability, regardless of whether its cost or
activation condition can currently be satisfied. It reads the active printed
face or copied ability list, includes granted activated abilities, and respects
lost abilities and the rules-text loss caused by becoming a basic land type.
Pure mana abilities and triggered abilities do not match. Combining it with
`Filter::LAND` expresses Tsabo's Web's untap restriction.

`StepKind::CombatEnd` and `Condition::AttackedOrBlockedThisCombat` express
Clockwork Beast's intervening condition. The combat history records declared
attackers and blockers by incarnation, survives removal from combat, and
resets for the next combat. `Effect::AddCountersUpTo { kind, amount, maximum }`
asks its controller for a number during resolution and applies the total cap
after counter replacements; it never removes counters already above the cap.

`FaceDef::x_mana_color` restricts the actual mana paying X. Generic reductions
still apply to X, and permissions to spend another color as black do not make
that mana black. The X choice and transactional payment use the same shared
solver. `Effect::DealDamageWithCappedLifeGain` gains the actual damage dealt,
capped by the recipient's pre-damage life or loyalty, or its current toughness
after damage and prevention have been processed. Prevented damage gains nothing.

`FaceDef::x_mana_colors: Option<ColorSet>` admits a set of actual mana colors
for X. When present it takes precedence over the singular `x_mana_color`;
neither spelling converts mana or restricts the fixed and additional costs.
Only the unreduced X component needs those colors, and a cast without paying
its mana cost has no restricted X payment. `Amount::ManaTypeSpentOnX(ManaColor)`
reads the actual units of that type allocated to this cast's X component,
excluding fixed, additional and increased costs. It returns zero without a
recorded payment; the mana spent on fixed costs is not a substitute.

Spell copies and retargeting share one choice path. Retaining a target is an
empty answer; newly chosen targets must be legal. Independent target groups
stay separate, swaps within a group are permitted, and division amounts move
with the corresponding target positions. Copies preserve nonmana additional-
cost information, X, modes and kicker, while recording no mana spent to cast
the copy.


### Variable target costs and payments during resolution

`FaceDef::extra_target_cost` adds generic mana for each chosen target beyond
one, while `AbilityDef::PerExtraTargetCost(ManaCost)` (`AbilityDef::strive(cost)`)
generalizes Strive (`CR 207.2c`) to arbitrary colored/hybrid `ManaCost` per
target beyond the first. Both count object and player targets together, after target announcement;
it does not change mana value. Unused generic reductions apply after this
increase and X are included. A short floating pool opens the ordinary mana-only
payment window after choices. Copies retain X and target count without paying
casting costs again. `Effect::DealDamageEvenly { amount, target }` divides by
the recipients still legal when resolving, rounds down, and does nothing for an
empty set. Pair it with `TargetReq::up_to(..., 255)` for any number of targets.
The compact DSL value 255 explicitly means unbounded, not exactly 255:
`TargetReq::bounds` expands it to `u32::MAX`, and each pending target question
caps that maximum to its actual legal options. Both pending bounds are `u32`;
exactly-X targeting also preserves the full X instead of truncating at 255.

`TargetReq::up_to_amount(spec, &Amount)`, `exactly_amount(spec, &Amount)` and
`counted(spec, &min, &max)` print a number of targets that is itself a count:
"up to X target creatures, where X is the number of verse counters on this",
"up to that many", "if the gift was promised, instead two target cards"
(`Amount::IfCondition` with `Condition::GiftWasPromised`, `Bargained`, or
`YourTurn` and the main phases of `DuringStep`). The engine reads the count
once, when the targets are chosen and before any cost is paid (CR 601.2c,
602.2b, 603.3d): a sacrificed source still counts, a later change takes no
target back, and a copy keeps the number it copied. Only an amount with an
answer at that moment may be a bound
(`Amount::known_when_targets_are_chosen`); any other is a compile error of the
card and never a bound of 0. "When you discard one or more cards this way,
up to that many target creatures …" is `Amount::EventAmount` on the reflexive
trigger's requirement: what the trigger remembers is its count. The literal `min` and `max` beside it hold the
widest range possible. A count cannot be combined with another
`TargetConstraint`. A kicked spell with another requirement keeps
`FaceDef::kicked_targets`, and one target per kick `times_kicked_plus`.

Targets of one group that stand in a relation to one another ("two target
creatures controlled by different players", "that share a creature type",
"with equal toughness") are `TargetReq::exactly(spec, 2)` or `up_to(spec, n)`
`.with_constraint(TargetConstraint::Related(TargetRelation::…))`:
`DifferentControllers`, `SharesCardType` (kindred counts),
`SharesPermanentType` (kindred doesn't), `SharesCreatureType`,
`DifferentNames`, `SameToughness`, `OneOfEachCardType` ("up to one target
nonland card of each card type": every target can be given a card type no other
target takes, so an artifact creature stands for the artifact or for the
creature, and `up_to(spec, 8)` is one of each of the eight types a nonland card
can have). Permanents and cards only, never players. The controller names them one at a time, each step
offering only what still leads to a complete group; an effect on every target
of the group acts on all of them, and `Effect::ExchangeControl` takes the first
two. A relation between two *different* groups is a filter of the second one
that reads the first target as `Reference`: `SharesCardTypeWithReference`,
`PowerAtMostReference`, `CmcAtMostAmount(&GreatestManaValueAmong(&Reference))`,
`Not(&NotControlledByReferenceController)` with `Not(&Reference)` for "another
target creature that player controls". A first target without a partner is not
offered (a spell's since rules revision 6, a trigger's always).

"Any number of target players" is `TargetReq::up_to(TargetSpec::AnyPlayer,
255)`, "two target opponents" `exactly(TargetSpec::AnyOpponent, 2)`; the
effects then name them all as `PlayerRel::Chosen`. `DrawCardsFor`,
`DiscardHand`, `DiscardForPlayers`, `DiscardAmountForPlayers`, `Mill`,
`LoseLife`, `GainLifeFor`, `SacrificeFilter`, `SacrificeAmountForPlayers`,
`ExileGraveyard` and `ExileTop` act on each of them in turn order. What acts on one player
(`SearchLibraryOf`, `ScryFor`, a coin, `YouAndTargetOpponent`) goes inside
`ForEachPlayer { players: PlayerRel::Chosen, .. }` with
`PlayerRel::EventPlayer`, and so does an amount that differs from one player
to the next. An "any target" requirement never makes `Chosen` more than one
player: its players and its permanents are reached by `DealDamage` together.

`Effect::PayManaToPreventDamage { player, amount }` captures its affected player,
opens a mana-only resolution window, then asks `NumberPrompt::ManaPayment`.
`ManaPayment::AnyAmount { preventable_damage }` describes the benefit, not a
payment ceiling: zero and overpayment are legal, bounded only by spendable mana.
This is an ordinary resolution payment, so spell-only restricted mana cannot
pay. The effect deals the full damage through the usual prevention pipeline;
its temporary prevention applies only to that event, including redirection,
and leaves no shield for another effect or turn. Fixed prices use
`ManaPayment::Fixed(ManaCost)` through the same public payment-window boundary.

`Effect::SacrificeChosenByOpponent { player, filter }` asks the sacrificing player
to select an opponent in multiplayer, then asks that opponent to choose among
the sacrificing player's matching permanents. `ChoicePrompt::SacrificeFor`
names the owner of that sacrifice decision separately from its chooser. Neither
choice targets. No matching permanent means no sacrifice question.
`Effect::TapSelf` affects only the resolving source's original battlefield
incarnation; an impossible tap does not stop subsequent sequence instructions.

### Temporary special actions

`Effect::GrantSpecialActionUntilEndOfTurn { timing, cost, effect }` creates a
reusable permission owned by the resolving spell/ability's controller. It is
neither an activated ability nor a spell and uses no stack (CR 116.2c, 405.6d).
`SpecialActionTiming::Priority` includes priority under split second;
`ManaAbility` additionally permits actual mana-payment opportunities.
X and targets are announced first; their questions do not themselves grant a
mana opportunity (CR 601.2b, 601.2g). Each use explicitly pays `Life(n)` or
`Mana(cost)`; ordinary activation taxes and restrictions do not apply.

`SpecialActionEffect::AddMana` produces fixed mana. Planning may count optional
life-to-colorless payments when offering casts and activations, but never pays
life automatically. A deferred payment stores its announcement, X, exact target
references and any enclosing payment separately from nested mana abilities.
Layers and triggered mana abilities update within the window; ordinary triggers
and state-based actions wait until the enclosing operation finishes (CR 117.5,
605.4a). Reaching zero life therefore does not interrupt that payment.

`PreventNextDamage` binds an exact permanent incarnation or player when the
permission resolves. Each use creates a separate finite shield. A recipient
leaving does not cancel the permission, but later uses cannot protect a returned
incarnation. Permissions expire during cleanup (CR 514.2) and on their player's
concession. They retain entitled historical recipient projections without making
mere presentation references eligible damage sources.

The wire offers `LegalActions::granted_actions`, each with a never-reused
`GrantedActionId`, source/provenance, timing, cost and already-bound result.
`TakeGrantedAction { id }` validates against the current offer. A grant whose
mana cost the pool cannot pay is offered only while the payment window it would
open has a way to make mana (see [payment windows](engine-internals/payments.md)). No client selects
new recipients or implicitly pays life. Numeric limitation: plain and snow pool counters now use `u32`, with an exact
`u64` total across colors. One recorded payment is bounded by `u32` total units;
individual restricted/rider entries and the existing single mana-production
instruction still use `u16` quantities. A capacity failure is technical, never a
loss or draw: `Engine::apply` restores the full previous decision, including
costs, journal and suspended frames. This is a finite representation, not an
unbounded arithmetic claim.

### Self effects and zone changes

Resolution-time `Filter::This` and `TargetSpec::ThisObject` bind the exact
subject incarnation. An old pump, regeneration, prevention, untap, counter or
sacrifice instruction cannot affect the permanent returned by a later blink
(CR 400.7). Damage attribution continues to read the original source and its
last-known characteristics independently of the subject being modified.

CR 400.7j permits other instructions of an effect to find an object that this
effect actually moved to a public zone. The resolver records that successful
move, carries it through nested branches and suspended choices, and does not
infer a successor merely because the arena handle now points at another
version. Enduring Vitality's own return followed by a type change uses this
path. A move through a hidden zone does not provide that lookup. Public-zone
moves made while paying the ability's own cost carry the same explicit
provenance; unrelated effects do not make those successors selectable damage
sources.

Per-turn ability tallies key by object incarnation and ability index. Departed
objects retain their tallies for pending abilities until the turn ends; a
returning permanent starts at zero. `IfActivatedThisTurnAtLeast` reads the
count when it resolves (CR 608.2h–i), including activations still on the stack.
For Dragon Whelp, five activations resolved one at a time create two delayed
sacrifice abilities; four activated before any resolves create four. Delays
created by old abilities still name the old incarnation and cannot sacrifice
a returned Whelp (CR 603.7c).

Zone-move triggers have a separate CR 400.7e lookup: a return instruction can
find its source's recorded public departure destination (Rancor in its graveyard).
That destination is an exact event reference, not the same card after another
zone change. This exception is used by moving instructions and their semantic
source references; it does not retarget self-pumps or change damage-source LKI.


### Typed text changes and composed copy abilities

`ChangeTextWord { kind }` offers `NumberPrompt::TextReplacement { kind, target }`
for the exact object incarnation, and `ChangeTextWordThisTurn { kind }` is the
same "until end of turn": `TextChangeEntry::lasting` holds what stands without
it, composed apart and not undone, and cleanup goes back to that (CR 514.2).
The twenty valid answers are distinct ordered
WUBRG pairs: `from = answer / 4`, and the remainder indexes the four words other
than `from`. Basic land types use Plains, Island, Swamp, Mountain, Forest in the
same order. Oracle strings remain unchanged; `PublicObject::word_changes` is a
separate effective-word projection.

`TextChangeMap` changes semantic color and basic-land-type words. Names, mana
symbols, chosen values and color indicators are not words to replace. Resolution,
stack-ability, trigger, death-observer and chosen-source contexts freeze the map;
printed static abilities read their exact source's live map. Layer-six grants
inherit their grantor's wording rather than the recipient's text changes. Token
creation freezes literal and quoted wording into the token's copiable base.
Defined delayed abilities likewise freeze the map when created; later changes
to their source's text or zone cannot rewrite their stored instructions.

`AbilityDefs` can hold a static slice or an `Arc<AbilityBundle>`. Every composed
entry keeps its original clause provenance and copiable base wording, including
runtime token P/T descriptors. Composition retains duplicates. `CopyMod::KeepColor`
uses the copier's previous copiable color; `KeepResolvingAbility` keeps the actual
quoted ability instance without constructing a recursively self-referential DSL
constant. Temporary copy effects hold frozen characteristic snapshots, rather
than consulting whatever the former copied target becomes later.

### Constrained mana instructions and instructed casts

`ActivateLandsAndTakeMana` opens an exact-incarnation list of controlled lands.
`ChooseManaAbility` identifies both the instruction step and the selected source;
a stale step or source is refused. Normal activation costs and nested color/X
choices remain in force. A successfully activated listed land is used once.
Unspent mana is transferred with its snow, spending restrictions and riders;
self-transfer does not duplicate it. Special actions and nonland abilities do
not satisfy the instruction.

Illusionary Mask records the actual activation receipt, announced X, fixed cost
and spending permissions. Candidate validation solves the creature's mana cost
and the fixed activation cost jointly from that receipt, with the creature's
share bounded by X. The view labels the receipt as total paid mana; it does not
invent a unique partition when several valid partitions exist. The subsequent
cast is a real face-down spell. Its event-driven reveal marker survives the
Mask's departure and participates in competing damage replacements; tapping and
combat-damage assignment also reveal it at the required event boundary.

`ControlPlayerPlayCard` separates authenticated decision actor from resource
owner. Only the active controller receives the controlled private hand, and
only during the relevant play/resolution segment. Mana for the instructed play
comes from the subject's existing pool and controlled lands. Newly produced
units carry an obligation to be consumed by that play or allowed land mana
activation costs. Alternative costs still use the subject's resources. A later
spell-resolution segment restores the controller; intervening ordinary priority
does not.

**Word of Command's "if able" (`Engine::commanded_cost_feasible`):** an
exact reachability search over the subject's land mana abilities — each land
once, in every order, every way of paying an activation's generic mana, a
mana ability that costs mana (a filter land's `{1}, {T}`) and one granted to
the land included — decides whether the commanded card can be paid with
every obligated unit consumed. It is asked as the ways of casting are offered
(a way the lands cannot pay is not offered, so no mode is chosen and then
reversed while another would have played; none left and the card is not
played) and between activations in the payment window (an unpayable price is
reversed before anything is tapped; a payable one cannot be abandoned).
Where a land's mana is beyond it — a cost other than mana and `{T}`, an
amount or colour only the board knows, a combination or restricted output,
more than sixteen lands or more than 50 000 states — it answers `None`, and
the older necessary-condition proof stands in: lenient, never refusing a
legal payment. Completion with an unconsumed obligation is refused
atomically, so it cannot silently become free floating mana.

`ManaSource::ColorsAmong { filter, zone }` offers one of the current colors of
matching objects in `ZoneSel`. It is distinct from `ManaForColorsAmong`, which
adds one mana of each matching color. An empty color set produces no mana;
colorless is not a color. The engine and host resolve the same dynamic menu.

`KeywordSet::RANGELING` and `ALL_NONBASIC_LAND_TYPES` carry the two copiable,
unconditional land-type CDAs. They use the generated land subtype set in every
zone. The latter excludes the five basic land types, not the Basic supertype.
`KeywordSet::PHASING` is read with the current characteristics before untapping;
the entering and leaving sets are captured before either changes.

`Effect::BecomeTargetPrepared` prepares the selected permanent only if it has
a prepare spell. `BecomePrepared` applies the same rule to the source, and
`PrepareAll(filter)` to every permanent the filter matches ("each creature you
control becomes prepared", Codie, Ravenous Codex). None of them adds another
prepared designation to an already prepared permanent.

`AbilityDef::Prepared { card, face }` points at the exact prepare-spell face.
It can reference a separate spell definition or an inset face of the same card;
the latter is not a cast mode of the physical card. Gaining the designation
creates that face's copy in exile immediately (CR 723.3c), with independent
characteristics and the usual casting wizard, targets, costs and mana riders.
`PlayLifetime::Prepared` ties the permission to the permanent's exact zone
incarnation; control changes transfer permission, and phasing out ends it.
Phasing in prepared creates a new copy. Only a successful cast unprepares the
permanent; cancelling preserves the designation and the exiled copy.

`Effect::CreateTokenModified` creates `amount` tokens through the ordinary token
replacement pipeline, optionally already tapped before entry is observed. Its
`haste` flag adds a separate until-end-of-turn effect to each created object;
it never changes the token's copiable definition. Use this for Sokenzan's
channel ability and tapped Powerstone/Vibranium creation.

`ManaUse::NonSpellPaymentsOrMatchingSpells` admits every nonspell payment,
including abilities of nonartifact sources and resolution taxes, but a spell
must match the restriction's filter. Powerstone and Vibranium use `ARTIFACT`.
The offer and payment share this admission rule. An unrelated payment excludes
mana reserved for an instructed cast; eligible land mana abilities can still
consume the reserved mana while producing the chosen spell's payment.

`ManaUse::Only(&[PaymentKind, …])` lists the payments a restriction names when
they are more than spells and sources: an ability of one kind
(`PaymentKind::Ability(ActivatedAbilityKind::Equip)`; a power-up ability, a
Class level), turning a permanent face up, unlocking a door, foretelling, a
spell cast face down or for its disturb cost, and
`PaymentKind::MatchingSpell` for the spells of the restriction's own filter.
`for_abilities_matching` narrows the source of the ability or the permanent
turned up. A seat is told of a source and not of its abilities, so
`LegalActions::restricted_taps` names a source only where such mana pays for
everything that source still owes.

`cargo xtask codegen --subtypes` regenerates only the append-only subtype table;
`--check` verifies it without writing. It can be used independently of a corpus
checkout and does not rewrite card implementations. The Scryfall catalog reader
supplements artifact types already present in CR 205.3g but absent from its API.

`saddle!(n)` creates the sorcery-speed saddle ability. Its paid creatures use
`CrewSaddlePowerBonus` only when the source is a Mount; crew uses the bonus only
for a Vehicle. The bonus never changes combat power. The saddled designation
is not copiable and expires on departure or cleanup (CR 702.171b).

`BlockableWithoutLandwalk(keywords)` ignores the named basic landwalk abilities
only for blocking. It neither removes the abilities nor overrides other evasion.
Text changes map the land-type words in the keyword mask as usual.
`Modifier::BlockableWithoutAnyLandwalk` extends this permission to every
landwalk kind, including `LandwalkMatching` and a chosen subtype. It leaves
the abilities present and leaves other blocking restrictions in force.
`IgnoreOpponentsHexproof` permits only the effect controller's spells and
abilities to target their opponents and their opponents' creatures through
hexproof. It is a continuing rules permission: new creatures are included,
shroud remains effective, and noncreature permanents keep their hexproof
restriction. Player hexproof blocks only opposing spells and abilities.

`CanBeTargetedAsThoughNoHexproof` instead applies to permanents matched by the
effect's filter, regardless of who controls the targeting spell or ability.
Nowhere to Run uses it for opposing creatures. It leaves their hexproof keyword
present, keeps shroud and protection effective, and never affects players.

`Connive { amount }` and `Recruit { token }` finish replacement-aware draws
before asking for discards. Connive uses the permanent's last controller when
it has departed, keeps its exact incarnation, and rewards only known nonland
cards. Large discard choices use bounded menus without moving any card between
menus. Connive zero causes no action or connive event.

`Trigger::Discarded { who, filter }` reads the card's hand incarnation, including
cost discards. `DiscardedThisByOpponent` functions from the hand and preserves
the causing spell/ability's controller as `EventPlayer`. An unrevealed discard
into a hidden zone cannot satisfy a characteristic-based condition (CR 701.9c).
`MayRevealOpponentDiscardToLibraryTop` offers Nephalia Academy's replacement
only for opposing effects. When Library of Leng also applies, the player chooses
which cards are revealed without changing their chosen library order.

`DiscardEachOrDraw { who }` makes each player discard one and draws for each
unable player. This and `DiscardForPlayers` gather private selections in APNAP
order before moving any of the cards. `SearchLibraryBeforeShuffle` postpones the
ordinary search shuffle; its enclosing program must include `ShuffleLibrary`
after any intervening effects, as Gamble does after its random discard.
`CostPart::DiscardRandom` pays one random hand card atomically, with no player
selection and no Library of Leng/Nephalia Academy replacement. It is supported
as an activation cost; the spell-cost vocabulary guard still rejects unsupported
uses as a printed alternative or mandatory additional spell cost.

### Player counters, energy payments and proliferation

`Effect::Energy { who, amount }` gives player counters; these never enter a mana
pool and survive phase changes. The activation cost parts `PayEnergy` (fixed amount) and
`PayEnergyX` require exact payment. The latter announces X before targets, so
`Filter::CmcExactlyX` uses the paid amount (HELIOS One). Spell costs reject these
activation-only parts. `Effect::MayPayEnergyOr { amount, effect }` asks during
resolution if the fixed payment is affordable, and runs its fallback on refusal
or insufficient energy. Earlier instructions have already happened when asked.

`Effect::Proliferate` chooses counter-bearing permanents without targeting, then
players. It gathers all choices before putting one more counter of every kind
present on each chosen recipient. Bounded choice pages keep the UI manageable
without imposing a 255-permanent rules limit. Poison, energy, radiation and
experience totals are public, journalled player resources; permanent-only
replacements do not multiply them. `Effect::PlayerCounters { who, kind, amount }`
gives players counters that have no effect of their own name (experience).
`Effect::AnotherCounterOfEachKind { target }` gives one target what
proliferating would give it (Powerful Broker).

`Trigger::CountersPlaced { filter, kind, by, first_this_turn }` observes actual
positive placements, once per recipient/event rather than once per counter.
`by` tests the placing player independently of the recipient's controller. With
`first_this_turn`, history is keyed by exact permanent incarnation and counter
kind, including placements made before that triggered ability was present.
Counter costs and entry placements also record this history; removing counters
or a placement reduced to zero cannot trigger it.

`Effect::MoveCounter { from, to, kind }` removes one counter and places it on a
second permanent as a single all-or-nothing instruction (CR 122.5). Both ends
use `TargetSlot`; `kind: None` asks for a movable counter kind during resolution.
The choice uses named rows and 32-bit option indices. A fixed kind skips the
question. Exact incarnations, phasing, absence of the counter, identical objects
and a destination counter cap are checked before removal. Counter-doubling
replacements apply to placement on the destination, never to removal from the
source. `MoveCounterToEvent` shares this checked path.

### Devotion and amass

`Amount::DevotionToManaColor` is contextual to `Effect::AddMana`: it counts
colored symbols on the controller's battlefield permanents for each offered
color. Hybrid and Phyrexian symbols count their colored components; generic,
X, snow and colorless symbols do not contribute. Choosing a color with zero
devotion is legal. It is not a general-purpose amount outside mana production.

`Effect::Amass { subtype, amount }` takes an `Amount`, including X. If no Army
creature is controlled, token creation uses the normal replacement machinery.
The controller then chooses one Army creature without targeting, including
when replacement effects created several. Counters use the normal placement
replacements, and an added Army subtype is a continuous type effect rather
than a change to the creature's copiable values (CR 701.47a).

### Counted and conditional sacrifice outcomes

`Effect::PlayerMaySacrificeNOr { player, filter, count, effect }` offers a
fixed-count payment during resolution. If fewer eligible permanents exist,
it runs the fallback without offering a partial payment. Accepting gathers
exactly `count` distinct permanents and sacrifices them simultaneously; the
player can instead decline the whole payment. Tapped permanents are eligible
unless the filter says otherwise. Mold Demon's two Swamps use this shape.

`Effect::SacrificeAndIf { filter, check, effect }` requires its controller to
sacrifice one eligible permanent if possible. It tests `check` against that
permanent immediately before departure, then runs `effect` when the test
matched. A graveyard-to-exile replacement does not undo the sacrifice, and a
copy reverting after departure cannot change this test. Serendib Djinn uses
it for the Island-dependent damage, separate from its no-lands state trigger.

### Choices before entering the battlefield

`EnterModifier::SacrificeOrGraveyard { filter, count }` and
`EnterModifier::DiscardOrGraveyard(&filter)` replace entry with the printed
payment, or a direct move to the owner's graveyard if payment is declined or
impossible. They are replacement effects, not triggered abilities: the card
cannot be tapped, targeted on the battlefield, or sacrificed as its own payment
while the question is pending. `EnterModifier::SacrificeOthers(&filter)` performs
the mandatory matching sacrifices before arrival. `EnterModifier::SacrificeForPowerToughness`
lets the controller choose any number and sacrifice exactly those permanents;
`PtCount::EntrySacrifices` reads that incarnation's count for Wood Elemental's
characteristic-defining power and toughness.

The entry queue covers land plays, resolved spells, reanimation, searches and
token copies. Copy replacements run first (CR 616.1c), then the copied face's
entry requirements. Payment choices exclude simultaneous arrivals (CR 614.13a).
Large selections collect every page before any payment is made. The suspended
resolution resumes only after the entries and their choices have completed.
Entry counters travel with that continuation, so a copied 0/0 is not checked
for state-based death before its entry counters have been placed.

### Scoped casting permissions and card copies

`Modifier::GrantsEscape(n)` grants matching graveyard cards escape for their
mana cost plus `n` other cards. The grant reads the card in the graveyard;
casting then checks the selected face, timing, modes and additional costs.
Kicker and prototype remain available; two alternative costs cannot combine.
`Modifier::GraveyardInstantSorceryOnce` provides Kess's permission during each
own turn and its exile replacement. `Modifier::GraveyardVampireOnce` provides
one creature cast, adds Vampire, and supplies an entry finality counter.
Permissions are consumed only after a successful cast, never on cancellation.
`FaceDef::beam_me_up` specifies a graveyard alternative cost with a controlled
creature returned as an additional cost and the spell exiled afterward.

`Modifier::OneSpellManaAnyType` offers North Star's permission for one spell's
mana cost; additional colored costs and snow requirements remain constrained.
`Effect::WhenNextSpellCastThisTurn { filter, effects }` creates a delayed
trigger for the next matching spell its controller casts this turn. It expires
unused at turn end and is consumed by the matching cast, independently of
whether that spell resolves. Its triggered ability uses the stack and can be
countered. `TargetSpec::EventObject` names the exact spell which caused it.
`Effect::EventSpellEntersWithP1P1 { n }` makes that spell enter with additional
+1/+1 counters if it resolves as a permanent. Chocobo Camp pairs these effects
with a Bird-creature filter; the delayed trigger is created by the mana
ability, regardless of how that mana is later spent. Separate activations can
all trigger from the same next matching spell.
`Effect::EventSpellEntersWith { kind, amount }` is the same for counters of any
kind and a number counted as the trigger resolves: "that creature enters with X
additional +1/+1 counters on it, where X is its mana value" is
`Amount::EventManaValue`.

`Effect::ExileEventSpellAsItResolves(ExiledSpell { counter, then })` is said of
the spell that triggered: "exile that card with a dream counter on it instead
of putting it into your graveyard as it resolves" (CR 614.1a). `then` is what
comes with it: `Stays`, `ReturnsToHandAtNextEndStep`, `GainsSuspend` or
`BecomesPlotted`. A spell that is countered goes to the graveyard as usual,
and a permanent spell is not exiled.

`Effect::Explore { target }` has the named creature explore using its
controller's library. The top card is revealed: a land goes to hand; otherwise
the creature gets a +1/+1 counter and its controller chooses whether to leave
the revealed card on top or put it into their graveyard. An empty library
still gives the counter. A Map token uses a separate target requirement for a
creature you control, and its activation is restricted to sorcery timing;
`Explore` itself does not supply those activation restrictions. Targets are
rechecked on resolution as usual.

`Modifier::NextSpellUncounterable` protects the next spell cast by the effect's
controller. `Modifier::NextDrawWish` replaces one draw during its duration;
Commander and controlled-player restrictions still govern outside-game access.

`Effect::ExileAndCastCopies { graveyard }` exiles the targeted cards (`None`) or
matching cards in the controller's graveyard (`Some(filter)`). It creates card
copies with their copiable values and offers each for casting during resolution.
The player chooses their order and may decline; mandatory additional costs and
casting prohibitions still apply. `TargetReq::distinct_mana_values` validates
Agadeem's set of targets in the engine and is carried into the player's prompt.

`Effect::EmpowerJace { token, amount }` creates the specified Jace token only
when needed, then puts loyalty on one controlled Jace token. `TokenDef::loyalty`
defines planeswalker entry loyalty independently of power and toughness.
`CounterKind::Finality` replaces a permanent's move to the graveyard with exile.

### Static source zones

`static_ability!(filter, modifier, zone = ZoneRef::Graveyard)` makes the
source ability function from the graveyard. Omission defaults to the battlefield.
This is independent of recipient `Filter::InZone`: Riftstone Portal grants
current battlefield lands an additional mana ability while its physical card
is in its owner's graveyard. The engine indexes eligible physical cards at
creation, uses their owner outside battlefield/stack, and expires grants at
the source zone or incarnation change. Only the exact supported graveyard
land-grant grammar is admitted by codegen; other source zones fail closed.

### Mana production and activation life prices

`AddChosenBasicLandType` adds the entry-chosen basic subtype without erasing
other types or rules. `ManaAbilitiesCostLife(n)` adds a life payment to every
mana activation of the affected permanent, including intrinsic and granted
abilities. Announcement, X affordability and suspended payment share the same
locked price; cancellation restores the payment checkpoint.

`ReplaceTappedMana { from, to }` rewrites production from actually tapping
that permanent for mana. Tapless and nonmana abilities are excluded. The
replacement preserves quantity and spending restrictions, and reflected
production uses the same rewrite inside its finite six-bit fixed-point graph.
The color words follow the resolving effect's frozen text changes. Codegen
rejects unsupported all-zone surcharge grammar rather than silently narrowing it.

`TappedManaInstead(TappedProduction)` says what else is produced: one mana of
a type "instead of any other type and amount" (from a least amount on: Damping
Sphere), as much of another type, as much of a color the player chooses, or a
multiple. From rules revision 6 on all that an ability makes is one production
(CR 106.12b, `resolve::tapped_mana`), each effect applies to it once, a card's
`ReplaceTappedMana` entries together count as one effect, and where their order
decides the type, the player who makes the mana is asked for the color
(CR 616.1). The order that makes more of the same type is taken unasked.
`mana_rules::produced_by` answers the same for a seat's plans.

### Whole targeting domains

`CantBeTargetedByWallOnly` examines every allowed target group of the chosen
spell or ability, including optional groups and selected modes. A broad
artifact/player group permits targeting even when that group has no current
candidates or no chosen targets. Positive Wall subtype constraints prove the
restriction structurally; the current battlefield is never used as a proof.
Announcements use the actual activated/granted definition and selected spell
face. Stack copies and resolution rechecks use frozen target requirements,
retaining the domain after a source leaves or changes abilities. No additional
per-object storage is needed. Nontargeting choices remain independent.

`CantBecomeEnchanted` forbids a new Aura attachment, including untargeted
entry and relocation, without invalidating an existing attachment. Untargeted
Aura entry chooses a legal host before the zone change; without one the Aura
stays in its old zone (CR 303.4f–g). The existing `NewHost` object-choice prompt
is also used for this mandatory entry decision.

`OtherPlayersCantGainControl` guards the actual final controller transition.
Resolving control instructions exclude forbidden recipients before registering
continuous effects; otherwise a failed indefinite steal would wake later.
Historical layer-2 writes remain ordered normally, with the final transition
checked against the current controller. Exchanges preflight both legs on the
same board. Neither prohibition depends on a stale tapped/phased-out source
snapshot between resolving instructions.


`AnimateNoncreatureArtifactWithoutAbilitiesUntilEndOfTurnAfterDeparture`
models Titania's Song as one continuous effect. It selects its noncreature
artifact cohort in layer 4, strips abilities from that same cohort in layer 6,
and sets its mana-value P/T in layer 7b. Keyword-dependent effects can depend
on its layer-6 contribution. The cohort is reconstructed for every projection,
not permanently frozen onto the artifacts present when Song entered.

A successful departure immediately carries the current printed/copied or
live granted clause forward until cleanup. The engine freezes its wording
and detaches its source dependency; later artifacts remain eligible. Phasing
creates no continuation, a replaced copied rules bundle cannot preserve a
stale effect, and a returned Song is independent of the old continuation.
This continuation is not a spell/ability-resolution effect whose recipient
set is frozen by `locks_its_set`.

### Activation-event countering and optional payment branches

`Effect::PlayerMayPayThenElse { player, mana, paid, unpaid }` resumes the
existing mana-payment window and chooses its branch from the actual payment
result. Both branches participate in the shared effect walker. A yes answer
without paid mana does not execute `paid`.

`Effect::CounterEventAbility` uses the exact stack incarnation recorded when
an activation finishes, independently of its source permanent and of ordinary
targets. Mana activations have no stack identity. Copies of the observer retain
that identity, while copying an activated ability does not create an activation
event. The source observer is evaluated after costs; sacrificing the enchanted
creature as a cost does not preserve an attachment-only observer.

`Effect::RemoveEventObjectFromCombat { unblock: true }` resolves the exact event
creature and unblocks only attackers historically blocked by that incarnation
alone. Combat stores one sole-blocker reference or an irreversible multiple
marker per exact attacker, rather than rescanning every historical pairing.
Removing a blocker or reusing its arena handle cannot rewrite that history;
both state fingerprints include the distinction.

### Source-scoped mana: Underdome

`ManaUse::CostsFromMatchingSource` with `Filter::UnCard` follows the physical
card imposing the cost. The receiving spell or ability alone cannot describe a
mixed Un-imposed and ordinary cost. Physical eligibility comes from trusted
rule-print metadata; the engine never interprets `PrintRef`.

Spell and activation pricing retain a compact `SourceAllowance` across mana
ability windows, including it in continuation fingerprints. For an ordinary
base, eligible generic increases provide a quota capped by the final generic
cost. For an Un base, the quota excludes the remaining ordinary-increase floor.
Reductions and selected convoke/delve payments consume the ordinary component
first; this is the engine's explicit mixed-component allocation policy.
Commander tax remains ordinary. North Star's conversion does not turn ordinary
taxes into eligible costs.

Planning and payment share the same allocator. Source-credit pools stay separate
from ordinary counters, including at saturation. Actual mana type, Snow,
generic color requirements and mandatory plain/Snow receipts remain independent
constraints; a successful preview must admit the same exact receipt at commit.
Ordinary payments retain the existing fast path; generic allocation is bounded
by the six mana types, not the numeric cost.

Underdome is hand-authored using the existing DSL. The corpus reader remains
fail-closed where its source grammar has not been verified; no speculative
parser rule is introduced to claim automatic support.

### Greatest toughness

`Amount::GreatestToughnessAmong(&Filter::YOUR_CREATURE)` reads the highest
projected toughness among your creatures. An empty set gives zero. Resolution
reads the board when the amount is used, including counters placed by an earlier
effect of the same ability. `Filter::ANOTHER_CREATURE_YOU_CONTROL` excludes the
source incarnation that made the ability (CR 400.7, 608.2h).

Use the amount for nonnegative results such as life gain, mana production and
generic cost reductions. The reader accepts the battlefield creature counts
for those contexts and leaves characteristic-defining or continuous P/T
formulas that could depend on their own result to a separate rule.

### What a resolution did: "this way" and "that many" (`Amount::ThisWay`)

A sentence that counts what its own spell or ability has already done —
"the creatures that died this way", "the damage dealt this way", "for each
card discarded this way", "then draws that many cards" — is
`Amount::ThisWay(ThisWay::…)`. It is read when its instruction runs
(CR 608.2c) and counts only this resolution's earlier instructions, never a
trigger or anything another spell did. Outside a resolution off the stack it
is 0.

| `ThisWay::` | counts | card |
|---|---|---|
| `DamageDealt` | damage the resolving source dealt (after prevention) | Syphon Soul |
| `DamageDealtToYou` | the part of it dealt to the controller | Mishra's War Machine |
| `Died(&Filter)` | permanents put into a graveyard from the battlefield that matched the filter as they left | Hellfire |
| `Destroyed(&Filter)` | matching permanents successfully destroyed by this resolution, including destruction moved to exile by a replacement; regeneration and indestructible do not count | Multani's Decree |
| `ExiledFromGraveyard(&Filter)` | cards exiled from a graveyard that match the filter in exile | Kirin-Touched Orochi's reflexive triggers |
| `ReturnedToHand(&Filter)` | permanents returned from the battlefield to a hand, matched as they left (`Filter::Another` excludes the source) | Arid Archway |
| `Discarded` | cards discarded | Recall |
| `Milled(&Filter)` | cards milled (CR 701.17a) that match the filter in the graveyard | Grist, the Hunger Tide |
| `PutIntoLibraryFromHand` | cards put from a hand into a library | Winds of Change, Valakut Awakening |
| `Drawn` | cards really drawn: a dredge drew nothing, a doubled draw counts twice | Rise of the Deathbringer |
| `CountersPut(CounterKind)` | counters of that kind put on permanents and players, after replacements | Guinan, Ancient Advisor |

"Put a counter on it. When you do, …" is `ReflexiveTrigger { when:
ReflexiveWhen::ThisWay(ThisWay::CountersPut(kind)), once: true, .. }`: no
counter put, no trigger; several put, still one (CR 603.12).

```rust
// Hellfire: "Destroy all nonblack creatures. Hellfire deals X plus 3 damage
// to you, where X is the number of creatures that died this way."
spell!(&[
    Effect::destroy_all(&NONBLACK_CREATURE),
    Effect::DealDamage {
        amount: Amount::Plus { base: &Amount::ThisWay(ThisWay::Died(&Filter::CREATURE)), offset: 3 },
        target: TargetSpec::Player(PlayerRel::You),
    },
])
// "If it deals damage to you this way, tap it." — a condition on the count:
Effect::IfCondition {
    condition: Condition::AmountAtLeast(Amount::ThisWay(ThisWay::DamageDealtToYou), 1),
    then: &[Effect::TapSelf],
    otherwise: &[],
}
```

`Condition::AmountAtLeast` inside `Effect::IfCondition` reads the amount
through the resolution, so every resolution-only amount works there.
`Destroyed` matches the permanent's characteristics before destruction. It
differs from `Died`: a destination replacement can preserve a successful
destruction without putting the permanent into a graveyard. Count the receipts
in one `GainLife` instruction when the card says "gain 2 life for each";
running one gain per destroyed permanent creates extra life-gain events.

`Amount::ThisWay` counts every player's part. `Amount::ThisWayBy { what, who }`
counts only the part of the players `who` names (whose cards, whose
permanents as they left, or to whom damage was dealt).
`Amount::HighestThisWay(what)` is the greatest part any one player had:
Windfall's "the greatest number of cards a player discarded this way" is
`HighestThisWay(ThisWay::Discarded)` after `DiscardHand { who: EachPlayer }`.

**"That player" inside an each-player instruction** is `PlayerRel::Recipient`:
the player a `DealDamage` to players, `LoseLife`, `GainLifeFor` or
`DrawCardsFor` is applying to now. Its amount is read once per player, every
player's before anything happens:

```rust
// Typhoon: "deals damage to each opponent equal to the number of Islands that player controls."
Effect::DealDamage {
    amount: Amount::ControlledCount { who: PlayerRel::Recipient, filter: &ISLAND },
    target: TargetSpec::Player(PlayerRel::EachOpponent),
}
// Winds of Change: "Each player shuffles the cards from their hand into their library, then draws that many cards."
Effect::ShuffleIntoLibrary { who: PlayerRel::EachPlayer, hand: true, graveyard: false },
Effect::DrawCardsFor {
    amount: Amount::ThisWayBy { what: ThisWay::PutIntoLibraryFromHand, who: PlayerRel::Recipient },
    who: PlayerRel::EachPlayer,
},
```

Anywhere else `Recipient` names nobody.

The verbs that go with it:

- `Effect::DiscardCount { who, count: Amount }` — each player in `who`
  discards `count` cards of their choice (Recall's "Discard X cards").
- `Effect::Repeat { times: Amount, effects }` — the list `times` times, the
  count read once as it begins (Recall's "return a card from your graveyard to
  your hand for each card discarded this way" is a `Repeat` of one
  `ChooseFromYourGraveyard`).
- `Effect::PutAnyFromHandOnBottom` — the controller puts any number of hand
  cards on the bottom of their library, in the order chosen (Valakut
  Awakening); `ThisWay::PutIntoLibraryFromHand` counts them.
- `Effect::ExileDamagedThisWayIfDies` — "if a permanent dealt damage this way
  would die this turn, exile it instead" (Spikefield Hazard): each permanent
  the source has dealt damage to in this resolution, and nothing it only
  aimed at.
- `PlayerRel::EachOtherPlayer` — "each other player" (Syphon Soul). Not
  `EachOpponent`: with teams a teammate is another player and no opponent
  (CR 102.3).

### Ending the game, player relations and death watches (wave 1)

- `Effect::WinGame` — "you win the game" (CR 104.2b): the controller wins
  (with their team), and the game ends at once (CR 104.1). Maze's End:
  `Effect::IfCondition { condition: Condition::ControlDistinctNames(&GATE, 10), then: &[Effect::WinGame], otherwise: &[] }`.
- `Effect::DrawGame` — "the game is a draw" (CR 104.4c).
- `Trigger::LastCounterRemoved { kind }` — "When you remove the last [kind]
  counter from this": its controller took the count from some to none, by an
  effect they control (e.g. its own `Effect::RemoveCounterSelf`) or a cost
  they pay. Another player's effect does not trigger it.
- New counter ids in `counters`: `INTERVENTION`, `WIND`, `GLYPH`, `SCREAM`,
  `SOUL`, `LUCK`.
- `PlayerRel::EachOtherPlayer` — "each other player" (not `EachOpponent`).
- `PlayerRel::MostLifeOrTied` — every player with the most life or tied.
- `PlayerRel::DefendingPlayer` — the defending player of an ability of an
  attacking creature (CR 508.5): the player the source attacks (or the
  controller of the planeswalker it attacks). Works in `LoseLife`'s target,
  in `TargetSpec::CardInGraveyard(&filter, PlayerRel::DefendingPlayer)` for a
  granted attack trigger (Hive of the Eye Tyrant), and wherever an effect
  names a player. Not the same as `Filter::ControlledByDefendingPlayer`.
- `PlayerRel::OwnerOfEvent` — the owner of the triggering event's object
  (Reincarnation's "its owner's graveyard").
- `Effect::ChoosePlayerFrom { among }` — "choose a player with the most life
  or tied for most life": the controller picks one of `among` (asked only
  with more than one); the rest of the resolution reads `PlayerRel::Chosen`.
- `Effect::CantBeBlockedByPlayerThisTurn { by }` — each target can't be
  blocked by creatures the player `by` names (as it resolves) controls this
  turn (The Black Gate: `by: PlayerRel::Chosen` after `ChoosePlayerFrom`).
- `Effect::ReturnAllOwnedToHand { filter, owner }` — "return all artifacts
  target player owns to their hand" (Hurkyl's Recall: target
  `TargetSpec::AnyPlayer`, `owner: PlayerRel::Chosen`).
- `Effect::DestroyAllExceptChosen { filter, keep }` — "choose up to two
  creatures, then destroy the rest" (Mount Doom), nothing targeted.
- `Effect::ReturnFromGraveyardOf { whose, filter }` — the controller chooses
  a matching card from `whose`'s graveyard as this resolves and returns it to
  the battlefield under its owner's control (Reincarnation's delayed trigger,
  `whose: PlayerRel::OwnerOfEvent`, inside `Effect::WhenTargetDiesThisTurn`).
- `Effect::TopOfYourGraveyard { filter }` — "the top [filter] card of your
  graveyard" (Corpse Dance). Moves nothing: it names the card, untargeted (CR
  115.1), and the instructions after it read that card as a target, so
  `Effect::reanimate(TargetSpec::Object(&Filter::Any))`, `Effect::ModifyTargets`
  and an `Effect::AtNextEndStep` about it all work. With no such card they do
  nothing. Spell abilities only: `graveyard_order::card_reads_order` looks there
  to turn on CR 404.3's ordering question, so another kind of ability needs
  that function taught first.
- `Effect::WhenSourceDiesThisTurn { effects }` — "when this creature dies
  this turn, …" (Golden Guardian); `Effect::ReturnSourceFromGraveyard { face: Some(1), .. }`
  inside it returns the card that died, transformed.
- `Trigger::AttackWithAtLeastMatching { n, filter }` — "whenever you attack
  with at least two creatures that have first strike, double strike,
  vigilance, and/or haste" (Path of Mettle).
- `Effect::DestroyRandom { filter }` — "choose a creature at random that
  attacked this turn. Destroy that creature" (Metzali).
- `Effect::RevealTopPutOntoBattlefield { count, picks }` — "reveal that many
  cards … you may put a creature card and/or a land card from among them onto
  the battlefield. Put the rest on the bottom in a random order" (Ojer
  Kaslem: `count: Amount::EventAmount`, `picks: &[&Filter::CREATURE, &Filter::LAND]`).
- `Effect::PickEach { from, picks, rest }` — the same for any cards and any
  destination: "look at the top four cards of your library. You may reveal a
  creature card and/or a land card from among them and put them into your
  hand. Put the rest on the bottom in any order" is
  `from: PickFrom::LookedTop { count, reveal_picked: true }`, one
  `CardPick { filter, to }` for each kind in printed order, and
  `rest: ChooseMove::BottomOfLibraryChosenOrder`. `PickFrom::RevealedTop`
  shows the cards to everybody, `PickFrom::Zone(ChooseZone)` takes the cards
  of a zone ("you may put a creature card and/or a land card from your hand
  onto the battlefield", `rest: ChooseMove::None`). A card is taken for one
  pick only, and everything moves as one event: never write two choices one
  after another for a sentence that names both cards.
- `Effect::AskPlayers { players, needs }` — "each player may …": the players
  are asked one after another in turn order, and only then does anything
  happen (CR 101.4). It stands as the `first` of a `CaptureAffected`; what
  follows acts on `PlayerRel::RememberedPlayer` (who said yes),
  `RememberedOpponent` (those of them who are your opponents) or
  `UnrememberedPlayer` (everybody else, also those who were not asked). A
  player who cannot do it is not asked: `AskNeeds::CardsInHand(1)` for "may
  discard a card", `AskNeeds::Search` for "may search their library",
  `AskNeeds::Draw(n)` for "may draw four cards", alone or with something else:
  nobody chooses to draw who can't draw all of them now (CR 121.2b, 121.3), and
  an empty library is no reason. "If they do, … If they don't, …" about one
  target is an `IfCondition` on `Amount::Players(PlayerRel::RememberedPlayer)`
  (Kuroki, Thief of Talents).
- `Effect::CantAttackYouNextTurn { players }` — "can't attack you during
  their next turn": one restriction for each player named. It waits
  (`Duration::DuringAffectedPlayersNextTurn`) until that player's next turn
  begins and ends with that turn (CR 508.1c, CR 611.2).
- `Effect::PlayersChooseMode` with one player in `players` is a choice that
  somebody other than the ability's controller makes between two sentences:
  a villainous choice (CR 701.55) and "target opponent may have you …. If
  they don't, …". `labels` are the two printed halves and are what the
  player reads; in a branch `PlayerRel::EventPlayer` is the player who
  chose. "Each opponent faces a villainous choice" stands in a
  `ForEachPlayer`, because each of them chooses and is dealt with before
  the next one chooses.
- `Effect::ForEachPlayer { players: PlayerRel::ControllerOfTarget, .. }` settles
  who controls the target before anything in it happens: "Gain control of
  target permanent. That opponent draws three cards" is about the player who
  had it (CR 608.2h).
- What a `CaptureAffected` remembers of `Effect::Amass` is the amassed Army
  alone, whether or not counters were put on it (CR 701.47b–c), and of the
  attach effects (`AttachSlot`, `AttachObject`) each Equipment, Aura or
  Fortification that *became* attached: one that was on that permanent
  already is not among them (CR 701.3b).
- `Effect::PlayerScries { player, amount }` — each player named scries in
  their own library.
- `Effect::PlayersSearch { players, filter, count, find, shuffle }` — each
  player named searches their own library for up to `count` cards (for exactly
  that many with `Filter::Any`); everything found moves as one event, then
  they shuffle. `SearchShuffle::Named` is "each player searches …, then
  shuffles" and shuffles also the library of a player who can't search;
  `SearchShuffle::Searched` is "each player who searched this way shuffles".
  "May search" is an `AskPlayers` in front of it.
- "May search …, then shuffle" for one player is a `MayDo` (`MayDoFor`) around
  the search. A player who can't search is not asked, and nobody shuffles;
  "search …, then shuffle" shuffles all the same (rulings on *Leonin Arbiter*).
- `Effect::EntersWith { filter, kind, amount, effects }` — carries `effects`
  out, and every permanent they put onto the battlefield that matches `filter`
  enters with that many more counters: "return it … with a finality counter on
  it", "if a creature enters this way, it enters with two additional +1/+1
  counters on it". The filter reads the permanent as it would be on the
  battlefield (CR 614.12); replacement effects that change counters apply.
- `Effect::CountersInExile { card, kind, amount }` and
  `Effect::GainSuspend { card }` — "put three time counters on that card. If it
  doesn't have suspend, it gains suspend": cards in exile, usually the ones a
  `CaptureAffected` remembers, named one by one through `ForEachRemembered` and
  `TargetSpec::EventObject`. The owner counts down and may cast the card
  (CR 702.62); it loses suspend as it leaves exile.
- `Effect::PlayRemembered { filter, grant, duration, limit }` — a permission
  over the cards a `CaptureAffected` around it remembered, for everything
  `ExileWithPermission` cannot say: a number of uses ("you may play one of
  those cards": `limit: Some(1)`), a price, or terms for lands. The grant is
  built from `ZonePlayGrant::exiled()`: `.with_lands()` for "play",
  `.to_owners(who)` for "its owner may play it",
  `.priced(AltCastPrice::NormalPlus(cost))` for "costs {2} more",
  `.priced(AltCastPrice::PayLifeEqualToManaValue)`, `.spending(mana)`,
  `.riding(ZonePlayCastRider::LandsEnterTapped)`. "For as long as it remains
  exiled" is `Duration::Indefinitely`. A `filter` other than `Filter::Any`
  holds `Filter::Reference`, which is the card.
- `MoveSubject::SourceAndTargets(targets)` and
  `Effect::ShuffleSourceAndTargetsIntoOwnersLibraries` — "this card and target
  card": both move in one event, and the one that is still there moves alone
  when the other is gone.
- `ReflexiveEvent::Sacrificed(&Filter)` — "you may sacrifice a creature.
  When you do, …": `Effect::MayDo { effects: &[Effect::SacrificeFilter { who: PlayerRel::You, filter: &Filter::CREATURE }] }`
  directly followed by `Effect::Reflexive { when: ReflexiveEvent::Sacrificed(&Filter::CREATURE), effects, target }`
  (Grist's −2).
- `Effect::RepeatWhile { effects, condition }` — "… if [condition], [more]
  and repeat this process" (Grist's +1): one pass of `effects`, then again
  while `condition` holds of what that pass did. `Amount::ThisWay` inside
  counts only the current pass:
  `RepeatWhile { effects: &[CreateToken(INSECT), Mill 1, IfCondition { condition: AmountAtLeast(ThisWay(Milled(&INSECT_CARD)), 1), then: &[AddCounterSource loyalty 1], otherwise: &[] }], condition: AmountAtLeast(ThisWay(Milled(&INSECT_CARD)), 1) }`.
- A static ability that "functions everywhere but the battlefield"
  (CR 113.6c; Grist's "as long as Grist isn't on the battlefield, it's a 1/1
  Insect creature in addition to its other types") is
  `static_ability!(Filter::This, modifier, zone = ZoneRef::NotBattlefield)`,
  one per layer (`AddType`, `AddSubtype`, `SetPT`).
- `resolves_if_targets_illegal = true` on `triggered!` — Gilded Drake's
  "this ability still resolves if its target becomes illegal".

### Combat memory, damage this turn, attachments and control sets (wave 2)

Engine side: `docs/engine-internals/events.md` §"What combat and damage leave
behind (wave 2)" and §"The reference object (RuleContext::reference)". A
relational filter reads the **reference object**: a resolution's first
target, else its triggering event's object (the `about` object of an
`Effect::AtEndOfCombat` delayed trigger), and, while a second target is
chosen, the first target. Nowhere else does it match anything.

Filters:

- `Filter::Blocked` — an attacking creature that became blocked this combat
  (CR 509.1h), even after its blockers leave combat. It is false before
  blockers are declared and after the attacker leaves combat. The filter macro
  spells it `f!(blocked CREATURE)` (Warpath).
- `Filter::Reference` — the reference object itself.
- `Filter::BlockingReference` — blocking the reference object now (Feint:
  `Effect::TapAll { filter: &Filter::BlockingReference }`).
- `Filter::BlockedByReferenceThisTurn` — was blocked this turn by the
  reference object, both still the objects they were (Glyph of Doom, Glyph of
  Reincarnation).
- `Filter::BlockedReferenceThisTurn` — blocked the reference object this turn
  (as a `second_targets` requirement: Glyph of Delusion's Wall).
- `Filter::BlockedThisTurnBy(&inner)` — was blocked this turn by a creature
  the inner filter matches now (Glyph of Delusion's first target:
  `BlockedThisTurnBy(&WALL)`).
- `Filter::AttachedTo(&inner)` — attached to a permanent the inner filter
  matches, read with the same "you" (Remove Enchantments: Auras you own
  attached to permanents you control, or to attacking creatures your
  opponents control).
- `Filter::SharesTypeWithReference(types)` — has a card type among `types`
  that the reference also has (Gauntlets of Chaos' second target:
  `SharesTypeWithReference(TypeSet::ARTIFACT.union(TypeSet::CREATURE).union(TypeSet::LAND))`
  next to `ControlledByOpponent`).
- `Filter::DealtDamageToSourceThisTurn` — dealt damage this turn to the
  source, as the object that dealt it (Brine Hag's dies trigger: "all
  creatures that dealt damage to it this turn").
- `Filter::DealtDamageBySourceThisTurn` — was dealt positive damage this
  turn by the source, after prevention and redirection. Both source and
  recipient are the exact incarnations recorded by the damage event; a
  returned permanent is a new object. Damage history is engine state, so
  public-view readers answer unknown rather than infer it from marked damage.
- `Filter::DealtDamageToPlayerThisTurn(who)` — dealt damage this turn to a
  player `who` names, combat damage or not, as the object it is now
  (CR 400.7): "target creature that dealt damage to you this turn"
  (*Reciprocate*, `PlayerRel::You`), "if this creature dealt damage to an
  opponent this turn" (`Condition::SourceMatches` of
  `PlayerRel::EachOpponent`), an opponent who has left since included
  (CR 800.4a). The reader writes it for `dealtDamageToYouThisTurn` and
  `dealtDamageToOppThisTurn`; the history is in no view, so the client and the
  house AI answer unknown.
- `Filter::HasToxic` — has toxic, whatever the number (CR 702.164a), read off
  the abilities it has now: a creature that lost its abilities has none. The
  reader writes it for `withToxic`.
- `Filter::AttackingDefender(DefenderIs)` — attacking what the `DefenderIs`
  describes. Inside `Trigger::Attacks` it is "whenever a creature attacks [a
  player who …]": `Player(rel)` ("one of your opponents", "enchanted player",
  "the player with the most life or tied for most life"), `Monarch`,
  `PlayerWithMoreLifeThanYou`, `PlayerNoOpponentTops`,
  `PlayerControlling(filter, n)`, `PlaneswalkerOf(rel)` and `Battle`. An attack
  on a planeswalker or a battle is none on a player (CR 508.3a). "Creatures
  attacking that player" is `Player(PlayerRel::DefendingPlayer)`. The same words
  ask "if that player is the monarch" as `Condition::AttackedPlayerIs`, of the
  player the triggering creature was declared attacking, and "while you have
  the most life" as `Condition::PlayerIs(who, what)`. The reader writes them for
  `Attacked$`; no card targets by them, so the client and the house AI answer
  unknown.
- `Amount::TimesDoneThisTurn(who, &[TurnDeed])` — how often a player has done
  any of these things this turn, added up: scry and surveil (with at least one
  card), a loyalty ability, a cycling ability, an ability of a card in a
  graveyard, a spell cast from one. "If you've scried or surveilled this turn"
  is `Condition::AmountAtLeast(…, 1)`. Kept and hashed only in a game with a
  card that asks (`state/deeds.rs`).
- `Condition::FirstSpellOfGame` — "if this spell is the first spell you've cast
  this game". Of a spell on the stack it asks for that very casting, so another
  spell cast in answer changes nothing; of a card that is about to be cast,
  whether you have cast none.
- `Modifier::MustAttackDefender(DefenderIs)` — the attack requirement of
  `Modifier::MustAttackPlayer` for a player who is described, read as attackers
  are declared: "attacks an opponent with the most life among your opponents
  each combat if able" is `DefenderIs::PlayerNoOpponentTops`. "Can't attack
  Jaces you control" needs no modifier of its own: it is
  `Modifier::CantBeAttackedBy` on those planeswalkers.
- `Effect::AttacksWhom { whom, or_planeswalker }` — "… that's tapped and
  attacking that player [or a planeswalker they control]": said before
  `CreateTokenAttacking`, `PutOntoBattlefieldAttacking` or `JoinAttack`, and
  holds for the rest of the resolution. The choice of CR 508.4 is then between
  what the sentence allows and is not asked when that is one thing; a player who
  has left is not attacked (CR 508.4a).
- `Effect::JoinAttack(DefinedObjects)` — the rest of "put it onto the
  battlefield tapped and attacking" for an effect that has put the card there by
  itself, as `PeekAndReveal` does: `if_picked: &[Effect::JoinAttack(
  DefinedObjects::Spec(TargetSpec::EventObject))]`. It never "attacked"
  (CR 508.3a).
- `Effect::ReturnExiledGroupLandsTapped` — inside
  `Effect::AtNextEndStepIfStillExiled`: every card of the group comes back under
  its owner's control, a land tapped.
- `Filter::Prepared` — is prepared (CR 723.3a). The client and the house AI read
  it off the prepared spell a view shows.
- `Filter::PreparedSpell` — the copy of a prepare spell that was cast because its
  permanent was prepared (CR 723.3c), for "whenever you cast a prepared spell";
  the same card cast from a hand is none.
- `Filter::NthMatchingSpellThisTurn(n, filter)` — the `n`th spell matching
  `filter` its caster cast this turn, "your fourth noncreature spell each turn";
  the spell itself must match `filter` too, which the reader writes beside it.
- `Trigger::LeavesBattlefieldTo { to, filter }` — goes from the battlefield to
  one of these zones: "is returned to its owner's hand", "leaves the battlefield
  without dying". It looks back (CR 603.10a) and triggers for each permanent.
- `Trigger::OneOrMoreBecomeTapped(filter)` — once for permanents tapped at one
  time (CR 603.2c); entering tapped is not becoming tapped (CR 603.2e).
- `Trigger::CountersPutTogether { kind, by, filter }` — "whenever you put one or
  more +1/+1 counters on one or more other Heroes you control": once for all the
  counters of the kind that one instruction puts on such permanents, and
  `Amount::EventAmount` is how many they are together. `Trigger::CountersPut`
  and `Trigger::CountersPlaced` trigger for each permanent. A permanent that
  enters with counters is a time of its own.
- `Trigger::Performs` with `KeywordAction::LeaveToChance` — "whenever you discard
  one or more cards at random, select targets or choose modes at random, flip one
  or more coins, or roll one or more dice": once for each time. Whatever makes a
  player select at random calls `GameState::note_chance`.
- `Trigger::AnyOf(&[…])` — one ability with several trigger events, "whenever you
  scry or surveil", so that "only once each turn" counts them together.
- `Trigger::OnlyOnce(&…)` — "this ability triggers only once", marked on the
  permanent and gone with it (CR 400.7).
- `Trigger::DiscardedThis` — "when you discard this card", whoever made you.
- `Filter::Emerged` — cast for an emerge cost, and since then the same object
  (CR 400.7d): true of the spell, of its copies and of the permanent it
  became, false once that left and came back. The fact (`Rider::Emerged`) is
  written only in a game that holds a card asking for it. The client and the
  house AI answer unknown.
- `Filter::HasDealtDamage` — has dealt damage since it became the permanent it
  is, in combat or not, to a player or a permanent; its negation is "as long
  as it hasn't dealt damage yet" (Palladia-Mors, the Ruiner). It outlasts the
  turn, unlike `DealtDamageToPlayerThisTurn`, and is false again for a
  permanent that left and came back (CR 400.7). Kept as
  `Rider::HasDealtDamage`, only in a game that holds a card asking for it. The
  reader writes it for `dealtDamagetoAny`; the client and the house AI answer
  unknown.
- `Filter::BlockingSource` / `BlockedBySource` now also answer for a source
  that has left the battlefield, as it last existed (Abu Ja'far:
  `Trigger::Dies(&Filter::This)` →
  `Effect::destroy_all_no_regen(&Filter::Or(&[Filter::BlockingSource, Filter::BlockedBySource]))`).
- `Filter::ControlledByDefendingPlayer` and `PlayerRel::DefendingPlayer` on
  an ability of an attacking creature name the player that creature attacks
  (CR 508.5), at any table size, and still that player once it has been
  removed from combat (killed in response to its own attack trigger).

A continuous effect whose filter reads the reference keeps the object it is
about: Feint's "prevent all combat damage that would be dealt this turn by
that creature and each creature blocking it" is
`Effect::continuous(&Filter::Or(&[Filter::Reference, Filter::BlockingReference]), Modifier::PreventDamageFromIt, Duration::UntilEndOfTurn)`,
and since a prevention does not lock its set (CR 611.2c) a creature that
blocks it later is covered too; an effect that changes characteristics or
control is bound to the objects the filter names as it resolves. A second
target whose requirement reads the reference makes the spell or ability
castable or activatable only when some legal first target leaves a legal
second one.

Amounts:

- `Amount::DamageThisTurn { to, by, combat }` — damage dealt this turn (after
  prevention) to `to` by sources `by` matches **as they were when they dealt
  it**, `combat: Some(true)` combat only, `Some(false)` noncombat only, `None`
  both. `DamageTo::You` (the controller), `DamageTo::Source` (the source; in a
  dies trigger, the creature that died), `DamageTo::Anything`. Reverse
  Polarity: `Amount::Times { base: &Amount::DamageThisTurn { to: DamageTo::You, by: &Filter::ARTIFACT, combat: None }, factor: 2 }`;
  Blazing Effigy: `Amount::Plus { base: &Amount::DamageThisTurn { to: DamageTo::Source, by: &Filter::And(&[Filter::Named("Blazing Effigy"), Filter::Another]), combat: None }, offset: 3 }`.

Conditions and triggers:

- `Condition::SourceWasBlockedThisTurn` — the ability source's exact
  battlefield incarnation was declared blocked earlier this turn. It compares
  the source's event-time object and version with `PerTurn::blocks`, not its
  current card, and is checked both when the trigger is collected and when it
  resolves (CR 400.7, CR 603.4). Fyndhorn Druid uses it on
  `Trigger::Dies(&Filter::This)`.
- `Condition::EventBlockedByOthers { some, none }` — intervening "if" about
  the triggering event's creature: at least one creature other than this
  source blocking it matches `some`, and none blocking it matches `none`
  (Wall of Caltrops on `Trigger::BlocksCreature`).
- `Condition::AfterCombat` — "cast this spell only after combat": the
  postcombat main phase or the end phase (`spell!(…, condition = Some(Condition::AfterCombat))`).
- `Trigger::DealsCombatDamageToYou(&filter)` — a matching source deals combat
  damage to the ability's controller, once per source; the source is the
  event object (Contested War Zone: `PlayerRel::ControllerOfEvent` gains
  control of the land).

Modifiers:

- `Modifier::MustBeBlockedByAllAbleMatching(&filter)` — every creature the
  filter matches that can block the affected creature does (Marble Priest:
  Walls).
- `Modifier::AssignsNoCombatDamage` — the affected creature assigns no combat
  damage (Floral Spuzzem's "if you do, this creature assigns no combat damage
  this turn": `Effect::continuous(&Filter::This, Modifier::AssignsNoCombatDamage, Duration::UntilEndOfTurn)`).
  Not a prevention: nothing is assigned, divided, dealt or prevented.

Effects:

- `Effect::WheneverTargetDealtDamageThisTurn { by, effects }` — a delayed
  trigger for the rest of the turn: each time the first target is dealt
  damage by a source `by` matches; "that much" is `Amount::EventAmount`
  (Glyph of Life: target Wall, `by` an attacking creature,
  `effects: &[Effect::GainLife { amount: Amount::EventAmount }]`).
- `Effect::AtEndOfCombatThisTurn { about, effects }` — "at this turn's next
  end of combat" (Glyph of Doom): `Effect::AtEndOfCombat`, except that the
  delayed trigger lapses with the turn; resolved after combat it never fires.
  Glyph of Doom: `AtEndOfCombatThisTurn { about: TargetSpec::Object(&WALL), effects: &[Effect::destroy_all(&BLOCKED_BY_IT)] }`
  with `BLOCKED_BY_IT = Filter::And(&[Filter::CREATURE, Filter::BlockedByReferenceThisTurn])`
  (the delayed trigger's reference is its `about` object, the Wall).
- `Effect::DealHalfOfSpellDamage { spell }` — Backdraft: one of the spells
  `spell` matches cast this turn (the controller picks with more than one;
  picking the spell names its caster), half of what it dealt this turn
  rounded down, to its caster.
- `Effect::MoveTargetAuraToAnother { types }` — Enchantment Alteration: the
  target Aura moves to another permanent sharing a type in `types` with the
  permanent it is on and that it could enchant (the controller chooses as it
  resolves; only the Aura is targeted). Target:
  `TargetSpec::Object(&Filter::And(&[AURA, Filter::AttachedTo(&CREATURE_OR_LAND)]))`
  with the pool's own filter names.
- `Effect::ExchangeLifeTotals { with }` — Mirror Universe: with the targeted
  opponent (`targets = Some(TargetReq::one(TargetSpec::AnyOpponent))`,
  `with: PlayerRel::Chosen`, which is how a resolution reads its target
  player, as Hurkyl's Recall does); all or nothing (CR 701.12a).
- `Effect::TargetPlayersExchangeLifeTotals` — "two target players exchange
  life totals" (Soul Conduit), with
  `targets = Some(TargetReq::exactly(TargetSpec::AnyPlayer, 2))`: the two
  named players with each other, and nothing where one of them is gone.
- `Effect::GainControlAll { filter, to }` — every permanent `filter` matches
  comes under `to`'s control for the rest of the game (Rohgahh of Kher Keep:
  `Effect::ChoosePlayerFrom { among: PlayerRel::EachOpponent }` then
  `GainControlAll { filter: …, to: PlayerRel::Chosen }`).
- `Effect::DestroyAurasOnTargets` — every Aura attached to any of the
  resolution's targets (Gauntlets of Chaos, after `Effect::ExchangeControl`,
  inside `IfCondition { condition: AmountAtLeast(ThisWay(ThisWay::ControlChanged), 2), .. }`).
- `Effect::ReturnPerBlockedDeath { filter }` — Glyph of Reincarnation's second
  sentence, after `Effect::destroy_all_no_regen(&Filter::And(&[Filter::CREATURE, Filter::BlockedByReferenceThisTurn]))`
  in the same resolution: for each creature that died this way, one card
  `filter` matches from the graveyard of the player who controlled it as it
  became blocked by the reference Wall; the controller picks after every
  death, all enter at once under their owners' control.

### Tokens attacking, last-turn history, chosen values, would-destroy, improvise (wave 3)

- `Effect::CreateTokenAttacking { token, amount, sacrifice_at_next_end_step }`
  — "create … tokens that are tapped and attacking" (CR 508.4): during a
  combat of their controller's turn they enter tapped and attacking, the
  controller choosing per token which defending player (or planeswalker of
  theirs) it attacks, asked only with more than one option; they never
  "attacked" (no attack trigger hears them, CR 508.3a). Outside combat they
  only enter tapped (CR 506.3b). `sacrifice_at_next_end_step: true` is
  "Sacrifice them at the beginning of the next end step". Den of the
  Bugbear's granted trigger: `Trigger::Attacks(&Filter::This)` →
  `CreateTokenAttacking { token: &tokens::GOBLIN_1_1_RED, amount: Amount::Fixed(1), sacrifice_at_next_end_step: false }`
  (check the token constant's exact name in `crate::tokens`).
- `Effect::WheneverYouAttackThisTurn { effects }` — "whenever you attack this
  turn" (Dalkovan Encampment): a delayed trigger firing on each of the
  controller's declarations of attackers for the rest of the turn (ruling:
  "each time you declare at least one creature as an attacker"), even if the
  source is gone; nothing on the next turn.
- `Modifier::CantAttackPlayerIdleLastTurn` — Arboria:
  `static_ability!(Filter::CREATURE, Modifier::CantAttackPlayerIdleLastTurn)`.
  A player who neither cast a spell nor put a nontoken permanent onto the
  battlefield during their last turn (a player who has had no turn yet
  included) can't be attacked; their planeswalkers can.
- `Filter::OfSourceChosenColor` — of the colour the source chose as it
  entered (`EnterModifier::ChooseColor`).
- `Filter::OfSourceChosenCardType` — has the card type chosen for the source
  by `EnterModifier::ChooseCardType`. It reads projected characteristics and
  belongs in a source-relative modifier such as `Modifier::ProtectionFrom` or
  `Modifier::PlayerProtectionFrom { who, from }`; the latter applies only the
  damage-prevention and targeting parts of protection to a player (CR 702.16b).
- `Condition::ChosenOpponentControls(&filter)` — the opponent the source chose
  as it entered (`EnterModifier::ChooseOpponent`) controls a matching
  permanent. Jihad: `enter_modifiers = &[EnterModifier::ChooseColor, EnterModifier::ChooseOpponent]`;
  `static_ability!(WHITE_CREATURE, Modifier::ModifyPT(2, 1), condition = Some(Condition::ChosenOpponentControls(&NONTOKEN_OF_CHOSEN)))`
  with `NONTOKEN_OF_CHOSEN = Filter::And(&[Filter::Not(&Filter::IsToken), Filter::OfSourceChosenColor])`
  (a `const`); the state trigger
  `triggered!(Trigger::State(&Condition::Not(&Condition::ChosenOpponentControls(&NONTOKEN_OF_CHOSEN))), &[Effect::SacrificeSelf])`.
- `Filter::SharesAColorWith(&filter)` — shares a colour with a battlefield
  permanent the inner filter matches (a colourless object shares none).
  Invoke Prejudice: `Trigger::SpellCast(&Filter::And(&[Filter::CREATURE, Filter::ControlledByOpponent, Filter::Not(&Filter::SharesAColorWith(&YOUR_CREATURE))]))`
  → `Effect::PlayerMayPayOr { player: PlayerRel::ControllerOfEvent, mana: Amount::TargetCmc, effect: &Effect::CounterTargetSpell }`
  with `targets = Some(TargetReq::one(TargetSpec::EventObject))` (as In the
  Eye of Chaos).
- `Condition::TargetSpellWouldDestroy(&filter)` — Equinox: a granted
  `Modifier::GrantActivatedDefinition(&EQUINOX_ABILITY)` whose ability is
  `activated!(Cost::TAP, &[Effect::IfCondition { condition: Condition::TargetSpellWouldDestroy(&YOUR_LAND), then: &[Effect::CounterTargetSpell], otherwise: &[] }], targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any))))`
  (check `activated!`'s target field spelling). It reads the spell's own
  top-level `Destroy` aimed at its targets and its `DestroyAll` sweeps; not a
  destruction behind a choice, by damage or by sacrifice (rulings).
- Improvise (CR 702.126a): `improvise = true` on the face (Whir of
  Invention); the cast asks which untapped artifacts to tap, each paying {1}
  of generic mana, through the same tap question as convoke.
  `Effect::NextSpellThisTurnHasImprovise` (Archway of Innovation) gives the
  controller's next spell this turn improvise; that cast spends it.

### Paying per unit, the last card drawn, sacrificed totals (wave 3, push B)

- `Effect::PlayerMayPayManaEachThenElse { player, each, times, paid, unpaid }`
  — Cyclone's "sacrifice this enchantment unless you pay {G} for each wind
  counter on it. If you pay, …": the price `each` repeated `times` (evaluated
  as it resolves, e.g. `Amount::CountersOnSource(counters::WIND)`), asked and
  paid at once; `paid` runs on a payment,
  `unpaid` otherwise; a price of nothing is paid.
- `Effect::UntapChosenPayingEach { who, filter, each }` — Magnetic Mountain's
  "that player may choose any number of tapped blue creatures they control
  and pay {4} for each creature chosen this way. If the player does, untap
  those creatures": a choice (`ChoicePrompt::Untap`, any number), then one
  payment of `each` per chosen permanent; unpaid, nothing untaps. For
  "each player's upkeep … that player", `who: PlayerRel::ActivePlayer` on
  `Trigger::StepBegin { step: StepKind::Upkeep, whose: PlayerRel::EachPlayer }`
  (as Howling Mine); the "don't untap" half is
  `Modifier::DoesNotUntap` on the blue creatures.
- `CostPart::DiscardLastDrawnThisTurn` — Jandor's Ring's "Discard the last
  card you drew this turn": the payer's last card drawn this turn while it is
  still in their hand; otherwise the ability is not offered.
- `Amount::SacrificedTotalPower` and `Effect::ExileSourceAndSacrificed` —
  Sword of the Ages: `cost!(TapSelf, SacrificeSelf, SacrificeX(&YOUR_CREATURE))`
  ("any number of creatures you control" is X chosen at activation), deal
  `SacrificedTotalPower` (their powers as they last existed), then exile the
  source and those cards from the graveyards.
- A spell's mana value on the stack counts X as chosen (CR 202.3e): Whir of
  Invention cast for X=2 has mana value 5 there.

### An Aura's trigger about its creature (Infinite Authority)

- `Trigger::AttachedBlocksOrBecomesBlockedBy(&filter)` — "Whenever enchanted
  (equipped) creature blocks or becomes blocked by a creature [filter]": the
  Aura's own triggered ability, never `Modifier::GrantTriggered` (its
  controller is the Aura's, CR 603.3a, and a creature that lost its abilities
  still has it fire). Once per pair; the other creature is
  `TargetSpec::EventObject`, the attached creature as it was then is the
  trigger's subject.
- `Trigger::AttachedBlocksOrBecomesBlockedByOneOrMore(&filter)` — the same
  source-owned trigger for "blocks or becomes blocked" without "by a
  creature": once when the attached creature blocks and once when it becomes
  blocked, however many opposing creatures are declared on that side (CR
  509.3a, 509.3c). `Filter::AttachedToBySource` selects the attached creature
  for its effects; the source's controller still controls the ability.
- `Effect::AtNextEndStepAboutSubject { effects }` — "at the beginning of the
  next end step, … the first creature": a delayed trigger about that subject,
  carried through delayed triggers made in between (`AtEndOfCombat`); in
  `effects` it is the event object and `Filter::Reference`
  (`Effect::AddCounterFilter { filter: &Filter::Reference, .. }`).

### Replacing a draw: dredge, Chains of Mephistopheles, Aladdin's Lamp (K12)

- `AbilityDef::Replacement(ReplacementRule::Dredge(n))` — "Dredge N"
  (CR 702.52a). It works from the owner's graveyard only and needs at least
  N cards in their library (702.52b); the engine offers it on every draw of
  theirs, card by card, as "mill N and return this card to your hand
  instead".
- `AbilityDef::Replacement(ReplacementRule::DiscardInsteadOfLaterDraws)` —
  Chains of Mephistopheles' whole sentence: every player's draws but the
  first of their draw step; discard a card, then draw; with an empty hand,
  mill a card instead of drawing. Several Chains each apply once.
- `Effect::NextDrawLooksAtTop { count: Amount }` — Aladdin's Lamp's "The
  next time you would draw a card this turn, instead look at the top X cards
  of your library, put all but one of them on the bottom of your library in
  a random order, then draw a card". With `x_value = ActivationX::AtLeast(1)`
  on the `activated!` for "X can't be 0" (as Lair of the Hydra).
- The drawing player orders several replacements of one draw (CR 616.1);
  the engine asks when the order matters.

### Next-turn upkeep delayed triggers and cumulative upkeep (`AtNextTurnsUpkeep`, `ManaUse::CumulativeUpkeep`, `Filter::HasCumulativeUpkeep`)

- `Effect::AtNextTurnsUpkeep { effects }` — "at the beginning of the next
  turn's upkeep" (CR 603.7b): registers a one-shot delayed triggered ability
  that triggers at the beginning of the next upkeep step regardless of whose
  turn it is, unlike `Effect::AtNextUpkeep` ("at the beginning of your next
  upkeep").
- `ManaUse::CumulativeUpkeep` — "Spend this mana only to pay cumulative
  upkeep costs" (CR 106.6, CR 702.24a; Adarkar Unicorn, Snowfall): restricted
  mana admitted only when paying a cumulative upkeep trigger's mana cost (and
  unavailable for spells, activated abilities, or other resolution taxes).
- `Filter::HasCumulativeUpkeep` — matches a permanent with at least one active
  printed or Layer 6 granted cumulative upkeep triggered ability (CR 702.24a;
  Balduvian Shaman's "that doesn't have cumulative upkeep").

### Dynamic conditions and exact-object instructions

`Condition::AmountIsEven(amount)` tests the evaluated magnitude, with zero
even; `Condition::Not` supplies the odd branch. Choose whether to test it
when a trigger fires, as an intervening condition, or inside a resolving
`IfCondition`: those are different timing contracts.

`Amount::LifeTotal(player)` reads the first player named by the relation,
floored at zero. `Amount::Divided { base, divisor: NonZeroU32, round_up }`
divides a magnitude by a positive integer; `round_up: false` rounds down.
`Amount::divided(&base, divisor, round_up)` is the const constructor and
rejects a zero divisor.
`Effect::DiscardAmountForPlayers { who, amount }` and
`Effect::SacrificeAmountForPlayers { who, filter, amount }` evaluate the
number separately for each named player as their instruction begins.
`PlayerRel::Recipient` inside the amount names that player. They gather
choices in APNAP order before moving any cards or sacrificing any permanents;
each player chooses from their own hand or matching permanents. A player with
fewer eligible objects supplies all they have. Separate instructions in a
sequence read the state left by earlier instructions.

`Condition::ChosenColorIsUniqueMostCommon(&filter)` counts the colors of
matching battlefield permanents controlled by the source's entry-chosen
opponent. Each multicolored permanent contributes to every color it has;
colorless permanents contribute none. The chosen color must occur at least
once and strictly exceed each other color. A tie, missing choice or departed
chosen opponent makes it false. The filter scopes the whole population
(for example, nontoken permanents), not just permanents of the chosen color.
Combine its negation with `Trigger::State` for a state-triggered consequence.

`PtCount::CountersOnAffected(kind)` reads each affected object's own counters.
`PtCount::HighestLifeTotal(PlayerRel)` is the highest life total among those
players still in the game, and `PtCount::HalfRoundedUp(&count)` half of another
count (Malignus: "half the highest life total among your opponents, rounded up").
`ModifyPTByCount` and `ReducePTByCount` use this count for layer 7c adjustments
such as Clamavus's bonus and Toxrill's reduction.

`Modifier::ModifyPTByAmount { power, toughness }` evaluates independent signed
`Amount`s relative to the continuous effect's source and controller in layer
7c. It can read that source's counters without using the affected creature's
counters. `Amount::is_negative` supplies each sign; magnitudes and the final
P/T adjustments saturate at the engine's representable bounds.

`Effect::ReanimateEnchantedTapped` has `ReanimateEnchanted`'s changed enchant
ability, return, reattachment and independent leave-trigger semantics, with
the returned creature entering tapped. It uses the ordinary entry pipeline;
attachment follows completion of entry replacements.

`Modifier::ExileInsteadOfLeavingBattlefield` changes an affected permanent's
non-exile battlefield departure into exile under its owner's ownership.
It covers hand, library and graveyard destinations; a move already into
exile is unchanged. A resolving continuous effect can bind it to one exact
incarnation, so a returned permanent does not inherit the old restriction.

#### Independent delayed observers

`Effect::CreateDelayedObserver { watch, when, about, effects }` resolves
`watch: TargetSpec` and `about: TargetSpec` separately. Both must identify
current battlefield objects at registration; their exact incarnations are
retained. Registration creates no target requirement of its own.
`DelayedObservation::LeavesBattlefieldOrUntaps` watches either future event;
`DelayedObservation::YouLoseControl` watches the registering controller's
future loss of control, including departure while that player controls it.
Earlier events do not count. The watch ends with that incarnation's first
departure and never follows a returned permanent.

The resulting one-shot delayed trigger is independent of later ability loss
or departure of the source that created it. Its controller remains the
registering ability's controller. In `effects`, `TargetSpec::EventObject`
names `about`, not `watch` or the original target list. Ordinary incarnation
checks still apply if the affected object has since left. These instructions
are delayed effects, not immediate effects on the watched object.

#### Landwalk choices, blocking and damage

`Effect::ChooseLandwalk { lands, target, basic_only, duration }` fixes its recipient
incarnations before offering the subtype choice. `basic_only: true` offers
the five basic land types; `false` offers the generated land-subtype catalog.
The existing `ChooseSourceLandwalk { duration }` is the source-only, basic
choice. A chosen basic type with `lands: &Filter::Any` grants its ordinary
keyword; otherwise the grant uses `Modifier::LandwalkOfSubtype { subtype, lands }`. A subtype selected during
resolution is not a printed word for text-change effects to replace.
Only recipients still on the battlefield as the same objects receive the
grant, for the supplied duration. `lands` adds a condition on the defending
player's land: `Filter::Any` permits ordinary landwalk, while a snow filter
requires that land to be snow as well as have the chosen subtype.

`Effect::ExchangeBlockersOfTargetAttackers` reads the first two object
targets, including a second independently announced group. It exchanges
their existing blocking assignments only when the resulting blocks satisfy
pairwise restrictions (`BlockRules::can_declare`) and blocker-count bounds. A creature blocking both
continues blocking both. No blocker is declared anew; existing blocked
status persists even if an attacker loses every blocker.

`Effect::PreventNextDamageFromSource { to, combat_only }` fixes this ability's
source incarnation and the players named by `to` as it resolves. For each
player it prevents the source's next qualifying damage event this turn,
not a fixed number of damage points. `combat_only` narrows the qualifying
event; the source's other incarnations and other sources remain independent.

`Effect::RedirectCombatDamageToYouThisTurn { by, to }` redirects only combat
damage that would be dealt to the resolving controller. It evaluates the
source filter `by` when damage occurs. `DamageRedirectTo::ThisObject` or
`Target(spec)` fixes an exact permanent destination on resolution;
`DamagingSourceController` instead names each damage source's controller.
The redirection lasts through this turn and does not affect noncombat damage
or damage to other players. Normal prevention and redirection ordering still
applies.

`Modifier::AttacksAloneOnly` forbids declaring any other attacker alongside
an affected creature. `Pending::ChooseAttackers.alone` lists every offered
creature with this restriction, including optional attackers. `required`
contains all individually eligible cost-free mandatory attackers;
`minimum_required: Some(n)` states how many of those requirements a legal
declaration must satisfy together. A missing value retains the legacy
requirement to attack with every `required` creature. In particular, two
mandatory solo attackers are alternatives when the maximum satisfiable
count is one. Defender limits continue to apply to each declared attacker.

#### Private choices and public card movement

`Effect::LookAtRandomFromHand { who, count }` privately shows the resolving
controller a seeded random subset of one player's hand. Cards remain in
their original hand order and are neither revealed publicly nor discarded.
`Effect::LookHandDiscard { player, count, filter }` privately shows that
player's entire hand to the resolving controller, who chooses matching cards
for its owner to discard. The count is limited by the matching cards;
an empty selectable subset still permits inspection of the whole hand.
Both instructions use a single player, the first player their relation
resolves to. Temporary inspection access ends with the decision.

`Effect::LookAtTopPickThenReorder { count, pick }` privately inspects the
controller's top cards, puts exactly `pick` into their hand (or all inspected
cards if fewer), then lets that controller order the rest on top.
`Effect::LookAtTopExileRandom { count, exile }` inspects up to `count` top
cards, exiles a seeded random subset of size `exile` (or all if fewer), and
lets the controller order the remainder on top. Exile is public; inspection
and ordering do not reveal the remainder to other players.
`Effect::PutFromHandOnTopFor { player, count }` instead lets the named hand's
owner choose and order that many cards onto their own library, or their
whole hand if smaller. It resolves one player, not every player of a plural
relation. These instructions use the ordinary movement-replacement paths.

`SearchDest::Exile` and `Find::EXILE` put a found card into public exile under
its owner's ownership. They add a destination to the existing search and
top-card instructions, not permission to play the exiled card.
`Find::EXILE_LINKED` links each card the search actually moves to exile to the
acquiring ability and its source incarnation. A later `PlaySource::LinkedExile`
instruction can read that link for the same source.
`Effect::ExileTop { who, count }` moves up to that many top cards from every
library named by `who` into public exile; it does not emit a prior reveal.

`Effect::RevealUntilNamed { player, matched, otherwise }` reveals down one
player's library until the first card matching the current resolution's
chosen name, moving misses to `otherwise` and the match to `matched`.
With no match it processes the remaining library. `Effect::RevealTopByNameThen
{ player, matched, otherwise, otherwise_effects }` processes only the top
card and runs `otherwise_effects` for a mismatch, even if replacement changes
its destination. An empty library runs neither branch. These effects read
the name chosen in this resolution and use `SearchDest` destinations; they
do not themselves choose a name or draw a card.

`PlayWindow::UntilYourNextUpkeep` expires when the benefiting player's next
actual upkeep begins, before upkeep triggers. A skipped upkeep does not
expire it. `PlayWindow::WhileExiled` lasts as long as that card incarnation
remains in exile, and `PlayWindow::WhileSourceOnBattlefield` lasts only while
the resolving source permanent's incarnation remains on the battlefield.
- `Effect::InsteadOfGraveyard { spell, to }` — "if that spell would be put into
  a graveyard, put it on the bottom of its owner's library instead"
  (`SpellDetour::LibraryBottom`; `SpellDetour::Exile`), for a spell already on
  the stack. Where every spell of an offer is exiled,
  `Effect::Play { exile_instead_of_graveyard: true, .. }` says it alone.
- `Effect::PutInLibrary { card, departed, place }` — one card or permanent into
  its owner's library: `LibraryPlace::Beneath(2)` is "third from the top" (the
  bottom of a smaller library), `LibraryPlace::Bottom` the bottom and
  `LibraryPlace::Shuffled` anywhere: the owner shuffles after it. `departed` is
  for "when this creature dies or is put into exile from the battlefield, put it
  into …": the card the permanent became, unless it has moved on (CR 400.7).
- `CaptureAffected { first: &[Effect::Play { .. }], then }` — "if you cast a
  spell this way": with a lone `Play` in `first`, only the cards played count,
  not what was paid for them; `Amount::RememberedCount` is zero when nothing
  was played.
- `Effect::HoldRemembered(from)` — `LinkRemembered` whose cards go back to the
  hand or graveyard they came from as the source leaves the battlefield (CR
  610.3): "you may exile a nonland card from it until this creature leaves the
  battlefield". The exile goes into the `first` of a `CaptureAffected` under
  `Condition::SourceInZone(ZoneRef::Battlefield)`, because a source that is
  gone exiles nothing. For permanents use `ExileUntil`.
- `Effect::MoveRemembered(ChooseMove)` — what the capture remembers changes
  zones as one event: "each opponent exiles a card from their graveyard" is a
  `ChooseCard` with `ChooseMove::None` for every opponent, in turn order, and
  then this (`CR 101.4`; *S.S. Botany Bay*, *Worlds Within Worlds*). The owner
  of a commander among them is asked first, and what moved stays remembered.
- `Effect::GrantAboutRemembered { target, ability }` — "that creature gains
  '[a triggered ability about the exiled card]'": the ability names the card
  the capture remembers as `PlaySource::OfGrant`, for this one instance of it
  and while the card stays in exile (*Massimo, the Magician*). Without a card
  nothing is gained.
- `Effect::LinkPermanent { target }` with `ZoneSel::LinkedPermanents` — a
  permanent one ability of the source acted on and another one names: "the
  Borg assimilated with this Saga" (`CR 701.72c`; *The Best of Both Worlds*).
  The link holds while the permanent stays the same object, whatever it is and
  whoever controls it, and the source's last ability still finds it after the
  source has left.
- `ChooseZone::HandOrTargets(player)` — one choice over the player's hand and
  the permanents the ability targets: "you may exile a nonland card from their
  hand or the chosen creature". The filter is asked of the hand alone. With
  `Effect::HoldRememberedWhereFound` in the place of `HoldRemembered(from)`,
  each card goes back to the zone it was exiled from.
- `Filter::AttachedToBySource` in `ExileAll`, `ReturnAllToHand`,
  `ReturnAllOwnedToHand` and `PutInLibrary` — "exile enchanted creature", said by
  an ability whose cost sacrifices the Aura: the permanent the source is attached
  to, or was attached to as it left (CR 608.2h).
- `Effect::ExileTopFaceDown { who, count, permission }` — "look at the top card
  of that player's library, then exile it face down. You may play that card for
  as long as it remains exiled" (CR 406.3). The controller of the effect may look
  at the cards; nobody else learns them before one is played.
- `Effect::CreateTokenCopyOfDeparted { amount, mods }` — "whenever another
  creature you control dies, you may exile it. If you do, create a token that's
  a copy of that creature": the creature as it was when it died, wherever its
  card is by now. `CreateTokenCopy` of the event's object copies the card.
- `Modifier::MustAttackSeats(seats)` is the engine's own form of
  `MustAttackPlayer(who)` once a resolution has named the player and the
  duration outlasts the turn; cards write `MustAttackPlayer`.
- `Duration::UntilCastFromExile` — "until this card is cast from exile", of an
  ability that exiled its own card as a cost. A card that leaves exile
  another way ends nothing (CR 400.7), and the effect then stays.
- `TargetReq::chosen_at_random()` — "target creature an opponent controls
  chosen at random": the engine draws the target with the game's seed and
  nobody is asked; an ability without a legal target is removed as usual.

`PlayWindow::WhileYouControlSource` is "for as long as you control" that
permanent and does not begin again once it has ended (CR 611.2b).
`PlayWindow::UntilYourNextEndStep` expires as the benefiting player's next end
step begins; one granted during an end step lasts until the following one.
`ExilePermission` (`ExilePermission::play(window)` for lands + spells or
`ExilePermission::cast(window)` for spells only, plus `.with_spell_types(...)`,
`.without_paying_mana_cost()`, `.spend_mana_as_any_color()` via
`ExileMana::AnyColor` per CR 609.4b, and `.spend_mana_as_any_type()` via
`ExileMana::AnyType` per CR 118.14) composes across
`Effect::ExileTopWithPermission { who, count, permission }`,
`Effect::ExileWithPermission { target, until, permission }`, and
`Effect::GrantLinkedExilePermission { permission }`. The permission otherwise
retains its ordinary casting, payment and land-play restrictions; it grants no
instant-speed timing.

#### Manifest and Manifest Dread

`Effect::ManifestTop { who, count }` manifests up to `count` cards from the top
of each `who` player's library one at a time (CR 701.40a–g): each card enters
the battlefield face down under `who`'s control as a `2/2` colorless nameless
creature without Ward (`Rider::Manifested`), and may be turned face up via the
`TURN_FACE_UP` special action for its printed mana cost if its front face is a
creature card with a mana cost (CR 701.40b) or for any printed morph/disguise
cost (CR 701.40c–d). `Effect::ManifestDread` looks privately at the top two
cards of the resolving controller's library, manifests one (`ChoicePrompt::ManifestDread`),
and puts the remaining looked-at card into their graveyard (CR 701.62a–b).
`Effect::TurnFaceUp { target }` turns face-down permanent(s) face up while
revealing and leaving face down any manifested instant or sorcery card without
firing `Trigger::TurnedFaceUp` (CR 701.40g).

#### Draw identity and draw replacements

`Effect::DrawThenDiscardDrawn { draw, discard }` completes replacement-aware
individual draws, then discards only cards actually drawn by this instruction
that remain the same hand incarnations. The instruction-draw ledger is
separate from the complete per-turn draw ledger: only original draws of this
instruction register their exact hand incarnations here. Existing hand cards,
replacement draws, and cards a replacement put into hand are ineligible. If fewer than `discard` eligible
cards remain, it discards all of them. Discard choices are gathered before
the cards move; the draws still generate their ordinary draw events.

`Effect::ExileTopFaceDownUntilYourNextEndStep` exiles the controller's top
library card unseen and schedules an independent one-shot return to its
owner's hand at the controller's next end step. Nobody receives permission
to inspect it from this instruction. The return retains the exact exile
incarnation and does not follow a card that left and returned to exile.
`Effect::ExileDiscardedCardFromYourGraveyard` instead reads the discard
trigger's exact successor: it exiles that card only while the same object
remains in the resolving controller's graveyard. Neither movement is a draw.

`Modifier::RevealYourHand` publicly reveals only the continuous effect's
controller's hand; `RevealAllHands` retains its all-player scope.
`ReplacementRule::RevealDrawPutMatchingInGraveyard(&filter)` applies to that
replacement's controller's draws. It reveals the would-be top card, puts a
match into its owner's graveyard instead of drawing it, and otherwise lets
the draw continue through its remaining replacements.
`ReplacementRule::RevealDrawOthersMayPayLife(life)` applies to every player's
draws: reveal the top card, then offer the other eligible players the life
payment in APNAP order. The first payment puts that exact card into its
owner's graveyard instead; if nobody pays, the draw continues. Each source
applies at most once to a given draw. Reveal and replacement do not create
an extra draw or suppress the other applicable draw replacements.



#### Ordered land choices and computed reductions

`EnterModifier::ChooseTwoBasicLandTypes` asks two ordered subtype questions.
At revision 9 the second offers only the four remaining basic land types.
The first is the source's ordinary chosen subtype and can select
lands through `Filter::MatchesChosenTypeOfSource`. The second belongs to
that source incarnation and is read by `Modifier::SetLandTypeToSecondChosen`.
Like `SetLandType`, this sets a basic land type under the existing type and
printed-ability replacement rules. `Modifier::AddChosenBasicLandType` instead
adds the first chosen basic type while retaining other types and rules.

`PtCount::ControllerOrDefenderControls(&Filter)` counts matching permanents
controlled by the affected object's controller while it is not attacking;
while attacking it uses that object's actual defending player, including
the controller of a planeswalker or battle it attacks. It does not read the
static ability's source as the attacker.
`Modifier::ReducePTByCount { count, minimum_toughness }` subtracts this dynamic
count from power and toughness in layer 7c. Its optional toughness bound
belongs to this effect at its timestamp; subsequent modifiers can reduce
toughness below the bound.

#### Mixed prices, untap replacements and life-loss events

`Effect::PlayerMayPayManaAndLifeEachThenElse { player, mana, life, times,
paid, unpaid }` evaluates the repetition count on resolution and offers the
combined repeated mana and life price as one optional payment. Payment must
complete both components before `paid` runs; refusal or inability runs
`unpaid`. `YesNoPrompt::PayManaAndLife { cost, life }` presents that complete
price, with a `u32` life component, in a single decision.

`Modifier::RemoveCountersInsteadOfUntapping(CounterKind)` replaces an
ordinary untap with removal of that kind's counters. When multiple untap
replacements apply, `YesNoPrompt::RemoveCountersInsteadOfUntapping {
permanent, kind, count }` lets the affected player select one replacement.
Declining advances to another applicable replacement; it never grants a
free untap, and the last applicable replacement is mandatory.
`Trigger::LosesLife(PlayerRel)` observes actual life lost by the named
players, including life payment and damage that causes life loss. It does
not count prevented damage, zero loss, or life-total changes that gain life.
What several sources deal to a player at once is one loss of its total
(from rules revision 6 on; below it every source's damage was one).

`Modifier::LifeGainNoLifeInstead { who }` replaces the named players' entire
life-gain event with nothing (CR 119.10, 614.1a). It is not
`LifeTotalCantChange`: the latter also governs exchanges, redistribution and
costs, and prevents another life-gain replacement from doing anything (CR
119.7). `LifeGainDrawsInstead { who }` instead replaces the whole gain with
that many replacement-aware draws. Multiple copies of either kind apply only
once; when both kinds apply, `ChoicePrompt::LifeGainReplacement` asks the
affected player which source to apply before any later gain (CR 614.5,
616.1). Neither complete replacement produces a life-gain event or tally.
Because the shared object choice names sources, a card may not carry both
kinds, directly or through a grant; the pool lint and runtime check prevent an
ambiguous source from silently selecting an arbitrary effect.

#### Destruction receipts and separately announced target groups

`Effect::DestroyAllThenForEachDestroyed { filter, no_regen, effects }`
destroys matching permanents, then runs its child instructions once per
successful destruction. Each child binds the captured pre-destruction
controller as `PlayerRel::EventPlayer` and the destroyed exact battlefield
incarnation as `TargetSpec::EventObject`. A destruction moved to exile by a
replacement still counts as destruction; a regenerated or indestructible
permanent does not. The movement uses `Cause::Destroy`.

`Effect::DestroyTargetSlots { targets: &[TargetSlot], no_regen }` destroys
all permanents in the selected separately announced groups simultaneously.
`First` and `Second` select their respective groups; `This` selects the exact
source incarnation. Repeated permanents are deduplicated, and destruction
finishes for the selected set before state-based actions. It does not reuse
an unselected group's surviving targets.
`PlayerRel::SecondTargetPlayerOrController` reads a targeted player or a
targeted permanent's controller from the second group.
`ZoneSel::GraveyardOf(PlayerRel)` selects the graveyards of the players that
relation names at resolution. Neither selector adds an announcement or
chooses a player itself.

`Effect::DealDamageWithLimitedLifeGain { amount, life_limit }` uses the
existing damage-and-life-gain path with both the recipient's pre-damage
life/loyalty/toughness cap and the independently evaluated `life_limit`.
The limit is fixed before damage; actual damage and prevention still govern
the resulting gain. `Amount::ManaTypeSpentOnX(ManaColor)` can supply a cap
based only on that color of mana spent toward X, excluding fixed costs.

`Modifier::SkipDrawStep { who }` replaces the entire draw step; explicit draw
instructions at other times still work. Face-down exile alone grants no
inspection rights even to the exiled card's owner. The independent return
for `ExileTopFaceDownUntilYourNextEndStep` uses the registering controller's
`DelayedWhen::NextYourEndStep` and keeps the exact exiled `TriggerAbout`.

#### Event iteration, conditional grants and directed choices

`Effect::ForEachTarget { effects }` runs the child instructions separately
for each surviving exact target, binding that object as `EventObject` and
its controller as `EventPlayer`.
`Effect::ForEachMatching { filter, effects }` does the same for each
permanent `filter` matches, counted once as it begins (CR 608.2h), its
controllers taking their turns in APNAP order (CR 101.4), one player's
permanents in battlefield order. When `effects` sacrifice through
`SacrificeFilter` ("for each creature, its controller sacrifices a permanent
of their choice unless they pay {1}": Fade Away), each player answers every
payment first and then chooses each permanent owed, a permanent chosen is
not offered again, a counted permanent that has left still counts, and
everything chosen is sacrificed at once after the last player has chosen
(`docs/engine-internals/resolution.md` §"For each permanent, its controller
(CR 608.2h, 101.4)"). Instructions that do not sacrifice act on the permanent
itself and pass over one that has left before its turn (CR 400.7).
`Effect::ForEachCreatureDamagedBySourceThatDiedThisTurn { effects }` instead
iterates the exact still-present graveyard successors of creatures damaged
by this source incarnation that died this turn. A card that left and returned
to its graveyard is not the original successor.
`Effect::GrantTriggeredIfAbsent { target, trigger, effects, duration }` grants
a non-targeting triggered ability to each current battlefield recipient only
when that same triggered ability is absent from its effective printed and
granted abilities. The grant binds the recipient's current incarnation.

`Effect::WheneverCombatEventThisTurn { event, filter, this_combat_only,
targets, effects }` creates a recurring observer for future combat events.
`CombatWatchEvent::Blocks` observes a creature becoming a blocker once per
declaration, rather than once per blocked pair. `AttacksAndIsntBlocked`
observes an attacker becoming unblocked after blocker declaration. The
filter is read at the event, and each resulting trigger announces its own
optional `TargetReq`. The observer ends at combat end when
`this_combat_only` is true, otherwise at cleanup.

`Condition::SourceBlockedOrWasBlockedSinceYourLastUpkeep` reads this source
incarnation's combat history since the controller's previous upkeep.
`SourceCameUnderYourControlSinceYourLastUpkeep` is echo's intervening `if`
(`docs/engine-internals.md`), which `AbilityDef::Echo` supplies and no card
writes. `CreatureDamagedBySourceDiedThisTurn` reads the current turn's source-specific
damage/death history. `SomeDefendingPlayerControlsNone(&Filter)` succeeds
when an eligible defending player controls no matching permanent.
`Duration::UntilStartOfAffectedNextUntap` ends before untap determination in
the affected incarnation's current controller's next actual untap step.

`Effect::PlayerMayGainControl { player, filter, duration }` gives the named
player an optional choice of a matching permanent and control of that chosen
incarnation for the supplied duration. The filter is evaluated relative to
the resolving ability's controller. `Effect::SacrificeNOrElse { filter,
count, otherwise }` sacrifices that many of the resolving player's matching
permanents, or all available if fewer; only an incomplete sacrifice runs
`otherwise`.

`Effect::ChooseSourceColor` records a resolution-chosen color on the source
without changing its colors. `Modifier::PlayersCantCast { who, filter }`
checks the actual casting player against `who` and the spell against `filter`,
independently of the card's owner or controller.
`Effect::DealDamageWithoutPreventionOrRedirection { amount, target,
recipients }` restricts prevention and redirection for matching current damage
recipients, rereading `recipients` after redirection.
`Effect::PreventNextDamageToAttached { amount }` creates a finite shield
through cleanup on this Aura's exact enchanted permanent without targeting.

`Effect::PutHandOnTop { player }` lets that hand's owner order their whole
hand onto their library. `Effect::SearchLibraryFor { library, receiver,
count, filter, find, optional }` lets the resolving controller search the
named library for up to the computed count, delivering cards according to
`find` to the separately named receiver. It reads the maximum once at search
start. Qualified searches retain the ordinary ability to fail to find;
`optional` controls choosing fewer in an unrestricted search.
`Effect::RechooseGraveyardCard { owner, chooser, cost }` gives `chooser` a
non-targeted graveyard-card choice; the resolving controller may pay `cost`
for another pass that excludes previous exact selections. The final chosen
card is returned to `owner`.

`Effect::AnyPlayerMayPayManaOr { cost, effects }` offers the full mana price
to each player in APNAP order. `Effect::AnyPlayerMayPayLifeOr { life, effects }`
does the same for a fixed life price, skipping players who cannot pay it. The
first complete payment stops either instruction; if nobody pays, `effects` runs.
`Effect::FlipCoinLifeExchangeRepeat { opponent, initial, multiplier }` flips
for opposite life gain and loss between the controller and `opponent`. The
winner may repeat with the stake multiplied by `multiplier`; the contest
remains one resolving instruction, including any replacement decisions
between life changes.

`FaceDef::entwine` (`entwine = Some(cost)` in `face!(…)`) adds an entwine
cost (CR 702.42) to a modal spell with `ModeCount::ONE`, allowing the caster
to choose all modes by paying the additional mana and/or non-mana cost parts.
`Modifier::EquipCostsLess(n)` reduces generic mana in equip costs of matching
Equipment by `n` (minimum `{0}`). `Modifier::CantActivateNonMana` prevents
activating non-mana activated abilities of matching permanents.
`Modifier::CopyLastExiledCreaturePTAndSubtypes` copies the power, toughness,
and creature subtypes of the last creature card exiled with the source in
layers 4 and 7b while retaining `Shapeshifter`.

`Trigger::EnchantedBecomesTarget` fires when the permanent enchanted by the
source Aura becomes the target of a spell or ability, recording that spell or
ability's controller as `EventPlayer`. `Filter::CmcEqualsCountersOnSource(k)`
matches objects whose mana value equals the number of `k` counters on the
source; `Filter::LowestManaValueOnBattlefield(f)` matches battlefield
permanents satisfying `f` with the minimum mana value among all such
permanents; `Filter::SameNameAsLinkedExile` matches objects sharing a name
with a card exiled with the source; `Filter::SharesNameWithAnotherPermanent`
matches an object when a different permanent on the battlefield has its current
name, regardless of controller or card type, and never matches a nameless
object; `Filter::CmcEqualsYourUnspentMana` matches objects whose mana value
equals the controller's unspent mana pool total.

`Effect::PreventNextDamageFromTarget { gain_life }` prevents all damage the
first target creature would deal the next time it would deal damage this
turn, optionally gaining life equal to the damage prevented.
`Effect::TargetPlayersCreaturesDontUntapNextUntap` prevents creatures the
target player controls from untapping during that player's next untap step.
`Effect::DontUntapNextUntapStep { who, filter, hold }` is the sentence for any
permanents. `UntapHold` says which step and which permanents are meant:
`AllInThatStep` is whatever `who` controls in their next untap step,
`ThoseInThatStep` is what they control now, held in that same step, and
`ThoseInTheirStep` is what they control now, each held in its controller's next
untap step (CR 502.3).
`Effect::AddManaAmountFor { who, color, amount }` adds `amount` of `color`
mana for each matching player. `Effect::ExchangeControlOfEventAndTarget`
exchanges control of the triggering event permanent and the first target
permanent. `Effect::UnattachAllEquipmentFromTarget` unattaches all Equipment
from the first target creature. `Effect::ChoosePhaseToSkipThisTurn` asks the
event player to choose draw step, main phase, or combat phase and skips each
instance of the chosen step or phase this turn.
`Effect::FlipCoinsUntilLossOrStopCumulative` flips coins until a loss (no
effect) or the controller stops, applying cumulative 1/2/3-win effects.
`Effect::AttachedGainControlBy { new_controller }` grants indefinite control
of the enchanted permanent to `new_controller`.
`Effect::RevealTopPlayerMayPutOntoBattlefield { player, filter }` reveals the
named player's top library card and lets that player put it onto the
battlefield if it matches `filter`.
`Effect::RevealUntilLandDealDamage { target }` reveals cards from the top of
the controller's library until a land card is revealed, deals damage equal to
the number of nonland cards revealed (doubled if the land is a Mountain) to
`target`, and puts the revealed cards on the bottom of the library in any
order.

### Pieces added for Mirrodin batch 2 (30.10.2026)

Each entry is the sentence the piece states; the card that needed it is in
brackets. Read them as vocabulary, not as card text.

**Controlling a player.** `Effect::ControlPlayerNextTurn { player }`
[Mindslaver] gives the resolving controller control of each player of
`player` during the next turn that player actually takes (CR 724.1). It
waits through every turn somebody else takes, extra turns among them, and
through a turn of theirs that is skipped (CR 724.1b); it covers that whole
turn and ends as the next turn begins, whoever takes it. Of several on one
player the last created works (CR 724.1a). It ends at once when either
player leaves the game. It is not `Effect::ControlPlayerPlayCard` (Word of
Command), which controls one instructed play.

**Coin flips.** `Modifier::FlipTwoCoinsIgnoreOne` [Krark's Thumb] is a
replacement (CR 614.1a): whenever the effect's controller would flip a coin,
they flip one more for each such effect they control and choose which
results to ignore until one is left. Every coin is journaled; the
instruction that flipped (a branch, a damage contest, a life contest)
goes on once, from the result kept.

**Triggers and conditions.** `Trigger::BecomesUntapped(&Filter)` [Mesmeric
Orb] fires when a matching permanent becomes untapped, by any cause but the
reversal of an undone payment (CR 734.1); the permanent is the event object,
so `PlayerRel::ControllerOfEvent` is its controller.
`Condition::HandSizeAtTurnStartAtMost(n)` [Mindstorm Crown] holds when the
active player had at most `n` cards in hand as this turn began, before any
turn-based action or trigger.

**What a resolution did (`Amount::ThisWay`).** `ThisWay::DiscardedMatching(f)`
[Lumengrid Augur] counts cards discarded earlier in this resolution that
match `f` as they are in the graveyard. `ThisWay::ExiledFromLibrary(f)` [Myr
Incubator] counts cards moved from a library to exile earlier in this
resolution that match `f` as they are in exile. `ThisWay::CountersRemoved(k)`
[Lightning Coils] counts the `k` counters removed from the resolving source
earlier in this resolution, actual reductions only.

**Players and filters.** `PlayerRel::LeastLifeOrTied` [Loxodon Peacekeeper]
is every player still in the game with the least life or tied for it, read
as the effect resolves; nothing is targeted.
`Filter::SharesColorWithExiledWithSource` [Mourner's Shield] matches an
object that shares at least one color with a card exiled with the source
(CR 406.6).

**Statics.** `Modifier::SpellsCostMorePerControlled(&Filter)` [Hum of the
Radix] makes each spell the static's filter matches cost {1} more for each
permanent its caster controls that matches the inner filter, counted for
that caster when they cast it. `Modifier::NamedPlayersCantLose(rel)` and
`Modifier::PlayersCantWin(rel)` [Platinum Angel] say the players of `rel`,
read from the effect's controller, can't lose the game and can't win it;
a concession is still a loss (CR 104.3a).
`Modifier::ProtectionFromExiledWithSourceTypes` [Mirror Golem] gives
protection from each card type among the cards exiled with the effect's
source, read from exile as it is now (CR 702.16).
`Modifier::CantAttackUnlessPayManaPerCounter(k)` and
`Modifier::CantBlockUnlessPayManaPerCounter(k)` [Myr Prototype] make the
creature cost {1} per `k` counter on it to attack or to block. It is offered
only when its controller could pay, from the pool or by the mana abilities a
payment window would offer, and the declaration opens that window when the
pool falls short (CR 508.1i, 509.1e). A requirement asks nothing of it: its
controller is never obliged to pay (CR 508.1d, 509.1c), so neither a lure
nor "attacks each combat" is broken by leaving it home.

**Effects.**
`Effect::ChooseDamageSourcePreventAllThisTurnMatching(&Filter)` [Mourner's
Shield] is `Effect::ChooseDamageSourcePreventAllThisTurn` with the choice
limited to sources matching the filter; with none, nothing happens.
`Effect::PutTargetOnTopOfLibrary` [Looming Hoverguard] puts each target on
top of its owner's library, the sibling of `PutTargetOnBottomOfLibrary`
(a commander may go to the command zone instead, CR 903.9b).

`Effect::GuessChosenNameInHand { who, guesser }`, `Effect::RevealHandForGuess`
and `Effect::DrawIfGuessWrong` [Liar's Pendulum] are one sentence in three
steps, after an `Effect::ChooseCardName`: `guesser` says (yes or no) whether
the named card is in the hand of `who`, without seeing it; the resolving
controller may reveal that hand (`RevealHandForGuess`, usually inside
`Effect::MayDo`); and `DrawIfGuessWrong` draws a card only if the hand was
revealed and the guess was wrong.

`Effect::AtNextEndStepForCreatedTokens { effects }` [Lightning Coils]
registers, for each token created earlier in this resolution and still on
the battlefield, its own delayed trigger at the next end step (CR 603.7)
whose `effects` read that exact token as `EventObject`.

`Effect::RevealLibrarySearch { filter, optional }` and
`Effect::PlayersWhoCastRevealedNameThisTurnLoseLife { who, amount }` [Grim
Reminder]: search your library for one card matching `filter` and reveal
it, moving nothing and shuffling nothing (a separate `ShuffleLibrary`
does). A search for a stated quality may find nothing (CR 701.23b); only a
search for any card at all with `optional: false` must find one. Then each
player of `who` who cast a spell this turn with the name of a card revealed
earlier in this resolution loses `amount` life, once.

`Effect::ExileChosenFromHandWithSource(&Filter)` and
`Effect::MayCopyCastLinkedExile` [Isochron Scepter]: the controller chooses
one matching card from their hand, if one matches, and exiles it linked to
the source (CR 406.6, 607.2a; wrap it in `MayDo` for "you may"); later the
controller may copy the card exiled with the source and cast the copy
without paying its mana cost (CR 707.12), the card staying in exile.

`Effect::ModifyFilter { filter, controlled_by, modifier, duration }` [Incite
War] applies one continuous `modifier` for `duration` to the objects matching
`filter` as it resolves, narrowed to the permanents of the players of
`controlled_by` when it names one; the set is fixed then (CR 611.2c).
`Filter::This` there is the instruction's subject (its object target, or its
source when it targets nothing) and nothing when that subject is gone.

`Effect::RemoveAllCountersFilter { filter, kind }` [Oblivion Stone] removes
every `kind` counter from each permanent matching `filter`, read from the
controller. `counters::FATE` is the fate counter it removes.

### Pieces added for the requested cards (PR #410, 01.11.2026)

Each entry is the sentence the piece states; the card that needed it is in
brackets. Read them as vocabulary, not as card text. The batch's other pieces
(foretell, `ChooseCardType`, the vote, the attackers' exile with its basic
land search, `Filter::OfSourceChosenCardType`) are written above, beside
their kin.

**Life totals.** `Effect::SetLifeTotal { who, amount }` [Angel of Grace]
makes each player of `who` have exactly `amount` life: they gain or lose the
difference (CR 119.5), so life-gain and life-loss rules see it.
`Effect::RaiseLifeTotalTo { who, amount }` [Resolute Archangel] does the
same only for a player below `amount`, and leaves an equal or higher total
alone. `Amount::StartingLifeTotal(who)` is that player's starting life total
for this game (CR 103.4), whatever the format made it, and
`Condition::LifeBelowStarting` holds while the controller's life is below
theirs; write it as the trigger's `condition` for an intervening "if"
(CR 603.4), as Resolute Archangel does. `Amount::LifeGainedThisTurn(who)`
[Resplendent Angel] is the life that player actually gained this turn, every
gain counted and no loss subtracted.

**Casting this turn.** `Condition::CastCreatureThisTurn` [Goblin Cohort]: the
controller has cast a creature spell this turn, countered or not; a spell
cast face down counts.

**Foretold.** `Amount::XIfSourceWasForetold { otherwise }` [Starnheim
Unleashed] is X when this spell was cast from a foretold card, else
`otherwise`. "Was foretold" belongs to the spell on the stack, not to the
permanent it becomes or to a later object; a foretold spell exiled from the
stack is not foretold and has no foretell permission (CR 400.7).

**Types.** `Modifier::CreatureWithManaValuePT` [Opalescence, added in the
review] is a creature in addition to its other types with base power and
toughness equal to its mana value, layers 4 and 7b as one effect; written
above beside `AnimateNoncreatureArtifact`.

**Combat.** `Trigger::ControlledBecomesBlocked(&Filter)` [Ib Halfheart] fires
once for each attacking creature matching the filter that becomes blocked,
however many creatures block it; the attacker is the event object.
`Effect::SacrificeEventDealDamageToEachBlocker { amount }` [Ib Halfheart]
has the controller sacrifice that attacker, only if they still control it
(CR 701.21a), and if they did, its last incarnation deals `amount` to each
creature that was blocking it. `Modifier::AttackTaxMana { mana }` [Archangel
of Tithes]: creatures can't attack the effect's controller or planeswalkers
they control unless their controller pays `mana` generic for each of those
creatures (CR 508.1h); attacks on anyone else are free.
`Modifier::CantAttackUnlessYouSacrifice { count, filter }` [Flooded Woodlands,
Leviathan]: each affected creature costs its controller `count` matching
permanents of their choice when declared as an attacker. Separate costs use
separate `CostSacrifice` choices; no permanent can pay two of them, and no
cost or attacker is committed before the complete declaration is paid.
`Modifier::CantBlockUnlessPayMana(n)` [Archangel of Tithes]: each affected
creature can't block unless its controller pays `n` (CR 509.1d).
`Effect::SkipNextCombatPhase { player }` [Blinding Angel]: each player of
`player` skips their next combat phase; one skip per effect, used by the next
combat phase that would happen, never by one another effect already skips
(CR 614.10a).

**Costs.** `Modifier::SpellsCostLessPerCounter(kind)` [Herald of War]:
matching spells cost {1} less for each `kind` counter on the effect's
source. `FaceDef.flashback_parts: &[CostPart]` [Cabal Therapy] holds the
non-mana parts of a flashback cost, paid while casting like any alternative
cost's parts; its mana half stays in `FaceDef.flashback` (`ManaCost::ZERO`
for a flashback with no mana at all).

**Counters on entry.** `Modifier::AdditionalCounterOnEntryByCount { kind,
count }` [Giada, Font of Hope]: each affected permanent enters with that many
more `kind` counters, the count read before it arrives, so "for each Angel
you already control" does not count itself. It is one replacement in the
counter-ordering plan like `AdditionalCounterPlacement`, applied only to
`kind`.

**Pumps by keyword.** `Effect::PumpFilterPerKeyword { filter, keywords,
count_protection, duration }` [Akroma, Vision of Ixidor] binds the matching
objects as it resolves (CR 611.2c) and gives each +N/+N, N being how many of
`keywords` it has, plus one for protection when `count_protection` is set.
Any number of protection abilities count as the one ability "protection".

**Libraries.** `Effect::RevealUntilMatching { player, filter, matched,
otherwise }` [Oath of Druids] reveals from the top of that player's library
down to the first matching card, recording the whole reveal before anything
moves; the match goes to `matched`, every other revealed card to `otherwise`,
and a library with no match is revealed and moved whole.
`Effect::RevealTopAllMatching { count, filter, found }` [Goblin Ringleader]
reveals the top `count` cards, moves every match to `found`, and puts the
rest on the bottom in an order the controller chooses.
`Effect::RevealTopFind { found, count, filter, otherwise }` [Malevolent Rumble]
reveals up to `count` cards, offers at most one matching card for `found`, and
moves every unselected card to `otherwise`. The whole reveal precedes every
move; no match finishes the remainder without an empty choice.
`Effect::PutTargetIntoLibraryBeneathTop { count }` [Unexpectedly Absent] puts
each target into its owner's library with `count` cards above it, or on the
bottom when the library is smaller.

**Card names.** `Effect::ChooseCardName`'s `excluded_types` [Cabal Therapy:
"choose a nonland card name"] is the printed types a named face must not
have; `TypeSet::EMPTY` excludes nothing.

**Targets.** `TargetSpec::ObjectOrCardInAnyGraveyard(&Filter)` [Angel of
Serenity] is one target list over permanents on the battlefield and cards in
every graveyard. `TargetSpec::OpponentWithMoreThanActivePlayer(&Filter)`
[Oath of Druids] is "target player who controls more [filter] than [the
active player] and is their opponent"; the trigger binds it to the player
whose step it is (`OpponentWithMoreThanPlayer`) before targets are offered,
and an unbound occurrence offers nobody.

### Symbol-counted non-mana costs (Drought, 03.11.2026)

`Modifier::SpellsCostSacrificePerManaSymbol { color, sacrifice }` adds one
`CostPart::Sacrifice(sacrifice)` to each spell matched by the static ability's
filter for every mana symbol of `color` in the announced face's mana cost.
`Modifier::AbilitiesCostSacrificePerManaSymbol` does the same for activated
abilities matched by its filter, counting the printed activation cost before
generic taxes and reductions; `PayAttachedManaCost` contributes the attached
object's mana cost. Each hybrid, two-or-color, Phyrexian or hybrid-Phyrexian
symbol counts once when it contains the color. Multiple effects add separate
sacrifices, and every chosen permanent may pay only one part.

### Targeted counters and the next spell's cost (11.11.2026)

**Removing counters.** `Effect::RemoveAllCountersTarget` removes every counter
of every kind from each still-current object target, or from each targeted
player when the target specification permits players. Only actual reductions
count as removals. `Effect::RemoveUpToCountersTarget { maximum }` distributes
at most `maximum` counters of any kinds present on its permanent target. For
each kind the controller answers one `ChooseNumber` from zero through the
remaining maximum; `YesNoPrompt::ContinueRemovingCounters` then offers another
kind or an early stop. Asking only once per kind makes repeated zero answers
finite without removing a legal distribution. A reached maximum, exhausted
kinds or a changed object incarnation ends the instruction and continues with
the following effect.

`ThisWay::CountersRemovedFromTargets` counts the counters actually removed
from this resolution's object and player targets, of every kind. It reads only
this resolution's journal, just as `ThisWay::CountersRemoved(kind)` reads one
kind removed from the source.

**The next spell.** `Effect::NextSpellThisTurnCostsLess(amount)` adds `amount`
to the resolving controller's pending generic-mana reduction. Multiple grants
add together. Ordinary and alternative costs use the same calculation for the
legal-action offer and for payment; colored symbols are never reduced
(CR 118.7a). A successfully announced cast consumes the whole pending grant,
even when no generic symbol remains, while cancelling the cast wizard leaves
it intact. An unused grant clears at the turn reset and participates in the
state hash. `LegalActions::spell_reductions` publishes the applicable amount
to the desktop, house AI and language-model seats.

**Counters in exile.** `Effect::ExileEventFromGraveyardWithCounters { kind, n }`
moves only the event card's immediate graveyard successor to its owner's exile
and puts `n` counters of `kind` on that new exile incarnation; a card that has
already moved on again is untouched (CR 400.7).
`Effect::RemoveCountersFromChosenExile { owner, kind, n }` offers a public,
non-targeting choice among cards in exile with the required owner relation and
at least `n` such counters, then removes exactly `n`. Candidates follow seat
and stable zone order, and the choice is validated again before removal.
`counters::HIT` is the shared hit-counter id [Mari, the Killing Quill].
`Effect::ExileEventCardFromGraveyard` is the first of them without counters:
"exile that card" about the card the trigger's event put into a graveyard, from
the battlefield or from anywhere [Planar Void, Wight]. At the head of a
`MayDo` it is what "if you do" asks: with the card gone nobody is asked. After
it `TargetSpec::EventObject` is the card in exile, so a copy is "a copy of that
card" [Myrkul, Lord of Bones] and not "of that creature" as it died.

These are rules modifiers, not layer effects with a locked object set. Spell
costs are evaluated against the projected stack object and activation costs
against the projected source. Both use the ordinary `CostSacrifice` choice and
the complete announced price survives payment windows and continuations.

### Creature-type choices (as-enters and on resolution)

`Modifier::AddChosenSubtype` (Layer 4, locks its set) adds the source
permanent's entry-chosen creature type (`EnterModifier::ChooseSubtype`,
CR 205.1b, CR 614.12a) in addition to its other types, rather than mutating
copiable base characteristics (CR 707.2). Permanents with
`EnterModifier::ChooseSubtype` alone (such as Brass Herald) remember the chosen
type for `Filter::MatchesChosenTypeOfSource` without gaining the subtype
themselves; permanents that also become that type (such as Roaming Throne)
carry `static_ability!(Filter::This, Modifier::AddChosenSubtype)`.
`EnterModifier::ChooseSubtype` offers `ALL_CREATURE_TYPES` (CR 205.3m).

`Effect::ChooseCreatureType { exclude }` asks the resolving controller to
choose a creature type during spell or ability resolution via
`Pending::ChooseSubtype` (CR 205.3m, CR 608.2d), optionally excluding one
subtype (such as `Wall`). The choice is stored on the resolution's
`SubjectContext`, exposed through `RuleContext::resolved_subtype` (taking
precedence over `source.chosen_subtype` and surviving source departure under
CR 113.7a), and is unaffected by text-changing effects (CR 612.1, CR 612.3).
`Effect::BecomeChosenCreatureType { filter, additive, duration }` registers a
Layer 4 `Modifier::ReplaceCreatureTypes` (or `Modifier::AddSubtype` when
`additive` is true) continuous effect for that chosen subtype, locking its
affected set at resolution (CR 611.2c) and handling `Filter::This` (target or
untargeted source), `Filter::AttachedToBySource` (including last-known
attachment), and broader creature filters.

`Effect::DestroyAllOf { who, filter, no_regen }` destroys all battlefield
permanents matching `filter` controlled by `who`, evaluated under the
resolution's full rule context (Tsabo's Decree).
`Effect::ShuffleGraveyardMatchingIntoLibrary { who, filter }` shuffles all
matching cards from `who`'s graveyard into their library, honoring CR 903.9b
commander replacements and always shuffling `who`'s library (Elvish Soultiller).
`Condition::ControlMoreThanEachOtherPlayer(&Filter)` holds when the controller
controls strictly more matching permanents than every other still-in-game
player (Peer Pressure).

### Static cost reductions, cycling reductions, and non-mana / variable-X kicker

- `Modifier::SpellsCostLessMana { cost, colored_only }` reduces the total cost
  of matching spells by `cost` after cost increases are applied (CR 601.2f,
  CR 118.7b–d). Set `colored_only: true` when the card specifies "This effect
  reduces only the amount of colored mana you pay" (Edgewalker, Morophon); set
  `colored_only: false` when unspent colored or colorless reduction spills over
  into generic mana (CR 118.7b–c).
- `Modifier::SpellsCostLessByAmount(amount)` reduces the generic mana component
  of matching spells by `amount` (CR 118.7a), evaluated in the effect's rule
  context. Self-cost static abilities declared with `zone = ZoneRef::Stack` or
  `ZoneRef::NotBattlefield` are also evaluated while pricing a card in hand,
  graveyard, exile, or command zone.
- `Modifier::CyclingCostsLess(n)` reduces generic mana in cycling and
  typecycling activation costs of matching cards (with `Filter::ControlledByYou`
  matching the player activating the cycling ability) by `n`, down to `{0}`
  (CR 702.29a, CR 118.7a — Fluctuator).
- `Filter::FaceDown` matches face-down spells on the stack and face-down
  permanents on the battlefield (CR 708.2 — Dream Chisel).
- `Filter::SharesCreatureTypeWith(&filter)` matches objects that share at least
  one creature subtype with `&Filter::This` (Mistform Warchief) or with a
  battlefield permanent matching `filter` (Coat of Arms).
- `FaceDef::additional_costs` supports variable-`{X}` kicker costs
  (`cost!("{X}")`, `cost!("{X}{2}")` — Verdeloth the Ancient, Kangee, Aerie
  Keeper; CR 702.33a) and non-mana kicker `CostPart`s (`Sacrifice`,
  `ReturnToHand`, `Discard`, `DiscardRandom`, `PayLife`, `ExileFromHand`,
  `ExileFromGraveyard`, `TapOther`, `TapN`), skipping unpayable kickers during
  announcement. `FaceDef::mandatory_additional_costs` supports the same
  non-mana parts plus `SacrificeAll`, `SacrificeX`, `TapX`, `PayEnergy`,
  `PayEnergyX`, and `ExileTopOfLibrary` (CR 118.8, CR 601.2b/f/h).

### Provoke and pair-specific combat block requirements

`KeywordSet::PROVOKE` (CR 702.39a–b) generates one synthetic attack trigger per
projected instance of provoke (`layers::keyword_instances`) whenever the
creature is declared as an attacker (`GameEvent::BecameAttacker`, CR 508.3a).
Its target is `TargetSpec::Object(&Filter::And(&[Filter::CREATURE, Filter::ControlledByDefendingPlayer]))`
(honoring multiplayer defending player via `CombatState::remembered_defender`,
CR 508.5a, including when the attacker leaves combat before resolution), and
its body is `Effect::MayDo { effects: &[Effect::UntapTarget, Effect::MustBlockSourceIfAbleThisCombat] }`.

`Effect::MustBlockSourceIfAbleThisCombat` ("target creature blocks this
creature this combat if able", CR 702.39a) and
`Effect::MustBlockIfAble { blocker, attacker, this_combat_only }`
("target creature blocks this/target creature this combat/turn if able",
Rampant Elephant, Trumpeting Armodon, Hunt Down) record exact `(blocker,
attacker)` `DamageSourceRef` requirements (CR 400.7) in `PerTurn::must_block_pairs`.
During declare-blockers validation (`combat::BlockRules`), each active pair
adds one requirement demand under CR 509.1c (exempt when blocking that attacker
requires a mana payment, and expiring at end of combat when `this_combat_only`
is `true` or at cleanup otherwise).

### Source-color, chosen-source, and per-source prevention shields

- `Effect::ChooseColor` asks `Pending::ChooseColor` during spell or ability
  resolution (CR 105.4, CR 608.2d) and stores the chosen color on the
  resolution's `SubjectContext` for `Filter::OfSourceChosenColor` (working on
  instants and sorceries such as Prismatic Strands as well as permanents).
- `Effect::PreventFromChosenSource { target, sources, next_only, combat_only, all_but, gain_life }`
  generalizes `PreventNextFromChosenSource` and
  `ChooseDamageSourcePreventAllThisTurnMatching`: `target: None` protects
  `Shielded::Everything` (Pilgrim of Justice, Pilgrim of Virtue, Penance),
  while `target: Some(spec)` protects each resolved player or exact permanent
  incarnation (Samite Blessing, Charm Peddler, Circle of Despair, and with
  `next_only: false` Shieldmage Advocate). Chosen-source shields freeze the
  resolving source incarnation's `chosen_color` and `chosen_subtype` (Story
  Circle, Prismatic Circle) so source removal or blink-and-rechoose never
  alters or erases the shield's criterion (CR 113.7a, CR 400.7, CR 609.7b).
- `Effect::PreventFromChosenSourceWithLifeCondition { target, sources, gain_life_sources }`
  creates a persistent `ShieldKind::AllFromWithLifeCondition`: every damage
  event from the chosen source is prevented, and its controller gains the
  prevented amount only when the actual source also matches `gain_life_sources`
  at that moment (Samite Ministration). The second filter does not narrow which
  source is chosen or which damage is prevented, and the shield is not consumed.
- `Effect::PreventNextFromMatchingSources { target, sources, combat_only }`
  creates a one-shot `ShieldKind::NextMatching` shield without choosing a
  source on resolution (Circle of Solace, Trained Pronghorn). When multiple
  matching sources deal damage simultaneously, CR 616.1 / CR 615.7 lets the
  affected controller choose which one source's damage is prevented.
- `Effect::PreventAllDamageFromMatchingThisTurn { target, sources, combat_only }`
  creates a turn-long `ShieldKind::AllMatching` shield covering spells,
  abilities, and permanents entering later in the turn (Prismatic Strands).
- `Modifier::PreventDamagePerSource { sources, include_you, combat_only, amount }`
  (Layer 3 rules, `locks_its_set == false`) prevents `amount` damage per
  matching source per simultaneous damage event across `you` (when
  `include_you` is `true`) and/or permanents matching the static ability's
  `filter` (Spheres of Duty/Grace/Law/Reason/Truth, Urza's Armor, and Cover of
  Winter's age-counter prevention across you and creatures you control using
  `Pending::AllocatePrevention`).
- `Modifier::PreventDamageToAffectedPerSource { sources, combat_only, amount }`
  (Layer 3 rules, `locks_its_set == false`) prevents `amount` damage per
  `(matching source, affected permanent)` pair per damage event (Daunting
  Defender).

### Generalized reflexive and delayed triggers, Sagas, and read ahead

**Sagas and read ahead (`CR 715`, `CR 702.155`).**
`chapter!(n, effects)` produces `AbilityDef::SagaChapter` for a plain single
chapter (or `AbilityDef::Triggered` with `Trigger::Chapter(&[n])` when
`second_targets` or `condition` is given). Multi-chapter Saga abilities
(`CR 715.2c`) use `chapters!(&[1, 2], effects)` (and modal multi-chapter
abilities use `modal_triggered!(Trigger::Chapter(&[1, 2]), modes)`).
`KeywordSet::READ_AHEAD` (`CR 702.155`, `CR 715.3b`) asks the controller to
choose `1..=final_chapter` via `NumberPrompt::ReadAhead` as the Saga enters the
battlefield, enters with that many lore counters (subject to counter
replacements), and suppresses chapter triggers on the entry turn unless the
Saga has **exact** lore count `== chapter` (`CR 702.155a`); on subsequent turns
crossing multiple chapters triggers each crossed chapter symbol normally
(`CR 715.2b–c`).

**On-resolution reflexive triggers (`CR 603.12`, `CR 603.4`).**
`Effect::ReflexiveTrigger { when, once, condition, targets, remember, effects }`
queues one or more separate stack triggers as the creating spell or ability
resolves:
- `when`: `ReflexiveWhen::Always` (immediate reflexive trigger inside an
  executed branch), `ReflexiveWhen::Event(ReflexiveEvent)`,
  `ReflexiveWhen::ThisWay(ThisWay)`, or `ReflexiveWhen::Tapped(&Filter)`.
- `once`: `true` for "when one or more …" (at most one trigger), `false` for
  "whenever a … this way" (one trigger per matched occurrence, `CR 603.12a`).
- `condition`: optional `&'static Condition` intervening-`if` checked both when
  queuing and when resolving (`CR 603.4`).
- `targets`: full `Option<TargetReq>` chosen when the reflexive ability is
  placed onto the stack (`CR 603.12`, `CR 603.3d`).
- `remember`: `TriggerRemember` (`None`, `Source`, `FirstTarget`, `EachTarget`,
  `EventObject`, `EventSubject`, `EachCreatedToken`, `SacrificedObject`,
  `EachExiledThisWay`), binding `TargetSpec::EventObject` and LKI power /
  toughness / mana value / controller onto the reflexive stack object. Or
  `Counting(&Amount)`: a number only this resolution can count, which the
  trigger has as its `Amount::EventAmount` ("at the beginning of the next
  upkeep, create a token for each creature returned to your hand this way").

**Generalized delayed triggers (`CR 603.7`, `CR 603.4`).**
`Effect::RegisterDelayedTrigger { when, condition, targets, remember, effects }`
registers one or more delayed triggered abilities during resolution:
- `DelayedTriggerWhen::AtStep { step, whose, this_turn_only, recurring }` over
  `DelayedStep::{Upkeep, Draw, MainPhase, CombatBegin, CombatEnd, EndStep, Cleanup}`,
  filtered to `whose: Option<PlayerRel>` (`None` for the next such step of any
  turn).
- `DelayedTriggerWhen::OnTrigger { trigger, watch, duration }` over any
  `&'static Trigger`, optional watched object(s) (`watch: TriggerRemember`,
  expiring if a watched battlefield incarnation leaves without satisfying
  `trigger`, `CR 603.7b` / `CR 400.7`), and `DelayedDuration::{OneShot,
  OneShotThisTurn, ThisTurn, ThisCombat, UntilYourNextTurn, Indefinitely}`.
- `DelayedTriggerWhen::OnObservation { watch, observation, this_turn_only }`
  over `DelayedObservation`.
- `condition`, `targets`, and `remember` behave identically to
  `ReflexiveTrigger` (`CR 603.4`, `CR 603.7c–d`).

### Granted Triggered & Activated Definitions and Phasing Triggers

- `Modifier::GrantTriggeredDefinition(&'static AbilityDef)` (Layer 6
  `Layer::Ability`, `locks_its_set == true`, CR 613.1f) grants any complete
  `AbilityDef::Triggered` or `AbilityDef::ModalTriggered` (built with
  `triggered!(...)` or `modal_triggered!(...)`) onto matching permanents,
  preserving arbitrary `TargetReq` bounds, `second_targets`, intervening-`if`
  `condition` (checked on trigger and resolution per CR 603.4), and
  `once_per_turn` (tracked per `(recipient incarnation, grant effect)`), while
  participating in Layer 6 timestamp and dependency ordering against
  `Modifier::LoseAllAbilities` (CR 613.7, CR 613.8). Complements
  `Modifier::GrantActivatedDefinition(&'static AbilityDef)`.
- `Trigger::PhasesIn(&'static Filter)` (`Trigger::PHASES_IN` for `&Filter::This`)
  fires when a matching permanent phases in (CR 702.26c, CR 502.1 — Shimmering
  Efreet, Teferi's Imp, Warping Wurm).
- `Trigger::PhasesOut(&'static Filter)` (`Trigger::PHASES_OUT` for `&Filter::This`)
  fires when a matching permanent phases out, looking back in time immediately
  prior to phasing out (CR 702.26b, CR 603.10b — Teferi's Imp) without firing
  leaves-the-battlefield triggers (CR 702.26d).
- `Trigger::DiesOrExiled(&'static Filter)` fires when a matching permanent dies
  or is exiled from the battlefield, looking back in time at its last-known
  battlefield characteristics and counters (`CR 603.10a`).
- `Trigger::PhasesOutOrLeavesBattlefield(&'static Filter)` fires when a matching
  permanent either phases out or leaves the battlefield (CR 702.26d, CR 603.10a,
  CR 603.10b — Ertai's Familiar).
- `Modifier::CantPhaseOut` (Layer 3 rules, `locks_its_set == false`) prevents
  affected permanents from phasing out either during the untap step or via
  resolving effects (CR 702.26a–b — Ertai's Familiar).

### Slot-isolated tapping, Generalized Copy (`CR 707`), Coin Flips (`CR 705`), and Dice Rolls (`CR 706`)

- **Slot-isolated tapping and last-counter trigger (`CR 701.26`, `CR 702.63a`):**
  `Effect::TapTarget` taps only primary `targets`; use
  `Effect::TapTargetSlot(TargetSlot)` / `Effect::UntapTargetSlot(TargetSlot)`
  when a dual-target ability taps or untaps a specific target slot (`Arena`).
  `Trigger::LastCounterRemoved { kind, by }` takes `by: Option<PlayerRel>`:
  `Some(PlayerRel::You)` requires the controller to remove the last counter
  (`Divine Intervention`), whereas `None` triggers regardless of who or what
  removed the last counter (`Vanishing`, `CR 702.63a`).
- **Generalized token copies, clone effects, and stack copying (`CR 707`):**
  - `CopyMod` additionally supports `SetName(&'static str)`, `KeepName`,
    `SetManaCost(ManaCost)`, `KeepManaCost`, `SetTypes(TypeSet)`, and
    `AddColor(ColorSet)` (`CR 707.9b`).
  - `Effect::CreateTokenCopy { target, controller, amount, mods, tapped, attacking, haste_until_eot, cleanup }`
    and `Effect::ChooseAndCreateTokenCopy { filter, amount, mods, tapped, attacking, haste_until_eot, cleanup }`
    create `amount` token copies with `CopyCleanup::{None, SacrificeAtNextEndStep, ExileAtNextEndStep, SacrificeAtEndOfCombat, ExileAtEndOfCombat}`.
  - `Effect::BecomeCopy { subject, subject_filter, original, original_is_second_target, until_eot, mods }`
    applies Layer 1 copiable values onto `subject` (or every battlefield
    permanent matching `subject_filter`, excluding `original`), reading
    `original` from primary targets, `second_targets`, `ThisObject`, or
    `EventObject` (including non-battlefield cards such as graveyard/stack cards
    for Lazav).
  - `Effect::CopySpellOrAbility { target, controller, amount, mods, may_choose_new_targets }`
    creates `amount` stack copies of a spell (including permanent spells, `CR 707.12`)
    or stack ability under `controller`, prompting for new targets per copy when
    `may_choose_new_targets` is `true` (`CR 707.10c`).
- **Multi-coin flips and dice rolls (`CR 705`, `CR 706`):**
  - `Effect::FlipCoins { count, stop_on_loss, per_win, if_won_all }` and
    `Effect::FlipUntilLose { max_flips, per_win, after }` use the seeded game
    RNG, honor `Modifier::FlipTwoCoinsIgnoreOne` (`Krark's Thumb`), emit
    `GameEvent::CoinFlipped` (`Trigger::CoinFlipped { who, outcome }`), and
    accumulate won flips in `Amount::CoinsWonThisResolution`.
  - `Effect::RollDice { count, sides, modifier }` rolls `count` `sides`-sided
    dice through the seeded RNG, honors `Modifier::RollAdditionalDieIgnoreLowest`
    (`CR 706.6`), emits `GameEvent::DiceRolled` for each kept natural roll
    (`Trigger::DieRolled { who, min_result }`, binding `EventPlayer` and
    `EventAmount`), and stores the modified total in `Amount::LastDieRoll` for
    downstream `Amount::LastDieRoll` consumers and chained
    `Effect::IfDieRollInRange { min, max, then, otherwise }` result tables.
- **Resolution-chosen color protection & sweeps (`CR 608.2d`, `CR 702.16`):**
  - `Filter::ChosenColor` matches objects having the color chosen earlier in the
    current resolution via `Effect::ChooseColor` (falling back to a permanent's
    persistent `chosen_color`), working across `DestroyAll`, `DestroyAllOf`,
    `ReturnAllToHand`, `ExileAll`, `DiscardMatching`, `RevealHandDiscard`,
    `LookHandDiscard`, `DealDamage`, `Amount::ControlledCount`, `Amount::CountOf`,
    and `ThisWay::Revealed`.
  - `Effect::GrantProtectionFromChosenColorUntilEot { filter }` grants protection
    from the resolution-chosen color until end of turn (`CR 702.16`, `CR 611.2c`),
    locking matching permanents on resolution (or binding surviving targets on
    `Filter::This`) so illegal Auras/Equipment unattach via SBA (`CR 704.5m`,
    `CR 704.5n`) and damage/blocking/targeting from sources of that color are
    prevented or illegal.
- **Re-entrant bounded iteration (`CR 101.4`, `CR 608.2h`):**
  - `Effect::RepeatEach { domain, effects }` executes `effects` sequentially across
    `RepeatDomain::{EachPlayer, EachOpponent, EachMatchingPermanent(&Filter), Times(Amount)}`
    in APNAP player order (`CR 101.4`) or deterministic permanent order, binding
    `PlayerRel::EventPlayer` (and `TargetSpec::EventObject` + LKI characteristics
    on `EachMatchingPermanent`) per pass and preserving outer event bindings when
    the loop completes, even across interactive `Pending` suspensions inside `effects`.
- **Generalized untargeted `ChooseCard`, `PeekAndReveal`, and `Reveal` (`CR 608.2d`, `CR 701.20`):**
  - `Effect::ChooseCard { chooser, zone, filter, min, max, movement, then }`
    selects `min..=max` objects from `ChooseZone::{Battlefield, Graveyard(PlayerRel)}`
    into `EventObject` (`Remembered`), applies `ChooseMove::{None, Hand, Battlefield { tapped }, TopOfLibrary, BottomOfLibrary, Graveyard, Exile, ExileLinked}`,
    and executes `then` per chosen object.
  - `Effect::PeekAndReveal { library, count, reveal_all, reveal_chosen, filter, min_pick, max_pick, picked, rest, if_picked }`
    inspects (or publicly reveals) the top `count` cards of `library`, chooses
    `min_pick..=max_pick` matching `filter` into
    `PeekPickDest::{StayOnTop, Hand, Battlefield { tapped }, TopOfLibrary, Graveyard, Exile, ExileFaceDown { seen_by }}`,
    places unchosen cards per
    `PeekRestDest::{StayInOrder, TopAnyOrder, BottomOfLibrary { random }, Graveyard, Exile, Hand}`,
    and runs `if_picked` when at least one card was selected.
    `ExileFaceDown { seen_by }` (`CR 406.3`) names the player who looks at the
    card and may go on looking (`None`: nobody, *Doomsday Excruciator*); with
    `min_pick: u8::MAX` and `Filter::Any` every inspected card goes and nothing
    is asked. Inside `CaptureAffected`, `GrantRememberedExilePermission` then
    lets a player play exactly the cards exiled this way (*Gonti, Lord of
    Luxury*, *Extract Power*). A filtered `Effect::Play` of
    `PlaySource::LinkedExile` judges the card itself, never its blank face-down
    side, and offers it only to a player who may look at it.
  - `Effect::RevealFromHand { who, filter, min, max, if_revealed }` reveals
    `min..=max` matching cards in place from `who`'s hand (`CR 701.20a`, `CR 701.20b`),
    and `Effect::RevealTop { player, count, filter, if_matches, otherwise }`
    reveals the top `count` library card(s) in place and branches on `filter`.
### Command-Zone / Eminence Primitives, Goad, and Combat Keyword Triggers

**Command-zone & eminence abilities (`CR 113.6b`, `CR 903.3`, `CR 603.4`).**
- `TriggerZone::Command` fires only while the source card is in its owner's
  command zone (`CR 113.6b` — Oloro, Ageless Ascetic);
  `TriggerZone::BattlefieldOrCommand` fires while the source is either on the
  battlefield or in its owner's command zone (`CR 113.6b` — eminence on Edgar
  Markov, Inalla, Arahbo, Sidar Jabari). Pair eminence triggers that print an
  intervening `if` with `Condition::SourceInZone(ZoneRef::Command)` or
  `Condition::SourceInZone(ZoneRef::BattlefieldOrCommand)` so `CR 603.4` +
  `CR 400.7` re-checks that exact source incarnation on resolution.
- `ZoneRef::BattlefieldOrCommand` matches objects on the battlefield or in the
  command zone, including `StaticAbility::source_zone` (`The Ur-Dragon`'s
  eminence cost reduction).
- `ActivationZone::BattlefieldOrCommand` offers an activated ability both while
  controlled on the battlefield and while in its owner's command zone
  (complementing `ActivationZone::Command` on *Derevi, Empyrial Tactician*).
- `Condition::ControlYourCommander` holds when you control one of your own
  designated unphased commanders on the battlefield, merged permanents and
  partners included (`CR 903.3c–d`, `CR 702.124d` — *Bastion Protector*, *Loyal
  Apprentice*); `Filter::YOUR_COMMANDER` and `Filter::COMMANDER_YOU_CONTROL`
  provide the matching permanent filters over `Filter::IsCommander`.

**Goad (`CR 701.15a–d`, `CR 508.1d`).**
- `Effect::Goad { target }` (`Effect::goad_target()` for `TargetSpec::Object(&Filter::CREATURE)`)
  and `Effect::GoadAll { filter, controlled_by }` goad matching battlefield
  creatures until the resolving controller's next turn (`CR 701.15a`, expiring at
  the turn boundary where a departed goader's next turn would have begun under
  `CR 800.4m`); `Modifier::Goaded` applies static goad while active (*Shiny
  Impetus*, *Bloodthirsty Blade*).
- Each distinct goading player adds two `CR 508.1d` requirements to the goaded
  creature ("attacks each combat if able" and "attacks a player other than the
  goading player if able", `CR 701.15b–d`), maximized across legal untaxed
  declarations.

**Combat attack keyword triggers (`CR 702.91`, `702.105`, `702.121`, `702.134`, `702.149`).**
Each triggers once per keyword instance (`layers::keyword_instances`):
- `KeywordSet::BATTLE_CRY` — battle cry (`CR 702.91a–b`).
- `KeywordSet::DETHRONE` — dethrone (`CR 702.105a–b`).
- `KeywordSet::MELEE` — melee (`CR 702.121a–b`), backed by reusable
  `Amount::OpponentsYouAttackedThisCombat`.
- `Amount::OpponentsYouAreAttacking` counts the distinct opponents under
  direct attack by creatures you currently control. Creatures that enter
  attacking count, and creatures removed from combat cease to count
  (`CR 506.3–4`, `CR 508.4`).
- `KeywordSet::MENTOR` — mentor (`CR 702.134a–b`), re-checking
  `Filter::PowerLessThanSourcePower` against source LKI on resolution
  (`CR 608.2b`, `CR 608.2h`).
- `KeywordSet::TRAINING` — training (`CR 702.149a–b`).
- `KeywordSet::MYRIAD` — myriad (`CR 702.116a–b`), backed by `Effect::Myriad`
  with per-opponent optional token copies tapped and attacking that opponent or
  a planeswalker they control, exiled at end of combat.
- `KeywordSet::EXTORT` — extort (`CR 702.101a–b`), triggering per instance on
  any spell you cast via `Effect::PlayerMayPayManaThen` (`{W/B}`) and
  `ThisWay::LifeLost`.

**Ninjutsu, commander ninjutsu, and exert (`CR 702.49`, `CR 701.43`).**
- Ninjutsu (`CR 702.49a–c`) and commander ninjutsu (`CR 702.49d`) decompose into
  `ActivationZone::Hand` / `ActivationZone::HandOrCommand`,
  `Condition::InCombatAfterBlockers`, `CostPart::ReturnUnblockedAttacker`, and
  `Effect::PutNinjutsuOntoBattlefield`.
- Exert (`CR 701.43a–d`) pairs `Effect::ExertSource` (which does nothing if the
  source left the battlefield, `CR 701.43c`) and `CostPart::ExertSelf` with
  `Trigger::Exerted(&Filter)` (`Trigger::EXERTED_THIS`) and
  `ReflexiveEvent::ExertedThis` (`CR 603.12`).
  From rules revision 9, `trigger::attack_exertion` reads the whole
  optional attack cost emitted by `scriptgen::optional_attack_cost`.
  A self attack with only a `MayDo` exerting the source and an optional
  `Reflexive` on that exertion is paid in declaration (CR 508.1g).
  Only the reflexive clause and separate exertion listeners can trigger.

- **Zone-batch triggers, sacrifice triggers, player-attached Auras (`Enchant Player`), and filter/condition/lock extensions (`CR 303.4`, `CR 508.3b`, `CR 603.2c`, `CR 603.10a`, `CR 700.6`, `CR 701.21a`):**
  - `Trigger::ChangesZoneAll { origin, destination, filter, exclude_self }` (`ZoneKind` / `ZoneRef`) fires once per simultaneous or action-batch zone change in which 1+ matching objects move (looking back in time on `Battlefield`, `Graveyard`, and public-to-hidden `Hand`/`Library` departures per `CR 603.10a`), binding `Amount::EventAmount` to the matched batch count and `EventObject` to the first matching object.
  - `Trigger::Sacrificed { who, filter }` fires on `GameEvent::Sacrificed` whenever a permanent is sacrificed via cost, effect, or Saga completion SBA (`CR 701.21a`, `CR 715.4`, `CR 603.10a`; distinct from destruction, lethal damage, zero toughness, and the legend rule), looking back to pre-sacrifice characteristics and binding `EventPlayer` (sacrificer) + `EventObject`.
  - Player-attached Auras & Curses (`CR 303.4a–j`, `CR 704.5m`, `CR 702.16c`): `Effect::AttachSelf { target: TargetSpec::AnyPlayer | TargetSpec::AnyOpponent | TargetSpec::Player(...) }` attaches an Aura to a player (both via resolving Aura spell and untargeted battlefield entry), with `PlayerRel::EnchantedPlayer`, `Filter::ControlledByEnchantedPlayer`, and `Trigger::PlayerAttacked(PlayerRel)` (`CR 508.3b`) resolving across triggers, effects, and static abilities.
  - `Filter::Historic` (`CR 700.6`), `Filter::HasCounters(Option<CounterKind>)`, `Filter::AnyCountersAtLeast(u16)`, `Condition::ObjectMatches { what, filter }`, `Condition::AmountCompare { left, op, right }` (`AmountCmp`), resolution-bound `PlayerRel` seats on `Effect::CreateContinuousEffect` (`Orim's Chant` / `Render Silent` / `Xantid Swarm`), and `Modifier::MatchingSpellCastLimitPerTurn { who, filter, limit }` (`Deafening Silence` / `Ethersworn Canonist` / `Curse of Exhaustion`).
  - `Condition::LifeTotalCompare { left, op, right }` compares signed life totals. `LifeTotalOperand::LowestOpponent` reads the least life among opponents still in the game, `HighestOpponent` the most ("if an opponent has more life than you"), and either fails the comparison if none remain. An intervening-if clause reads current life at triggering and resolution. A conditional effect reads live totals after earlier instructions of the resolving spell or ability.
  - `Condition::LifeLostLastTurn { by_opponent }` asks whether you or at least one of your opponents still in the game lost life in the last turn that actually took place. Later life gains leave that loss recorded. The first turn has no preceding loss history.
  - `Condition::CountersPlacedThisTurn { kind, by_you, on }` checks actual counter placements after replacements. Its subject is the exact source incarnation, a creature, or a permanent the ability controller controlled when the counter was placed. The history includes counters put on a permanent as it entered and survives later changes to the recipient.

**Wither, horsemanship, skulk, spell-cast targeting, enlist, and bolster.**
- `KeywordSet::WITHER` (`CR 702.80a–d`, `CR 120.3d`) deals damage to creatures in
  the form of `-1/-1` counters (including via source LKI, placing counters once
  when combined with `KeywordSet::INFECT`), while dealing ordinary damage to
  players, planeswalkers, and battles.
- `KeywordSet::HORSEMANSHIP` (`CR 702.31b`) restricts blocking so an attacker
  with horsemanship can't be blocked except by creatures with horsemanship.
- `KeywordSet::SKULK` (`CR 702.118a–c`) restricts blocking so an attacker with
  skulk can't be blocked by creatures with greater power.
- `Trigger::SpellCastTargeting { who, spell, target, targets_you, only }`
  (`Trigger::HEROIC` for `who: You, spell: &Filter::Any, target: Some(&Filter::This)`)
  fires once per cast spell (`CR 207.2c`, `CR 601.2h`, `CR 603.2c`) when at
  least one current target matches (or when the spell has only that single
  distinct target in total for `only: true`), never on abilities or spell copies.
- `KeywordSet::ENLIST` (`CR 702.154a–d`) offers an optional tap cost per enlist
  instance during `declare_attackers` (`CR 508.1g`) over untapped non-attacking
  creatures you control that aren't summoning sick, emits
  `GameEvent::CreatureEnlisted` (`Trigger::Enlisted(&Filter)` /
  `Trigger::ENLISTED_THIS`), and pumps the attacker `+X/+0` until end of turn
  using `Amount::EventPower`.
- `Effect::Bolster(Amount)` (`CR 701.39a`) chooses a creature you control with
  the least toughness among creatures you control (untargeted, unreduced by
  marked damage per `CR 120.6`, auto-selecting when unique and prompting on a
  tie) and puts N `+1/+1` counters on it.

**Maximum blocker bounds, noncombat damage prevention, damage multipliers & adders, and renown.**
- `Modifier::MaxBlockers(u8)` (`CR 509.1b` — *Alpha Authority*, *Madcap Skills*,
  *Familiar Ground*, *Bristling Boar*) caps how many creatures can block the
  affected attacker in a declaration, combining multiple bounds via `.min(...)`
  and making the creature unblockable whenever `min_blockers > max_blockers`
  (e.g. menace with `MaxBlockers(1)`).
- `Modifier::PreventNoncombatDamageFrom(&'static Filter)` (*Blessed Sanctuary*,
  *Tajic, Legion's Edge*, *Mark of Asylum*) and
  `Modifier::PreventNoncombatDamageToPlayers { who, from }` (*Personal Sanctuary*,
  *The Wanderer*) prevent all noncombat damage (`!is_combat`) from matching
  sources (`CR 615.1a`).
- `Modifier::MultiplyDamageFrom { sources, factor, combat_only, noncombat_only, recipients }`
  (*Furnace of Rath*, *Fiery Emancipation*, *Dictate of the Twin Gods*, *City on
  Fire*, *Solphim*) and
  `Modifier::AddDamageFrom { sources, extra, combat_only, noncombat_only, recipients }`
  (*Torbran, Thane of Red Fell*, *Mechanized Warfare*, *Jaya, Venerated Firemage*)
  over `DamageRecipients::{Any, Players(PlayerRel), Permanents(&Filter), PlayersOrTheirPermanents(PlayerRel)}`
  apply once per damage event (`CR 614.5`) to positive damage (`CR 120.8`, even
  when unpreventable), with affected-player / controller ordering under `CR 616.1`.
- `KeywordSet::RENOWN` (`CR 702.112a–c`), `Condition::IsRenowned`, and
  `Effect::BecomeRenowned(u8)` implement renown `N` via
  `triggered!(Trigger::DealsCombatDamageToPlayer(&Filter::This), &[Effect::BecomeRenowned(n)], condition = Some(Condition::Not(&Condition::IsRenowned)))`,
  keeping the noncopiable `Renowned` designation on that battlefield incarnation
  until it leaves the battlefield (`CR 702.112b`) and re-checking the
  intervening `if` on resolution (`CR 702.112c`).

- **Modal trigger `second_targets`, self-damage & `X`-object costs, Forage, Modular, and Soulbond (`CR 115.3`, `CR 603.3d`, `CR 701.61`, `CR 702.43`, `CR 702.95`):**
  - `SpellMode::second_targets` is supported on `AbilityDef::ModalTriggered` and `AbilityDef::ModalActivated` as well as `ModalSpell` (`CR 115.3`, `CR 603.3d`), prompting for the second target instance after the mode and first target instance are chosen.
  - `CostPart::DealDamageToYou(n)`, `CostPart::DiscardX(filter)`, `CostPart::ExileFromGraveyardX(filter)`, and `CostPart::Forage` (`CR 701.61a`) work uniformly across activated abilities, spell additional costs, and `Effect::PlayerMayPayCostOr` / `Effect::PlayerMayPayCostThen`, with `SacrificeX`, `TapX`, `DiscardX`, and `ExileFromGraveyardX` binding `Amount::X`.
  - Modular N (`CR 702.43a–b`): pair `EnterModifier::modular(n)` on the face with `KeywordSet::MODULAR` (repeated on the face/card or granted via `Modifier::AddKeyword(KeywordSet::MODULAR)` for multiple instances; triggers per instance on death reading pre-departure `+1/+1` counters onto target artifact creature per `CR 603.10a`).
  - Soulbond (`CR 702.95a–e`): `KeywordSet::SOULBOND` supplies both untargeted ETB pairing triggers per instance (`Condition::SoulbondSelfCanPair`, `Condition::SoulbondEventCanPair`, `Effect::SoulbondPair { with_event_object }`), automatic immediate unpairing on leaving the battlefield, changing control, or losing `CREATURE` (`CR 702.95e`), and static/activated queries via `Filter::PairedWithSource`, `Filter::SOULBOND_PAIR`, and `Condition::IsPaired`.

**Incubate, double-faced tokens, exploit, craft, evolve, and bloodthirst.**
- `Effect::Incubate { who, count }` (`Effect::incubate(n)` for `who: PlayerRel::You, count: Amount::Fixed(n)`,
  `CR 701.53a–b`, `CR 111.10i`) creates a predefined double-faced
  `INCUBATOR_TOKEN` (`TokenDef::back_face: Some(&PHYREXIAN_TOKEN)`) that enters
  with `count` `+1/+1` counters via counter replacements (`CR 614.16`) and
  transforms in place via `{2}: Transform this token.` (`CR 701.27a,c,g`,
  `CR 707.8a`).
- `KeywordSet::EXPLOIT` (`CR 702.110a–b`) queues an optional ETB sacrifice
  trigger (`Effect::Exploit`) per instance allowing its controller to sacrifice
  any controlled creature (including itself if still a controlled creature on
  the battlefield), emitting `GameEvent::CreatureExploited` for
  `Trigger::Exploited { exploiter, exploited }` (`Trigger::EXPLOITED_THIS`),
  which looks back in time (`CR 603.10a`) and binds `EventObject`,
  `EventPower`, `EventLastToughness`, `EventManaValue`, and `EventPlayer`.
- `CostPart::CraftMaterials { filter, min, max }` and
  `Effect::ReturnCraftedTransformed` (`CR 702.167a–c`, `CR 712.11a–b`) implement
  `"Craft with [materials] [cost]"` as a sorcery-speed activated ability with
  `CostPart::ExileSelf` + `CostPart::CraftMaterials { .. }`, exiling matching
  controlled permanents on the battlefield and/or cards in the activator's
  graveyard and returning the source card transformed under its owner's control
  with the exiled material cards linked (`ZoneSel::LinkedExile`).
- `KeywordSet::EVOLVE` (`CR 702.100a–d`) and `Condition::EvolveFromEvent` trigger
  per instance whenever another creature enters under your control with strictly
  greater power or strictly greater toughness, re-checking the intervening `if`
  on resolution (`CR 603.4`, `CR 608.2h`) before placing a `+1/+1` counter.
- `KeywordSet::BLOODTHIRST` (`CR 702.54a–c`),
  `Condition::OpponentDealtDamageThisTurn`,
  `Amount::DamageDealtToOpponentsThisTurn`, and
  `EnterModifier::Bloodthirst(Amount)` implement `Bloodthirst N`
  (`EnterModifier::Bloodthirst(Amount::Fixed(n))`) and `Bloodthirst X`
  (`EnterModifier::Bloodthirst(Amount::DamageDealtToOpponentsThisTurn)`),
  reading damage dealt to opponents this turn (distinct from non-damage life
  loss) and applying through counter replacements (`CR 614.16`).

- **Warp, Snow `{S}` provenance, Devour, and Spree (`CR 107.4h`, `CR 700.2`, `CR 702.82`, `CR 702.172`, `CR 702.185`):**
  - Warp (`CR 702.185a–c`): `FaceDef::warp: Option<Cost>` paired with `KeywordSet::WARP` offers `CastModeKind::Warp` from hand, schedules a next-end-step `Effect::ExileWarped` delayed trigger on the resolved permanent, grants its owner permission to cast the exiled card on any later turn (`Filter::WarpedInExile`), and feeds `Trigger::SpellWarped { who, filter }`, `Condition::WarpCostPaid`, `Condition::SpellWarpedThisTurn(Option<PlayerRel>)`, and `Amount::SpellsWarpedThisTurn(PlayerRel)`.
  - Snow `{S}` (`CR 107.4h`): snow mana floating in pools (`ManaPoolView::snow`) and snow mana spent to cast or activate (`Amount::SnowManaSpentToCast`, `Condition::SnowManaWasSpent`, `Filter::CmcAtMostSnowManaSpent`) persist across `Stack -> Battlefield` and onto triggered abilities (`CR 400.7d`, `CR 608.2h`).
  - Devour N (`CR 702.82a–c`): `EnterModifier::devour(n)` / `EnterModifier::Devour { filter, factor }` (`factor: 0` for Thromok's `count * count`) paired with `KeywordSet::DEVOUR` offers optional simultaneous sacrifice of other controlled matching permanents via `ChoicePrompt::Devour { factor }`, places `+1/+1` counters through counter replacements (`CR 614.16`), and records `Amount::EntrySacrifices` (`PtCount::EntrySacrifices`).
  - Spree (`CR 702.172a–c`): `KeywordSet::SPREE` with `AbilityDef::ModalSpell { choose: ModeCount::ONE_OR_MORE, modes }` supports up to 16 target clauses across modes (including player targets and `second_targets` within modes, `CR 700.2c–d`, `CR 608.2b–c`) and combines cleanly with Plot (`CR 702.170d`, `CR 118.9d`: waiving `face.mana_cost` while paying every chosen mode's `additional_cost`).

- **Retrace, Scry triggers, Monstrosity, Suspect, Riot, and Unleash (`CR 702.81`, `CR 701.22`, `CR 701.37`, `CR 701.60`, `CR 702.136`, `CR 702.98`):**
  - Retrace (`CR 702.81a`): `KeywordSet::RETRACE` permits casting the card from its owner's graveyard by discarding a land card (`CostPart::Discard(&Filter::LAND)`) as an additional cost, returning to the graveyard on resolution/counter rather than exiling itself.
  - Scry triggers (`CR 701.22a–d`): `Trigger::Scried { who }` fires after a player matching `who` completes a scry of 1 or more cards (including on an empty library per `CR 701.22d`; scry 0 emits no event per `CR 701.22b`), binding `PlayerRel::EventPlayer` and `Amount::EventAmount`.
  - Monstrosity (`CR 701.37a–c`): `Effect::Monstrosity(amount)` puts `N` `+1/+1` counters on its source permanent if still on the battlefield and not yet monstrous, sets the noncopiable `Monstrous` designation (`Condition::IsMonstrous`, `Filter::Monstrous`), and fires `Trigger::BecomesMonstrous` with `Amount::EventAmount = N`.
  - Suspect (`CR 701.60a–d`): `Effect::Suspect { target }`, `Effect::Unsuspect { target }`, `EnterModifier::Suspected`, `Condition::IsSuspected`, and `Filter::Suspected` manage the noncopiable `Suspected` designation (`PublicObject::suspected`), granting `KeywordSet::MENACE | KeywordSet::CANT_BLOCK` in layer 6 while suspected (`CR 701.60c`).
  - Riot (`CR 702.136a–b`) & Unleash (`CR 702.98a`): `KeywordSet::RIOT` prompts per instance as the permanent enters to choose between a `+1/+1` counter or indefinite `KeywordSet::HASTE`; `KeywordSet::UNLEASH` prompts per instance as the permanent enters for an optional `+1/+1` counter and grants `KeywordSet::CANT_BLOCK` in layer 6 whenever the permanent has at least one `+1/+1` counter.

- **Umbra armor, mobilize, toughness & as-though-unblocked combat damage, detain, and player life-gain / sacrifice locks:**
  - `KeywordSet::UMBRA_ARMOR` (`CR 702.89a–b`, formerly *totem armor*) on an Aura replaces the destruction of the enchanted permanent (from lethal/deathtouch SBA or destruction effects, including simultaneous `DestroyAll`) by clearing all marked damage and deathtouch on that permanent and destroying one attached Aura with umbra armor instead, without tapping it or removing it from combat, and without firing when the host has `INDESTRUCTIBLE` or was already saved by regeneration / shield counters.
  - `KeywordSet::MOBILIZE` and `Effect::Mobilize(Amount)` (`Effect::mobilize(n)`, `CR 702.181a`) create `N` tapped and attacking `1/1` red Warrior creature tokens (`WARRIOR_1_1_RED`, `CR 508.4`) and sacrifice them at the beginning of the next end step (`CR 702.181a`).
  - `Modifier::AssignCombatDamageUsingToughness` and `Modifier::AssignCombatDamageUsingToughnessIfToughnessGreater` (`CR 510.1c`) have affected creatures assign combat damage (and trample excess) using toughness (or `max(power, toughness)`); `Modifier::MayAssignCombatDamageAsThoughUnblocked` (`CR 510.1c`, `YesNoPrompt::AssignDamageAsThoughUnblocked`) lets the controller of a blocked attacker assign its combat damage to the player, planeswalker, or battle it is attacking as though it weren't blocked.
  - `Effect::Detain { target }` (`Effect::detain(target)`, `Effect::detain_target(filter)`) and `Effect::DetainFilter { filter }` (`CR 701.35a`) detain permanents until your next turn (`Duration::UntilYourNextTurn`), locking `CANT_ATTACK | CANT_BLOCK` and `Modifier::CantActivate` (including intrinsic and printed mana abilities) onto those exact battlefield incarnations even if animated later.
  - `Modifier::PlayersCantGainLife(PlayerRel)` (`CR 119.7`, `CR 614.17c`, static or resolution-bound) prevents matching players from gaining life across `GainLife*`, lifelink damage (damage is still dealt), upward `SetLifeTotal` / `RaiseLifeTotalTo` / `ExchangeLifeTotals`, and life-gain replacement effects; `Modifier::CantBeSacrificed { opponents_only }` (`CR 701.21`) prevents matching permanents from being sacrificed to opponent spells/abilities (`opponents_only: true`) or to any cost, effect, or state-based action (`opponents_only: false`).

- **Commit a Crime, Expend N, Clash, Additional Combat Phases, Transmute, and Scavenge (`CR 500.8`, `CR 700.13`, `CR 700.14`, `CR 701.30`, `CR 702.53`, `CR 702.97`):**
  - Commit a Crime (`CR 700.13`): `Trigger::CommittedCrime { who, once_per_turn }` (`Trigger::COMMITTED_CRIME`, `Trigger::COMMITTED_CRIME_ONCE_PER_TURN`) and `Condition::CommittedCrimeThisTurn(PlayerRel)` fire once per spell cast, activated ability, or triggered ability put onto the stack that targets at least one opponent, permanent/spell/ability an opponent controls, or card in an opponent's graveyard (`EventPlayer` bound to the player who committed the crime; copies and retargeting do not commit a crime).
  - Expend N (`CR 700.14`): `Trigger::Expended { who, threshold }` fires when a spell cast moves `who`'s cumulative mana spent on spells this turn from `< threshold` to `>= threshold` (`EventPlayer` and `EventAmount` bound; mana spent on activated abilities or taxes outside spell casting does not count), paired with `Condition::ExpendedThisTurn(threshold)` and `Amount::ManaExpendedOnSpellsThisTurn(PlayerRel)`.
  - Clash (`CR 701.30a–d`): `Effect::Clash { on_win, on_loss }` chooses an opponent when multiple living opponents exist, simultaneously reveals the top card of each clashing player's library, asks each clashing player in APNAP order whether to put their revealed card on the bottom of their library (`YesNoPrompt::ClashBottom`), moves chosen cards simultaneously, determines a winner by strictly greatest revealed mana value (ties and empty libraries do not win), emits `GameEvent::Clashed` for `Trigger::Clashed { who, won_only }`, and executes `on_win` or `on_loss` according to whether the resolving controller won.
  - Additional Combat Phases (`CR 500.8`): `Effect::AdditionalCombatPhase { followed_by_main_phase }` inserts an additional combat phase (and optional additional main phase) immediately after the current phase in LIFO order while preserving any remaining normal phases of the turn afterwards.
  - Transmute (`CR 702.53a–b`) & Scavenge (`CR 702.97a–b`): `KeywordSet::TRANSMUTE` + `AbilityDef::transmute(mana)` (`AbilityDef::transmute_with_parts`) activate from hand at sorcery speed with `CostPart::DiscardSelf` and `Filter::SameManaValueAsSource` (reading pre-discard LKI without counting as cycling); `KeywordSet::SCAVENGE` + `AbilityDef::scavenge(mana)` (`AbilityDef::scavenge_with_parts`) activate from graveyard at sorcery speed with `CostPart::ExileSelf`, putting `Amount::SourcePower` `+1/+1` counters on target creature (including off-battlefield P/T CDAs).

- **Disjunctive costs (`Either`), opening-hand actions, The Ring Tempts You, Strive, and Firebending (`CR 118.8`, `CR 103.6`, `CR 701.54`, `CR 207.2c`, `CR 702.189`):**
  - `CostPart::Either(&'static Cost, &'static Cost)` (`CR 118.8`): expresses `"As an additional cost to cast this spell, [cost A] or [cost B]"` (*Spark Harvest*, *Bone Shards*, *Cathartic Pyre*, *Final Payment*) and disjunctive activated costs, prompting `YesNoPrompt::ChooseFirstCostBranch { index }` when both branches are payable and automatically taking the sole payable branch when only one can be paid.
  - Pre-game opening-hand actions (`CR 103.6a–b`): `ReplacementRule::OpeningHandOnBattlefield` (*Leyline* cycle) and `ReplacementRule::OpeningHandRevealAtFirstUpkeep(&'static [Effect])` (*Chancellor* cycle / *Sphinx of Foresight*) walk every player's kept opening hand in turn order before turn 1 begins (`YesNoPrompt::OpeningHandBattlefield` / `YesNoPrompt::OpeningHandReveal`), keeping revealed cards visible until turn 1 begins and queuing delayed abilities at the first upkeep (`DelayedWhen::NextUpkeepOfAnyone`).
  - The Ring Tempts You (`CR 701.54a–e`): `Effect::RingTemptsYou` increments the player's cumulative Ring emblem tier (`1..=4`), prompts `ChoicePrompt::ChooseRingBearer` over controlled creatures when at least one creature is controlled (still advancing the Ring and firing `Trigger::RingTemptsYou { who }` when zero creatures are controlled), exposes `Filter::RingBearer` and `Condition::HasRingBearer`, clears Ring-bearer status on leaving the battlefield or changing controller, and enforces all four cumulative Ring tiers (`CR 701.54c`: Tier 1 legendary + skulk, Tier 2 attack loot, Tier 3 end-of-combat blocker sacrifice, Tier 4 3-life loss to each opponent on combat damage to a player).
  - Strive (`CR 207.2c` / `CR 601.2f`): `AbilityDef::PerExtraTargetCost(ManaCost)` (`AbilityDef::strive(cost)`) adds `(targets - 1) * cost` (supporting colored and hybrid symbols) after target announcement and before generic cost reductions.
  - Firebending N (`CR 702.189a–b`): `KeywordSet::FIREBENDING` with `Effect::Firebend(Amount)` adds `N` `{R}` combat-sustained mana that survives step transitions until the end of combat (`mana::add_combat_mana`) and emits `GameEvent::PlayerFirebent` for `Trigger::Firebends(PlayerRel)`.

- **Freerunning, Sneak, Sunburst, Ravenous, Graft, and Counter/Token Keywords (`CR 701.63`, `CR 702.44`, `CR 702.58`, `CR 702.77`, `CR 702.107`, `CR 702.130`, `CR 702.135`, `CR 702.156`, `CR 702.173`, `CR 702.190`):**
  - `KeywordSet::FREERUNNING` (`CR 702.173a`), `Condition::DealtCombatDamageToPlayerByAssassinOrCommanderThisTurn`, and `AlternativeCost::freerunning(cost)` unlock a spell's freerunning alternative cost when a player was dealt combat damage this turn by a creature that was an Assassin or a commander under your control at the time it dealt that damage.
  - `KeywordSet::SNEAK` (`CR 702.190a–b`) and `StaticAbility::sneak(cost)` / `AbilityDef::sneak(cost)` (`Modifier::Sneak(Cost)`) offer `CastModeKind::Sneak` any time you could cast an instant during your declare blockers step by paying `cost` and returning an unblocked attacking creature you control to its owner's hand; resolving permanent spells cast via sneak enter tapped and attacking the same player, planeswalker, or battle (`CR 702.190b`, `CR 506.3a`).
  - `KeywordSet::SUNBURST` and `EnterModifier::Sunburst` (`CR 702.44a–d`) place `+1/+1` counters (if entering as a creature ignoring Layer 4 type-changing effects) or `CounterKind::Charge` counters (otherwise) equal to the number of colors of mana spent to cast the spell when entering from the stack.
  - `KeywordSet::RAVENOUS` (`CR 702.156a`) pairs `EnterModifier::ravenous()` (`EnterModifier::WithCounters { kind: CounterKind::P1P1, amount: Amount::X }`) with `AbilityDef::ravenous_draw()` (ETB draw gated by `Condition::XAtLeast(5)`).
  - `KeywordSet::GRAFT` (`CR 702.58a–b`) pairs `EnterModifier::graft(n)` with `AbilityDef::graft_trigger()` (`Effect::MoveCounterToEvent { kind: CounterKind::P1P1 }` on another creature entering while this permanent has a `+1/+1` counter).
  - `KeywordSet::OUTLAST` (`CR 702.107a`), `KeywordSet::AFTERLIFE` (`CR 702.135a`, `SPIRIT_1_1_WHITE_BLACK_FLYING`), `KeywordSet::AFFLICT` (`CR 702.130a`), `KeywordSet::REINFORCE` (`CR 702.77a`), and `Effect::Endure(Amount)` (`Effect::endure(n)`, `CR 701.63a–b`, `YesNoPrompt::Endure`, `SPIRIT_X_X_WHITE`) round out the counter/token keyword quintet.

- **Splice, Awaken, Conspire, Cipher, Champion, and Tribute (`CR 702.47`, `CR 702.72`, `CR 702.78`, `CR 702.99`, `CR 702.104`, `CR 702.113`):**
  - Splice (`CR 702.47a–e`): `KeywordSet::SPLICE` + `AbilityDef::Splice { onto, cost }` (`AbilityDef::splice` / `AbilityDef::splice_mana`) allow revealing `1+` cards with splice from hand (each card at most once per spell) while casting a spell matching `onto` (`ChoicePrompt::Splice`), paying their `Cost`s and appending their spell instructions and target clauses onto the cast spell while keeping the revealed cards in hand.
  - Awaken (`CR 702.113a`): `KeywordSet::AWAKEN` + `AbilityDef::Awaken { count, cost }` (`AbilityDef::awaken` / `AbilityDef::awaken_cost`) offer alternative cast cost `CastModeKind::Awaken`, adding an extra target (`Filter::YOUR_LAND`) and resolving `Effect::AwakenLand { count }` (`count` `+1/+1` counters + indefinite `0/0` Elemental creature with haste that remains a land).
  - Conspire (`CR 702.78a–b`): `KeywordSet::CONSPIRE` offers optional additional cost `YesNoPrompt::Conspire` per conspire instance on the spell, tapping two untapped controlled creatures matching `Filter::SharesColorWithSource` and triggering a spell copy on cast (`may_choose_new_targets`).
  - Cipher (`CR 702.99a–c`): `KeywordSet::CIPHER` (and `Effect::Cipher` / `Effect::CipherCastEncoded`) allows the controller of a resolving card-backed spell to exile it encoded on a controlled creature (`ChoicePrompt::CipherEncode`); while the card remains exiled and that permanent remains on the battlefield, combat damage dealt by that creature to a player lets its controller copy the encoded card and cast the copy without paying its mana cost.
  - Champion (`CR 702.72a–b`): `KeywordSet::CHAMPION` + `AbilityDef::Champion { filter }` (`AbilityDef::champion`) trigger `Effect::Champion { filter }` on ETB (sacrifice unless exiling another matching controlled permanent via `ChoicePrompt::Champion`) and `Effect::ReturnChampioned` on LTB (returning the exiled card to the battlefield under its owner's control).
  - Tribute (`CR 702.104a–b`): `KeywordSet::TRIBUTE` + `EnterModifier::Tribute(n)` (`EnterModifier::tribute`) ask a chosen opponent via `YesNoPrompt::Tribute` whether the creature enters with `n` additional `+1/+1` counters, recording `Rider::TributePaid` so `"if tribute wasn't paid"` triggers check `Condition::TributeWasNotPaid`.

- **Counter, Token, and Draw Replacements, General Exile Counting, and Process Loops (`CR 121.2`, `CR 401.4`, `CR 608.2b–c`, `CR 614.1a`, `CR 614.5`, `CR 614.10–11`, `CR 616.1`):**
  - Counter-placement replacements (`CounterReplaceOp::{Add, Sub, Multiply, HalveFloor}`): `ReplacementRule::ModifyCounterPlacement { object_filter, kind, placer, effect_only, op }` (*Hardened Scales*, *Winding Constrictor*, *Vorinclex, Monstrous Raider*, *Blightbeetle*) and `ReplacementRule::ModifyPlayerCounterPlacement { recipient, kind, placer, op }` modify positive counter placements on permanents and players, participating in CR 616.1 affected-controller/player ordering when additive and multiplicative replacements compete.
  - Token-creation replacements (`CR 614.5` once per source per token-creation event): `ReplacementRule::AdditionalTokenCreation { controller_filter, token_filter, bonus_token, match_count, condition }` (*Chatterfang*, *Peregrin Took*, *Xorn*), `ReplacementRule::SubstituteTokenCreation { controller_filter, token_filter, replacement, condition }` (*Divine Visitation*, *Jinnie Fay*), and `ReplacementRule::ManufactorTokenCreation { controller_filter, clue, food, treasure }` (*Academy Manufactor*) compose with `DoubleTokenCreation` and `MultiplyTypedTokens`.
  - Draw replacements (`CR 121.2`, `CR 614.5`): `ReplacementRule::ReplaceDrawWithDraws { who, skip_first_in_draw_step, condition, count }` (*Thought Reflection*, *Teferi's Ageless Insight*), `ReplacementRule::OpponentsExtraDrawsYouDraw` (*Notion Thief*), `ReplacementRule::SkipDrawInstead { who, optional, empty_library_only }` (*Obstinate Familiar*, *Omen Machine*), `ReplacementRule::WinOnEmptyLibraryDraw` (*Laboratory Maniac*), `ReplacementRule::ReplaceDrawLookTop { count, rest_to_graveyard }` (*Underrealm Lich*, *Tomorrow, Azami's Familiar*), and `ReplacementRule::ReplaceDrawExileTop { who, face_down, may_play_this_turn }` (*Uba Mask*).
  - General exile resolution counting & simultaneous library placement: `ThisWay::Exiled(&Filter)` counts cards or permanents actually put into exile from any zone during the current resolution (using LKI for battlefield departures per `CR 608.2h`, and exile characteristics otherwise, alongside `ThisWay::ExiledFromGraveyard`); `Effect::PutTargetOnTopOfLibrary` and `Effect::PutTargetOnBottomOfLibrary` ask each owner of two or more simultaneously placed cards to choose their relative library order via `Pending::Arrange` (`CR 401.4`, *Plow Under*).
  - Process repetition (`Effect::RepeatProcess { effects, max_times, pre_condition, post_condition, optional, optional_before_first, per_pass_this_way }`): repeats `effects` with optional pre-pass and post-pass `Condition` checks, optional `"you may repeat this process"` `YesNo` prompts, optional `Amount` iteration bounds, and selectable per-pass vs cumulative `Amount::ThisWay` tracking (*Kindle the Carnage*, *Dance with Calamity*).

- **Counter-Removal Costs, Voting, One-Shot Spell Cost Reductions, and Nested `Effect::Play` (`CR 118.3`, `CR 601.2f`, `CR 608.2g`, `CR 701.38`):**
  - Counter-removal costs (`CR 118.3`): `CostPart::RemoveAnyCounter { count, kind, filter }` and `CostPart::RemoveAnyCounterX { kind, filter }` remove counters (`kind: None` for any counter kind, `Some(k)` for a specific kind) from `Filter::This` or from among controlled permanents matching `filter` across both activated abilities and spell costs.
  - Voting (`CR 701.38a–d`): `Effect::Vote { options, outcome, secret }` (`VoteOption`, `VoteOutcome::{MajorityOrTied, AllWinners, PerOptionCount, RepeatPerVote}`, `Amount::VoteCount(idx)`, `CastModeKind::VoteOption(idx)`) and `Effect::VoteObjects { zone, filter, optional, secret, action, if_no_votes }` (`VoteObjectAction`) prompt voters in turn order starting with the resolving controller while honoring `Modifier::AdditionalVotes { count, optional }` (`CR 701.38c`).
  - Temporary & one-shot spell cost reductions (`CR 601.2f`, `CR 608.2h`): `Effect::ReduceNextSpellCost { who, filter, generic, mana, colored_only, next_only, duration }` evaluates `generic` on resolution and applies generic and/or colored reductions either until `who` finishes casting one matching spell (`next_only: true`) or across `duration` (`next_only: false`).
  - `Effect::SuspendCard { target, counters }` (`CR 702.62b`): time counters on a card in exile, and suspend if it has none; its owner's upkeeps count it down. `Effect::MayDoElse { then, otherwise }` is "you may …. If you don't, …": a no, and an option that cannot be carried out, run `otherwise` (*Black Widow*). `Effect::ExileUntilManaValue { library, at_least }` exiles from the top until the mana values of the cards exiled add up (*Tasha's Hideous Laughter*).
  - `Effect::SearchAndReveal { library, graveyard, filter, count, distinct, reveal }` (`CR 701.23`) finds cards and leaves them where they are; the instructions after it, inside the same `Effect::CaptureAffected`, say what becomes of them and shuffle (`Effect::ShuffleLibrary`). With `ChooseCardEx { chooser: PlayerRel::Chosen, zone: Remembered, .. }` it is "target opponent chooses one of those cards" (*Intuition*, *Gifts Ungiven*, *Threats Undetected*), with `Effect::Play` of `PlaySource::Remembered` "you may cast that card" before the shuffle (*Sunforger*); with `not_chosen_movement: ChooseMove::Graveyard` it is "put it into your hand or graveyard" (*Dark Tutor*). `SearchCount::{UpTo, Of, Exactly}` tells "up to four", "three cards" and "exactly two or none" apart; `SearchDistinct` asks for different names or powers one card at a time.
  - `Effect::PutAllInLibrary { filter, top }` (`CR 401.4`) sweeps permanents onto one end of their owners' libraries, each owner ordering their own cards (*Terminus*, *Harmonic Convergence*).
  - `Effect::ShuffleSearched` (`CR 701.24`) is "then each player who searched their library this way shuffles" (*Wave of Vitriol*): every search before it in the same resolution leaves the library as it is, `OptionalBasicLandSearchFor` in a loop over the lands included, and whoever did not search does not shuffle.
  - Nested resolution plays (`CR 608.2g`): `Effect::Play { source, filter, controller, count, cost, cast_only, copy, exile_instead_of_graveyard, optional }` (`PlaySource`, `PlayCount`, `PlayCostMode`) offers matching cards (or copies) to `controller` mid-resolution via `EffectPlay`, recording played cards in `ThisWay` and resuming any trailing `Effect`s after the nested cast(s) complete.

- **Trigger-Time-Only Conditions, Modified Creatures, Composable `RevealUntilThen`, and `RepeatEachObject` (`CR 603.4`, `CR 700.9`, `CR 701.20a`, `CR 101.4`, `CR 608.2h`):**
  - Trigger-time-only conditions (`CR 603.4`, `NoResolvingCheck`): `Condition::TriggerOnly(&inner)` evaluates `inner` when determining whether a triggered ability triggers (e.g. *Battalion*, *Pack Tactics*, `"Whenever ~ attacks while [condition]"`), and skips re-checking `inner` as an intervening `if` clause on resolution — both when `TriggerOnly` is the ability's top-level `condition` and when combined inside `Condition::All(&[Condition::TriggerOnly(&trigger_only), intervening_if])`.
  - Modified creatures (`CR 700.9`): `Filter::Modified` (and `Filter::YOUR_MODIFIED_CREATURE`) matches a creature on the battlefield (or in battlefield-departure LKI for dies/leaves triggers, `CR 603.10a` / `CR 608.2h`) that has any counter on it, is equipped by any Equipment (regardless of who controls that Equipment), or is enchanted by an Aura controlled by that creature's controller (an opponent's Aura does not make a creature modified).
  - Composable reveal-until / exile-until (`CR 701.20a`, `DigUntil.RememberFound`): `Effect::RevealUntilThen { library, filter, count, max_revealed, exile_while_revealing, found, rest, then }` (`RevealUntilFound`, `RevealUntilRest`; appended alongside existing `Effect::RevealUntil`) reveals or exiles cards from the top of `library` (up to `max_revealed` when `Some`) until `count` cards matching `filter` are found or the library ends, moves matched cards to `found` (`SameAsRest`, `StayInLibrary`, `Hand`, `Battlefield { tapped, under_your_control }`, `TopOfLibrary`, `Graveyard`, `Exile`, `ExileLinked`) and remaining cards to `rest` (`StayInLibrary`, `TopOfLibrary`, `BottomRandom`, `BottomChosenOrder`, `ShuffleIntoLibrary`, `Hand`, `Graveyard`, `Exile`), and — whenever at least one matching card was found — binds the found card(s) to `TargetSpec::EventObject` and `SubjectContext::found` (plus `Rider::Linked` for `ExileLinked`) and executes `then`.
  - Per-object sequential loops (`CR 101.4`, `CR 608.2h`, `RepeatEach.RepeatCards`): `Effect::RepeatEachObject { zone, filter, only_found, then }` (with `ZoneSel::{ExileAll, HandOf, LibraryOf}` alongside `Battlefield`, `LinkedExile`, and graveyard/hand/library selectors) snapshots matching objects in deterministic order (controller APNAP + battlefield order on the battlefield; owner APNAP + zone order off the battlefield; optionally narrowed to `SubjectContext::found` when `only_found` is `true`), skips objects that left their zone mid-loop (`CR 400.7`), binds `TargetSpec::EventObject` and `PlayerRel::EventPlayer` on each pass, supports interactive `Pending` choices and nested loops, and restores outer event bindings afterward.

- **Variable-Sized Tokens (`CreateTokenSized`), Divided Counter Placement (`PutCountersDivided`), and Repeating Modal Spells (`AbilityDef::Modal` with `can_repeat_modes`) (`CR 111.3`, `CR 601.2d`, `CR 608.2b–c`, `CR 700.2d`, `CR 707.2`, `CR 707.10`):**
  - `Effect::CreateTokenSized { token, amount, power, toughness, who, tapped, attacking, haste_until_eot, cleanup }` (`CR 111.3`, `CR 707.2`): evaluates `amount`, `power`, and `toughness` (`Amount`, clamped `>= 0`) at creation time and stamps `(power, toughness)` directly into the created tokens' copiable `base` characteristics (so `Populate`, `Clone`, and token-multiplying/substituting replacement effects see the defined size), supporting symmetric `X/X` (*Hydra Broodmaster*, *Finale of Glory*), asymmetric `X/1` (*Urabrask's Forge*), temporary `haste_until_eot`, `tapped` / `attacking` entry, and `CopyCleanup` delayed sacrifice/exile.
  - `Effect::PutCountersDivided { kind, amount }` (`CR 601.2d`, `CR 602.2b`, `CR 603.3d`, `CR 608.2b`, `CR 707.10`): announces a positive-integer distribution of `amount` counters of `kind` across chosen targets via `NumberPrompt::DivideCounters { kind, target, index, of, left }` across spells, choose-one modal spells, triggered abilities (preserving LKI source counters/power on dies triggers such as *Quirion Beastcaller*), activated abilities (*Bretagard Stronghold*), and loyalty abilities (*Ajani, Mentor of Heroes*), clamping maximum target counts to the available counter total, preserving shares across spell/ability copies, and leaving surviving targets' shares unchanged if other targets become illegal.
  - `AbilityDef::Modal { modes, choose, can_repeat_modes }` and `ModeCount::{THREE, FOUR, FIVE}` (`CR 700.2d`, `CR 608.2c`, `CR 707.10`): when `can_repeat_modes: true` (*Mystic Confluence*, *Fiery Confluence*, *Sublime Epiphany*/Confluence-style multi-picks), offers `CastModeKind::RepeatedModes(u32)` (4 bits per mode `0..8`) and stores `Rider::RepeatedModes(u32)` on the stack object, asking target clauses once per chosen mode occurrence in printed order (allowing repeated occurrences of a targeted mode to name either the same or different legal targets), preserving multiplicities and per-occurrence targets across spell copies, and resolving each chosen occurrence in printed order.
  - `spell_mode!(.., pawprints = N)` (`CR 700.2i`): "choose up to five {P} worth of modes" is `choose: ModeCount { min: 0, max: 5 }` with `can_repeat_modes: true` and what each mode is worth. The question lists every choice that costs at most that many; a mode without a worth beside one that has it is a lint fault.
  - `ModalRestriction::AtRandomUnless(Option<&Condition>)` (`CR 700.2b`): "choose one at random". The engine draws one of the modes that can be chosen with the game's RNG. With a condition the controller chooses instead whenever it holds as the ability is put on the stack.
  - `cost: AbilityDef::LOYALTY_MINUS_X` (`CR 606.4`, `CR 107.3a`): a loyalty ability that costs −X. X is asked for as for any other cost, up to the loyalty there is, and `Amount::X`, target counts and target filters read it.
  - `Duration::UntilNextMatchingSpell` with `Effect::AddGlobalTempModifier { filter, modifier, .. }`: "the next creature spell you cast this turn costs {2} less", "… can be cast as though it had flash". It ends as its controller casts a spell the filter matches, and at the latest with the turn.

- **Modified Reanimation/Blink, Donor Activated Abilities, Continuous Alt-Cost Permissions, Same-Controller Targets, and Excess Damage (`CR 115.1`, `CR 118.9`, `CR 120.10`, `CR 601.3e`, `CR 611.2e`, `CR 613.1f`):**
  - `Effect::MoveAndModify { subject, expected_origin, blink, owner_control, tapped, face, counters, modifiers, duration, attach_source, when_source_leaves }` (`MoveSubject::{Target, AllInZone}`, `SourceLeaveAction::{Sacrifice, Exile}`) moves or blinks object(s) onto the battlefield with `modifiers` bound to the entering incarnation before ETB replacement/trigger checks (`CR 611.2e`), optional entry `counters`, optional source Aura attachment (`attach_source`), and optional source-LTB cleanup (`when_source_leaves`, e.g. *Animate Dead*, *Necromancy*, *Enduring Curiosity*, *Abuelo's Awakening*). From rules revision 6 the cards of one instruction, every card of `AllInZone` or several targets of one `Target`, move as one event: they leave together, their entry choices are made before any of them enters, and an Aura can't enchant another arrival (`CR 101.4`, `CR 303.4f`).
  - `Modifier::GainActivatedAbilitiesOf { filter, zone }` (`AbilityDonorZone::{Battlefield, Graveyard(PlayerRel), LinkedExile, Exile(PlayerRel), TopOfYourLibrary}`, `Layer::Ability`, `CR 613.1f`) grants affected permanents all activated abilities (including loyalty and intrinsic basic-land mana abilities) of donor objects matching `filter` in `zone`, with cycle-safe transitive battlefield resolution (*Experiment Kraj*, *Necrotic Ooze*, *Dark Impostor*, *Manascape Refractor*, *Mirran Safehouse*, *Conspicuous Snoop*).
  - `Modifier::MayCastWithAltCost { who, zones, grant_zone_permission, allow_lands, with_flash, max_mana_value, once_per_turn, price }` (`static_ability!(card_filter, Modifier::MayCastWithAltCost { .. })`, `AltCastZones::{AnyPermitted, Zones(&[ZoneRef]), TopOfLibrary, LinkedExile, OwnGraveyardOrOutside}` (the last one also opens what the player owns outside the game, CR 400.11, but not in Commander, CR 903.11), `AltCastPrice::{Mana(ManaCost), PayLifeEqualToManaValue}`, `CR 118.9`, `CR 601.3e`) offers alternative-cost casting (`CastModeKind::Permission` or `CastModeKind::LibraryTopLife`) for cards/faces matching `card_filter` (`Filter::Any`, `Filter::CREATURE`, or `Filter::This`), granting zone access (and optional land plays) only when `grant_zone_permission: true` (*Bolas's Citadel*, *Valgavoth*) and strictly piggybacking on existing non-alternative zone permissions when `grant_zone_permission: false` (*As Foretold*, *Fires of Invention*, *Aluren*, *Fist of Suns*).
  - `TargetConstraint::SameController` (`TargetReq::with_constraint(TargetConstraint::SameController)`, `TargetChooser::ConstrainedController`) restricts multi-object target groups to permanents sharing one controller or non-battlefield cards in one player's zone across spells, activations, triggers, `CR 115.7` retargeting, and `CR 608.2b` resolution re-checks; `ThisWay::ExcessDamage` (`CR 120.10`) sums excess damage dealt to creatures, planeswalkers, and battles earlier in the current resolution.

- **Generalized `ChooseCardEx`, `ChooseZone`, Chooser/Relative Controller Filters, and `SeparateIntoTwoPiles` (`CR 608.2d`, `CR 609.3`, `CR 700.3`, `CR 701.20a`):**
  - Extended `ChooseZone` (`Hand(PlayerRel)`, `Exile(PlayerRel)`, `LinkedExile`, and `Found` alongside `Battlefield` and `Graveyard(PlayerRel)`), `ChooseMove` (`BottomOfLibraryChosenOrder`, `BottomOfLibraryRandom`), and `Filter` (`Filter::ControlledBy(PlayerRel)` for resolution-relative controllers such as `PlayerRel::EventPlayer` on *Killing Wave* or `PlayerRel::Chosen` on *Liliana of the Veil*, and `Filter::ControlledByChooser` for the seat actively making a `ChooseCard`/`ChooseCardEx` selection).
  - `Effect::ChooseCardEx { chooser, zone, filter, min, max, reveal_chosen, movement, not_chosen_movement, then, for_unchosen }` (appended alongside `Effect::ChooseCard`): selects `min..=max` eligible objects/cards with `CR 608.2d` / `CR 609.3` clamping, records `GameEvent::Revealed` only when `reveal_chosen: true` (preserving hidden information on private selections and unchosen cards), applies `movement` to chosen objects and `not_chosen_movement` to remaining eligible objects, runs `then` (when non-empty) with `SubjectContext::found` + `TargetSpec::EventObject` bound to the chosen objects, runs `for_unchosen` (when non-empty) with `SubjectContext::found` + `TargetSpec::EventObject` bound to the unchosen objects, and leaves `SubjectContext::found` + `EventObject` bound to the chosen objects afterward (*Fireglass Mentor*, *You Find Some Prisoners*, *Queen Kayla bin-Kroog*, *Killing Wave*).
  - `Effect::SeparateIntoTwoPiles { separator, pile_chooser, zone, filter, only_found, chosen_pile, unchosen_pile }` (`CR 700.3`): snapshots eligible objects in `zone` matching `filter` (optionally restricted to `SubjectContext::found` when `only_found: true`), asks `separator` to divide them via `ChoicePrompt::FirstPile` (`Pending::ChooseCards`, where either pile may contain zero objects) and `pile_chooser` to select a pile via `Pending::ChoosePile`, and executes `chosen_pile` and `unchosen_pile` sequentially with `SubjectContext::found` + `TargetSpec::EventObject` bound to each pile's remaining in-zone objects (*Liliana of the Veil*, *Jace, Architect of Thought*, *Unesh, Criosphinx Sovereign*, *Hostile Negotiations*, *Truth or Tale*, *Do or Die*). Use `Effect::RepeatEachObject { only_found: true, .. }` when a branch applies a singular `TargetSpec::EventObject` effect to every object in its pile.

- **Second Main Phase, Per-Defender Attack Triggers, and LKI Graveyard-Exile Replacements (`CR 505.1`, `CR 508.3`, `CR 603.10a`, `CR 614.6`):**
  - `StepKind::SecondMain` (`CR 505.1`, `Phase.PhaseCount$ 2`): fires `Trigger::StepBegin` on the second actual main phase begun this turn (tracked by `PerTurn::main_phases_begun`, so a third main phase after an extra combat + main phase triggers neither `FirstMain` nor `SecondMain`), and is supported by `Condition::DuringStep` and `Condition::BeforeStep` (*Fireglass Mentor*, *Neheb, the Eternal*, *Grand Warlord Radha*, *Carpet of Flowers*).
  - `Trigger::AttackersDeclaredAtTarget { attackers, attacked, exact_count }` (`AttackedTargetKind::{Any, Player, Opponent, You, Planeswalker, Battle, YouOrYourPlaneswalker, OpponentOrTheirPlaneswalker, EnchantedPlayer}`, `CR 508.3`, `AttackersDeclaredOneTarget`): fires once per qualifying attacked defender whenever one or more attackers matching `attackers` are declared attacking that defender and optional `exact_count` equals total attackers declared at that defender (e.g. `Some(1)` for "attacks a player alone" / no other creatures attacking that defender: *Jiang Yanggu*, *Jin Sakai*, *Whirlwind, Killer Cyclone*, *Breena*). Binds `EventPlayer` to the attacked player (or attacked planeswalker's controller / battle's protector-or-controller), `EventObject` to the first matching attacker, `EventAmount` to the matching attacker count toward that defender, and `SubjectContext::found` (`Rider::EventFoundObject`) to all matching attackers toward that defender; respects `TriggerMultiplier` (`TriggerEventKind::Attack` for *Wulfgar* / *Isshin* and `TriggerEventKind::Any`) and `TriggerSuppress`.
  - `ReplacementRule::ExileInsteadOfGraveyard { filter, origin, owner, controller_lki, damaged_by, link_to_source, counter }` (`DamagedByScope::{Any, SourceThisTurn, SourceControllerThisTurn}`, `CR 603.10a`, `CR 614.6`, `Moved.ValidLKI`): evaluates `filter`, `controller_lki` (using `CR 109.4` owner fallback off the battlefield/stack), and turn-local damage history (`damaged_by`) against pre-move LKI when a card or token would enter a graveyard from `origin` (or any zone when `None`), optionally linking the exiled card to the replacement source (`Rider::Linked` / `Rider::ExiledWith` / `Rider::LinkedExile`) and/or placing `counter` (*Etching of Kumano*, *Incendiary Oracle*, *Valgavoth, Terror Eater*, *Gisa, Glorious Resurrector*).

- **Relative Cast Cost Adjustments and `OnePerPlayer` Targets (`CR 115.1`, `CR 115.7`, `CR 601.2f`, `CR 608.2b`):**
  - `Modifier::AdjustSpellCostByCast { who, filter, delta_per_unit, metric }` (`SpellCastMetric::{DistinctTargets, XPaid, CardsDiscardedThisTurn, PermanentsSacrificedThisTurn(&'static Filter), LifeGainedThisTurn, LifeLostByOpponentsThisTurn, SpellsCastThisTurn, CardsDrawnThisTurn}`, `Layer::Text`, `CR 601.2f`): adjusts the generic mana cost of matching spells cast by `who` by `delta_per_unit * units` (negative reduces, positive taxes) both during castability preview and when finalizing total cost after `X` and targets are chosen — supporting self-statics (`Filter::This`, `ZoneRef::Stack`, e.g. *Hollow One*, *Dargo, the Shipwrecker*, *Hierophant Bio-Titan*) and board statics (e.g. *Hinata, Dawn-Crowned*, *Damping Sphere*).
  - `TargetConstraint::OnePerPlayer` applies the count separately to each player
    in scope (CR 115.1). With `up_to_one`, the chooser can skip any player
    even with legal targets. With `one`, each player in scope must have
    a legal target. Each slot stays bound to its player when changing targets
    or checking legality on resolution (CR 115.7, 608.2b).
  - For "target creature of an opponent's choice they control", use
    `TargetReq::one(TargetSpec::Object(&Filter::OPPONENT_CREATURE)).chosen_by_opponent()`.
    The activator picks one opponent who controls a legal creature. Only that
    opponent's creatures are offered (Arena, Preacher). With `Filter::CREATURE`
    the opponent can choose any legal creature (Nova Pentacle).

- **Non-Kicker Optional Additional Costs (`FaceDef::optional_cost`) and Choice of Counter Kind (`Effect::PutCounterChoice`) (`CR 118.8b`, `CR 118.9d`, `CR 122.1`, `CR 122.1b`, `CR 614.16`, `CR 701.4a`, `CR 701.59a`, `CR 707.10`):**
  - `FaceDef::optional_cost: Option<Cost>` (`CR 118.8b`, including `CostPart::Behold(&Filter)` per `CR 701.4a` and `CostPart::CollectEvidence(u8)` per `CR 701.59a` with `ChoicePrompt::CollectEvidence { mana_value }`): offers `CastModeKind::OptionalCost` alongside `Normal` and composes with alternative costs (`CR 118.9d`), stamping `Rider::OptionalCostPaid` (preserved on spell copies per `CR 707.10`) without triggering any Kicker checks (`Filter::Kicked`, `Effect::IfKicked`, `Condition::KickedWith`, `Amount::TimesKicked`), and queried by `Condition::OptionalCostPaid` across spell resolution (`Effect::IfCondition`, `Amount::IfCondition { condition, then, otherwise }`) and permanent `Trigger::ETB` triggers (*Voltage Surge*, *Piercing Exhale*, *Vitu-Ghazi Inspector*).
  - `Effect::PutCounterChoice { target, choices, amount }` (`CR 122.1`, `CR 122.1b`, `Pending::ChooseCounterKind`, `PlayerAction::ChooseCounterKind`): prompts the resolving controller to pick one `CounterKind` from `choices` (including all standard `CR 122.1b` keyword counters `FirstStrike`, `DoubleStrike`, `Haste`, `Hexproof`, `Menace`, `Reach`, `Trample`, `Vigilance` alongside `P1P1` and other counter kinds) and places `amount` counters of that kind onto `target` through counter-placement replacement effects (`CR 614.16`, *Doubling Season*, *Hardened Scales*, *Solemnity*) and `Trigger::CounterPlaced` (*Elspeth Resplendent*, *Kayla's Command*, *Boon of Boseiju*). With `choices: &[]` the kinds offered are the ones on the one object `target` names ("choose a counter on target enchantment, put another counter of that kind on it", *Dathon, His Heart Open*).

- **Zone-Aware Normal-Cost Play Permissions, Private Top-of-Library Look, Generalized Flash Grants, and Dynamic Filter Comparisons (`CR 101.2`, `CR 107.1b`, `CR 107.3b`, `CR 118.6`, `CR 118.8`, `CR 208.3`, `CR 400.7d`, `CR 601.3b`, `CR 601.3e`, `CR 608.2h`):**
  - `AltCastPrice::Normal` and `AltCastPrice::NormalPlus(Cost)` on `Modifier::MayCastWithAltCost` (`CR 118.6`, `CR 118.8`, `CR 601.3e`): enable casting spells from `TopOfLibrary` (*Elven Chorus*, *Conspicuous Snoop*, *Elsha of the Infinite*, *Assemble the Players*, *Crystal Skull, Isu Spyglass*, *Eladamri, Korvecdal*, *Benjamin Sisko*) or `Zones(&[ZoneRef::Graveyard])` (*Lurrus of the Dream-Den*, *Danitha, New Benalia's Light*, *Abandoned Sarcophagus*, *Arcade Gannon*, *Banon*, and self-statics such as *Demonic Embrace* / *Alien Symbiosis*) for their normal mana cost (plus an additional `Cost` under `NormalPlus`), keeping `{X}` selectable (`CR 107.3b`), refusing unpayable costless faces (`CR 118.6`), leaving `alt_cast == false`, and supporting `allow_lands: true` (including `once_per_turn` consumption on land plays). `Modifier::PlayLandsFromGraveyard` also honors its static ability's `filter` for subtype/supertype-restricted graveyard land drops.
  - `Modifier::MayLookAtTopOfLibrary { who }` (alongside unit `Modifier::LookAtLibraryTop`, `Layer::Text`): grants players matching `who` private continuous visibility of their own library's top card (`casting::library_top_visible_to` and simulation `fork_for`) without revealing that card to opponents or spectators (`library_top_revealed` remains `false`).
  - `Modifier::GrantFlash { who, filter }` (`Layer::Text`, `CR 601.3b`, `CR 101.2`): grants players matching `who` permission to cast spells matching `filter` as though they had flash (*Raff Capashen, Ship's Mage*, *Shimmer Myr*, *Liberator, Urza's Battlethopter*, *Yeva, Nature's Herald*, *High Fae Trickster*, *Gandalf, Friend of the Shire*), evaluated against the prospective spell face/form (Adventure, MDFC, Prototype, Disguise) and overridden by restrictions such as `Modifier::OpponentsCastAsSorcery`.
  - `Filter::CmcAtMostAmount(&Amount)`, `Filter::CmcEqualsAmount(&Amount)`, `Filter::PowerAtMostAmount(&Amount)`, and `Filter::PowerAtLeastAmount(&Amount)` (with a cycle-safe re-entrancy depth cap, `CR 208.3` power presence check, and LKI support on `Amount::SourcePower` and `Amount::ManaSpentToCast` across `Stack -> Battlefield` ETB triggers), plus `Amount::GreatestPowerAmong(&Filter)` and `Amount::GreatestManaValueAmong(&Filter)` (`CR 107.1b`, as an effect's result `0` when none match or greatest power is negative, while a filter that compares with it uses the negative number from rules revision 6; *Alesha, Who Laughs at Fate*, *Abaddon the Despoiler*, *Anticausal Vestige*, *Arcane Proxy*, *Astelli Reclaimer*, *Beseech the Queen*, *Bortuk Bonerattle*, *Broodcaller Scourge*, *Buster Sword*, *Expel the Interlopers*, *Bouncer's Beatdown*).
  - `Amount::TotalCountersAmong { filter, controller, kind, exclude_source }`
    adds the counters on each matching unphased permanent once. `kind: None`
    counts every kind of counter on those permanents. `controller` can name a
    targeted player during resolution. An excluded source must be the same
    incarnation. `PtCount::TotalCountersAmong { filter, kind }` supports static
    power and toughness with filters that read earlier layers, including a
    characteristic-defining ability in any zone (CR 122.1, 400.7, 604.3, 613.4a,
    702.26b).

- **Target-Dependent and Generalized Dynamic Cost Adjustments (`CR 118.7a–d`, `CR 601.2f`, `CR 602.2b`, `CR 700.5`, `CR 700.8a–c`):**
  - `Modifier::ReduceCostIfTargets { who, spell_filter, target_filter, reduction, abilities }` (`Layer::Text`, `CR 601.2f`, `CR 602.2b`, `ReduceCost.ValidTarget`): reduces the total cost of a spell (`abilities: false`) or activated ability (`abilities: true`) matching `who` and `spell_filter` by `reduction` (`ManaCost`, supporting both generic and colored reductions per `CR 118.7a–d`, e.g. `{1}{U}` for *Brush Off*) once per modifier whenever at least one chosen object target matches `target_filter`. Works on both self-statics (`ZoneRef::Stack`, `Filter::This`) and board statics (*Ajani's Response*, *Animist's Might*, *Banish from Edoras*, *Bitter Downfall*, *Bladegraft Aspirant*, *Bouncer's Beatdown*, *Brush Off*, *Bury in Books*, *This Town Ain't Big Enough*). Pre-target `can_cast` / `can_activate` affordability checks apply the reduction optimistically only when at least one legal target matching `target_filter` exists on the board/stack, and finalized targeting in `CastWizard` and `start_activation` applies exact colored+generic target reductions (opening a payment window or reversing per `CR 734.1` if a non-matching target makes the final cost unaffordable).
  - `Modifier::AdjustSpellCostByAmount { who, filter, increase, amount }` (`Layer::Text`, `CR 601.2f`, `S: Mode$ ReduceCost` / `S: Mode$ RaiseCost` with dynamic `Amount`): increases (`increase: true`) or reduces (`increase: false`) the generic mana cost of spells matching `who` and `filter` by `amount` with a cycle-safe depth guard, working on both self-statics in `ZoneRef::Stack` and board statics alongside `Amount::Devotion { who, colors }` (`CR 700.5`, excluding nonmodal DFC back faces per `CR 712.8e`, *Daybreak Chimera*), `Amount::PartySize(who)` (`CR 700.8a–c`, *Deadly Alliance*), `Amount::SpellsCastThisTurn(who)` (*Delightful Discovery*), `Amount::CardsDrawnThisTurn(who)` (*Deem Inferior*), and `Amount::TotalPowerAmong(filter)` (`CR 107.1b` signed sum floored at `0`, *Ghalta, Primal Hunger*).

- **Generalized Multi-Target Chains (`Effect::WithSecondTarget`, `third_targets`, `Effect::WithThirdTarget`, `TargetConstraint::DistinctFromPriorTargetGroups`, and `Effect::AttachSlot`) (`CR 115.1`, `CR 115.3`, `CR 115.7`, `CR 301.5c`, `CR 303.4d`, `CR 601.2c`, `CR 608.2b`, `CR 701.3`):**
  - `Effect::WithSecondTarget(&'static [Effect])` and `Effect::WithThirdTarget(&'static [Effect])` (`CR 608.2b`): execute nested `Effect` slices with the active resolution target group (`res.targets`, `res.target_players`, `res.chosen_player`) temporarily swapped to the second or third target group and restored afterward via suspension-safe `TargetRestoreFrame` entries — so every existing `Effect` (including interactive `MayDo`, `PlayerMayPayOr`, `ChooseCardEx`, `SeparateIntoTwoPiles`, and `IfCondition` branches) works on independent target groups without per-verb slot duplication (*Aether Helix*, *Aether Tradewinds*, *Badlands Revival*, *Angrath's Fury*, *Cone of Flame*), while `TargetSlot::First` still addresses the outer first target group and illegal object targets never fall back to the source.
  - `third_targets: Option<TargetReq>` and `TargetSlot::Third` (`CR 601.2c`, `CR 602.2b`, `CR 603.3d`, `CR 608.2b`): supported across `AbilityDef::{Spell, Activated, Triggered, ActivatedConditional, Loyalty}` and `spell!`, `activated!`, `triggered!`, `loyalty!`, `chapter!`, and `chapters!` (default `None`), reusing `Pending::ChooseTargets` across spell casting, ability/loyalty activation, triggered abilities, `CR 115.7` retargeting, and `CR 608.2b` legality re-checks.
  - `TargetConstraint::DistinctFromPriorTargetGroups` (`TargetReq::with_constraint(TargetConstraint::DistinctFromPriorTargetGroups)`, `CR 115.1`, `CR 115.7`): requires targets chosen in a target group to be distinct from all targets (objects and players) already chosen in earlier target groups of the same spell or ability (*Arm the Cathars*, *Cone of Flame*), enforcing both backward exclusion and joint forward completability during cast/activation/trigger announcement as well as `CR 115.7` retargeting.
  - `TargetReq::with_total_at_most(TargetMeasure::{ManaValue, Power}, &Amount)` (`TargetConstraint::TotalAtMost`, `CR 601.2c`, `CR 608.2b`): "any number of target creature cards with total power 10 or less". Only on "up to" and "any number of", with a limit known at announcement (`Fixed`, `X`, `EventAmount`); anything else is a compile error. The engine asks for one more target per question and offers only what still fits, so no answer can pass the limit and none ends the group. As the spell or ability resolves, a group that has come to more than the limit is illegal as a whole. New targets (`CR 115.7`) keep the limit too.
  - `Effect::AttachSlot { object: TargetSlot, to: TargetSlot, optional: bool }` (`CR 301.5c`, `CR 303.4d`, `CR 701.3`, `CR 702.16c`): attaches battlefield Equipment, Aura, or Fortification permanent(s) in `object` (`This`, `First`, `Second`, `Third`) to the single battlefield permanent (or player, for `EnchantPlayer` Auras) in `to`, prompting `YesNoPrompt::MayDo` when `optional: true` and at least one legal attachment can occur (*Aura Finesse*, *Barret, Avalanche Leader*, *Cloud, Ex-SOLDIER*, *Amy Rose*).

- **Temporary Continuous Modifiers (`AddTempModifier` / `AddGlobalTempModifier`), Damage Halving & Prevention-with-Rider, and Generalized `GainControl` (`CR 509.1c`, `CR 602.5`, `CR 611.2b`, `CR 615`, `CR 616.1`, `CR 701.5`):**
  - `Effect::AddTempModifier { target, modifier, duration }` and `Effect::AddGlobalTempModifier { filter, modifier, duration }`: register temporary continuous modifiers deriving their `Layer` from `modifier.layer()`, supporting `Duration::UntilEndOfTurn`, `Duration::UntilYourNextTurn`, and `Duration::WhileSourceOnBattlefield` (honoring `CR 611.2b` pre-resolution departure and `CR 400.7` immediate cleanup when the source leaves the battlefield).
  - Player-scoped and combat modifiers: `Modifier::PlayerCantCast { who, filter }` (*Silence*, *Orim's Chant*, *Abeyance*), `Modifier::PlayerCantActivateNonMana { who }` (forbids non-mana activated abilities — including loyalty and in-hand cycling — while permitting mana abilities and special actions, *Abeyance*), `Modifier::SpellsCantBeCountered { who, filter }` (protects matching `ObjectKind::Spell` objects on the stack from `CounterTargetSpell`, `CounterTargetSpellToExile`, and `CounterTargetSpellOrAbility` without protecting `ObjectKind::AbilityOnStack`, *Veil of Summer*, *Determined*, *Prowling Serpopard*), and `Modifier::MustBlock` (requires affected creatures to block at least one attacker this combat if able per `CR 509.1c`, *Academic Dispute*).
  - Damage halving and prevention-with-rider replacements: `DamageAmountReplacement::{HalfDown, HalfUp}` (usable on `Modifier::ReplacePlayerDamage` and `Modifier::ReplaceDamage { sources, recipients, combat, replacement }`, applying per-source halving across players and permanents even for unpreventable damage, *Ghosts of the Innocent*); `Effect::PreventNextDamageWithThen { sources, recipients, combat_only, then }` (one-shot shield for the next matching damage event this turn, *Awe Strike*), `Modifier::ReplaceOrPreventDamageWithThen { sources, recipients, combat, is_replacement, then }` (continuous prevention when `is_replacement: false`, *Gloom Surgeon*, or continuous replacement ignoring unpreventable damage when `is_replacement: true`, *Force Bubble*), and `ThisWay::DamagePrevented` binding the amount prevented or replaced. Wrap the single immediate instruction in `DamageRider::new(&[effect])`. Any resulting counter replacement, token entry or graveyard ordering uses the ordinary player choice queues.
  - Generalized `GainControl`: `Effect::GainControlEx { target, to, duration, untap, haste_until_eot }` and `Effect::GainControlAllEx { filter, to, duration, untap, haste_until_eot }` (plus `Duration::Permanent` alias for `Duration::Indefinitely` and `PlayerRel::EventSourceController` alias for `PlayerRel::ControllerOfEvent`), supporting `WhileSourceOnBattlefield`, `UntilEndOfTurn`, `Permanent`, relative player selectors (`EventSourceController`, `EventPlayer`, `DamagedPlayer`, multiplayer recipient choice), optional untap, and optional haste until end of turn (*Charisma*, *Contested War Zone*, *Fractured Loyalty*, *Blim, Comedic Genius*, *Flayer of Loyalties*, *Broadcast Takeover*, *Ashiok, Sculptor of Fears*, *Call for Aid*).

- **Sacrifice Memory & LKI Totals, Restricted Inline Modal Choices, Power-Up Activations, and Created-Token `SubjectContext::found` Binding (`CR 101.4`, `CR 107.1b`, `CR 118.7a–g`, `CR 400.7`, `CR 603.10a`, `CR 608.2h`, `CR 700.2i`):**
  - `Effect::SacrificeAnyNumber { who, filter }`: asks each seat named by `who` in APNAP order via `Pending::ChooseCards` (`min: 0`, `max: all`) to choose any number of permanents they control matching `filter`, then sacrifices all chosen permanents simultaneously (`CR 101.4`, `CR 603.10a`). Every resolution sacrifice effect (`SacrificeAnyNumber`, `SacrificeFilter`, `SacrificeAll`, `SacrificeSelf`, `SacrificeGrantor`, `SacrificeObject`, `SacrificeOneThen`, `SacrificeAndIf`, `SacrificeChosenByOpponent`, `PlayerMaySacrificeN*`, `PlayerMayPayCost*` with sacrifice costs, `Exploit`, etc.) captures pre-departure LKI (`CR 608.2h`) before moving victims, binds their post-move identities into `SubjectContext::found`, and accumulates resolution LKI totals queried by `ThisWay::SacrificedCount`, `Amount::SacrificedTotalPower` (signed power sum floored at 0 per `CR 107.1b`), `Amount::SacrificedTotalToughness` (signed toughness sum floored at 0 per `CR 107.1b`), `Amount::SacrificedTotalManaValue`, and `Amount::SacrificedDistinctColors` (*Angelic Aberration*, *Bound*, *Birthing Ritual*, *Disciple of Bolas*, *Ruthless Technomancer*). `ThisWay::SacrificedCount` counts sacrificed permanents even when a replacement effect such as Rest in Peace sends them to exile instead of a graveyard.
  - Printed modal triggers use `modal_triggered!(..., restriction = ...)`. The controller chooses a mode when the ability goes on the stack (CR 603.3c, 700.2i). Gala Greeters reserves it for the turn and Henrika Domnathi for that permanent incarnation, so another trigger already waiting on the stack observes the reservation. `Effect::ChooseOneRestricted` handles inline choices during resolution. Both forms retain original mode indices.
  - `ActivationLimit::OncePerPermanent` (`once_per_permanent = true` on `activated!` / `modal_activated!`) and `CostReduction::OwnManaCostIfEnteredThisTurn` (`reduce_by_own_mana_cost_if_entered_this_turn = true`): per-incarnation activation bitmask cleared on any zone change (`CR 400.7`), combined with printed/copiable mana-cost reduction (`CR 118.7a–g`, colored + generic + excess colored spillover) on the turn the permanent entered the battlefield (unlocking Power-up abilities).
  - Created-token memory (`Token.RememberTokens`): every token-creating and token-copying effect (`CreateToken*`, `CreateTokenCopy*`, `Populate`, `Fabricate`, `Endure`, `Amass`, `Incubate`, `ExileTargetsCreateTokens`, etc.) binds the created tokens' battlefield `DamageSourceRef`s into `SubjectContext::found` without altering `ThisWay` counters or clobbering `res.event_object`, allowing follow-up `RepeatEachObject { only_found: true }` (including `Goad`, `AddCounter`, etc.), `UntapFound`, `ChooseCardEx { zone: ChooseZone::Found }`, and existing `AddCounterCreatedTokens` / `AtNextEndStepForCreatedTokens` to act directly on the created tokens.

- **Dynamic Number Choice / Variable Resource Payment (`Effect::ChooseNumberEx`, `Amount::ResolutionChosenNumber`) and Battlefield Attachment Relocation (`Effect::MoveAttachment`) (`CR 107.1`, `CR 107.14`, `CR 118.3`, `CR 119.4`, `CR 119.8`, `CR 301.5c`, `CR 301.6`, `CR 303.4d`, `CR 608.2d`, `CR 701.3a–b`):**
  - `Effect::ChooseNumberEx { chooser, min, max, prompt, pay_cost, then }` (`NumberChoiceKind::{Choice, EnergyPayment, ManaPayment}`, `VariablePayKind::{Energy, GenericMana, Life}`, `Amount::ResolutionChosenNumber`, `Pending::ChooseNumber`): evaluates dynamic `min` and `max` on resolution relative to `chooser`, clamps `max` to affordable `{E}` / spendable floating generic mana / payable life (`CR 118.3`, `CR 119.4`, `CR 119.8`) when `pay_cost.is_some()` (skipping the prompt, payment, and `then` when `min > clamped_max`), pays the chosen cost when `pay_cost.is_some()` (with zero spurious events on `0`), binds `Amount::ResolutionChosenNumber` for both `then` and any trailing `Effect`s in the same resolution (hashed in `GameState` and `SubjectContext`), and executes `then` (*Galvanic Discharge*, *Aether Spike*, *Aether Refinery*, *Die Young*, *By Invitation Only*, *Expel the Interlopers*, *Choice of Damnations*).
  - A resolving spell or nonmana ability with a positive generic payment maximum opens a mana-only window before measuring the pool (CR 605.3a). Passing asks the payer how much to spend within the original range and the spendable pool. A resolving mana ability uses the current pool so it can continue in an existing payment window.
  - `Effect::MoveAttachment { attachment, recipient_filter, must_change_recipient, optional, then_if_moved }` (`CR 301.5c`, `CR 301.6`, `CR 303.4d`, `CR 701.3a–b`, `Pending::ChooseCards` with `ChoicePrompt::NewHost` / `ChoicePrompt::Generic`): offers the resolving controller legal battlefield permanents matching `recipient_filter` (excluding the current host when `must_change_recipient: true`, enforcing Aura `Enchant` legality and `CantBecomeEnchanted` guards per `CR 303.4d`, Equipment/Reconfigure creature legality per `CR 301.5c` / `CR 702.151b`, Fortification land legality per `CR 301.6`, and protection per `CR 702.16c`, while allowing untargeted relocation onto permanents with hexproof/shroud per `CR 303.4j`), attaches `attachment` to the chosen permanent, and runs `then_if_moved` only when the attachment actually moved onto a different permanent (`CR 701.3b`) (*Aura Graft*, *Crown of the Ages*, *Breath of Fury*, *Armed and Armored*).

- **Multi-Dice Rolling (`Effect::RollDiceEx`, `EnterModifier::WithDiceRollCounters`, `Trigger::{DiceRolledOnce, DieRolledInRange, DieRolledHighestNatural}`), Treasure Mana Provenance (`Amount::TreasureManaSpent`), and Group Combat Restrictions/Requirements (`CR 107.4h`, `CR 508.1b`, `CR 508.1d`, `CR 509.1b`, `CR 509.1c`, `CR 706.1–706.6`):**
  - `Effect::RollDiceEx { count, sides, add_modifier, sub_modifier, mode }` (`DiceRollMode::{Sum, Highest, Difference}`, `CR 706.2`, `CR 706.6`) rolls `count` `sides`-sided dice (applying `Modifier::RollAdditionalDieIgnoreLowest` before mode aggregation), ignores lower kept results under `DiceRollMode::Highest` per `CR 706.6` (emitting `GameEvent::DiceRolled` only for non-ignored results plus a batch `GameEvent::DiceBatchRolled { player, total, max_result }`), applies dynamic `add_modifier` / `sub_modifier` (clamped at `0`) into `Amount::LastDieRoll`, and records per-batch natural counts in `SubjectContext` queried by `Amount::{LastDiceEvenCount, LastDiceOddCount, LastDiceMaxFaceCount, LastDiceDistinctCount}` (*Mr. House, President and CEO*, *Luck Bobblehead*, *Clown Car*, *Circuits Act*, *Berserker's Frenzy*, *Iron Mastiff*, *Diviner's Portent*, *Revivify*).
  - `EnterModifier::WithDiceRollCounters { kind, count, sides }` rolls `count` `sides`-sided dice as the permanent enters the battlefield (emitting zero events when `count == 0`, applying `RollAdditionalDieIgnoreLowest` and counter replacements when `count > 0`) and enters with that sum of `kind` counters (*Neverwinter Hydra*, *Dungeon Master*); `Trigger::DiceRolledOnce { who, capture_max }` triggers once per non-empty dice batch binding `Amount::EventAmount` to the batch sum (`capture_max: false`, *Vexing Puzzlebox*) or maximum natural result (`capture_max: true`, *Farideh, Devil's Chosen*); `Trigger::DieRolledInRange { who, min, max, sides, natural_only }` and `Trigger::DieRolledHighestNatural { who }` match range/die-size/natural results (*Netherese Puzzle-Ward*, *Atomwheel Acrobats*, *Critical Hit*).
  - `Amount::TreasureManaSpent` (alongside `Condition::TreasureManaWasSpent` and `Rider::TreasureManaSpent(u32)`) counts mana produced by Treasure sources spent on the resolving spell, activation, or cast permanent's triggered ability, strictly isolating permanent cast payment from later activated abilities on that permanent (*Mr. House, President and CEO*).
  - `Modifier::{MustBeBlockedByAtLeastIfAble(u8), CantAttackUnlessCoAttackers { min_others, filter }, CantBlockUnlessCoBlockers { min_others, filter }, CantAttackUnlessGreaterPowerAttacks, CantBlockUnlessGreaterPowerBlocks}` (`Layer::Ability`, `CR 508.1b`, `CR 508.1d`, `CR 509.1b`, `CR 509.1c`) enforce minimum-blocker requirements when satisfiable by untaxed eligible blockers (*Gorm the Great*, *Nacatl War-Pride*, *Gaea's Protector*) and fixed-point group co-attacker / co-blocker / strictly-greater-power restrictions across legal declarations, requirement maximization, and AI combat search (*Ember Beast*, *Mogg Flunkies*, *Okk*, *Orcish Conscripts*, *Scarred Puma*, *Sightless Brawler*).
## Wave 30 — Cases, Eerie, Surveil Triggers & Ingest

- `Filter::Solved`, `Condition::IsSolved`, `Effect::SolveSource`: Murders at Karlov Manor Case solved designation (`CR 720.3a`–`CR 720.3c`).
- `Effect::HarnessSource`, `Condition::IsHarnessed` (`CR 701.64`, `CR 702.186b`): "Harness [this]" marks the permanent for as long as it is this object; a copy of it is not harnessed. Its ∞ ability is a triggered ability with `Condition::TriggerOnly(&Condition::IsHarnessed)`: the permanent has it only while harnessed, and nothing asks again as it resolves (*The Mind Stone*).
- `Trigger::RoomFullyUnlocked { who }`: Duskmourn Eerie / Room full-unlock trigger (`CR 709.5i`, `CR 207.2c`).
- `Trigger::Surveilled { who, first_this_turn }`: fires after `who` completes surveilling one or more cards (`CR 701.25a–d`), binding `Amount::EventAmount` to the surveilled count.
- `KeywordSet::INGEST`: Battle for Zendikar ingest keyword (`CR 702.115`).

## First attacks, first combats and activated-ability targets (15.12.2026)

- `Condition::SourceAttackingForTheFirstTimeThisTurn` (`CR 508.1`, `CR 400.7`): "whenever ~ attacks for the first time each turn". True when this source, as the object it is now, has been declared as an attacker exactly once this turn (`PerTurn::attacked` holds one entry per declaration). It belongs to the trigger event, so a card writes it as `Condition::TriggerOnly(&Condition::SourceAttackingForTheFirstTimeThisTurn)` and the ability still resolves after its source has left (*Aurelia, the Warleader*, *Godo, Bandit Warlord*). The reader writes it for `T:Mode$ Attacks | ValidCard$ <Self> | FirstAttack$ True` and refuses `FirstAttack$` on any other attacker.
- `Condition::FirstCombatPhaseOfTurn` (`CR 506.1`, `CR 500.8`): "if it's the first combat phase of the turn", an intervening `if`. The first combat phase begun this turn, which is an additional one when an effect in the first main phase created it. `PerTurn::combat_phases` counts every beginning of combat; the count enters the state hash only in a game where a card reads the condition (`reads::card_reads_first_combat_phase`), so no older record changes. The reader writes it for a trigger's `FirstCombat$ True` (*Genji Glove*).
- `TargetSourceKind::AbilityMatching(&Filter)` (`CR 602.1`): for `Trigger::BecomesTargetEx`, only an ability on the stack matching the filter; "the target of an activated ability" is `AbilityMatching(&Filter::ActivatedAbilityFrom(&Filter::Any))`, which excludes triggered abilities (*Professor Hojo*). The reader writes it for `ValidSource$ Activated`, and reads `Mode$ BecomesTargetOnce` ("one or more … become the target") only with `ActivationLimit$ 1`, where one trigger per target and one per targeting cannot differ.
- The reader reads `Count$Valid <permanents>$CardManaCost` as `Amount::TotalManaValueInZone { zone: ZoneSel::Battlefield, … }` ("the total mana value of historic permanents you control", *Excalibur, Sword of Eden*).

## Countered spells' controllers, one player's casts and mana from creatures (17.12.2026)

- `TriggerRemember::TargetController` (`CR 603.7a`, `CR 608.2h`): a delayed trigger binds the controller of the resolving ability's first target, as it last existed when the resolution began, as its `PlayerRel::EventPlayer`, with no object: "Counter target spell. Its controller may draw up to two cards at the beginning of the next turn's upkeep" (*Arcane Denial*). Read off the targets' look-back, so a countered copy that has ceased to exist (`CR 707.10a`) still names its controller; nothing is registered for a player who has left (`CR 800.4a`). The reader writes it for a `NextTurn$ True` upkeep `DelayedTrigger` (`DelayedTriggerWhen::AtStep { step: Upkeep, whose: None, .. }`, the next upkeep to begin) with `RememberObjects$ RememberedController` after a `Counter | RememberTargets$ True` line with one spell target; `Defined$ DelayTriggerRemembered` in its body is that player.
- `Amount::OtherSpellsCastThisTurn { filter, caster }`: the spells of that turn that matched as they were cast, without this spell or the one this permanent was ("if you've cast another black spell this turn"). A card cast twice was two spells (`CR 400.7`).
- `Amount::HighestSpellsCastThisTurn(PlayerRel)`: the most spells one player of `who` cast this turn, countered or not, an opponent who has left included (`CR 800.4a`). "If an opponent cast three or more spells this turn" is `Condition::AmountAtLeast(Amount::HighestSpellsCastThisTurn(PlayerRel::EachOpponent), 3)`: one opponent must cast three, not the opponents together (*Mindbreak Trap*'s ruling of 2025-09-19). The reader (`scriptgen::player_count`) writes it for `PlayerCount{Opponents,Players}$Condition<GE n> SpellsCastThisTurn` compared `GE1` (its negation for `EQ0`), in an alternative cost's or a static's `CheckSVar$` (*Ertai's Scorn*'s cost reduction reads too).
- "Any number of target spells": a `TargetMax$` counting the stack (`Count$ValidStack <valid>`) is the whole target pool of a spell target, `TargetReq::up_to(TargetSpec::Spell(..), 255)` (*Mindbreak Trap*).
- `Filter::XInManaCost` (CR 107.3): the printed mana cost has {X}, whatever X was announced as and also when the spell was cast without paying it: "whenever you cast a spell with {X} in its mana cost" (Zaxara, the Exemplary).
- `Filter::LoyaltyAbility` (CR 606.2): a loyalty ability on the stack, beside `Filter::ActivatedAbilityFrom` for whose it is: "counter target loyalty ability of a planeswalker" (*Verdant Command*). The reader writes it when the printed text says so; the script names only the planeswalker.
- `Filter::ManaFromSpentAtLeast(SpentManaSource, u8)` with `SpentManaSource::{Creature, Treasure}` (`CR 106.3`, `CR 601.2h`): a spell at least that many mana of which, spent to cast it, a source of that kind produced (the source of mana is the source of the ability that made it, CR 106.3; the engine takes its kind as the mana is made, `ManaProvenance::from_creature`, `from_treasure`, so a source sacrificed to make it still counts). Which floating units of one colour pay is not the player's choice: restricted units go first, then the ordinary ones in the order they were made (`docs/dev/observed-faults.md` #86). Read off the spell's own payment, so it belongs in a cast trigger's filter, asked as the spell becomes cast; the intervening "if" asked again on resolution (CR 603.4) would read the same history, so it is not asked again: "whenever you cast a creature spell, if three or more mana from creatures was spent to cast it" is `Trigger::SpellCast(&Filter::And(&[Filter::YOUR_CREATURE, Filter::ManaFromSpentAtLeast(SpentManaSource::Creature, 3)]))` (*Inga and Esika*). A creature tapped for convoke spends no mana (`CR 702.51a`). The reader writes it for a cast trigger's `ValidSA$ Spell.ManaFrom{Creature,Treasure}[_n]` (one when unwritten); `Spell.ManaFromCard.StrictlySelf` keeps `Trigger::SpellCastUsingSourceMana`. The creature fact enters the provenance digest only from rules revision 3 (`COMPAT(rules_revision 3)`).

## First draws revealed, one player's any-color mana and cards found face down (19.12.2026)

- `Modifier::RevealsFirstDrawOnOwnTurns` with `Trigger::DrawRevealed(&Filter)` (`CR 701.20a`): "Reveal the first card you draw on each of your turns. Whenever you reveal a [filter] card this way, …". The reveal is the static's, made as the card is drawn (no stack, nobody asked): `GameEvent::Revealed` shows it to every player and `GameEvent::DrawRevealed` names the source, so each source sees its own reveal alone. `EventObject` is the card. A turn whose first card was drawn before the source arrived reveals none (*Keranos, God of Storms*). `Modifier::RevealsFirstDrawEachTurn` is "the first card you draw each turn", on every player's turn (*Rowen*, *Primitive Etchings*). The reader (`scriptgen::first_draw_reveal`) writes both for `T: Mode$ Drawn | Static$ True | ForReveal$ True`, the reveal as the static and each `ImmediateTrigger` as a triggered ability of its own; "you **may** reveal" (`OptionalDecider$`) is a question inside a draw and is refused.
- `Modifier::SpendManaAsAnyColor` (`CR 609.4b`): "You may spend mana as though it were mana of any color" for the static's controller. `Modifier::ManaIsAnyColor` is the same for every player (*Mycosynth Lattice*). Neither pays a colorless requirement with colored mana (*Chromatic Orrery*). The reader writes it for `S: Mode$ ManaConvert | ValidPlayer$ You | ManaConversion$ AnyType->AnyColor`; with a `ValidCard$` or `ValidSA$` the sentence says what the mana may be spent on ("to cast planeswalker spells", "to activate abilities of creatures you control"), which only `Modifier::CreatureAbilityManaAnyColor` says so far, and is refused.
- `SearchDest::ExileFaceDown`, written `Find::EXILE_FACE_DOWN` (`CR 406.3`): the found card lies face down in exile, known to the searching player alone, and is linked to the source, so `PlaySource::LinkedExile` and `Effect::ReturnLinkedExile` find it. The reader (`scriptgen::face_down_search`) reads the whole chain of such a search: "you may cast the exiled card …" plays the linked card, "put it into your hand if it wasn't cast this way" is `ReturnLinkedExile`, and "for as long as that card remains exiled, you may play it" is `Effect::GrantLinkedExilePermission` (*Hoarding Broodlord*). `GameEvent::FoundFaceDown` precedes the move, so the game log names the card to its finder alone even when one resolution takes it on to a hand.
- `PlayCostMode::WithoutPayingIfManaValueAtMost(n)`: "you may cast it without paying its mana cost if that spell's mana value is n or less", asked of the face being cast with X = 0 (`CR 107.3b`, `CR 202.3d`). A card with no such face is not offered (*Beseech the Mirror*).
- **"From among them"**: `PlaySource::Remembered` offers the cards an earlier instruction of the same `Effect::CaptureAffected` moved, revealed or let its controller look at, wherever they are by then. A look with `PeekAndReveal { reveal_all: false, max_pick: 0, rest: StayInOrder }` remembers what was looked at as it is answered. What is left over goes with `ChooseCardEx { zone: Remembered, filter: InZone(..), max: 0, not_chosen_movement: .. }`. `PlayCostMode::WithoutPayingIfManaValueWithin(&amount)` is the limit that is counted ("with mana value less than or equal to the number of artifacts you control", *Cosmic Cube*); it is counted once, as the offer is made.

Sentences the reader learned with those cards (19.12.2026), each general and none of them new vocabulary:

- "Must be blocked this turn if able" (`CR 509.1c`) given until end of turn: `KW$ HIDDEN CARDNAME must be blocked if able.` on a `Pump` or `PumpAll` and `HiddenKeywords$` on an `Animate` are `Modifier::MustBeBlockedByAtLeastIfAble(1)`, on the source, the target, a group or the animated land.
- "Return it to your hand unless target opponent pays …" (*Athreos, God of Passage*; *Pia's Revolution*): the targeted player is the one who pays (`PlayerRel::Chosen`), and the card that moves is the event's.
- "[It] dies or is put into exile, return that card …" from `Origin$ Graveyard,Exile`: the card is taken from whichever of the two zones it went to. Only a return to the battlefield has an effect; "to its owner's hand" (*Ashnod's Intervention*) and "into its owner's library third from the top" (the God-Eternals) are refused by name.
- "If it's a [filter] card, put it into your hand. Otherwise, you may put it into your graveyard" (`Dig` with `DestZone2Optional$ True`): `scriptgen::reveal_top_rest_optional`, the form *Nylea, Keen-Eyed* was written in by hand.

### Related choices and delayed effects (revision 6)

- `Trigger::SearchesOwnLibrary` requires the searcher to be the owner.
  `SearchesLibrary` accepts either library. A face-down search of an
  opponent's library can grant the searcher permission to play the card
  for as long as it remains exiled. Looking and playing are separate rights.
- `Modifier::OpponentsCantActivate` filters the source, then tests the
  actor against the effect's controller. Apply it to both ordinary and mana
  abilities, including abilities open to any player.
- `Filter::ByGift` combines two object filters for preliminary legality.
  Use only the selected branch for targeting and for checking the target on
  resolution. A required promise still needs an explicit recipient.
- Copy-on-entry can combine a mana-value bound using `ManaSpentToCast`
  with copiable subtype and keyword additions. The amount is the total paid,
  including colored mana. For an optional life payment followed by a draw,
  reuse an amount only when paying life cannot change it.
- `ExtraTurnWithEndStep` takes an effect slice. Its delayed instruction
  belongs to that specific queued turn, even when newer turns intervene.
- After `ExileGraveyard`, use `GrantExiledThisWayPermission` for the
  casting window and `AtNextEndStepIfStillExiled` for the conditional
  delayed action. `RelatedCardStillExiled` checks the same incarnations at
  triggering and resolution. `ReturnDelayedExileToGraveyard` returns the
  survivors to their owners. A subsequent `ExileSource` is outside the group.
- States of a permanent as filters: `Filter::Goaded` (CR 701.15),
  `Filter::Renowned` (CR 702.112b), `Filter::Transformed` (a double-faced
  permanent with its back face up, CR 701.27g) and, for a card in exile,
  `Filter::Suspended` (CR 702.62b). `Filter::ManaValueParity { odd }` counts
  zero as even. A ban on casting by parity is not expressible with it: X is chosen after the ban is asked (CR 601.3a).
- `Filter::Blocking` also knows a creature that left while it was blocking,
  as `Filter::Attacking` does (from rules revision 6 on).
- `Modifier::PlayerShroud { who }` is a player with shroud (CR 702.18):
  nobody can target them, their controller included.
- `Modifier::MaxHandSize { who, change }` with
  `HandSizeChange::{Unlimited, Set, Plus, Minus}` applies in timestamp order
  (CR 613.11), never below zero. `Set` takes a `PtCount`, counted when it is
  asked.
- `PtCount::Of(&Amount)` and `PtCount::Sum(&, &)` make any amount that needs
  no resolution a power, a toughness or a hand size.
- `Amount::YourSpeed` is zero without speed (CR 702.179f);
  `LifeTotalOperand::HighestOpponent` is the most life among opponents still
  in the game.
- "Each opponent sacrifices … Each opponent who can't discards a card" is two
  instructions on every opponent, the second with
  `ConstantMinus { constant: 1, subtract: ThisWayBy { SacrificedCount,
  Recipient } }`. A `RepeatEach` would let one opponent see the other's
  creature leave first (CR 101.4).
- Teamwork N is the cost part `Teamwork(n)` as
  `optional_cost = Some(cost!(Teamwork(n)))`: any number of
  untapped creatures you control with total power N or more, summoning-sick
  ones too (no {T} symbol, CR 302.6), and without the crew bonus of
  `CrewSaddlePowerBonus`. "If this spell was cast using teamwork" is
  `Condition::OptionalCostPaid`; "choose one; both instead if …" is
  `entwine = Some(cost!(Teamwork(n)))`. The question is `ChoicePrompt::CostTap`
  with the power in `Pending::ChooseCards.total`; every reader takes N from
  there.
- `Filter::CastUsingTeamwork` is asked of a spell ("whenever you cast a spell
  using teamwork"); a copy of one was not cast and does not match, though its
  condition is true (CR 707.10). `Trigger::TappedForTeamwork(&Filter)` is
  "becomes tapped to pay a teamwork cost", once for each creature, beside its
  ordinary "becomes tapped".
- `Amount::SubtypesAmong { kind, filter }` counts the different creature types
  or planeswalker types among permanents. A changeling has every creature
  type; a land type on a creature is not one.
- `Filter::AttackingAlone` is CR 506.5: no other creature attacks now, however
  many were declared. `Filter::HasAttached(&Filter)` is a permanent with a
  matching one attached to it, the other way round from `AttachedTo`.
  `Filter::ColorInManaCost(Color)` asks for a mana symbol and not for a color
  of the object; a hybrid symbol is both of its colors.
- `Filter::HasDealtCombatDamage` and `Amount::ExtraTurnsBegun` ask the whole
  game. `GameState::game_facts` writes them down only while a card in the game
  asks, so other games keep their replay hashes. No view carries the first
  one: client and AI treat it as unknown.
- `Amount::EventColors` and `Amount::EventManaSymbols(Color)` read the event's
  object as the trigger saw it (CR 608.2h). `Amount::EventAmount` of a
  `Trigger::CountersPlaced` is the number of counters put, from rules
  revision 6 on; below it there was none.
- `Trigger::AttackWithExactly(n)` counts the creatures of the whole
  declaration, whomever each attacks, and has them as its found objects
  (`RepeatEachObject { only_found: true, .. }`).
- "Whenever a [thing] enters, if you control at least five other [things]" is
  `Condition::ControlCountExceptEvent(&Filter, 5)`.

## Things done at once (22.12.2026)

- Exploring (`CR 701.44`) is a `KeywordAction` in three readings: `Explore` is
  "whenever a creature you control explores", `ExploreLand` and
  `ExploreNonland` "explores a land card" and "explores a nonland card". Each is
  noted as the process is complete, also where no card was revealed and for a
  creature that has left, as it was last on the battlefield (`CR 701.44b`,
  `701.44c`).
- `Trigger::EachCounterPut { filter, kind, by }`: "whenever a +1/+1 counter is
  put on", once for each counter; `kind: None` takes every kind.
  `Trigger::CountersPut` is "one or more counters", once for the permanent.
- `Trigger::SpellCopied(&spell)`: "whenever you copy a spell", never a spell
  that is cast. `SpellCastOrCopied` takes both (magecraft).
- `Trigger::EntersFrom { from, filter }`: a permanent the filter names enters
  from that zone. `EnteredThisFrom` is the same for the source itself.
- `Trigger::ShufflesLibrary(who)`: a player shuffles their library, once for
  each time (`CR 701.24`). `EventPlayer` is that player.
- More one-word actions of `Trigger::Performs`: `Proliferate` (`CR 701.34a`, also
  where nothing is chosen), `CompleteDungeon` (`CR 309.7`), `BecomeMonarch`
  (`CR 726.3`, not by who is the monarch already), `BecomeRenowned`
  (`CR 702.112b`), `Mill` (`CR 701.17a`), once for each card, which is the event's
  object where it went, `CounterSpell` (`CR 701.6a`), by a spell or ability of
  `who`, and `Tap` (`CR 701.26a`), by an effect of `who`. Costs and attacks tap
  too and are not told, so the reader takes `Tap` only for other players'
  permanents.
- `Trigger::RingBearerChosen(&filter)`: "whenever you choose a creature as your
  Ring-bearer" (`CR 701.54a`), and "if you chose a creature other than this".
  `RingTemptsYou` is heard without a creature as well.
- `Trigger::GetsPlayerCounters { who, kind }`: "whenever you get one or more {E}",
  once for all that come at one time. `Amount::EventAmount` is their number.
- `Trigger::DamageAtOnce { source: &Filter::Any, to: DealtTo::Permanent(&Filter::This),
  once: OncePer::Source, .. }`: "whenever a source deals damage to this creature",
  with "that source's controller" as `PlayerRel::ControllerOfEvent`.
- "Two or more creatures you control attack a player" is `AttackersDeclaredAtTarget`
  with `Condition::AmountAtLeast(Amount::EventAmount, 2)`: the event counts the
  creatures that attack that player. `AttackersNumber` counts the declaration.
- "Whenever you create a token" is `EntersBattlefield` of a token you own: who
  creates it owns it (`CR 111.2`).
- `Trigger::Performs { action, who, filter }`: a player, or a permanent of theirs, does what a `KeywordAction` names. `FaceDilemma` (`CR 700.17`) is "whenever you face a dilemma": one or more modes are chosen for a spell as it is cast, for an activated ability as it is activated or for a triggered ability as it goes on the stack, once for each however many modes. A copy has its modes already, a choice made while something resolves (`Effect::ChooseOne`) chooses no mode, and overload, which the pool writes as a second mode with its own cost, is none either. `Connive` (`CR 701.50`) is "whenever a creature you control connives", also for one that has left, as it was last on the battlefield (`CR 701.50c`). `PlayerRel::EventPlayer` is the player, `TargetSpec::EventObject` the permanent.
- `Condition::FacedDilemmaThisTurn(rel)`: "if you faced a dilemma this turn". `PerTurn::dilemmas_faced` is kept, and hashed, only in a game where a card asks.
- `Trigger::CountersPut { by, filter }`: "whenever you put one or more counters on a Goblin you control", once for each permanent, whatever the kinds and the number (`Amount::EventAmount`). Counters a permanent enters with are put on it (`CR 122.6`). `Trigger::CountersPlaced` is the older form for one kind.
- `Trigger::DamageAtOnce { source, to, combat, once }`: damage dealt at one time, which is all combat damage of a step (`CR 510.2`) or all that one instruction deals (`CR 120.3`). `to` is `DealtTo::{Anything, Player(rel), Permanent(filter)}`, `combat` is `Some(true)`, `Some(false)` ("noncombat damage") or `None`, and `once` is how often it triggers: `OncePer::Recipient` ("one or more Heroes you control deal damage to a player"), `OncePer::Time` ("one or more opponents are dealt noncombat damage") or `OncePer::Source` ("a source you control deals noncombat damage to one or more opponents"). `Amount::EventAmount` is all of that damage, the found objects are its sources ("tap those creatures": `RepeatEachObject { only_found: true, .. }`), `EventPlayer` is the player and `EventObject` the permanent dealt it, or with `OncePer::Source` the source.
- `Trigger::AttackersNumber { attackers, min, max }`: "whenever two or more creatures attack you", once for a declaration (`CR 508.3d`), counting the attackers that match; `max: None` has no upper bound. `Amount::EventAmount` is their number and `EventPlayer` the attacking player.
- `Trigger::SpellCastAt { who, spell, player, permanent, only }`: a player casts a spell that targets such a player or such a permanent, once for the spell however many of its targets match; with `only` it has no other target. `EventObject` is the spell.
- `Trigger::SpellOrAbility { who, spell, ability }`: "whenever you cast a spell or activate an ability" of what the filters name. `ActivatedUse` says which activated abilities count, also only those with {X} in their cost or of one keyword (`kind`, "a power-up ability", "an exhaust ability"); `None` leaves that half out.
- `Condition::NoncombatDamageLastTurn(rel)`: "if an opponent was dealt noncombat damage last turn". `PerTurn` keeps the players only in a game where a card asks.
- `Effect::WithEventObject(&[..])`: the effects inside act on the event's object as if it were their target, which it is not: neither hexproof nor a missing target stops them, and an object that has changed zones is none.
- `Effect::PayAnyNumberOfTimes { cost, most, then }`: "you may pay {1}{W} any number of times", asked one payment after another with the ordinary question for a price, until it is declined, cannot be paid or was paid `most` times. Then, if it was paid at all, `then` is done once, with the number of payments as `Amount::ResolutionChosenNumber`: "when you pay this cost one or more times" is a `ReflexiveTrigger` with `ReflexiveWhen::Number(Amount::ResolutionChosenNumber)` in it.
- `Effect::ReflexiveAbility { when, once, remember }`: "when you do, choose one —". A reflexive ability with modes is written as an ability of its own, `modal_triggered!(Trigger::WhenYouDo, MODES, ..)`, directly after the one whose instruction makes it trigger; nothing else does, and a lint holds the two together. `when`, `once` and `remember` are those of `Effect::ReflexiveTrigger`, and what is kept is read as an event's (`Amount::EventAmount` in `TriggerModes::up_to` is "choose up to that many", `Amount::EventManaValue` the mana value of the card moved). The modes are chosen as it goes on the stack (`CR 603.12`, `603.3c`).
- `CounterDonor::JustPut { one_of_each }` in `Effect::PutAllCountersFrom`: the counters whose placing triggered this ability, by kind and number ("the same number and kind of counters"), or one of each of those kinds. They are kept as they were put, so what comes later on that permanent does not count.
- `Effect::EventXBecomes { value }`: the value of X of the triggering spell or ability becomes another (`CR 107.3`). What was paid stays, targets and divisions already chosen stay; everything that reads X afterwards, also as the permanent enters, reads the new value.
- `Effect::PlayerCounters { who, kind, amount }` gives players counters of any kind a card names (`counters::CONTRACT`) as well as poison, energy, rad and experience counters. `Player::named_counters` keeps them, `SeatView::named_counters` shows them, proliferate and `Amount::PlayerCounters` see them.
- `Trigger::DealsCombatDamageToPlayerWithout { source, counter }`: "to a player who doesn't have a contract counter", asked as the damage is dealt and not again.
- `Effect::WhenPlayerLoses { who, while_counter, remember, effects }`: "for as long as they have a contract counter, when they lose the game, …", one delayed trigger for each of `who`. It ends with the last counter of that kind. It looks back (`CR 603.10f`) at the permanents they controlled that match `remember`, noted before any of them leaves with the player (`CR 800.4a`), and `Effect::CreateCopyOfEachRemembered` creates a token copy of each, all at once.
- "Take an extra turn after this one. During that turn …" is `Effect::ExtraTurnWith { during, end_step }`: the modifiers hold for that turn and no other, also when another extra turn comes first.
- `Trigger::PutIntoGraveyard { origin: Some(ZoneRef::NotBattlefield), .. }` is "from anywhere other than the battlefield"; the reader writes it for `Origin$ Library,Hand,Exile,Command,Stack`.
- `modal_triggered!(TRIGGER, MODES, choose = &TriggerModes::exactly(Amount::Fixed(2)))`: a triggered ability that chooses several of its modes. The constructors are `exactly(n)` ("choose two"), `up_to(n)` ("choose up to one"; choosing none removes the ability from the stack, `CR 603.3c`) and `one_to(n)` ("choose one or more"); `optional: true` is "you may choose two". `max` is an `Amount` counted as the modes are chosen, so "choose one; if you have no cards in hand, one or more instead" is an `Amount::IfCondition`, and `Amount::X` the X of the spell that became the permanent (`CR 107.3m`). `different_players: true` is "each mode must target a different player". Only sets the ability can choose are offered: a mode without a legal target is in none, and where "choose two" finds one legal mode the ability is removed. Each mode asks for its own target, three in all at most; one dilemma is faced however many modes. The question is the one a modal spell asks (`Pending::ChooseCastMode` with `CastModeKind::Modes`; `Modes(0)` chooses none).
- Filters about size: `ToughnessAtMostAmount` and `ToughnessAtLeastAmount`
  compare with an amount, `BasePower(cmp, n)`, `BaseToughness(cmp, n)` and
  `PowerAgainstBase(cmp)` with the base value (CR 208.4b: before +X/+Y effects,
  counters and a switch). An object without the characteristic matches none of
  them, so "with toughness less than" is `Not(ToughnessAtLeastAmount)` beside a
  creature filter.
- `Filter::AbilityFrom(&source)` is an activated or triggered ability on the
  stack by its source, `Filter::TriggeredAbilityFrom(&source)` a triggered one
  only. The source is read as it last existed (CR 113.7a); under `Filter::Any`
  an ability without a source matches too.
- `Filter::YouPutCounterOnThisTurn(kind)` is "that you've put a counter on this
  turn": who put it counts, counters it entered with count, and the counter
  need not be there any more.
- `ReplacementRule::EntryTriggerSuppress(&entering)` is "[these] entering don't cause
  abilities to trigger" (*Torpor Orb*): what entered decides, not whose
  ability it is. A "one or more" trigger leaves those members out. Dying is not
  covered (*Hushbringer* needs the look back of CR 603.10a).
- `StaticRule::TapsWithPower { uses, value }` is what a creature is worth when it
  is tapped for its power: to crew, saddle or station, by its toughness, with N
  more, or times N. `StaysWithoutLoyalty`, `NegativePowerDealsDamage` and
  `TriggersAgain` are one rule of the game each.
- `Effect::ActivateOnlyIf { condition }` stands first in a loyalty ability that
  says "activate only if …" and does nothing as it resolves. Every other
  activated ability has a field for its condition.
- `Trigger::FirstAttackWithTotalPower(n)` counts every attack of the turn, also
  those before its permanent was there: an earlier one with that power uses the
  "first time" up.
- `Trigger::SpellCastWithHelp(&spell)` is "if another player spent mana to cast
  it" (assist); its event player is who helped. Assist itself may be granted
  with `Modifier::AddKeyword` to a spell on the stack.
- A target that an announced cost replaces is one filter with both
  restrictions: `Filter::ByGift { ordinary, promised }` or
  `Filter::ByOptionalCost { ordinary, paid }`, in `TargetSpec::Object`, `Spell`
  or `CardInGraveyard`. The optional cost must have no mana part. Kicker uses
  `FaceDef::kicked_targets` instead.
- `Amount::StartingDeckSize(who)` counts the commander and not the sideboard.
  `Effect::ExileAllButBottom { who, keep, face_down }` counts each library
  alone. `CopyMod::AddCountersOfCopied` is an entry action, no copiable value.
- An inset "Vengeance" spell on a creature card is a second face with
  `aftermath = true` and `castable_from_hand = false`.

## Effects, modes and choices (lane "effects", 22.12.2026)

- "Cast this spell only … if you've been attacked this step" is `Condition::YouWereAttackedThisCombat`: a creature was declared as an attacker attacking *you* in this combat (`CR 508.6`), so it stays true when that attacker has left combat, and an attack on a planeswalker or a battle you protect does not count.
- "Choose up to one —" on a trigger is the printed modes and one more, `mode!(&[])`, which a player picks to decline. No mode chosen, no ability on the stack (`CR 603.3c`, from rules revision 6 on; before it the ability went there and did nothing, *Ertai Resurrected*).
- `Announce$ X` on a modal spell is the X of its mana cost (`CR 601.2b`); nothing else may be announced there.
- "End the turn" is `Effect::EndTheTurn` and "end the combat phase" `Effect::EndCombatPhase` (`CR 725`). The rest of the same resolution still happens; then the stack is exiled, the spell itself included, and what had triggered is dropped. What triggers on the way goes on the stack in the cleanup step. Outside a combat phase the second does nothing, so a card needs no condition of its own for that.
- An instruction to another player ("its controller amasses Goblins X", *Azog, Moria's Ruin*) is `Effect::AsPlayer { who, effects }`: inside it "you" is that one player. Put no amount in it that asks about the ability's controller; the reader takes a number, X and the target's power and refuses the rest.
- "It connives" of the permanent a trigger is about, or of the enchanted creature, is `Effect::ConniveObject { target, amount }`; `Effect::Connive` stays the target's or the source's. "It becomes unprepared" is `Effect::BecomeUnprepared { target }`.
- "Choose odd or even. Destroy each … of the chosen quality" is `Effect::ChooseOne` between the two sentences, each with `Filter::ManaValueParity { odd }`. Its options say "odd" and "even" by themselves (`cards::lines::inline_mode_words`). A quality chosen as a permanent enters is not this.
- "Each player gains control of all [permanents] they own" is `Effect::PermanentsToOwners { filter }`, and `Effect::AllCreaturesToOwner` for all creatures.
- "If you've scried or surveilled this turn" is `Amount::TimesDoneThisTurn` of both, at least one; scry 0 and surveil 0 are neither.
- "Surveil 1. If you put a [filter] card into your graveyard this way, put that card into your hand" is `CaptureAffected` around the surveil with `GraveyardAllToHand { filter: &Filter::And(&[Filter::IsRemembered, …]) }` after it.
- "You may reselect which player or permanent that creature is attacking" is `Effect::ReselectAttacked { creatures, players_only }` (`CR 508.7`). Write no `MayDo` around it for the "may": what the creature attacks now is among the answers. What it was declared against stays what it attacked.
- "Until end of turn, you may activate loyalty abilities of [these] any time you could cast an instant" is `Effect::continuous` with `Modifier::MayActivateLoyaltyAsInstant`; a planeswalker that arrives later counts too.
- "Choose one. If you control a commander as you cast this spell, you may choose both instead" is `ModeCount::ONE` in the ability and the higher count in the face: `modes_instead = Some(ModesInstead { condition, choose: ModeCount { min: 1, max: 2 } })`. The condition is asked as the modes are chosen and never again. "Choose both instead" without a "may" is not this.
- "Airbend" is `Effect::Airbend { what: MoveSubject }`: the target, the event's permanent, or `AllInZone { zone: ZoneSel::Battlefield, filter }`. The permission to cast for {2} belongs to each card's owner and lasts while the card stays in exile.
- "Gain control of target spell" is `Effect::GainControlOfSpell { target }`; "you may choose new targets for it" stays its own effect behind it.
- "Exchange your life total with this creature's toughness" is `Effect::ExchangeLifeWithSource { player, toughness }`. If either half can't happen, neither does (`CR 701.12a`).
- "Loses all creature types" is `Modifier::LoseAllCreatureTypes`; "becomes the creature type of your choice" is written behind it, never before.
- "The greatest power among creatures that player controls" is `Filter::GreatestPowerOfItsController(&filter)`. It is asked for each permanent about its own controller, so one filter serves "each opponent sacrifices". `Filter::GreatestManaValueOfItsController(&filter)` is the same for "with the greatest mana value".
- "A card with cycling", "with flashback", "a spell that has convoke" is `Filter::WithAbility(NamedAbility::Cycling)`: the ability counts whether it is printed or given by something else, and typecycling is cycling (CR 702.29f). `NamedAbility::Any` is any ability at all, so "a creature with no abilities" is `Filter::Not(&Filter::WithAbility(NamedAbility::Any))`; "can't block" said by an effect is none (CR 113.12). The keywords of a `KeywordSet` stay `Filter::HasKeyword`. A creature measured against itself is `Filter::PowerAgainstToughness(AmountCmp::LessThan)` ("toughness greater than its power"); "total power and toughness 5 or less" is `Filter::PowerPlusToughnessAtMost(5)`.
- "If at least four mana was spent to cast it" is `Filter::ManaSpentToCast(AmountCmp::AtLeast, &Amount::Fixed(4))` on the spell a cast trigger sees, "if no mana was spent" the same with `Equal` and 0, and "less than its mana value" is `Filter::ManaSpentBelowItsManaValue`.
- Tiered is `ModeCount::ONE` with an `additional_cost` at every mode (`CR 702.183a`); it is added to what the spell costs however it is cast, and a mode of a choose-one spell never both adds a cost and replaces it.
- "You may pay {X}. When you do, … X …" is `ChooseNumberEx` with `ReflexiveWhen::Always` and `TriggerRemember::Counting(&Amount::ResolutionChosenNumber)` inside a `MayDo`: X may be nought, and that is not the same as not paying. Where X only says how many counters or how much damage, `ReflexiveWhen::Number(Amount::ResolutionChosenNumber)` needs no `MayDo`. What is paid beside the X, `{R}` of `{X}{R}`, is a `PlayerMayPayManaThen` around it.
- "Change the target of target spell to this creature" is `Effect::ChangeOneTarget { from, to, sole }` (`CR 115.7b`): one target changes and the others stay. `sole` is "if target spell has only one target". "Choose new targets for that spell", on what triggered, is `Effect::ChooseNewTargetsOfEvent`.
- What "any player may" pay is an `AnyPlayerCost`: life, a discard, tapping what a filter names, or any of these with `OfOpponents(&cost)` for "any opponent may".
- "Time travel" is `Effect::TimeTravel` (`CR 701.56a`), written as often as the card says it. The two questions are the permanents and suspended cards that get a time counter, then the ones that lose one.
- A second target that is there only if the kicker or the optional cost was paid is `TargetReq::times_kicked_plus(spec, 0)`, with the effect behind `IfKicked` or `Condition::OptionalCostPaid`. The cost is not offered where that target is missing (`CR 601.2c`).
- "If two cards that share a color were milled this way" is at least 2 of `ThisWay::Alike { of: &ThisWay::Milled(..), by: Likeness::Color }`; `Likeness::Name` is "with the same name". "If you do, repeat this process" after a card was put onto the battlefield is `ThisWay::PutOntoBattlefield(&filter)`. Both want `per_pass_this_way: true`.
- "Choose a card type" while something resolves is `Effect::ChooseCardType { types, choices }`: one list of instructions for each type, with the type written into its filters. The choice made as a permanent enters stays `EnterModifier::ChooseCardType`.
- "It becomes night" is `Effect::BecomeDayOrNight(DayOrNight::Night)` (`CR 732.1`); `TheOther` is "if it's night, it becomes day; otherwise, it becomes night".
- "Conjure a card named …" is `Effect::Conjure(&Conjure { cards, count, to, reveal })`: a new card from outside the game that its conjurer owns, no token. Several `cards` are one of them at random. `ConjureTo::AttachedToEach(&filter)` makes one for each permanent it may be attached to. What a card can conjure is admitted when the game is set up, so the card named must be in the pool.
- "Choose one that hasn't been chosen [this turn]" of a modal activated ability is `limit = ActivationLimit::EachModeOncePerPermanent` (`EachModeOncePerTurn`): a mode chosen before is not offered, and with none left neither is the ability. It is remembered for this object only (`CR 400.7`).
- "Earthbend X, where X is …" is `Effect::EarthbendAmount(amount)`, counted as it resolves; "earthbend 1, then earthbend 1" is the second one in `Effect::WithSecondTarget` with a second target of its own, which may be the same land.
- "Choose up to two" of a spell's modes is `ModeCount { min: 0, max: 2 }`: the empty set is an answer of its own. One sentence for the targets of all modes is `Effect::WithAllTargets` in each mode.
- "Three or more lands with the same name" is `Condition::ControlSameName(&filter, 3)`; nameless permanents share none (`CR 201.2a`).
- "If this spell was kicked, choose any number instead" is `modes_instead = Some(ModesInstead { condition: Condition::KickedWith(0), choose })`: a single mode is the spell as printed, a set of modes is the kicked spell, and nothing asks about the kicker again (`CR 601.2b`).
- What happens later to several targets at once ("those planeswalkers phase out at the beginning of the next end step") is one delayed trigger, `remember: TriggerRemember::TargetsTogether`, with the instructions inside `Effect::WithRememberedObjects(&[..])`, where the remembered objects stand in the place of targets. `EachTarget` makes one trigger for each of them. For the cards a reveal found ("sacrifice those lands at the beginning of your next end step") it is `TriggerRemember::FoundTogether` in the reveal's `then`, with `Effect::SacrificeDelayedObjects`.

### The spell that triggered, and the players a number was remembered for (23.12.2026)

- `Effect::exile(TargetSpec::EventObject)` exiles a permanent from the
  battlefield and a spell from the stack (CR 406.2): "whenever you cast your
  first instant, sorcery, or Villain spell each turn, exile it". A copy of a
  spell ceases to exist there, and a spell that already left the stack is not
  followed. `Amount::EventManaValue` keeps the value it had as it was cast.
- `Effect::RevealUntilThen` binds the event object to the card it found. Put it
  into an `Effect::ForEachPlayer { players: PlayerRel::You, .. }` where a later
  step still speaks of the first event: the loop gives the event back.
- `PlayerFilter::Remembered(rel)` is every player of `rel` this resolution has
  recorded: with `SecretNumberChoice::remember_highest`, "choose an opponent
  with the highest number" is an `Effect::ChoosePlayerEx` over it. Players who
  tie share one number, so `on_highest` keeps it once
  (`Effect::AccumulateChosenNumber` behind a comparison with 0).

### A face-down pile and a face-up pile (23.12.2026)

- `Effect::SeparateFaceDownAndFaceUp` is "look at the top four cards of your
  library and separate them into a face-down pile and a face-up pile"
  (`separator`, `pile_chooser`, `library`, `count`, and the two branches of
  `Effect::SeparateIntoTwoPiles`). "Target opponent looks at" is
  `PlayerRel::Chosen` on a spell or ability that targets
  `TargetSpec::AnyOpponent`; "an opponent" and "choose an opponent" are
  `PlayerRel::Opponent`, chosen as it resolves.
- The first pile is the face-down one: `ChoicePrompt::FirstPile` asks which
  cards lie there, and `Pending::ChoosePile` carries it as `piles[0]`. Its ids
  are `ObjectId::face_down_in_pile(place)`, which names no object, so the
  chooser, a seat and the house AI read a count and no card. The face-up pile
  is a `GameEvent::Revealed` for everybody.
- Only the separating player looks at the cards, and only while separating.

### A source that deals someone exactly n damage (23.12.2026)

- `Trigger::DealsDamageOfExactly { source, amount }` is "whenever a source you
  control deals damage, if at least one permanent or player was dealt exactly 2
  of that damage": once for each source and event, to however many. All combat
  damage of a step is one event (CR 510.2), and so is what one instruction
  deals. "Deals exactly 1 damage to you" is about one player and, alone, needs
  no trigger of its own: `Trigger::DealsDamageToPlayer` with a condition on
  `Amount::EventAmount`. Beside another event in one ability it is
  `Trigger::DealsExactDamageToPlayer`.
- "Sacrifice them at the beginning of the next end step" (encore,
  `CopyCleanup`, `sacrifice_at_next_end_step`) is one delayed trigger about all
  tokens of the instruction. The engine writes its `SacrificeDelayedObjects`;
  below rules revision 6 the tokens went without an ability.

### "You may create that many … instead" (23.12.2026)

- `ReplacementRule::MayCreateTokensInstead { controller_filter, instead,
  condition }` offers the player who would create tokens something else, one
  for each of them (CR 614.1a): `TokensInstead::Token(&CLUE)` ("that many Clue
  tokens"), `CopiesOfAttached` ("copies of equipped creature", "of enchanted
  permanent") or `CopiesOfChosen(filter)` ("choose a creature other than this
  one"). "The first time you would create one or more tokens each turn" is the
  condition `Amount::TokensCreatedThisTurn` = 0, and declining is a first time
  too.
- The tokens are not there while the player is asked. No instruction can stop
  halfway, so one that meets the offer is carried out, taken back whole and
  carried out again with the answer (`resolve/token_offer.rs`). Every
  instruction for which `Effect::creates_a_token` is true gets this, so a new
  effect that creates tokens is named there; what it asked before is answered
  again from what the player said. The questions are `YesNoPrompt::MayDo`
  naming the replacing ability, and `TargetPrompt::CopyOf` with nothing or one.
  What a no and a yes come to, and where the offer stands among the other
  replacements, is `DecisionContext::tokens_instead`
  (`docs/protocol/decisions.md` §"What a question is about"). An answer counts
  for the offer it was given to: who leaves instead of answering has answered
  nobody else's.
- Tokens another replacement creates (a creature that dies is exiled and a
  Zombie created, a draw step's draw is replaced by a Bear) are owed
  (`token_offer::create_or_owe`) and created, with the offer, before anything
  else happens. A mana ability asks nothing, so its own tokens come without the
  offer.
- With other replacements of the same tokens ("plus that many Squirrels",
  "twice that many") the offer is made before them and, after a no, once more
  behind them (CR 616.1e), if the two come to different tokens. The others keep
  the order of the list among themselves.
- What is created instead of a copy is no copy: the abilities a copy's
  exceptions grant go to the copies alone, from rules revision 6 on.

### Twice the life lost

`Modifier::DoesInstead(DeedInstead::LoseTwiceTheLife { who })` is "if [a player]
would lose life, they lose twice that much life instead" (CR 614.1a): from
damage, by paying it (CR 119.4) or by a new life total (CR 119.5) just as well.
Each such effect doubles once more. The damage itself stays as it was.

### Perpetually, and attached to a player

`Duration::Perpetual` is the lifetime of "perpetually": it stays with the card
in every zone, where `Duration::Indefinitely` ends with the object it named (CR
400.7). A copy of the card has the printed values. The word is digital-only and
no Comprehensive Rule covers it.

`Filter::AttachedToPlayer(who)` is "attached to you", "attached to that
player": Auras and Curses on a player, whoever controls them (CR 303.4b).
"For each Aura attached to you, attach it to an opponent of your choice" is
`Effect::ForEachMatching` over it, with `Effect::ChoosePlayerEx` and
`Effect::AttachObject { object: TargetSpec::EventObject, .. }` inside.

### Exactly one life, damage taken for others, and phased-out permanents (23.12.2026)

- `Trigger::DealsExactDamageToPlayer { source, player, amount }` is "whenever a
  source you control deals exactly 1 damage to you", once for each source.
  `Trigger::LosesExactLifeTo { who, by, amount }` is "whenever a spell or
  ability you control causes you to lose exactly 1 life": by an effect of it,
  or by life paid as its cost (CR 119.4). Life lost with damage is the damage's
  doing (CR 120.3a) and is not heard a second time. A card that says both in one
  sentence has one ability, `Trigger::AnyOf(&[…])`, so
  `Effect::IfResolvedTimesThisTurn` counts for both. The journal names whose
  spell or ability it was (`GameEvent::LifeLostTo`) only in a game with a card
  that listens. (A condition on `Amount::EventAmount` would be asked of every
  event of the list, which is why the number stands in the trigger.)
- `DamageRecipients::PlayersOrPermanents(who, filter)` is "you and creatures you
  control" where `PlayersOrTheirPermanents` is "and permanents". With
  `Modifier::RedirectDamageToAffected` on a target it is "all damage that would
  be dealt to you and creatures you control is dealt to the chosen creature
  instead".
- `PlayerFilter::EnchantableByEventObject(who)` leaves of `who` the players the
  event object, an Aura, can enchant (CR 303.4c): "attach it to an opponent of
  your choice" offers no other.
- `Amount::PlayersThisWay(what)` is how many players had a part in what was just
  done: "for each player who controlled a permanent destroyed this way".
- `TurnDeed::FaceDilemma` counts "for each dilemma you've faced this turn": one
  for each spell or ability a mode was chosen for, however many modes.
- `Modifier::CantPhaseIn` is "permanents can't phase in" (CR 702.26a). It
  reaches permanents that are phased out, and one that phases in together with
  others keeps none of them out.

### The opponent whose turn it is, and casts within a total (23.12.2026)

- `TargetSpec::ActiveOpponent` is "target opponent whose turn it is": the
  active player, if that is an opponent of the chooser. On the chooser's own
  turn an ability that needs it has no target and can't be activated.
- A player other than the controller casts mid-resolution with
  `Effect::Play { source: PlaySource::Zone { zone, owner: PlayerRel::Chosen },
  controller: PlayerRel::Chosen, .. }`. "If they do, you copy that spell" is
  `CopySpellOrAbility` with `TargetSpec::EventObject` in an
  `Effect::ForEachRemembered` behind it, inside the capture described under
  "if you cast a spell this way".
- `PlayCostMode::WithoutPayingWithinTotal(n)` is "you may cast any number of
  spells with total mana value n or less from among them without paying their
  mana costs", with `PlayCount::All`: each offer lists what still fits, by the
  mana value of the face being cast with X = 0, and each spell cast takes its
  mana value from what is left.
- A −X loyalty ability with `TargetReq::x_targets(spec)` or `up_to_x(spec)`
  ("[−X]: Untap X target artifacts") asks for X first and then for the targets;
  `x_targets` offers no greater X than there are targets for.
- `Amount::PlayersWho(rel, DefenderIs)` counts the players of a relation that
  are what the second part says. "For each graveyard with seven or more cards
  in it" is `PlayersWho(EachPlayer, PlayerWithGraveyardOf(7))`, every player
  having one graveyard; tokens on their way out are not cards and not counted.

### Words of the league decks' cards (23.12.2026)

- `Trigger::AtOnce { what: AtOnce, filter }` is "whenever one or more …" for
  what becomes of several objects at one time (CR 603.2c): one trigger for the
  event, `Amount::EventAmount` the number that match, the found objects those.
  `AtOnce::Attack(target)` is a declaration of attackers,
  `AtOnce::AttackUnblocked(target)` the declaration of blockers that blocks none
  of them, once for each player who attacks with them. There is no
  `EventObject`; `PlayerRel::EventPlayer` is the attacking player.
- `Trigger::ManaAbilityResolves(filter)` is "whenever a mana ability of [filter]
  resolves"; `EventAmount` is the mana it produced.
- `Effect::JoinBlock { creatures, attacker }` is "… that's blocking that
  creature" of tokens or cards put onto the battlefield just before (CR 509.4).
  They never "blocked", so no "whenever this creature blocks" hears it.
- `Effect::ExileFaceDown { cards: HiddenCards, seen_by: HiddenSight }` is "exile
  … face down" (CR 406.3). The cards have no characteristics there (CR 406.3a)
  and are found again as `ExiledWithSource`; inside `CaptureAffected` they are
  the remembered ones. Who may look is `seen_by`, and nobody else's view names
  them.
- `Effect::PutOnTopInAnyOrder { cards }` puts your cards on top of your library
  in an order you choose (one `Pending::Arrange`).
- `DefinedObjects::Remembered` is what the innermost `CaptureAffected`
  remembers, as far as it is still where that left it (CR 400.7).
- `Effect::PermitDeadCard(ExilePermission)` permits casting the card a creature
  became as it died, from that graveyard (CR 400.7). The types of the permission
  pick the face: "as an Adventure" of a creature with a sorcery Adventure is
  `with_spell_types(TypeSet::SORCERY)`.
- `StaticRule::AbilitiesCantBeCountered` is "abilities can't be countered", of
  everybody's. Spells have `Modifier::SpellsCantBeCountered`.
- `Filter::ExertedThisTurn` is "if this creature hasn't been exerted this turn"
  under `Not` (CR 701.43a). `Filter::ControllerIs(DefenderIs)` says a clause about
  a player of an object's controller, and
  `DefenderIs::DealtCombatDamageBySourceThisTurn` is such a clause: "whose
  controller was dealt combat damage by this creature this turn".
- `Filter::CmcAtMostItsControllers(amount)` is "mana value less than or equal to
  the number of … its controller has": "you" inside the amount is the player who
  controls the object asked about. `Filter::TargetsYou` is a spell or ability on
  the stack that targets you.
- `Amount::PlayersWhoLostLifeThisTurn(who)` counts players, not life: "for each
  opponent who lost life this turn".
- `Condition::ChosenColorIs(color)` reads the color chosen earlier in the
  resolution, or the one the source keeps. The game's colorless is no color.
- `Modifier::GainToxic(n)` is a granted toxic N; toxic values add up
  (CR 702.164c).
- `Effect::TopToBottomInAnyOrder { count }` puts the top cards on the bottom in
  an order their owner chooses. `Effect::ShuffleBelowTop { keep }` shuffles the
  library below its top cards ("shuffle and put those cards on top"). Of an
  offer of life whose first instruction is the former, the player sees the cards
  it would put away.
- A mana ability counts what it did "this way" from its own start (from rules
  revision 6): it has no object on the stack whose resolution could mark it
  (CR 605.3b).
