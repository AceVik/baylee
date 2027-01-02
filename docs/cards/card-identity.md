# How Baylee identifies a card

[Documentation](../README.md) › Cards

**What this is.** The **normative** reference for card identity and who may
change it. **For** anyone writing a card, saving a deck or displaying a printing.

**In short.** One set of rules can have many printings and more than one
name. Use `CardIndex` in the engine, the Oracle ID to match a reprint and
the printing ID to select a particular edition. Show the player the name.

## The four names

| | What it is | Who assigns it | What it survives |
|---|---|---|---|
| `CardIndex` | rules identity, a `u32` | `cargo run -p xtask -- ledger`, once, for good | everything |
| `oracle_id` | Scryfall's rules identity, a UUID string | Scryfall | reprints, errata, renames |
| `scryfall_id` | one printing, a UUID string | Scryfall | nothing — it *is* the printing |
| the printed name | what a player types and a deck line says | Wizards of the Coast | reprints, but **not** a rename |

`CardIndex` is the only one the rules ever see. `baylee-engine` never looks a
card up by name or by any Scryfall id, which is why an engine that has never
heard of Scryfall can run a game. The only card strings it holds at all are
the ones interned behind `NameRef`, below, so that "creatures named X" can be
compared as a number.

It is an **identity and not a position**. The ledger numbers every card there
is — 33 694 of them, in first-appearance order — and this repo compiles 1365
of them, so most indices name a card no `CardDef` exists for yet. The
consequences are the point:

- Implementing an old card **inserts nothing**. Its number was assigned before
  anybody wrote the file.
- The 32 329 `None`s in `generated::BY_INDEX` are the corpus showing through,
  not cards that have left.
- A number, once handed out, is never handed to another card. `DeckEntry`
  carries one into every game, and a `GamePreset` serialized today has to mean
  the same cards when it is read back, so reusing a number would silently
  rewrite stored data.

`oracle_id` is the ledger's **key**: it is what says two rows are the same
card, because it is the one thing Scryfall guarantees across printings. It is
what `xtask ledger` matches on when it re-derives the table, and what
`generated::by_oracle_id` and `xtask cross-read` address a compiled card by.
`scryfall_id` names one piece of cardboard — the *reference printing* codegen
read — and is what the client asks the catalog for printed text with and what
resolves art. It is the wrong key for anything about rules: two copies of a
card with different finishes are the same card.

The printed name is the one identifier outside our control that a **player**
uses, which is why it is the one a deck is stored under.

It also has **two spellings** here, and they are different strings. The ledger
keeps a card's whole name — `Row::name` for 17140 is `Conqueror's Galleon //
Conqueror's Foothold` — while a `FaceDef` is one face, so the pool calls that
card `Conqueror's Galleon`. **`by_name` answers to both**, through two tables:
the pool's own names, and the 121 whole spellings of the cards where the two
differ. It did not, and the cost of that was not hypothetical — 106 lines of
`data/card-pool.txt` are written in Scryfall's spelling, so this repo's own
pool file used a spelling its own lookup rejected, and a decklist exported by
any ordinary deck site did too.

A **back face** is not a third spelling and must not become one. 21 of the
874 two-faced cards have a back that is a card in its own right — the
ledger's example is `Emeritus of Conflict // Lightning Bolt` and this pool's
is `Emeritus of Woe // Demonic Tutor` — so accepting one would make
`Lightning Bolt` ambiguous between the card everybody means and a modal DFC.
Four more backs are claimed by two cards each. Both pools carry a test named
after that case, so widening the lookup later fails loudly instead of
quietly.

Nor does either lookup **split** the name it is given. `Lightning Bolt //
Anything` resolves to nothing: a tier only ever answers a spelling somebody
printed, while a split would invent one, and a deck import is exactly where
an invented name arrives.

## Stored by name, played by index, lived by object

This is the layering worth remembering, because each step is a different
crate's problem:

1. **Stored** — a deck is `Vec<String>` in the gateway's database and the
   same lines in an export: `4 Lightning Bolt (M11) 149 [de] *F*`. Text,
   because a deck that round-trips through a file has to be the deck that
   never left (`docs/play/deck-format.md`).
2. **Played** — `POST /decks` resolves every line with
   `baylee_cards::decks::by_name` and refuses the deck if a line does not
   resolve. What reaches the engine is `DeckEntry { card: CardIndex, print:
   PrintRef }`, and `GamePreset::prints` is the table the second one indexes.
3. **Lived** — every entry becomes an `ObjectId` before the first turn, and
   that handle dies with the game.

So the name → index step happens **once per deck save and once per game
start**, never in a rules loop. That is also the step a Scryfall rename would
break: an index is safe from a rename and a stored name is not. Nothing
guards against that today beyond the rename showing up in the ledger's diff,
which is why `Row::name` is the one field of five the ledger does not call
frozen.

