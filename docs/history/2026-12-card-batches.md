# Card batches in December 2026

Running log of what works when delegating card implementations. It began
with local models (MacBook M1 Max 64 GB, at most one active at a time) and
the two lanes in use now are remote and cheap, which changes the constraint
from "one at a time" to "what is each one actually good at". Maintained by
the orchestrator; entries dated, newest first.

**History note (08.12.2026).** Entries that describe driving `agy`, Codex,
Claude Code, opencode or Junie as a lane's model (their flags, quotas, sign-ins
and transcripts) record how things were done until the owner's rule of
08.12.2026: no Baylee program starts an agent CLI any more; agents connect
over MCP (`docs/llm-seat.md` §"An agent over MCP"). What they learned about
cards, readers and review stays valid.

## 2026-12-31 — Counters on the same creature

Stop after Cloudshift and the new entry trigger, with the old trigger
still on the stack. Railway Brawler has already put two counters on
Grizzly Bears. Four after both triggers means the first one followed
the card across two changes of zone. Shelinda still needs the old
creature's power for the comparison. Grow it before it leaves to tell
the two readings apart. Aunt May puts the reference inside a subtype
test. Big Mother Mouser comes back with two counters of its own to
show whether the attack trigger can double them.

The revision 9 search covered both `AddCounterFilter` and
`DoubleCountersFilter`. The following cards share the code that finds
a trigger's recipient. A separate target, an object chosen on resolution and a group
already checked by incarnation do not by themselves show the fault.

**Placement**

- **A–D** · Anointer of Valor · Armory of Iroas · Aunt May ·
  Aurification · Aveline de Grandpré · Basri, Devoted Paladin ·
  Black Panther, Claws of Bast · Bone Sabres · Captain America, Team Leader ·
  Case of the Pilfered Proof · Cazur, Ruthless Stalker · Curse of Predation ·
  Dovin, Grand Arbiter · Duchess, Wayward Tavernkeep · Durable Handicraft
- **E–L** · Emeria Captain · Experiment Twelve · Exsanguinator Cavalry ·
  Ferocity · First Day of Class · Gleam of Battle · Good-Fortune Unicorn ·
  Greatsword of Tyr · Ichorplate Golem · Infinite Authority ·
  Janice Rand, Essential Aide · Jiang Yanggu, Alone · Juniper Order Ranger ·
  Keleth, Sunmane Familiar · Love on the Battlefield
- **M–R** · Marcus, Mutant Mayor · Martyr's Soul · Mighty Emergence ·
  Miles "Tails" Prower · Miriam, Herd Whisperer · Momentum Rumbler ·
  Necropolis Regent · Obelisk Spider · Olivia, Mobilized for War ·
  Ordeal of Erebos · Ordeal of Heliod · Ordeal of Nylea · Ordeal of
  Purphoros · Ordeal of Thassa · Pip-Boy 3000 · Quagmire Lamprey ·
  Quilled Greatwurm · Railway Brawler · Rakish Heir · Rite of Passage
- **S–X** · Salt Road Ambushers · Serra Redeemer · Shaman of the Great Hunt ·
  She-Hulk, Wallbreaker · Shelinda, Yevon Acolyte · Sigil Captain ·
  Sphere Grid · Stensia Masquerade · Sumala Sentry · Support Mission ·
  Surrak and Goreclaw · Sword of Hours · Temporal Distortion · The Great
  Henge · The Last Ronin · The Naked Time · The Revelations of Ezio ·
  White Widow, Yelena Belova · X-23, Deadly Weapon

**Doubling** · Aragorn, Hornburg Hero · Big Mother Mouser · Byrke, Long
Ear of the Law · Fractal Harness · Level Up · Seismic Tutelage · Sword of
Hours

Skyclave Apparition is the only card in the pool with
`CreateTokenFromLinked`. Panharmonicon and Donate separate the number
of linked cards from the number of owners. Moving a card out of exile
in response to the leave trigger settles when to count it.

## 2026-12-30 — Play through the next decision

Observe the board at the first priority after a permanent enters.
Thief of Blood and the old trigger leave the same number of counters
after the stack empties. Only the entry replacement moves them before
anyone can respond. The test stops there, then also plays the trigger
in the old game.

Separate the subjects of a count. Put Equipment on Kellan and leave
the other creature bare. Try two creatures under Valkmira against one
Pyroclasm. For Monstrosity of the Lake have one creature tapped before
the instruction starts. These plays distinguish who supplies a number,
who receives the effect and which objects a later instruction remembers.

Give the third player a choice that changes after a concession. In the
Sepulchral Primordial test that player's graveyard goes away between
targeting and choosing the subset to return. In the Kozilek test a
spell leaves during payment. The discard must stay in hand.

Check the house player's activation census even for a change that uses
an existing effect. The option to take no card from Vessel of Nascency
changed which effect the value reader had to recognise.

Play a kindred artifact without making it a creature. Firdoch Core
has every creature type. It distinguishes “an Elf” from “an Elf
creature” in play, including in a count or a cost. Match the noun in
the relevant clause. The same sentence can ask for both kinds.

With three players, stop at the middle question and look at the first
player's board and hand. A held sacrifice names the permanent, a held
discard only the player. Have the middle player leave and answer the
last question. Only cards still in their original zones and players
still in the game can pay.

## 2026-12-30 — Ask before starting a search or declaring an attacker

An optional search has two independent decisions. First the player can
decline without seeing the library or shuffling. After consenting they can
still fail to find a card with the stated quality (CR 701.23b). Check the
journal as well as the hand. Partner with can name another player, who
makes both decisions.

An exert cost in an attack declaration belongs to the attacker's
controller, including on a shared team turn. The first priority window
comes after payment. A target of "when you do" is chosen for the reflexive
trigger, and a declined cost puts no such ability on the stack (CR 508.1g,
701.43d). Compare the same attack in a game below revision 9 before
changing how these clauses are read.

A count of tokens alone cannot distinguish investigating twice from a
single creation of two Clues. Peregrin Took supplies the witness. It adds
a Food once per creation (CR 614.5), so two investigations make two Foods.
For a repeated keyword, count the triggers. A single keyword flag can
represent multiple instances through the layer calculation.

## 2026-12-30 — Reading a definition against the engine

- Put the dealer and recipient of damage on opposite sides in a test.
  `DealtDamageThisTurn` checks the recipient, `HasDealtDamageThisTurn`
  the dealer. For a targeted opponent, give the player two opponents.
- Check what the table can see, both for a private choice from hand and
  for a public reveal followed by a choice. Check the journal even when
  the cards end up in the right places.
- A capture can explicitly remember an empty selection. Read the
  instruction that makes the choice before counting journal entries.
- Run `cargo run -p xtask -- check-faces` against the local printings
  before changing a printed number. A missing printing needs a separate
  check.

## 2026-12-22 — The reader's version of 37 cards

- A script read in full is not a card that plays. Two of 39 read cleanly
  and played wrong at the very clause that had been missing (Metalworker,
  Foreshadow). Only a test that presses that clause showed it.
- "It has the shape of a finished card" proves nothing if that card's test
  does not press the ability. Metalworker matches Sacellum Godspeaker, whose
  reveal makes no mana either.
- A test at the default house rules plays rules revision 0, so it plays the
  legacy copy. Pass the current revision, or the new definition is never
  played.
- A finished card moves lists elsewhere: the house AI's counter gate and
  activation census both changed.

## 2026-12-22 — The cards that were held back

- **A clause-by-clause comparison is not a game.** All 95 definitions had been
  read against their Oracle text and passed every lint. Playing 29 of them
  found three that did nothing: Lost in the Woods, Durkwood Tracker and Rhuk,
  Hexgold Nabber. Each said the right words. What was wrong is what the engine
  binds them to. Play a card before its hold is lifted.
- **`Effect::RevealTop` takes the event over.** It makes the revealed card the
  event's object, so "that creature" after it is a card in a library. Where
  the sentence still speaks of the event, reveal with `PeekAndReveal`.
- **A question about the source is asked of its last known information.**
  `Condition::ObjectMatches` on `ThisObject` finds the incarnation that
  activated the ability, on the battlefield for ever.
  `Condition::SourceInZone` asks the live object, whichever incarnation it is.