### When a card names another card

Magic prints exactly one sentence in which a card names another card by name:
`Partner with <name>` (CR 702.124j). It is stored as an index like everything
else — `PartnerKind::PartnerWith(CardIndex)` — and the resolution happens at
codegen time, in `IndexLedger::entry_named`, so the printed name never leaves
the generator.

Three reasons, and the first is the one that decided it. The deckbuilder is
where the fact is used, and a `PoolCard` already carries `index`: "may these
two lead one deck" is then one integer compare, rather than a name match that
would have to pick between the card's whole name (`Sheoldred // The True
Scriptures`, which is what the ledger stores) and its front face
(`Sheoldred`, which is what the pool stores and what the printed sentence
says). Second, the ledger numbers **every card there is**, so
`index::TOOTHY_IMAGINARY_FRIEND` resolves whether or not this repo compiles a
`CardDef` for Toothy — a name would have had to survive the same trip
unchecked. Third, a misspelled name compiles and then pairs with nothing, in
silence, for as long as nobody plays that pair; a misspelled constant does
not compile. The generator emitted exactly that bug for as long as the field
was a string: the reminder text rides on the same printed line, so what it
wrote was `PartnerWith("Toothy, Imaginary Friend (When this creature enters,
…)")`.

The lookup is two-tier — whole name, then front face — and refuses on zero
matches **and** on several, which is the whole safety argument for looking a
name up at all: the corpus is append-only, and a set shipping two cards of
one name would otherwise hand one of them the other's index.

## Three lookups, and what `None` means in each

| Lookup | Cost | Answers `None` when |
|---|---|---|
| `baylee_cards::by_index(i)` | O(1), a sparse array | no `CardDef` is compiled at that index (usually: the corpus has the card, this repo does not) |
| `baylee_cards::decks::by_name(s)` | O(1), two perfect hashes | no card **in the pool** prints that name, as either its front face or its whole `A // B` |
| `generated::by_oracle_id(s)` | O(log n), a binary search over `ALL` | same as `by_index` |

`by_name` is `crates/cards/src/generated_names.rs`, a compile-time
perfect hash over the pool's 1365 names: a 512-entry displacement table, a
2048-slot table of `u16` positions, and the names themselves beside the
answer. The arithmetic it shares with its generator is `baylee_core::phf`, and
it is written exactly once because two copies drift **silently** — a table
built with one hash and read with another answers `None` for every key, which
is indistinguishable from a table nobody filled in. The spelling is compared
after the slot is found for the same kind of reason: a perfect hash is perfect
only over its own keys, so every other string lands in some slot too.
Measured, release: 21 ns against the 11.4 µs the linear scan over 1365 cards
took.

The reverse direction needed nothing built — `by_index(i).map(CardDef::name)`
was already O(1) — and the table adds no strings to the binary, because every
name in it was already in `baylee-cards` as a `FaceDef::name`.

`by_name` used to give one `None` for two different facts, and the gateway
reported both as `unknown card`: a name that is no card at all, and a name
that is a real card this build compiles no `CardDef` for. Not an
*unimplemented* one — a `Coverage::Unimplemented` stub is a compiled card, has
a row in this table and resolves; what was missing were the cards with no file
at all. The message ruled out the one thing that was true and sent them hunting
a typo they had not made.

`baylee_cards_index::row_by_name` is the second lookup, and it is a **second
function with different semantics** rather than a widening of the first,
because the pool is what `by_name` is asked about everywhere else. It is
asked only where the pool has already missed, so a deck that imports cleanly
never reaches it. Since 0.6.1 a deck may hold a real card with no file
(§"Cards with no file"), so `POST /decks` asks it only about a card left out on
purpose: `that card exists but no deck here may hold it`. A name nobody prints
stays `unknown card`.

Two tiers, because the two tables spell a two-faced card differently — this
one follows Scryfall (`Sheoldred // The True Scriptures`), the pool names the
front face alone (`Sheoldred`) — so the whole name is tried first and the
part before the ` // ` after it. That is only an answer while it is an
unambiguous one, and it is: no front face is also another card's whole name
and no front face is claimed twice, over all 874 two-faced rows. Neither
property is this repo's to control, so
`the_two_tiers_cannot_disagree_about_a_card` measures both rather than
assuming them, and a set that breaks one fails the build with the card in
hand. Without the second tier, 753 of those 874 would be reported as no card
at all.

## Cards with no file

A player brings the deck they own, and it may hold cards nobody has written
yet. So every real card can be found, put in a deck and looked at, and only a
game turns it away. `baylee_cards::unbuilt` holds them: a table of names,
types, costs, colours, text and picture ids (`crates/cards/data/unbuilt.tsv`),
packed into the build and read into `CardDef`s with
`Coverage::Unimplemented` and no abilities.

There are two questions, and each has its own function:

- **May a game hold it?** `baylee_cards::by_index` and `all()` know compiled
  cards only, and `baylee_cards::plays` says which of them are played in full.
  The engine, the AI and everything that deals cards ask these. None of them
  can be handed a card with no file.
- **Is it a card?** `baylee_cards::known` and `decks::known_by_name` answer for
  both, a compiled definition first. Deck rows, format checks, digests and the
  builder's pool ask these.

A stored row names a card by its English name and never by a pool index, so
nothing stored changes on the day the card is written: the next build resolves
the same name to the compiled card.

`cargo run -p xtask -- unbuilt` writes the table from the ledger and the card data the
other commands already fetch; `--check` says whether it is current. Run it
after the ledger grows. A card that has been written since needs no new run: its
row is passed over. Left out are the nine cards played for ante, cards no deck
holds (planes, schemes, vanguards, conspiracies, attractions) and the
rebalanced doubles `A-…`.

## Who may write what

One writer each, and that is what keeps the numbers still:

- **The ledger** — `cargo run -p xtask -- ledger`, and nothing else, ever by
  hand. It is `crates/baylee-cards-index/src/generated.rs`, one `Row` per
  card, and it *is* the assignment rather than a cache of one; it was
  `data/card-index.tsv` until a data file proved to be a second truth beside
  the code that nothing checks. The assigner **links the crate it writes**,
  reads the table one build old, and appends: a run over yesterday's table
  re-derives exactly the rows that table already has. What it cannot do is
  move one. A card this repo implements that the corpus filter drops is named
  in `data/corpus-keep.tsv` — a hand-kept, additive *input*, not a ledger —
  and is admitted whole, in its own chronological place. The crate is its own
  because the rows carry about 2.7 MB of `oracle_id`s and names the rules
  engine has no use for, and a Cargo feature would not have kept them out of
  it — features unify across a workspace build, a crate the engine does not
  link does not.
- **The constants** — `cargo run -p xtask -- codegen` writes
  `crates/baylee-core/src/generated/index/`, the same assignment as one
  `pub const` per card, one `set_<code>.rs` per first-appearance set, globbed
  into one namespace so a caller writes `index::LIGHTNING_BOLT` and never
  learns which set that was. Every module carries the `set_` prefix because
  three set codes (`2x2`, `40k`, `5dn`) begin with a digit, and a prefix
  applied to only those three is a rule somebody has to remember. Both ways
  such a tree fails are invisible — a module missing from `mod.rs` is merely
  unreachable, two sets exporting one name are a glob ambiguity rustc reports
  at the *use site* — so `mod.rs` ends in a generated test naming one constant
  from every set module.
- **The card file** — `index`, `oracle_id` and `scryfall_id` are generated and
  stay as generated. Codegen does **not** write the ledger: it reads the row a
  card needs and fails loudly if there is none. `codegen --reclaim "<name>"`
  may return an adopted `Implemented` card to generator ownership after a
  full script read and accepted canonical tests. It preserves the existing
  index, Oracle ID, pinned printing and canonical path, plans the entire
  explicit selection before writing, and rechecks every original source.
  `--check` previews the generated diff without transferring ownership.
  An audited hand-owned `Partial` uses `codegen --complete-partial "<name>"`
  with the same pinned identity, path and whole-selection checks. See
  `docs/cards/cards.md` for the acceptance and verification rules.
  An existing machine-owned unfinished stub instead uses
  `codegen --complete-stub "<name>"`: the same pinned identity and path checks
  apply, but accepted canonical tests decide between `Generated` and
  `Implemented`. This stub-only route refuses hand-owned, Partial and already
  completed sources; it plans all selected outputs before any write and its
  `--check` prints the complete preview. Only generator paths write ownership
  markers; do not add them by hand.
- **The name table** — codegen again, from the pool it compiles, which makes
  it two-phase like the ability-line table: a card added by the run that
  writes the table gets its row on the *next* run, and `decks::name_table_tests`
  is red in between. `decks::name_table_tests` is what turns a forgotten second
  run into a build failure, and it is a test rather than `codegen --check`
  because codegen does not run in CI: a runner has no card-script reference,
  so the generator there writes different files than the machine that
  committed them.

A card file **names** its index — `index = index::MOX_OPAL` — and the `card!`
macro takes that field as a `path` rather than a literal, so a bare `11391` is
refused by the matcher before the type system is reached. The reason is the
one this whole page is about: a number says only that somebody typed a number,
and a digit typed wrong names a different card that compiles. The constant is
read out of the ledger row and never re-derived from the name, which is what
the frozen `const` column is for — `render_stub` takes the whole
`LedgerEntry`, so the generator cannot spell a constant the ledger did not
freeze.