- **Read what a test board does before its first main phase.** An upkeep
  trigger, a Saga's first chapter and a melded 0/0 without lands each looked
  like a broken card and were the rules. Cast the card, or settle the stack,
  before the assertion.
- **The reference scripts say less than the cards.** "In a random order", "you
  may" and "whenever you put" were missing or added. Where the script and the
  printed line disagree, the reader takes the line, and the dump shows which
  other cards that moves.
- **A hold's reason goes stale.** Of the 106 entries that are not Alchemy cards, 93
  were held for a lint, an identity check or a reader rule that had
  since changed, or that a small general fix could teach.
## 2026-12-22 — The first reader package (57 cards)

- A comparison with "each other" read as an equality of two counts holds only
  while the creature is on the battlefield. Selvala, Heart of the Wilds, was
  read in full and denied a draw it owed once the 6/4 had left. Play "if it
  left in response" for every sentence that compares the event's object with
  the board (CR 608.2h).
- A Card-Forge zone change to the battlefield without `GainControl$` puts the
  card there under its owner's control. The reader takes it as yours, which
  only shows for a card from another player's graveyard (Bilbo, Unexpected
  Adventurer).
- A delayed trigger that names a choice of its source needs that choice after
  the source has left, so it is made with the choice in it. Medomai's Prophecy
  drew nothing once the Saga was destroyed after chapter III, or in response to
  it. Test a Saga's last chapter with the Saga gone.
- "You may" with nothing to do it to is not asked (CR 608.2d). For "do this
  only once each turn" the question also spent the turn's go: play the card
  once with no candidate and again when there is one.
- A test that asserts "only this one is offered" needs something else in the
  same zone that must not be.
- A linked worktree has its own `data/scryfall-cache`. `xtask batch` stopped at
  a card that has nothing to do with the batch ("no cached printing") until the
  payloads missing there were copied from the main checkout.
- `xtask batch` and `validate` do not run the censuses that walk the pool. Run
  `baylee-ai` (activations), `baylee-engine` (mana of the other permanents) and
  `baylee-cards` (back faces) before the admission is committed, and give each
  admission commit its own delta file.
- `KeywordSet::contains` asks whether any of the keywords is there, not all of
  them, and is false for `EMPTY`. A test of several keywords asks for each.

## 2026-12-21 — Jadzia Dax, Living Legacy

- For mana counted on the source, read every counter at the point the
  instruction resolves. Doubling Season changes the number just placed.
  Other kinds already on the source contribute too.
- An object target can be unrelated to the source. Keep the original
  source version through resolution even if the source leaves and returns.
  The regression saw seven counters on the returned object before the
  resolution path was taught to use the original five.
- The mana reader also recognizes the restricted mana of Nardole,
  Resourceful Cyborg. Only Jadzia was selected for admission. The existing
  hand activation and discard cost cover Transfer Symbiont.
- Independent review (gpt-6.2-astra) found both abilities match the cached
  Oracle text. The four card tests and the engine, reader and trigger-order
  regressions passed. The trigger-order cleanup preserves firebending's
  existing amount calculation.
- The initial batch missed the house AI census update. Transfer Symbiont
  contributes one activated ability whose effect the AI can value. That
  accounts for the observed increase from 6,425 of 8,544 to 6,426 of 8,545.
- The nonland mana census also counts Jadzia. Her first-main trigger adds
  one eligible and readable playable card, one creature and one triggered
  line. The focused population test passed with those four counts updated.

## 2026-12-04 — Aggregate amount drain

- Read the whole generated body before admitting a newly readable card.
  Attack-cost exert and counter placement by a specific player still
  need their own rules paths. In this batch, a printed any-number hand
  choice exceeded the resolver's limit even though the count of targets
  already supports an unbounded range.

## 2026-12-04 — Search placement before shuffle

- A zone change before a shuffle can suspend resolution. Bifurcate's
  Vesuva chooses what to copy while Courser of Kruphix still shows the
  top of the library. Keep the explicit shuffle after that entry choice.
- A same-name search reads the target's name at resolution. True
  Polymorph in response changes the offered find. The player can find
  nothing in this quality search and still shuffles (CR 701.23b).
- The reader takes the printed "put it ..., then shuffle" order only for
  the same-name searches (09.12.2026). Codex's broader rule (any single
  find onto the battlefield) reached 222 played cards, fetch lands and
  Sakura-Tribe Elder among them, and the Lander token, each of which would
  need a legacy definition for older records; a plain single find keeps
  the shuffle first until a revision decides that order engine-wide.
- Measure a reader change against `codegen --check` before and after, not
  the card file against the reader: main already had 105 stale cards on
  09.12.2026, and the token-sacrifice rule alone reached 15 more.

## 2026-12-04 — Self effects and permanent identity

Phasing preserves a permanent's identity and counters. Cloudshift returns a
new permanent even when the arena reuses its object ID. Resolve a pending
self-prepare or self-counter instruction against its live source incarnation
before applying the designation or entering the counter-replacement pipeline.
The Warping Wurm scenario lets the trigger reach the stack before casting
Cloudshift. Skycoach Waypoint exercises the corresponding target rule.

## 2026-12-03 — Measuring linked prepare spells

- Read a linked prepare spell from the same reference checkout when measuring
  coverage and when generating the card. Resolving the links raised the full
  corpus count from 27,524 to 27,543 of 34,482 scripts. Seventeen of those
  cards were eligible new paper admissions on the December 3 pool.
- For Cheerful Osteomancer, a creature card in the opponent's graveyard and a
  noncreature card in yours leave Raise Dead without a legal target. Cancelling
  the target choice preserves both the exiled copy and the mana for another
  attempt. A completed cast consumes both.

## 2026-12-03 — P/T adjustments from counters on each affected object

- Read the affected object's counters when one static ability adjusts each
  permanent by its own count. Keep the effect's source as the subject for
  abilities that count counters on their own card, such as Banshee's Blade.
- With the previous generated definitions, Clamavus made an allied 2/2 with
  one +1/+1 counter into a 5/5 when Clamavus had two counters. Toxrill's end
  step left a marked opposing 2/1 alive. Play tests exercise both failures.

## 2026-12-04 — Scoped Wave 2 paper drain

- The pinned Forge corpus gave 27 new reads at the merged Wave 2 reader
  revision. The first 26-card replay, after holding Mimeofacture,
  reproduced the generated files but did not settle rules accuracy.
  Review also held Night Dealings and Studious First-Year for search order
  and ten self-preparing cards for the source's change of incarnation.
  The audited 14-card run brought the pool to 27,954, including 453 stubs.
  The compiled pool diff contained exactly those additions and reach fell
  to zero.
- Rebuild the compiled names table before regenerating precon offers so the
  deck checker can resolve the newly admitted cards. Blitz Hellion unlocked
  Rumbler and Ratchet Bomb unlocked Deathfed. The training-deck list stayed
  at 112.
- Audit readable stubs separately. The three newly readable same-name
  searches still shuffle too early. Their stub comments keep broad codegen
  from promoting them before the search order is fixed.

## 2026-12-04 — Early paper Partial follow-up

- The [early Partial audit](2026-12-04-early-reviewed-partials.md)
  records three complete reads whose behavior still needs work. Check source
  identity, emitted events and replacement destinations before accepting a
  regenerated body.
- Regenerated Elephant Grass offers its generic upkeep payment through
  `PayTax`. Tests of consecutive casts should reserve colored mana for the
  later spell when an earlier spell pays a generic cost.
- Soldevi Heretic adds one non-mana activation to the census. Its independently
  targeted opponent can draw a card, so the worth table leaves the activation
  unread and only the denominator moves.
- Relentless Assault unlocks Goblins, Goblin Fire and Goblin Assault as offers.
  Goblin Fire and Goblin Assault also meet the training requirements.

## 2026-12-06 — A counter line without a subject in a targeted chain

- A `PutCounter` line with neither `Defined$` nor a target of its own puts
  its counters on the host card, even when an earlier line of the same
  chain declared the ability's target. The generic chain reader emitted
  `Effect::AddCounter`, which follows the ability's targets, so Nurturing
  Pixie's counter went to the permanent it had just returned to hand (owner's
  QA, 06.12.2026, #22). The reader now emits `Effect::AddCounterSource`
  there, on permanents only; a spell's line keeps its old reading.
- Rendering the candidates with the old and the new reader (not the card
  file against the new reader, since some files are stale for unrelated
  reasons) gave nine changed cards. Each said "this creature" or "this
  permanent" for the counter. Nurturing Pixie gained its test and was
  promoted. Conformer Shuriken, Flaming Tyrannosaurus, Forum Familiar,
  Grimgrin (attack trigger), Heirloom Mirror's back face, Lion Sash, Memory
  Worm and Olivia Voldaren are `Generated` without tests. No targeted
  codegen mode writes those, so their files still read `AddCounter` until
  the next full codegen run with the corpus, or until each gains a test and
  `--promote-generated`. Memory Worm's target is a player, so its old
  output already fell back to the source; the other seven were wrong in
  play.

## 2026-12-07 — "Can't be blocked" for creatures picked by power or toughness

- `S:Mode$ CantBlockBy` naming only attackers became
  `Modifier::AddKeyword(KeywordSet::UNBLOCKABLE)` on the attacker filter. A
  keyword is granted in layer 6, so a filter on power or toughness read the
  creature before layer 7: under Tetsuko Umezawa, Fugitive a 0/0 Army with
  three +1/+1 counters counted as power 0 and could not be blocked (report
  01a23c74). When the rendered subject reads power or toughness, the reader
  now emits `Modifier::CantBeBlockedBy(&Filter::Any)`, which
  `combat::can_block` reads against each attacker as blockers are declared
  (CR 509.1b). Every other subject keeps the keyword, so no other card's
  output changes.
- Tetsuko gained its tests and was promoted (`--promote-generated`; a
  `Generated` card is refused by `--reclaim`). Its old definition is
  `legacy::r0_tetsuko_umezawa_fugitive`, fixed in rules revision 1.
  Thieves' Tools ("as long as its power is 3 or less") and Stature, Size
  Shifter ("if her power is 1 or less") had the same defect. Each then
  gained a card test (a pumped 6/6 Giant under the Tools, a powered-up 3/3
  Stature), was promoted the same way and keeps its old definition in
  `legacy::r0_<slug>`, also fixed in revision 1, so a full codegen run
  changes none of the three.
- The restriction is not a keyword, so the view's keyword bits and the house
  AI's attack estimate (`combat::could_block`) no longer show the evasion,
  as for every other `CantBeBlockedBy` card. The block offer is right.

## 2026-12-09 — Waves 5 and 6 of the promotion tests, reviewed and landed

Fifteen `agy/promo-w5-*` / `agy/promo-w6-*` commits of 02.12.2026 (Gemini,
one per batch, `Review: pending` or no trailer at all) added 733 card tests
for 732 `Generated` cards and were never landed. Reviewed by Claude against
main of 09.12.2026:

- **None of them had been compiled.** Five module roots lacked
  `use super::*`; the tests called APIs from memory: `on_stack` with a seat,
  `tap_all_mana_but` and `legends_kit::use_ability` with an object,
  `CounterKind::Quest` (it is `counters::QUEST`), `Phase::PrecombatMain`
  (`FirstMain`), `TypeSet | TypeSet` and `KeywordSet | KeywordSet` (`union`),
  `baylee_core::subtypes` (`generated::subtypes`), `GameObject::is_token`
  (`token.is_some()`). About 300 errors in five shard crates; the commit
  messages still said "faithful" and "tested".
- **166 of 800 tests failed** once compiled, in the tests of 163 cards. Their
  files were removed before landing (they remain in the history of the
  batch commits; the panics are in `~/.claude/baylee-qa/promo-w56/`), so those
  cards stay `Generated`. A first reading (not yet confirmed by a run)
  suspects the tests more often than the cards: Tarmogoyf's and Cutthroat
  il-Dal's tests read P/T and keywords right after `hand_to_graveyard`, which
  moves the card but does not refresh characteristics (`pt` reads the cached
  projection), and several Eidolon and graft tests float one mixed pool for
  two spells and then find the second unaffordable.
- **A passing test is not a played card.** Every promoted card's tests were
  run with `BAYLEE_ABILITY_LOG`, and a card was promoted only when each
  ability the recorder logs had fired. Five passing cards did not qualify and
  are held in `data/card-test-holds.tsv` with their tests kept: Glarewielder
  (evoke never cast), Mantle of Tides (equip never paid) and three Leylines
  (the opening-hand question never answered; the wave 4 kit's
  `settle_leyline_start` shows how).
- **Promotion re-renders a card through the reader.** For Gruul Charm and
  Perpetual Timepiece the reader now writes a different definition than main
  holds (`CantBlock` for `AddKeyword(CANT_BLOCK)`,
  `ShuffleTargetsIntoYourLibrary` for `…OwnersLibraries`), so
  `--promote-generated` would have changed old records. Both are held; a full
  codegen run would change them too, and that wants a rules revision. Read the
  promotion's diff for anything besides the coverage line.
- **Defects the author logged and left untested** (its scratch notes, not
  verified here; the cards stay `Generated`): Stalking Yeti, Zur the
  Enchanter, Ulasht the Hate Seed, Fathom Seer, Firewake Sliver, Psionic
  Sliver, Spellwild Ouphe, Weight of Conscience, Knollspine Invocation, Force
  Away, Stubborn Denial, Lowland Oaf, Mox Amber, Visage of Bolas, Lurebound
  Scarecrow, Gigantiform, Orchard Warden.
- 562 cards were promoted (`codegen --promote-generated`, only the coverage
  line changes), six more precons became playable in training, and Endrek
  Sahr's wave 5 test (the sacrifice at seven Thrulls) joined its existing one.

## 2026-12-15 — The owner's twelve cards (Equipment, extra combats, Hojo)