## What is not card identity

Four handles sit close enough to be mistaken for it. Three of them are minted
per game and must never be stored:

- **`ObjectId`** — `slot:24 | generation:8`, a generational arena handle. The
  generation is what distinguishes an object from an earlier one that used the
  same slot, which is what a zone change into a hidden zone produces. It means
  nothing in another game.
- **`PrintRef`** — a `u16` index into *this* game's `GamePreset::prints`,
  presentation only; the rules never look inside one. `PrintRef::UNKNOWN` is
  the printing a game does not have, which is what a card the rules conjure
  gets — an index picked out of the air would be some other card's art, and a
  seat shown it would earn a printing out of an opponent's deck.
- **`NameRef`** — a per-game interner (`state::Names`) giving rules identity to
  a *name string*, which is what "creatures named Ondu Cleric" needs. It is
  not for display and it is not stable between games.
- **`AbilityRef`** — the one in this list that **does** survive a game:
  `(CardIndex, index into that card's ability list)`. That is what lets a
  client label a stack entry and what lets an account's standing answer —
  "always yes for this one" — be replayed into every future game. Indices
  count **down from `u32::MAX`** for the card-scoped questions that are not
  entries in the ability list at all (`SPELL`, `ENTERS`, `ADDITIONAL_COST`,
  `MIRACLE`, `SYNTHETIC`, `COMMANDER_ZONE`,
  `COMMANDER_REPLACE`), so a real ability index and a reserved one can never
  collide.

A fifth is on the wire and **is** frozen, by the same kind of ledger a card
has:

- **The token id** — `PublicObject::token`, an index into
  `baylee_cards::tokens::ALL`, which is how a client knows a Soldier is a
  Soldier and which picture it wears. A token has no printing, so it has no
  `CardIndex` and no `PrintRef`; the index is the whole of its identity. The
  table it indexes lives in `crates/cards/src/generated_tokens.rs`,
  written by `cargo run -p xtask -- codegen`, and may only ever be appended to — an
  insertion in the middle renumbers every token after it and hands one of
  them another's picture.

  What the ledger records is the **order ids were assigned in**, and not
  which half of the table an entry came from. That is the whole reason it
  exists: the hand-written tokens grow and the generated ones grow, so either
  list placed before the other would renumber it the next time somebody added
  to the first. Two rows may never be the same permanent —
  `no_two_rows_of_the_ledger_are_the_same_token` is the build failure that
  says so, because two ids for one token is a card wearing whichever picture
  it happened to name.

And one that was stored and unstable until 2026-09-19, which is worth saying
plainly because the fix is what makes the sentence above true of it:

- **`SubtypeId`** — generated from Scryfall's catalogs, and **append-only**
  since #43. It was sorted alphabetically and numbered sequentially per kind,
  so a subtype landing before an existing one renumbered every subtype after
  it — and because ids ran in one range partitioned by kind, a single new
  *creature* type moved all 157 ids of every other kind. A `SubtypeSet` is
  serialized on the wire in `PublicObject::subtypes`, so the two ends of a
  renumbering do not disagree about the *shape* of anything: they agree, and
  read different subtypes out of the same bits. `VIEW_VERSION` cannot see
  that, which is the whole reason a version number was not enough.

  The generated table is now its own ledger, the way `baylee-cards-index` is
  the card ledger: `cargo run -p xtask -- codegen` reads the assignment it compiled
  against, keeps every id a name already has, and gives a new name the next
  free number wherever it sorts. A subtype Scryfall stops printing keeps its
  id and its row rather than closing the gap, because `NAMES` is indexed by
  id. Two tests hold it —
  `the_committed_table_is_what_the_emitter_writes_for_it` (rendering the
  committed table again is byte-identical, so a run that changes nothing
  renumbers nothing) and `a_new_subtype_appends_and_renumbers_nothing`, which
  adds an alphabetically-first creature type to the *real* 507-name table and
  checks that not one id moved.

  What is still asymmetric is the direction of time, and it now fails the
  right way round: a build reading ids from an **older** one is exactly
  right, and one reading an id from a **newer** one gets `None` from both
  `subtypes::kind` and `subtypes::name` instead of a plausible wrong answer.
  `SubtypeSet::contains` says `false` for an id past its bitmap rather than
  panicking, for the same reason.

Beyond the rules there is a fourth world that shares none of this: accounts,
decks and games are UUID strings in the gateway's database, minted by
Postgres. Nothing in `baylee-core` knows they exist.

## The rule, in one sentence

A number may leave a process only if something froze it — `CardIndex` and the
`AbilityRef` built on it — and everything else is minted for one game and dies
with it.