- Three of the twelve were held back for reasons that had gone away.
  Sigarda's Aid and Hammer of Nazahn were held as "`AttachObject {
  object: EventObject }` unread by the engine"; the engine had read it all
  along (`resolve_spec_attachments`, played in
  `animate_and_attach.rs`), and only the census
  `every_event_object_in_the_pool_is_one_the_engine_reads` lacked the
  spelling. Sword of War and Peace was held for a `DamagedPlayer` recipient
  the reader has written since a later fix (Furnace Scamp's entry is stale
  the same way). Render the card before trusting a hold: `xtask explain`
  now prints what the reader makes of it, not only that it reads it.
- "Attacks for the first time each turn" is not "triggers only once each
  turn": a creature that attacked before it had the ability, or a blinked
  one (CR 400.7), answers differently. `PerTurn::attacked` already held one
  entry per declaration, so the condition needed no new state, only to be
  read as the trigger triggers (`Condition::TriggerOnly`), since the
  ability resolves after Aurelia or Godo has left.
- "The first combat phase of the turn" needed a count the engine did not
  keep, and a count of every game's combats would have changed the hash of
  every recorded game. It is counted always and hashed only where a card
  reads it (`PerTurnCombatPhases`, the `PerTurnTracked` pattern), and an
  engine test holds both halves.
- Professor Hojo's static had a modifier written for it already
  (`FirstActivatedAbilityEachTurnCostLess`); the trigger was refused only
  because `TargetSourceKind::Ability` also matches triggered abilities.
  Look for a card's name in the DSL's doc comments before building.
- Akiri and Armored Skyhunter are hand-owned: their reference scripts chain
  remembered choices the reader does not follow. Both compose existing
  pieces (`CaptureAffected` + `ChooseCard`, then `TapAll`/`PumpFilter` by
  `AttachedHostOfRemembered` for "that creature" and `Unattach`;
  `PeekAndReveal` + `IfEventObjectMatches` + `RelocateAttachment`).
- "That creature" is the one the Equipment is on, not "the remembered
  creature that is no Equipment": a Rabbit Battery standing as a creature
  wears Equipment too, and a reconfigured one is a creature again the
  moment it comes off (CR 702.151b). Akiri first told the two apart by
  subtype and so never tapped a Battery; it now taps and shields the host
  by `AttachedHostOfRemembered` before the Equipment comes off, inside one
  resolution; only a tap trigger asking "if it's equipped" (Warchanter
  Skald) sees the order, and its "if" fails on resolution (CR 603.4).
  Found by the advisor's question during the final check, not by the
  review: test the creature that is also the other kind of thing.
- "Volcano of Roku's Island" is no card: it is the flavor name of the TLE
  printing of Valakut, the Molten Pinnacle, which the pool has implemented
  and tested. Read off the code, not observed: the catalog SQL files
  flavor names as English local names and the client's deck paste matches
  `alt_names`, so a pasted line should resolve where the gateway's catalog
  holds the TLE printing; the offline and dev-board paths know pool names
  only and refuse it (a dev board refuses a name the pool does not hold).
  **Wrong, as the 0.4.1 smoke test showed (17.12.2026):** the catalog SQL
  that files flavor names is the search projection (`/catalog/search`);
  the builder's search and paste read `/pool`, whose `alt_names` come from
  `Catalog::names`, which never read `flavor_name`. The name found nothing.
  0.4.2 sends flavor names in `/pool` (`flavor_names`, resolved last). A
  claim read off the code names the path it read; two paths that look
  alike are two claims.
- Played in the client (dev-control, a dealt board), every card's main
  sentence answered. One defect was the client's, not the card's: Sigarda's
  Aid's flash for Equipment was refused with "This card cannot be played in
  this window" while the engine listed the card as payable, because the
  client's reach checks timing a second time and knows only printed flash
  and the card types of `flash_types`, not `Modifier::GrantFlash` by a
  filter (24 cards of the pool print one). Fixed in `reach.rs` by taking the
  engine's `payable` where such a permanent is out, or where the card
  grants itself flash from the hand (Hungering Yeti; the second review
  found that half). Still awkward, not
  fixed: Akiri's "choose up to one Equipment" lists no rows, and the
  Equipment tucked under its creature shows a strip of a few pixels to
  click.

## 2026-12-16 — What the twelve cards' reader rules reach

- **Measure a reader rule by the reader before it.** The rules of
  `6b3de15af0` were written for five of the owner's twelve cards. Built once
  with the three reader files of the commit before (`3a0a1bbeeb`) and once as
  they are, `transcode-report --list-read --samples` over the same corpus
  (Card-Forge commit bf2e330ee54) read 27,599 and 27,614 scripts in full,
  none lost. The fifteen new are the five plus ten cards nobody had asked
  for, all admitted and played here. `reach-list`, which names only cards
  not yet in the pool, would have said 21: the ten, and eleven names the
  reader before the rules read just as well, which are not this batch's.
- **A refusal moved is not a card one short.** The report names a script's
  first refusal only. Three scripts' first refusal moved: Scourge of the
  Throne to `CheckDefinedPlayer`, Leyline of Combustion and Psychic Battle
  to the new `BecomesTargetOnce` guard. Whether anything stands behind the
  next refusal is unknown until it is patched and measured again.
- **A dev-board Saga has entered.** A Saga placed with `Duel::battlefield`
  gets its first lore counter at the start, and chapter I asks before the
  first main phase; set the lore counter after answering it, or the test
  meets chapter I where it waited for chapter IV.
- **`reach_main_phase` answers priority only.** From the other player's
  turn it meets their attack declaration and panics; `reach_their_main_phase`
  (a `pass_until`) walks past it.
- **An anthem in the board is part of the arithmetic.** Fear of Missing
  Out's first attack was made under the Glorious Anthem that later became
  its graveyard's fourth card type, as a 3/4.
- **The end of combat comes without attackers** (CR 508.8 skips declare
  blockers and combat damage only): Zariel's emblem triggered after a first
  combat nobody attacked in, as printed.
- `codegen --promote-generated --check` prints whole-file diffs. Apply it
  and read `git diff -U0` instead: here only the ten coverage lines moved.
- A copied `data/scryfall-cache` from another checkout can lack the cards
  admitted since; `batch` then stops at `codegen --tables` ("no cached
  printing"). `xtask scryfall-cache` fetches the gaps and the pinned
  printings; then restart the batch from a clean tree.
- The review (Claude Sonnet 5.5) found no rules defect in the ten; what
  the author left out were boundaries a sentence draws that no first draft
  reached for: an intervening "if" that fails between triggering and
  resolving (Fear of Missing Out's delirium), "you attack" against an
  opponent's attack (Karlach), and a creature that arrives after a
  "creatures you control get" resolved (Zariel's +1, CR 611.2c). Write
  those three cases with the first draft.
- Write a `Reviewed:` trailer after the last rebase. The review commit of
  this batch named the commits by their SHAs before the rebase that
  preceded the push, which then named nothing on the branch; a later
  commit names them again (`5b0cddad74`, `4ce8143386`).
- **A script can count less than its card prints.** Earthquake Dragon's
  script counts the mana value of Dragon creatures (the type under
  `Creature.`) where its sentence says "Dragons you control", which is
  every Dragon permanent (CR 109.2, 205.3m): a Kindred artifact with
  changeling counts too. The reader read the script faithfully, and the
  card test, all of whose Dragons were creatures, could not tell. The
  `$CardManaCost` rule now drops `Creature.` where the sentence names the
  type and not "creature"; a test with a noncreature of the type (Firdoch
  Core) is the one that tells.

## 2026-12-17 — Arcane Denial, Mindbreak Trap, Inga and Esika

- **Three cards, seven scripts.** The rules written for them read seven
  more scripts of the corpus in full (27,614 → 27,621 by
  `transcode-report`, the same corpus commit): the three, and outside the
  pool Ertai's Scorn, Mastermind Plum, Smaug, Wicked Worm and Alchemist's
  Talent. None of the pool's cards moved: `codegen --check` against the
  corpus lists the same 104 stale files (corpus drift) before and after
  each rule. Alchemist's Talent's "deals damage … to each opponent" reads
  as `TargetSpec::Player(PlayerRel::Opponent)`, a reader matter older than
  these rules; look at it before admitting the card.
- **A delayed trigger about a countered spell cannot remember the spell.**
  `TriggerRemember::FirstTarget` finds nothing once a countered copy has
  ceased to exist (CR 707.10a), and a moved card's controller is its
  owner's; "its controller" is the controller the targets' look-back holds
  (`PlayerRel::ControllerOfTarget`), so the new `TargetController` binds
  that player instead of the object.
- **"An opponent cast three" is one opponent.** Mindbreak Trap's ruling
  says so; `Amount::SpellsCastThisTurn(EachOpponent)` sums the opponents
  and would have unlocked the Trap at a table of four on three single
  casts. `HighestCardsDrawnThisTurn` was the pattern.
- **Mana from creatures is a fact of the mana, not of the source later.**
  Every unit already keeps its producer (`ManaProvenance`), and a source
  sacrificed to make mana is gone by the time the spell is cast; the fact
  is captured as the mana is made, like `from_treasure`. Hashing it would
  have moved the hash of every recorded game in which a creature made
  mana; it is hashed from rules revision 3 only
  (`COMPAT(rules_revision 3)`), kept and read at every revision, and an engine
  test holds that the hash ignores it at 0 and 2 and not at 3. 61 of 61 live
  records replayed exactly (`BAYLEE_REPLAY_DIR`, `tests/replay_dir.rs`).
- **Completing a held stub raises the rules revision.** Revision 2 had
  shipped with 0.4.1, so Arcane Denial's stub went to
  `crates/cards/src/legacy` with `fixed_in` 3 and `RULES_REVISION` became 3.
- `xtask batch` needs a clean tree: commit the reader and engine first,
  admit, then write the card test and `--promote-generated`.
- `replay_exact` reports `Unbuildable` for a record whose loop policy needs
  loop detection; replay as convert4 does, by the record's `loop_policy`.
- Played in the client (dev-control, a dealt house duel): Arcane Denial on
  the house's spell (the house chose two at the next upkeep) and on the
  player's own (the client asks "Choose a number (0–2)"), Mindbreak Trap
  for {0} after the house's third spell (the cast menu shows both ways),
  Inga and Esika's granted ability (a colour question), its draw and its
  vigilance. Awkward, not wrong: the trigger-order dialog shows Arcane
  Denial's two delayed triggers as the same card text (only one carries
  "About" the other player), and the number prompt does not say it counts
  cards to draw.
- **Review (Claude Sonnet 5.5, 17.12.2026) — what the author got wrong.**
  The engine and the reader held; the gaps were in the tests and the
  words. The card tests played each sentence's main line but not its
  edges: that a delayed draw comes once, that a target gone before
  resolution leaves nobody drawing (CR 608.2b), that a spell cast in an
  upkeep waits for the next turn's, that a countered copy and a spell under
  another player's control still name their controller, the exact third
  cast and a cast that has not resolved, and a creature spell countered
  under its cast trigger. The docs claimed the copy case before a test held
  it, cited CR 603.7c (an ability that refers to an object) where 603.7a
  (creating the delayed ability) applies, and said the two new cards "join
  in the same revision" as if they were gated. The author ran the card
  tests but not clippy on their crate, and `to_vec` on a borrowed list
  stopped the gate. And a filter that reads which units paid made the
  engine's pool order a rules matter (`observed-faults.md` #86), which
  nobody had to decide before.

## 2026-12-17 — Lion Sash: a permanent card, and a fix left in the reader

- **A reader fix that leaves a card's file stale is half a fix.** Lion
  Sash's counter went on the card it had just exiled. The reader had
  stopped writing that on 06.12. (Nurturing Pixie's source-counter rule),
  and its commit named the eight pool cards it moved; all eight were
  `Generated` without a test, which no targeted codegen mode rewrites, so
  the files kept the old reading and a player found it eleven days later
  (reports 01a26eb2, 01a26444). A card test is what lets
  `codegen --promote-generated` rewrite such a card through the current
  reader; the other seven wait for the next full run, each with a legacy
  copy.
- **`Permanent` means two things in a script.** On the battlefield every
  object is a permanent, so it asks nothing; in a card zone it is a
  permanent card (CR 110.4a), one of six types. `filter_expr_in_zone` knew
  that, but the "this way" counts answered `Card | Permanent` with
  `Filter::Any` before they asked it, so "if it was a permanent card" grew
  the Sash for an instant too. One helper (`valid_is_unrestricted`,
  `this_way_filter_ref`) now decides for every such count that knows
  whether its cards are cards or permanents. The `Card | Permanent`
  shortcuts left elsewhere read battlefield objects (cast triggers,
  sacrifices, enter replacements).
- **Measure a rule by the output it moves.** `transcode-report --dump`
  writes the reader's output for every script read in full; two dumps
  diffed named Lion Sash as the one script of 27,621 whose output the rule
  moves, where `--list-read` would have shown no change at all.
- **The legacy copy comes from the file, not from the reader before the
  fix.** The promoted diff is everything the current reader changes in the
  card (here the counter's recipient as well as the filter), and the record
  played the file.
- **Review (Claude Sonnet 5.5, 17.12.2026) — what the author got wrong.**
  No defect in the card, the legacy copy or the reader. The tests played
  two of the six permanent types (a land and a creature), so a union that
  lost a member would have passed; and they left out a kindred instant (a
  card with a type besides instant that is still no permanent card), a
  target gone before resolution, Reconfigure's sorcery speed, unattaching,
  and a second counter on the equipped creature. When a sentence names a
  class of cards, play every member and the nearest non-member.

## 2026-12-17 — The pool regenerated over Card-Forge 2e249914d01

- **Split a regeneration by cause before reading it.** The run was done
  three ways:
  1. a dump of the reader over the old corpus (`transcode-report --dump`);
  2. the same over the new corpus;
  3. `pool-dump` before and after the run, hashed per card.
  Every changed card then had one explanation. Of 96 rewritten files, 9
  changed only in coverage, 1 only in its printing, 20 only in source
  text, 1 (Dodecapod) only in its hold-back reason, and 65 in play: 7 counter lines, 2 completed stubs, 2 new stubs,
  2 upstream fixes and 52 files that predated reader rules. `codegen
  --check` had listed 103 stale files for weeks, and that list was the
  real size of the run.
- **A respelled script is a regression waiting for the next run.**
  Upstream rewrote seven pool scripts in November, and the reader read
  none of the new spellings, so the run would have turned seven playable
  cards into stubs. Five were cheap: an AI-hint key, `ThisTargetedPlayer`,
  `DB$ EndOfTurn`, a reflexive trigger's remembered phase player, and the
  attacking player. A reader test that reads both spellings and holds
  their outputs equal (`tests/respellings.rs`) is the test that fits.
  Two (Not Dead After All, Reality Scramble) became stubs.
- **A held stub without a reason is undone by the next run.** Mesmeric
  Fiend's stub hid a reader bug: a field `Effect::RevealHand` does not
  have, so the completed card never compiled. Dodecapod's stub hid a
  `validate` lint gap. Only the `// Held back:` marker survives a full
  run; prose in a doc does not.
- **A legacy copy is a file, not a reader's idea of it.** Seventy-three copies
  (65 after the review) were too many to type. `xtask legacy-copy --from <commit>` copies each
  file from git below a module comment and keeps the rows in order.
- **Review (Claude Sonnet 5.5, four reviewers, 17.12.2026).** The
  reviewers read the 17 newly full cards (one checked against Scryfall,
  the rest against their validated headers), every changed card, the
  reader fixes and the legacy-copy tool. Nothing new was wrong in the
  cards; the reader review narrowed the reflexive-trigger respelling to
  bodies that read it, and the tool now refuses a `ROWS` row it cannot
  read back. Seven regenerated cards were worse than their files:
  - Lazav: every player exiles from their own graveyard.
  - Yuna's Decision and Warren Weirding: a sacrificed token no longer
    counts.
  
  The nontoken reading comes from the reader's assumption that `Card.<type>` on
  the battlefield excludes tokens. That holds for "a creature card is put into
  a graveyard this way" and not for "if you do" or "a Goblin is sacrificed
  this way". These three keep their files; the reader reads them right since
  23.12.2026 (`docs/generated-held-back.md`). Four imprint cards (Isochron Scepter,
  Soul Foundry, Spellbinder, Prototype Portal) would nest one `MayDo` in
  another and ask "may" twice; they keep their files too.
- **A card test at the default house rules plays revision 0.** Every
  `Duel` and `lk::game` without `house_rules` plays the legacy copy of a
  card a later revision changed, so the changed cards' own tests passed
  while reading only the old definitions. Demoralize's test read the
  `CANT_BLOCK` keyword the new definition no longer grants. The five
  changed `Implemented` cards' tests now play both revisions
  (`lk::game_at`).

## 2026-12-19 — Seven cards for an Esika deck

Claude Opus 5.5 wrote Anzrag, the Quake-Mole; Athreos, God of Passage;
Athreos, Shroud-Veiled; Beseech the Mirror; Chromatic Orrery; Keranos, God
of Storms; and Nylea, Keen-Eyed by hand.

- **The reader refuses each of them at one sentence.** `transcode-report
  --scripts <a folder with only these scripts>` names it in a second:
  `ManaConvert`, `ChangeZone.ExileFaceDown`, `Dig.DestZone2Optional`,
  `Drawn.Static`, the opponent as `UnlessPayer$`, the hidden "must be
  blocked" keyword and the last-known coin counter. The cards take over
  nothing the reader could write; the next section teaches it.
- **"Reveal the first card you draw" is no trigger.** Written as one it
  would wait on the stack, could be countered, and would miss a card that
  left the hand meanwhile. The static reveals in the draw itself, and only
  "whenever you reveal …" uses the stack.
- **A cap on "that spell's mana value" belongs to the cast, not to a filter
  on the card.** A face-down card has no characteristics to filter
  (CR 406.3a), and a split card's halves each have their own mana value.
- **The log reads a resolution after it is over.** A card exiled face down
  and put into a hand in one resolution is face up again by the time the
  game log names it, so an opponent was told what Beseech the Mirror found.
  The review (Claude Sonnet 5.5) asked for the test that showed it; the
  engine now records who knows the card before it moves.
- **A choice of none is how a move is mandatory.** `ChooseCardEx` with
  `max: Amount::Fixed(0)` and a `not_chosen_movement` moves every match
  without a question (Nylea's creature goes to the hand unasked).

## 2026-12-19 — The reader learns the seven Esika cards' sentences

Claude Opus 5.5 taught the reader the sentence each of the seven was
refused at, and completed Replenish (rules revision 5).

- **Ask the reader before believing a Partial.** Replenish had said since
  the Destiny batch that Auras cannot come back attached. The engine has
  asked for their hosts since the reanimation wave, entering together since
  revision 1, and the reader read the whole card. The card was a filter
  away: `transcode-report --scripts <a folder with only this script>` says
  so in a second, and `codegen --complete-partial` writes it.
- **A hold names the day it was true.** Eiganjo Dynastorian // Replenish was
  held because an Aura could enchant what returned with it. Revision 1 closed
  that gap and left the hold. Play the example a hold gives whenever its
  mechanic is touched.
- **A pinned refusal says what it protects.** Three reader tests refused
  "must be blocked if able" so that nobody read it as a Lure. By then the
  modifier for it existed, and a `K:` line already used it; the refusals kept
  twelve cards out.
- **One script line can be several abilities.** The reference writes the
  first-draw reveal and its "whenever you reveal" sentences as one trigger
  line. The reader rewrites each "whenever" into a trigger line of a mode of
  its own and sends it back through `triggered`, so its effect, targets and
  conditions come through the one reader instead of a copy of it.
- **Two dumps, after every rule.** `transcode-report --dump` before and
  after, diffed by script: 24 new blocks, no changed one. A rule that also
  moves a script that was already read is a card that will play differently.
- **A hand-written card is the test of the reader that comes after it.**
  `codegen --reclaim` put the reader's own version of all seven in the hand
  versions' place in a scratch checkout, and their card tests passed. The
  hand files stay.
- **Payloads from an archive are not the live ones.** The seven cards' tables
  had been generated offline, and eighteen cards came out with the wrong
  rarity (`generated_sides.rs`). Regenerate tables once Scryfall answers.
- **A card read in full may still be the first to play its parts together.**
  Hoarding Broodlord's two effects existed and compiled, and its card test
  failed three ways: the "you may play it" permission looked for a link only
  face-up exile writes, and a land exiled face down was offered and then
  refused, because the offer read the face its player may look at and the
  play read the blank one. Both are engine fixes with a rule test. A
  generated card without a test would have shipped them.

### 20.12.2026 — Eight cards, review of linked choices

- Test an activation restriction with an ability any player can activate
  in both directions. The original filter checked the permanent's controller
  and let the wrong player through.
- A union for preliminary cast legality is insufficient. Try a target that
  works only with a gift and a creature land that works only without it.
  The original wizard let a player choose a branch with no legal target.
- For an intervening condition, remove the last matching object in response.
  Check the non-resolution event. The original test checked only where the
  cards ended up and missed a spuriously resolving trigger.

## 2026-12-22 — "When you do" and loops over captured objects

- **A count can stand for one.** The reference creates a reflexive trigger
  `TriggerAmount$` times and divides by what the line makes, so that "create
  two …. When you do" comes out at one. The number alone does not say "when"
  or "whenever": the reader asks the number and the printed words, and refuses
  where they disagree or the amount is open.
- **"When you do" needs the deed.** `ReflexiveWhen::Always` fires even where
  the instruction did nothing. After tokens, remember them
  (`TriggerRemember::EachCreatedToken` arms nothing when there are none);
  after a counter, capture the instruction and ask `RememberedCount`. Play it
  with the source gone.
- **A loop's current object has two names.** With `UseImprinted$ True` it is
  `Imprinted` and `Remembered` is still the whole set; without it the two are
  one word. `EventPlayer` is the controller from before it left, never the
  owner.
- **A script can lack a printed word.** Soul of Emancipation's says "nonland
  permanent" where the card says "other": the reader read it faithfully and
  the card would be wrong. Compare each new read with the Oracle text, clause
  by clause.

## 2026-12-22 — Three reader lanes merged into one

- **Two lanes read one sentence, and the first asked wins.** "If exactly one
  creature is attacking" and "for each counter on this" had a reader in two
  lanes each. No conflict marker shows it: the dump before and after each
  merge does. Compare the corpus after every merge, and the reviewed
  definitions one by one.
- **A second reader can open an older one.** The filter lane let pumps ask an
  older rule that counts the subject's counters; the values lane's own test
  then found the wrong amount. Ask the narrower reader first.
- **Write the name of an effect in full.** `PlayerMaySacrificeN{outcome}` hid
  both names from the test that checks the reader's words against the DSL.
- **A review holds what the reader takes.** 35 of the cards read in full play
  wrong in the engine or in the script. A row in `data/held-back.tsv` keeps
  the next batch from offering them.

## 2026-12-22 — Finished cards that played wrong

- **"Sacrifice it" names who does it.** `Effect::SacrificeEvent` has whoever
  controls the permanent sacrifice it. A delayed "sacrifice it" is its own
  controller's to do, and only while they control the permanent (CR 701.21a):
  write `Effect::SacrificeObject { target: TargetSpec::EventObject }`.
- **Quotation marks change whose ability it is.** "It has 'At the beginning of
  the end step, sacrifice this token'" is the token's: whoever controls it
  sacrifices it, and a copy of the token has it (CR 707.9a). The script says
  `AtEOTTrig$` for it, but one card has the same parameter for a delayed
  "sacrifice it at the beginning of your next end step". Read the quotation
  marks, and refuse the parameter without them.
- **One printed "you may" is one question.** The script can say it twice, as
  `OptionalDecider$` on the trigger and as `Optional$` on its line. 24 finished
  cards asked twice, and no test noticed, because saying yes to everything
  works. Count the questions in the test.
- **"Card" in a condition leaves tokens out, no other word does.** "If a
  creature card is put into a graveyard this way" and "if a Goblin is
  sacrificed this way" are the same `Card.<type>` in the script (CR 111.6).
- **"A Dinosaur card" need not be a creature.** The script says
  `Creature.Dinosaur` for *Priest of the Wakening Sun*'s reveal, and Crib Swap
  is a Dinosaur card in a hand (CR 308.2, 702.73a). The printed noun decides.
- **"Dies this way" is not "is destroyed this way".** `RememberLKI$` on a
  `Destroy` remembers the creature that was exiled instead as well (Rest in
  Peace), and Kalitas, Bloodchief of Ghet made a Vampire of it. Play such a card
  once with Rest in Peace on the table.
- **Read the sentence without its reminder text.** "(… cards in their
  graveyards is a crime.)" made every player exile a card for *Lazav, Familiar
  Stranger*.
- **Take the permanent away in the test.** Every one of the first fourteen had
  a green test, because the ability's controller still had the permanent. The
  shared shape (`card_tests/auto/misc/delayed_sacrifice.rs`) lets an opponent
  take it first.
- **Where the script leaves a printed word out, the card is written by hand.**
  "In a random order", "you control", "nontoken" and a missing "you may" are
  one word each and no reader rule; the header says which word it is.
- **One parameter, two permissions.** `MayPlay$` stands for "you may cast" and
  for "you may play". Only the sentence tells them apart, and it matters for a
  card with a land on its other face.

## 2026-12-22 — Four sentences for old sets, engine and reader only

"Do this only once each turn", "put into a graveyard from anywhere", "dealt
damage to you this turn" and "exile that card", without a card admitted.

- **"Do this only once each turn" counts what was done.** The ability triggers
  until its action was taken, not until it triggered once: a "no", a countered
  ability and a new controller each leave the action to take (CR 603.2h). A
  test that only says "yes" cannot tell the two readings apart.
- **A token leaves by two ways.** A destroyed token and one a state-based
  action puts into the graveyard reach the trigger collection in different
  states, and the mutation "a token there has no trigger" survived until the
  test killed the token both ways.
- **Freeze the incarnation the event made, not the one there is now.** One
  instruction can mill a land and return it. The trigger is collected after
  both, and "that card" is then the one that was milled, which no longer
  exists; the version is counted back from the moves made since.
- **After an exile the event's object is the card in exile.** So "a copy of
  that card" (Myrkul) reads, and "a copy of that creature" (Nightmare Shepherd,
  Brenard) does not: they differ when a copy of another creature died. Which
  noun is printed decides (`docs/observed-faults.md` 91).
- **Three pinned refusals were only old limits.** Two said "no such trigger
  yet" and one "only this creature exiles itself". A new trigger should make
  such a test fail; read what it protects, then replace it with what is still
  refused.
- **A name twice is not two abilities.** A script lists a granted trigger's
  body under `AddAbility$` too so that it can reach it (Decaying Soil). Read
  literally that is a second, activated ability no one printed.

## 2026-12-23 — The second bundle: entering together, and what a check can't see

- **"Together" has more than one door.** `MoveAndModify` with a whole zone,
  the same with several targets and `GraveyardToBattlefield` each moved their
  cards in a loop of their own. After fixing one, search every `move_object`
  onto the battlefield for a loop around it.
- **A question that seems idle may decide a timestamp.** The order of entry
  was left out where no arrival had a choice, and that was wrong for two
  static abilities (CR 613.7) and for an Aura that has to choose its host.
  Name every case that can matter before a question goes, each with a test.
- **A third card hid the missing question.** The test for the order of two
  static abilities had a tapland beside them, and only the tapland made the
  engine ask. Test a rule with nothing on the board that it does not need.
- **An expectation about old behaviour is a claim too.** "Below revision 6 a
  copy could take the other card" was written into the protocol from reading
  the code. The test at revision 5 said no: earlier arrivals of an event were
  left out for copies already, and only an Aura could take one.
- **"Another" needs an answer even after the first card has moved.** Blood for
  Bones reads as two returns, and the first card has left the graveyard by
  then, unless it could not enter the battlefield (Grafdigger's Cage).
- **A new way to say a count has to be taught to `validate`.** It compares
  "up to X target" with the source and knew no `up_to_amount`, so 14 right
  cards came out as wrong ones.
## 2026-12-22 — Filter words, hand sizes and counted powers, reader only

States of a permanent as filters, a player with shroud, maximum hand sizes as
numbers and powers from any amount, without a card admitted.

- **A new filter can open a rule nobody asked for.** `cmcEven` was written for
  "destroy each creature with even mana value" and at once a ban on casting
  even spells read too. That ban is asked before X is chosen, so it would stop
  too much or too little. Compare every newly read card with its text, not
  only the cards the piece was written for.
- **"Dies" asks a creature that is gone.** Attacking had a memory of its
  departure and blocking had none, so "a blocking creature dies" never
  matched. A filter used in a leaves trigger needs its last known answer.
- **A helper that moves a card behind the engine collects no trigger.** The
  test failed and the engine was right: the creature had been moved while a
  player already held priority. Let a card of the test do it.
- **A loop over the opponents is not "each opponent".** Reading a sacrifice as
  `RepeatEach` lets the second opponent see what the first one lost.

## 2026-12-22 — Teamwork N, reader only

- **A new cost may be an old one with another price.** Teamwork is the optional
  additional cost of its face, so its condition, its flash and its "both
  instead" were there; new were the price itself, two watchers and the words.
  The reader rewrites the script's own words into the older ones once, on
  faces with the keyword, and no reader behind it learned a word.
- **The question carries the number, not its reason.** A new `ChoicePrompt`
  cannot be sent to older clients. The plain tap with a stated total says all,
  if client, seats and house AI read the total.
- **A creature named for a cost can still be a mana source.** Creatures are
  named before the mana is made (CR 601.2b, 601.2g), so the payment window has
  to leave out the mana abilities that would tap them.

## 2026-12-22 — Numbers an event carries, reader only

- **One script line may say one sentence twice.** "If you control at least five
  other Forests" is written as six when it triggers and five others when it
  resolves. Read apart, both halves were refused; put together before reading,
  they are one intervening "if" the engine already had.
- **"While" beside "whenever" is no "if".** "Whenever this creature attacks
  while you control another …" is asked at the event and not again on
  resolution (CR 603.4), so it goes into the trigger's own filter.
- **A fact about the whole game is kept only for who asks.** Written down for
  everybody it would change every replay hash.
## 2026-12-22 — Cards without a script, and an emerge that is given

The Noble Serpent, Xeketh, Revenist Faithful and Ratonhnhaké꞉ton written from
their Oracle text, and what they needed from the engine.

- **A way to cast can come twice.** Xeketh gives Elder Deep-Fiend emerge at
  its mana cost beside the emerge it prints (CR 702.119a), and a player may
  want either: two generic mana less or two blue ones less. Every place that
  looked for "the emerge way" by its kind alone took the first of the two:
  the wizard's price, the client's chooser, its payment and its answer to the
  engine's question. The engine keeps the chosen cost with the option; the
  client matches kind and price (`castmodes::way_at_price`), because the
  question carries no more than those two.
- **The giver may be the creature sacrificed.** The way was announced while
  it stood there (CR 601.2b), so the cost stays with the cast and is not
  looked up again when it is paid.
- **"It emerged" and "it hasn't dealt damage yet" are facts of an object, not
  of a turn.** Both are riders that a zone change drops (CR 400.7), written
  only when a card of the game asks, so that every other game keeps its
  hashes. A static ability that reads such a fact needs
  `invalidate_projections` where the fact is written; nothing else tells the
  layers that it changed.
- **A test that stays green under the fault it names tests nothing.** The
  first "blinked creatures did not emerge" looked at the board before the
  trigger could have gone on the stack, and passed with the rider left on. One
  more action after the move made it fail.
- **A missing script can be a missing letter.** The scripts type
  Ratonhnhaké꞉ton with an ordinary colon and "All Good Things..." with spaced
  dots. `ScriptLookup` now asks for the typed name when the printed one is
  not in the index. Compare the names under a loose fold before writing a
  card by hand.
- **The ledger keeps a name's first spelling until it is told.** Both Nauctis
  cards were assigned under the names of their first preview. `ledger
  --corpus` with a two-line list renames the rows; index and constant stay,
  so `THE_IGNOBLE_SERPENT` is The Noble Serpent for good.

## 2026-12-23 — "Look at" and "reveal" are different promises

- **`Reveal$ True` does not always mean "reveal the top cards".** On Astor,
  Bearer of Blades, Forging the Anchor and Kamahl's Druidic Vow the script says
  it of a look; the card shows only what is picked. Read as written it gave
  hidden cards away to the whole table, and the card test passed, because it
  asked where the cards went and not who saw them. The Oracle text decides.
- **Test hidden information from the other seat.** Ask that seat's view and
  its log (`baylee-gamehost`, `view/tests/revealed.rs`) at the moment of the
  choice and afterwards, and once with nothing taken.

## 2026-12-23 — The newest sets: piles, exact damage and cards written by hand

- **Face down is an id, not a flag.** A pile the chooser may not see has to
  reach them without a name, an order or an index that gives a card away. Ids
  that name no object do this for the client, a seat and the house AI at once;
  a flag beside the real ids would have to be honoured in three places.
- **An AI that counts a hidden pile needs a price for a card it cannot see.**
  With none it took every face-up card over three hidden ones. The price is a
  constant of the unseen, not a look at the card.
- **"Was dealt exactly 2 of that damage" counts events, not rows.** The journal
  has a row for each recipient. One instruction may write several with counters,
  life and speed between them, and a combat step is one event for all sources
  together (CR 510.2).
- **Damage is not "a spell or ability causes you to lose life".** CR 120.3a
  makes the loss a result of the damage and CR 119.3 names spells and abilities
  apart from it. Read both before a card with either sentence is written.
- **The batch command admits only what the reader reads.** A card written by
  hand is a file in its place and a name in `data/card-pool.txt`, then
  `codegen --registry` and `codegen --tables`.
- **A remembered player outlives the question.** "An opponent with the highest
  number" is a choice among those the comparison recorded, and "that much
  damage" is the number they share: added up over the tied players it doubles.

## 2026-12-23 — The third bundle: eight lanes in one reader

- **Compare the union, not the lanes.** Each lane's reader was right about its
  own cards. What a review signs is a definition, so the merged reader dumps
  the corpus once and every reviewed card is compared with the definition its
  review saw. A card that reads differently is named with its cause or held.
- **A reader that writes a type has to be compiled once.** `CopyTie` and
  `TappedMana` were read, tested and reviewed, and no generated card compiled:
  the prelude did not export them. Reader tests compare text. Compile one card
  file for each new type.
- **`xtask batch` refuses a name that stands in `data/held-back.tsv`.** One
  such name stops the whole list before a card is written. Take the row out
  with the review that lifts it, not at the admission.
- **Teach `validate` a new offer in the commit that adds it.** Thirty correct
  cards were reported as "you may, and the code never asks", because the
  effect that asks was new to the check.
- **Pins are recounted after a merge, never added up.** Two lanes that each
  add one variant to 130 both write 131.

## 2026-12-23 — The newest sets, second part: tokens instead of tokens

- **An instruction that has to ask in its middle can be taken back whole.** Many
  instructions create tokens and none stops halfway. Carrying one out, putting
  the state back and carrying it out again with the answer gives every one of
  them the offer without a change to any; the player is asked about the board
  as it was before.
- **What replaces a copy is no copy.** A token created instead of one took the
  haste and the sacrifice of the copy's exceptions, because the list of what was
  created was read as the list of the copies.
- **A refusal needs a sentence that would be read without the change.** A test
  that "`Aura.AttachedTo Player` is refused" passed while the catalogue of the
  test knew no Aura at all. Assert the plain `Aura` too.
- **Script counts get their condition in one place.** "The first time each turn"
  is `EQ0` on a count; the reader of conditions had the amount in two dialects
  and not in the third.
- **A word without a rule still has a page.** "Perpetually" is digital-only: no
  Comprehensive Rule names it, so its meaning is quoted from where it is
  documented and the doc says so.
- **What is one event is recorded, not guessed.** "Dealt exactly 2" took the
  damage rows before it for the same event as long as only life and counters lay
  between. Two instructions of one spell look the same there. The journal marks
  damage dealt together (`same_damage`); ask it.
- **A rule kept from the exact path is a rule lost.** Doubling the loss before
  the prohibitions are asked let damage change a life total that can't change.
  Double first, then ask everything a loss is asked.

## 2026-12-22 — Cards off the top of a library, exiled face down

- **Exiled face down is two rights, not one.** Who may look and who may play
  are printed apart, and in one card they are different people (Vulcan
  Mind-Meld). The exile names the looker, the permission names the player; a
  script that grants neither look nor "no one looks" is short and is refused.
- **A blank card is "noncreature".** "You may cast a Hero or noncreature spell
  from among cards exiled with it" asked of the face-down object lets every
  hidden creature through and stops every hidden Hero. The filter has to see
  the card, and only for a player who may look at it, or the list of offers
  tells what is hidden.
- **Script and card disagree on "any color" and "any type".** Colorless is a
  type and not a color (CR 106.1b); the card's word decides.
- **"The greatest number a player discarded" is counted per player from what
  was discarded**, not from hand sizes: a card replaced into exile was
  discarded, and the count of one player is never the sum.
- **"If you don't" also follows what could not be done.** The other half of
  "you may …; if you don't, …" happens on a no and where the option was never
  possible (CR 608.2d), so the offer is dropped and the rest still runs.
- **An Aura that was found and has nothing to enchant is still a found card.**
  "You may put it onto the battlefield. If you don't, put it into your hand"
  is two moves: the second takes whatever is still in the library.
- **An opponent splits what you found against you.** The house AI valued the
  cards with its own lands in play; the lands that count are those of the
  player who searched.
- **Two targets that share a creature type are offered together.** A card
  without a partner is no target at all, and a changeling is everyone's.
- **A later reader can take over an older card.** A rule that only runs where
  the chain was refused still changes a card whose trigger-level reader comes
  after the chain (Herald of Amity). "Nothing lost" is not enough: compare the
  bodies.

## 2026-12-24 — Two cards as old as their scripts

- **A generated card is as old as the script it was read from.** Aggressive
  Sabotage aimed at an opponent only and Covetous Elegy made untapped Treasures,
  because the scripts said so when the cards were written. The scripts were
  corrected later, and nothing tells a finished card about that. The reader was
  right: `codegen --promote-generated` with the new scripts gave both. Before a
  reader is changed for a wrong card, read today's script.
- **An untested generated card is a claim nobody has checked.** Both faults show
  in the first test that plays the printed sentence.
- **"Each player chooses …, then sacrifices the rest" is two steps, not a loop.**
  Seven cards sacrificed or destroyed one player's rest before the next player was
  asked. The board after it looked right in every simple test. A creature borrowed
  from the second player showed it: with its keeper gone it was home before they
  chose, and they had to give it up. Assert at the second question that nothing has
  left yet.
- **Review (Claude Sonnet, 24.12.2026).** It read both cards, their legacy copies and
  their tests. It confirmed Aggressive Sabotage, the copies and the tests, and found the
  order of the sacrifices in Covetous Elegy, which the author had seen and left. The test
  it asked for, a creature that watches deaths and leaves early, passes in both forms;
  the borrowed creature is the one that fails.

## 2026-12-29 — "Target creature" that was only one's own

- **A target that is too narrow is a fault nobody reports.** Eleven cards let their
  controller choose only among their own permanents where the card prints "target
  creature" or "target noncreature artifact". The offer looks complete and nothing
  is refused: what is missing is missing from the list. The scripts they were read
  from said so.
- **The pool is checked by the line, not by the card.** `whose_targets` (`crates/cards`)
  holds every target that must be the player's or an opponent's against the printed
  line of its ability, and there against what stands behind "target". Asked of the
  whole card it would miss four of the eleven, which say "you control" or "your
  graveyard" of something else. Each target needs a word of its own: "earthbend" or
  "your graveyard" in a line speaks for one target and not for the next one.
- **What a definition may name grew, so ask who aims.** Epic Fight could now double an
  opponent's creature, and the house did: its reader took a number that is not on the
  card for zero and saw no side (house generation 40). A wider target is played by the
  house, with its creature and without, before the card is done.
- **A keyword can mean "you control" without printing it.** Earthbend, equip,
  reconfigure and soulshift do. They stand in `MEANT` with their rule; a card name
  never does.
- **Eleven cards and ten scripts.** Ten scripts still say "you control", and the reader
  corrects them. The eleventh, A Good Day to Die, had been put right in the reference
  the same morning, so reading it again was enough. The reader had missed it: the
  script describes the line in two halves, and half a line shares too few words with
  the whole. A description that stands in one printed line word for word names it now.
- **An empty diff is the wrong proof while the pool is behind.** The reference moves
  daily, and a full `codegen` changed 46 other cards before this fix as after it. What
  a change to the reader does is the difference between two generated trees, before
  and after, from one reference: here the eleven cards and nothing else. The second
  run of `codegen` still moves the compiled tables, the third is the one that rests.
- **The reader corrects such a script** (`scriptgen::as_printed`): it takes the word out
  where the card's own line has none for it. A script's description of the line can
  carry the same mistake (Dueling Coach), so it only leads to the line.
- **A card test plays revision 0 unless it or the run says otherwise.** At `Duel`'s and
  `lk::game`'s default (`BAYLEE_TEST_RULES_REVISION`, or 0) a fixed card is still
  the old one. A test of a fix names `RULES_REVISION`.
- **An attacking creature is not always one's own.** "Target attacking creature" on a
  card that triggers when its player attacks differs from "you control" only where a
  teammate attacks too, so its test plays a team (`lk::team_game_at`).

## 2026-12-29 — What a creature was given, asked after it died

- **"Until its source leaves" ends before the question is asked.** The triggers are
  collected after the move, and by then the grant that made the creature say "when
  this dies" is gone. Whatever a departure ends has to be kept until that departure
  has been read, with the last event it stood for (`trigger/ended_grants.rs`).
- **Look for the way a grant ends, not for the card.** One fault had six ways in: the
  source leaves, the giver left earlier, a counter goes with the creature, a condition
  stops being true, a soulbond pair breaks, "triggers an additional time" dies with
  its board. Each has a test in `mechanics_tests/granted_last_words.rs`.
- **A test at two revisions names what changed.** `now_and_before` plays one board at 7
  and at the current revision and compares both numbers. A case that is equal at both
  is worth keeping as well: it says what was right already (granted undying, a
  creature that died as a copy).
- **Card tests forced to a revision fail for two reasons.** With
  `BAYLEE_TEST_RULES_REVISION=8` a test of old behaviour fails because it is old.
  Compare the failures at the revision before with those at this one, then run the
  shared ones without the override.
