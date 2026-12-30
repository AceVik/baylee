# Set progress — 2026-10-04

## Planechase (2009, ohop)

The registry holds all forty planes. Each has a play test. The reader
supplies the 39 complete planes in the [planar deck](../cards.md#planes).

Glimmervoid Basin is `Partial`. Chaos gives each player except the target
creature's controller a copy of that creature. The cast trigger still needs
to copy the spell for each other legal target and let the caster order
those copies on the stack (CR 707.10d). The plane stays out of the deck.

## Finished cards played as printed — 2026-12-23

Faults `oracle-check` found in cards that were finished. The reader has each
rule now, except where a card is hand-owned. Games below rules revision 6 keep
the old definitions.

- **Another target, the others, may draw**: Immovable Rod; Jirina Kudro;
  Martha Jones; Skeletal Swarming; Solemn Simulacrum; Torch Courier.
- **A gain without a printed end stays**: Blastoneuron; Cabaretti
  Confluence; Chrome Dome; Cogwork Assembler; Depthshaker Titan; Determined
  Iteration; Dominion Infiltration; Emperor of Bones; Feldon of the Third
  Path; Felhide Spiritbinder; Flameshadow Conjuring; Hate Mirage; Helm of the
  Host; Inalla, Archmage Ritualist; Jaxis, the Troublemaker; Kindred Charge;
  Mirror March; Molten Echoes; Orthion, Hero of Lavabrink; Rionya, Fire
  Dancer; Saheeli Rai; Saheeli, the Sun's Brilliance; Tempestra, Dame of
  Games; Venser, Fervent Forger. Emperor of Bones and Depthshaker Titan also
  sacrifice only what their controller controls, and the Titan every target
  instead of the first.
- **"May search" is asked first** (`MayDo`, `MayDoFor`): 70,000 Light-Years
  from Home; Arcum Dagsson; Assassin's Trophy; Avengers Disassembled; Boldwyr
  Heavyweights; Borderland Explorer; Boseiju, Who Endures; Charitable Levy;
  Cleansing Wildfire; Courier of Comestibles; Demolition Field; Dune Mover;
  Flagstones of Trokair; Flamekin Harbinger; General Tazri; Geomancer's
  Gambit; Ghost Quarter; Guidelight Pathmaker; Jungle Wayfinder; Myr
  Kinsmith; Noble Benefactor; Oath of Lieges; Old Thrush; Old-Growth Dryads;
  One with Nature; Price of Freedom; Primeval Titan; Ranger-Captain of Eos;
  Recruiter of the Guard; Sandworm; Sift Through Sands; Spellseeker; Veteran
  Explorer; Volatile Fault; White Orchid Phantom; Yavimaya Granger.
  Charitable Levy, Dune Mover and Myr Kinsmith have no old copy: no released
  build knows them.
- **"Goblin creature" is a creature, "you control" is yours**: Avengers
  Quinjet; Cloud, Ex-SOLDIER; Dusk Legion Sergeant; Earth King's Lieutenant;
  Enduring Sliver; Firewake Sliver; Gallifrey Stands; Gisa and Geralf;
  Griffin Rider; Henry Wu, InGen Geneticist; Highland Berserker; Intrepid
  Paleontologist; Jandor, Fortuned Traveler; Joraga Bard; Kazuul Warlord;
  Lowland Oaf; Orchard Warden; Origin of the Avengers; Psionic Sliver; Rivaz
  of the Claw; Seascape Aerialist; Streambed Aquitects; Tomb Tyrant; Urge to
  Feed; Uugguu, the Omniplasm; Village Cannibals; Zuberi, Golden Feather.
  Lowland Oaf also sacrifices only what its controller controls.
- **"Tap any number" taps every one chosen**: Devout Invocation; Guild Summit;
  Harmony of Nature; Jaddi Lifestrider; Ledev Champion; Marshaling the Troops;
  Minas Tirith Garrison; Orphans of the Wheat; Plargg, Dean of Chaos; Siege
  Striker; Urge to Feed.

`card_tests/auto/misc/pool_rules_revision_6` plays each kind through its whole
list at both revisions. A card found later goes into the list of its kind.

## Scope and evidence

Use first-printing Oracle identities from the generated set index, then read
**every corresponding card file's coverage declaration**. Current print-set
headers are reprints and cannot inventory an original set. A passing cast-only
smoke test is not proof that a card's rules text works. `Implemented` is a
maintainer claim; behavioral tests and remaining Oracle clauses still need review.

The earlier feedback handoff's "seven Alpha Partials" tracked only seven cards
whose cast-only tests were backfilled, not the entire set. Its subsequent "one
remaining" claim was incorrect. This complete inventory supersedes those counts.

## The fourth bundle of the reader lanes — 2026-12-23

- **245 cards enter.** 45 of them are played in a card test of their own, 15 of
  those written by hand. The other 200 are the reader's, and the sweeps over
  the whole pool play them. A review compared each definition with its Oracle
  text, and `xtask oracle-check` asked once more for every printed word no part
  of a definition answers.
- **20 stubs and 4 cards played in part are complete** from rules revision 6
  (`docs/protocol.md` names them). Each is played in its own test.
- **What the reviews hold back** has its cause in `data/held-back.tsv` under
  "Fourth bundle" and "Newest sets".
- The union of the lanes was read over the whole corpus after each group of
  merges and compared with the reading before it: no script was lost, and no
  finished card reads differently without a decision.
- The reader takes 29,713 of 34,491 scripts in full, 29,472 before. A card
  that reads and has had no review stays out of the pool.
- `xtask validate`: 29,440 of 29,790 cards finished, 2,753 of them
  hand-owned and 26,687 machine-owned; 350 stubs.

## The third bundle of the reader lanes — 2026-12-23

- **904 cards enter**, read by the lanes for triggers, targets, statics,
  values, effects, zones, filters and the newest sets, eleven of them written
  by hand with a played test each. A review compared each definition with its
  Oracle text clause by clause, and `xtask oracle-check` asked once more for
  every printed word no part of a definition answers.
- **41 cards that read in full are held back** by the reviews, with their
  cause (`data/held-back.tsv`, "Third bundle").
- **44 stubs and 24 cards played in part are complete** from rules revision 6
  (`docs/protocol.md` names them). Each is played in its own test.
- The union of the lanes was read over the whole corpus and compared with the
  definitions the reviews had read, card by card: eleven are written
  otherwise, none means anything else.
- The reader takes 29,472 of 34,491 scripts in full, 28,377 before.
- `xtask validate`: 29,175 of 29,545 cards finished, 2,742 of them hand-owned
  and 26,433 machine-owned; 370 stubs.
- 80 more precons are offered, three more of them in training.

## The second bundle of the reader lanes — 2026-12-23

- **276 cards enter**, read by the lanes for zones, statics, values and tools,
  four of them `Implemented` with their tests of the day before. A review
  compared each definition with its Oracle text clause by clause, and `xtask
  oracle-check` asked once more for every printed word no part of a definition
  answers.
- **27 cards that read in full are held back** by the reviews and by that
  check, with their cause (`docs/generated-held-back.md`). Disembowel, Molder,
  Repeal and Reroute, held back the day before, are in: the client previews
  the targets of an X now.
- **27 stubs and 10 cards played in part are complete** from rules revision 6
  (`docs/protocol.md` names them). Each is played in its own test.
- Cards that one instruction moves enter together from rules revision 6, all
  of a zone and several targets alike. Eleven of the new cards and Michelangelo,
  Improviser needed it.
- The reader takes 28,377 of 34,484 scripts in full, 28,027 before.
- `xtask validate`: 28,227 of 28,641 cards finished, 2,751 of them hand-owned
  and 25,476 machine-owned; 414 stubs.
- 38 more precons are offered (439), six more of them in training.

## Finished cards that played wrong — 2026-12-22

- **63 cards play as printed from rules revision 6** and keep their old
  definition below it (`docs/protocol.md` §"Rules revision"): 27 had an
  opponent sacrifice a permanent that opponent had taken, the tokens of four
  lacked the ability to end themselves, six had lost a printed word, 24 asked
  their "you may" twice, *Redcap Melee* did not count a token, and *Timeless
  Witness* was a stub. Each is played at both revisions.
- **The reader writes seven more files as the pool has them.** *Isochron
  Scepter*, *Soul Foundry*, *Spellbinder* and *Prototype Portal* are asked
  once, a sacrificed token counts for *Warren Weirding* and *Yuna's Decision*,
  and *Lazav, Familiar Stranger* exiles one card from one graveyard. A full
  codegen run no longer has to restore them. *Decaying Soil* stays a stub and
  says why (`engine-gap`).
- **Nine cards name one target for each opponent** from rules revision 6. The
  engine asks differently and their definitions are the same; each is played
  at both revisions.
- *Sigarda, Champion of Light*, *Carrion Cruiser*, *Totentanz, Swarm Piper* and
  *Supernatural Rescue* are hand-owned now, because their scripts leave the
  word out.
- *Sarkhan's Dragonfire* joins the pool, hand-owned for the same
  reason. The precon *M19/sarkhan* is complete with it and is offered.
- `xtask validate`, with the 276 cards of the second bundle: 28,229 of 28,642
  cards finished, 2,756 of them hand-owned and 25,473 machine-owned; 413
  stubs.

## Held-back cards and three reader lanes — 2026-12-22

- **89 cards held back until now are in**: every card of
  `data/held-back.tsv` whose cause was fixed. Disembowel, Molder, Repeal and
  Reroute read in full too and stay out, because the client's target preview
  shows nothing for them. Chittering Host, Titania, Gaea Incarnate and
  Ragnarok, Divine Deliverance are shared tokens now, as every other melded
  face is.
- **240 cards enter as `Generated`**, read by three new lanes of the reader
  (`scriptgen/lane_static.rs`, `lane_filter.rs`, `lane_values.rs`) and by
  package 3: 94, 74, 65 and 7. A review compared each definition with its
  Oracle text clause by clause.
- **35 cards that read in full are held back** by that review, 31 for an
  engine gap and 4 because the script says less than the card prints
  (`docs/generated-held-back.md`).
- **4 stubs and 2 cards played in part are complete** from rules revision 6:
  Corpse Harvester, Hunter Sliver, Mischievous Quanar, Temporary Insanity,
  Hakim, Loreweaver and Mwonvuli Ooze. Each is played in its own test.
- The reader takes 28,027 of 34,484 scripts in full, 27,735 before.
- `xtask validate`: 27,924 of 28,365 cards finished, 2,761 of them hand-owned
  and 25,163 machine-owned; 441 stubs.
- 21 more precons are offered.

## Cards played in part, finished by the reader — 2026-12-22

The reader now reads cards that were written by hand with a clause missing.
Its version replaced them from rules revision 6 (Card-Forge d5ae75d13e3).

- **36 cards played in part are complete**: Abeyance, Avenging Druid,
  Bestial Fury, Bone Harvest, Brine Seer, Broken Visage, Cinder Seer, Coral
  Fighters, Corrupting Licid, Dream Cache, Enraging Licid, Ensnare,
  Ferocity, Fugitive Druid, Gliding Licid, Haunting Misery, Ivy Seer,
  Jasmine Seer, Leeching Licid, Mind Maggots, Nightshade Seer, Nurturing
  Licid, Prophecy, Rapid Decay, Repopulate, Reprocess, Rootwater Thief,
  Sacred Guide, Scalding Salamander, Shadow Guildmage, Soldevi Sage,
  Stinging Licid, Tempting Licid, Thwart, Tidal Bore and Transmogrifying
  Licid.
- **1 stub is complete**: Pack Hunt.
- Each plays the clause that was missing in its own test, and all 37 are
  `Implemented`.
- **Two were taken back** after their tests failed: Foreshadow and
  Metalworker (`docs/generated-held-back.md`; Metalworker is finished since
  23.12.2026).
- `xtask validate`, before and after: 27,590 and 27,591 of 28,036 finished,
  2,796 and 2,760 of them hand-owned, 24,794 and 24,831 machine-owned; 446
  and 445 stubs.
- Eight more precons are offered: Aerodoom, Breakdown Enhanced, Replicator
  Enhanced, The Spikes, Radiant's Revenge Enhanced, and the decks of Janosch
  Kühn (1997), Brian Hacker (1998) and Jakub Šlemr (1999).
## The first reader package — 2026-12-22

Five sentence blocks (the greatest power among creatures, noncombat damage,
combat damage to a player or battle, the first such spell each turn, "do this
only once each turn") were taught to the reader. It then read 46 more cards of
Card-Forge d5ae75d13e3 that the pool lacked, and 13 it could already read were
still missing. `validate` counted 28,036 cards before (27,590 finished and 446
stubs) and 28,093 after (27,647 finished and 446 stubs).

- **44 cards admitted** for the new sentences: Chandra's Spitfire, Might Makes
  Right, Tuvasa the Sunlit, Wildfire Elemental, Sevinne, the Chronoclasm,
  Medomai's Prophecy, Primal Empathy, Chandra's Incinerator, Chandra's Pyreling,
  Double Vision, Nykthos Paragon, Donal, Herald of Wings, Historian's Wisdom,
  Riveteers Ascendancy, Aetherblade Agent, Archpriest of Shadows, Attentive
  Skywarden, Beamtown Beatstick, Deeproot Wayfinder, Doomskar Warrior, Furnace
  Reins, Invasion of Kamigawa, Calix, Guided by Fate, Legolas, Counter of Kills,
  Éomer of the Riddermark, Ondu Spiritdancer, Aquatic Alchemist, Virtue of
  Courage, Pantlaza, Sun-Favored, Discreet Retreat, Getaway Glamer, Fear of
  Burning Alive, Niv-Mizzet, Visionary, Psemilla, Meletian Poet, Krile
  Baldesion, Tidus, Yuna's Guardian, High Score, Asgardian Inspiration, Cosmic
  Crucible, Iron Man, Bleeding Edge, Jennifer Walters, Thor, Guardian of
  Midgard, Thorin, Company's Leader and Massacre Girl, Most Wanted.
- **13 cards admitted** that were readable before: Last Chance, Warrior's Oath,
  Sakashima's Student, Dack's Duplicate, Ob Nixilis, Unshackled, Chance for
  Glory, Myrel, Shield of Argive, Malleable Impostor, Nardole, Resourceful
  Cyborg, Synth Infiltrator, Visage Bandit, Deceptive Frostkite and
  Omni-Changeling.
- **10 are `Implemented`**, each with a card test of its own: Might Makes Right,
  Chandra's Spitfire, Deeproot Wayfinder, Tuvasa the Sunlit, Nykthos Paragon,
  Historian's Wisdom, Wildfire Elemental, Furnace Reins, Donal, Herald of Wings,
  and Medomai's Prophecy. The other 47 are `Generated`.
- **2 held back** because they read and would play wrong: Selvala, Heart of the
  Wilds, and Bilbo, Unexpected Adventurer (`docs/generated-held-back.md`).
- Three more precons are offered: M11 Breath of Fire and Red Deck A, M21
  Chandra, Flame's Catalyst.
- **Closed in the engine after the review**, with a test each:
  - Medomai's Prophecy keeps the chosen name when the Saga leaves before the
    named spell: the delayed trigger is made with it.
  - An ability that says "do this only once each turn" does not trigger again
    for the player who has done it (CR 603.2h, rules revision 6), and a new
    controller of the permanent has it to do.
  - Calix, Guided by Fate asks nothing while there is no enchantment to copy,
    and keeps the turn's go.
  - A creature of negative power can have the greatest power (CR 107.1b, rules
    revision 6), for the six new cards that compare with it and for Topple.

## The seven Esika cards' sentences — 2026-12-19

The reader learned the sentences seven hand-written cards were refused at and
now reads 27,649 of 34,484 scripts in full (Card-Forge d5ae75d13e3), 24 more
than before. No script it already read came out differently.

- **Replenish is `Implemented`** (rules revision 5): the reader had read it all
  along, and the engine attaches Auras that return.
- **2 stubs completed**, from revision 5: Rowen, Primitive Etchings.
- **16 cards admitted**:
  - "must be blocked this turn if able": Compelled Duel, Deadly Allure,
    Disturbed Slumber, Elemental Uprising, Emergent Growth, Enlarge,
    Goldenhide Ox, Irresistible Prey, Joraga Invocation, King Harald's
    Revenge, Loathsome Catoblepas, Satyr Piper, Vengeant Earth;
  - a card found face down in exile: Hoarding Broodlord;
  - "unless target opponent has it deal 3 damage to them": Pia's Revolution;
  - a hold that fell: Eiganjo Dynastorian // Replenish.
- All eighteen have a card test of their own and are `Implemented`. Stormtide
  Leviathan is promoted too: its test was there.
- Four more precons are offered: BNG Death's Beginning and Insatiable Hunger,
  ORI Green Deck, THS Blazing Beasts of Myth.
- What stays refused, and why: `docs/generated-held-back.md`.

## Card-Forge 2e249914d01 — the pool regenerated — 2026-12-17

The owner asked on 17.12.2026 to bring the card-script reference up to
date and generate again. Card-Forge moved from bf2e330ee54 (25.11.) to
2e249914d01 (17.12.). In `cardsfolder`, 75 scripts changed and 2 were
added. The reader of this branch carries the Lion Sash fix, the reveal fix and
five respelling fixes, and reads 27,625 of 34,484 scripts in full.
Without them it read 27,621 over the old corpus and 27,620 over the new
one.

A full codegen run rewrote 96 pool files (after the review kept seven
at their old reading), the ability-line table and the script index:

- **65 cards play differently from rules revision 3**, each with a legacy
  copy:
  - 7 counter lines now go on their source (Nurturing Pixie's rule);
  - 2 stubs are read in full (Mesmeric Fiend, Tayam, Luminous Enigma);
  - 2 cards become stubs (Not Dead After All, Reality Scramble: upstream
    respelled them);
  - 2 cards follow upstream fixes (Deepway Navigator, Kishla Skimmer);
  - 52 take reader rules written since their files were generated.
- **9 cards are promoted** to `Implemented` (tests existed, rules
  unchanged); Lux Artillery changes only its pinned printing.
- **20 files change only in source text**, and Dodecapod's only in the
  reason it is held back for.
- **Kept or held back:** Dodecapod stays a held stub. Seven cards keep
  their older reading, because the review found the current reader
  worse, which it no longer is (above, 22.12.2026): Lazav, Familiar Stranger,
  Yuna's Decision and Warren Weirding, and four imprint cards that would
  ask "may" twice (Isochron Scepter, Soul Foundry, Spellbinder, Prototype
  Portal).

The reader then read 15 cards in full that the pool lacked, and `xtask
batch` admitted them as `Generated`:

- Feudkiller's Verdict, Survival Cache, Feast on the Fallen, First
  Response, Fairgrounds Trumpeter;
- Paladin of Atonement, Glorious Enforcer, Sigardian Paladin;
- Ertai's Scorn, Mastermind Plum, Alchemist's Talent;
- Lord Jyscal Guado, Wakka, Devoted Guardian, Lasting Tarfire, Smaug,
  Wicked Worm.

Three more precons are offered: M15 Price of Glory, M19 Eternal Thirst
and WOE Backup Beatdown. Alchemist's Talent is `Implemented`: its card test
plays both its levels at a table of three, because its Treasure grant is a
priced mana grant the AI guard names (`docs/ai-coverage-todo.md`).

`validate` before: 27,991 cards conform (27,541 finished: 2,790
hand-owned, 24,751 machine-owned, 13,397 untested; 450 stubs). After:
28,006 (27,556 finished: 2,790 hand-owned, 24,766 machine-owned, 13,402
untested; 450 stubs).

## What the twelve cards' reader rules reach — 2026-12-16

The reader rules written for the owner's twelve cards (`6b3de15af0`: a
trigger's `FirstCombat$`, a self attack's `FirstAttack$`,
`BecomesTargetOnce` beside `ActivationLimit$ 1`, `ValidSource$ Activated`,
`Count$Valid <permanents>$CardManaCost`) were measured over the corpus
(Card-Forge commit bf2e330ee54) with the reader before them
(`3a0a1bbeeb`) and with them: 27,599 then 27,614 scripts read in full,
none lost. Five of the fifteen are the twelve's own (Aurelia, Godo,
Genji Glove, Excalibur, Professor Hojo). The other ten were admitted with
`xtask batch --card` in ledger order, played each in its own test, and
are `Implemented`: Finest Hour (ARB),
Metalwork Colossus (KLD), Zariel, Archduke of Avernus (AFR), Earthquake
Dragon and Karlach, Fury of Avernus (CLB), Hexplate Wallbreaker (ONC),
Nyxborn Behemoth (CMM), Fear of Missing Out (DSK), Summon: Bahamut (FIN),
Raph & Leo, Sibling Rivals (TMT). None was held back.

Still refused, with their first refusal moved by the new rules: Scourge of
the Throne (now `Attacks.CheckDefinedPlayer`, "if it's attacking the player
with the most life"), Leyline of Combustion and Psychic Battle (now the new
rule's own guard: "one or more" without a once-each-turn limit). Next to the
new pieces, not measured as one short: Raiyuu, Storm's Edge and Tifa,
Martial Artist (`AddPhase.ConditionFirstCombat`, the first-combat condition
on an effect), Ancient Ooze (`Count$Valid Creature.Other+YouCtrl$CardManaCost`
in its P/T), and Furnace Scamp, whose hold is stale
(`docs/generated-held-back.md`). `reach-list` names eleven more cards the
reader before the rules read as well; they are not this batch's.

`validate` before: 27,979 cards conform (27,528 finished: 2,790
hand-owned, 24,738 machine-owned, 13,398 untested; 451 stubs). After:
27,989 (27,538 finished: 2,790 hand-owned, 24,748 machine-owned, 13,398
untested; 451 stubs).

## The owner's twelve cards — 2026-12-15

Akiri, Fearless Voyager; Aurelia, the Warleader; Genji Glove; Godo, Bandit
Warlord; Hammer of Nazahn; Professor Hojo; Sigarda's Aid; Sword of War and
Peace; Excalibur, Sword of Eden; Volcano of Roku's Island; Wear // Tear;
Armored Skyhunter. Eight came in through `xtask batch` once the reader read
them (first attacks, first combat phases, "one or more targets of an
activated ability", the total mana value of permanents) and three stale
holds were lifted; Akiri and Armored Skyhunter are hand-owned; Wear // Tear
was Generated and is now tested; Volcano of Roku's Island is the flavor name
of Valakut, the Molten Pinnacle's TLE printing, implemented before. Each
card is played in its own test and in the client (`docs/llm-learnings.md`
§"2026-12-15"), which found one client defect, fixed (filter-granted
flash). No rules revision.

`validate` before the batch, derived from the run that admitted it: 27,969
cards conform (27,518 finished: 2,788 hand-owned, 24,730 machine-owned,
13,399 untested; 451 stubs). After: 27,979 (27,528 finished: 2,790
hand-owned, 24,738 machine-owned, 13,398 untested; 451 stubs).

## Delve link, LeavesGraveyard, and Murktide Regent — 2026-11-26

- **Murktide Regent** is `Coverage::Implemented`, promoted from its stub with
  played card tests (`creatures/mv_7/murktide_regent.rs`) covering delve counter
  counts (instants/sorceries vs non-instant/non-sorcery cards), an exiled
  instant leaving exile before resolution, per-card `Trigger::LeavesGraveyard`
  growth (yours vs opponent's graveyard), and recasting as a new object
  (CR 400.7).
- **Delve link (`CR 607.2q`)** tracks exact exiled incarnations via
  `Rider::DelvedCard` on the stack and transfers `Rider::ExiledWith` onto the
  resolving permanent when the card remains in exile with the same version,
  tested in `baylee-engine::engine::delve_link_tests`.
- **`Trigger::LeavesGraveyard(Filter)`** and codegen readers for `K:Delve`
  linked-exile `etbCounter` and `ChangesZone` `Origin$ Graveyard | Destination$
  Any` are implemented with reader tests in `baylee-cards-codegen`.

## Madness and Basking Rootwalla — 2026-11-06

- Basking Rootwalla is `Coverage::Implemented` through the selective
  `codegen --promote-generated` transition. Its canonical test plays the
  +2/+2 activation, the once-per-turn restriction and its renewal, the `{0}`
  madness cast during an opponent's turn and the graveyard fallback on a
  decline.
- Madness is implemented as the printed destination replacement plus a real
  triggered ability and an ordinary alternative-cost cast. Effect, chosen,
  random, self and cleanup discards share one event/successor path. The cast
  wizard covers X, targets, non-mana parts, additional costs and payment;
  desktop, language-model and house seats consume the named route without
  exposing hidden identities. The versioned fallback cannot move an old or
  already-cast incarnation, and countering trigger versus spell remains
  distinct.

## Buyback and multikicker — 2026-11-04

Owner request, for the engine and every client of it. Rules read in the
Comprehensive Rules of 25 September 2026 (702.27a, 702.33c–e, 601.2b, 601.2f–h,
608.2b, 608.2n, 701.6a, 702.34a, 616.1e, 707.10, 704.5e, 118.7a, 118.8d, 118.9d,
400.7d, 607.2i).

- **Buyback, every spell that prints it:** the 26 that were
  `Coverage::Partial` for it are `Implemented`, each played paid, declined,
  countered and, where it has a target, with its target gone.
- **Memory Crystal** ("Buyback costs cost {2} less") is `Implemented`, adopted
  from its stub (`Modifier::BuybackCostsLess`).
- **Whim of Volrath** is `Implemented`, adopted from the stub the review of PR
  394 held it back to: its text change now ends with the turn
  (`Effect::ChangeTextWordThisTurn`, `TextChanges::end_turn`).
- **Corpse Dance** is `Implemented`, adopted from the stub the review of PR 394
  held it back to, which had found any creature returned, and for good.
  `Effect::TopOfYourGraveyard` names the top creature card of the ordered pile
  without targeting it (CR 404.2, 115.1), the effects a target has then return
  it, give it haste and exile it at the next end step, and a game holding the
  card has its owners order what falls together (CR 404.3). Shallow Grave says
  the same sentence and is one card file away (`docs/generated-held-back.md`).
- **Multikicker:** no card in the pool prints it and none was added. A real one
  needs `data/card-pool.txt`, a full `codegen` over the corpus, and its turn in
  release order (Worldwake, 2010, against a frontier in the 1990s:
  `docs/mechanics-roadmap.md` §E8). The rule is played on made-up cards
  (`engine/multikicker_tests.rs`), and the reader reads `K:Multikicker:` and
  `Count$TimesKicked`, so such a card comes out whole when its batch arrives.
- The corpus is not on this machine. Every card here was hand-owned or adopted
  with `codegen --adopt-stub`, and only `codegen --tables` ran.

## Requested card completion — 2026-11-01

The owner-requested card set is implemented with clause-playing tests: The One
Ring, the named Angel and white-card package, Chrome Mox, Coalition Relic,
Journey to Nowhere, The Birth of Meletis, the Elves-vs.-Goblins package, Oath of
Druids, Force of Vigor, Fireblast, Fatal Push, Cabal Therapy, Call of the Herd,
Doomskar and Starnheim Unleashed. Shared work includes foretell, card-type
choices, reusable alternative/pitch-cost handling, chosen-type protection,
voting and the associated desktop prompts.

Verification on this source: `codegen --tables --check` and
`hooks require-card-tests` pass; `validate` accepts all 12,542 cards; the full
`engine::card_tests::` selection passes **13,979 tests with zero failures**.
`cargo dev gate rules` reaches workspace lint but remains blocked because the
deliberately untouched `baylee-train` crate lacks seven exhaustive match arms
for the new `Pending::ChooseCardType` and `CastModeKind::Foretell` variants.
No complete workspace gate is claimed until those compatibility arms are
resolved and both required gates pass on the rebased source.

The review (01.11.2026, `docs/llm-learnings.md`) added those arms on existing
trained slots, fixed the card, engine and codegen defects listed there,
restored the 287 review holds the full codegen run had dropped, and returned
four cards that run finished wrong (Hazy Homunculus, Wall of Vipers,
Opalescence, Mercenary Informer) to their stubs (`docs/generated-held-back.md`).

The follow-up review (02.11.2026) completes those four cards with corrected
clauses and individual tests, and closes the cross-crate compatibility gaps.
Public ballots now reach every seat and spectator; Foretell reaches the LLM
wake/menu path and neural candidates; counter replacement ordering rechecks
applicability after Giada introduces the first counter. The PR records the
final full-workspace and feature-gate results.

## Limited Edition Alpha

290 distinct Oracle identities in `set_lea.rs`: **286 Implemented, 0 Partial,
4 explicitly excluded** by the existing owner scope in `data/unplayable.tsv`
(measured from the card files on 2026-10-10).
Every one of the 286 in-scope cards is `Coverage::Implemented` and has a card
test that plays its printed clauses. The last nine (Animate Dead, Drain Power,
Illusionary Mask, Kudzu, Lich, Magical Hack, Sleight of Mind, Time Vault,
Vesuvan Doppelganger) were played live on 2026-10-09 and found to behave per
Oracle (Time Vault's turn-order defect was fixed first, CR 500.7, `412892f38`);
their flags were flipped on 2026-10-10 after a clause-by-clause review of card,
Oracle text and tests, with three tests added: Magical Hack and Sleight of
Mind at the cards' own test paths (addressed by oracle id, the change held
across a round of turns), and Lich's "nontoken" shown against tokens on the
board.

Gloom, Cyclopean Tomb, Creature Bond, Consecrate Land, Animate Artifact,
Nether Shadow, Sunglasses of Urza, Sengir Vampire, Earthbind, Personal Incarnation,
Channel and Guardian Angel are included in the Implemented count. Their
dedicated behavioral tests replace the earlier cast-only evidence; milestone
validation and native screenshots are in `docs/history/feedback-fixes-2026-10-01.md`.

Excluded cards: Chaos Orb (dexterity); Contract from Below, Darkpact and Demonic
Attorney (ante). These are explicit scope exclusions, never counted as implemented.

### Remaining cards

None. The table that stood here listed the nine cards above with "final live
acceptance pending"; that acceptance happened on 2026-10-09.

### Interrupted-session takeover — 2026-10-04

The owner requested complete Alpha acceptance, not only persistence of the
interrupted milestone. Engine implementation and review are reserved for Astra
at medium or higher, or Claude Opus 5.5 at high or higher. Client integration,
live acceptance and the final Git milestone remain separate responsibilities.

The inherited intrinsic-mana migration had a missing client match arm, old
codegen expectations, unmigrated handwritten duals and verification readers.
Those integration gaps were repaired, with explicit client tests for changed
land colours and missing/wrong-index host projections. The all-card ability
sentence gate also exposed six library-moving mana abilities; its reader now
agrees with the current non-mana classification, and the generated line table
was regenerated normally. The 30 sentence-reader tests and the complete native
sentence-assignment test pass. A subsequent full Workspace run was stopped by
the 300-second execution limit during Gamehost tests; it is not a completed
Workspace gate. Logs are in `scratchpad/junie-alpha-*.log`.

No card is promoted solely on these integration checks. The accepted Alpha
count above remains unchanged until the remaining rules and live checks pass.

#### Native Engine checkpoints and Client integration

The owner's native `engine` session confirms Claude Opus 5.5/high and owns rules
implementation. Shared handoff/status/inbox files under `scratchpad/` coordinate
explicit source and Cargo pauses; there are no further automated continuations
of another session. Milestone 1 validates inherited Time Vault, Aura-binding and
constrained-cast work and completes Animate Dead. Milestone 2 completes Lich.
Each checkpoint regenerates the tables through two regular xtask passes.

Time Vault's new yes/no is wired through Client Core, AI and Seat: the question
names the whole-turn cost, cannot be automated, is answerable only by the correct
seat, and the narrator binds a reply to its question. The conservative house AI
declines this turn trade without declining free optional effects.

Live Sleight acceptance exposed a mixed-target browser that covered a legal
battlefield answer while displaying only its off-board alternatives. Its
reproducer failed before the fix. The browser now uses its existing obscured-
battlefield path for `ChooseTargets` as well as `ChooseCards`; mandatory/private
sheet ownership remains unchanged. Tests require exactly the offered rows,
forbid duplicate rows and check reset to an off-board-only question. All 54
browser tests pass.

Checkpoint 2 gates pass for Cards (130 tests), Client Core (1210), Client (1194
unit tests plus integration targets), AI (220), Seat, Codegen and all Gamehost
targets (209 active unit tests plus integration targets). Existing ignored tests
are unchanged; none were added or bypassed. Workspace Clippy with `-D warnings`,
the formatting check and the `dev-control` Client build pass. The first combined
240-second run spent 130 seconds compiling and ended before two Gamehost tests;
the subsequent complete isolated Gamehost run passes in 70.20 seconds of unit
test execution. The earlier full Workspace timeout is still not a complete
Workspace gate; the final current-source gate remains due.

Milestone-1 live evidence confirms Mask's zero/two-blue receipts and actual
face-down cast, Doppelganger's full upkeep Oracle and second blue copy, Hack's
actual Island-to-Mountain red production and Drain Power's exact mixed-colour
transfer including an already-tapped land counterexample. These observations
do not certify later source changes; see
`scratchpad/junie-alpha-milestone1-live.md` for the bounded evidence.

Checkpoint 3 wires Island Sanctuary's own draw-step draw and attack restriction,
but its additional draw-step draws remain a known completion blocker; coverage
stays Partial. Its two table-generation passes and Cards/Client Core/AI/Seat
gates pass. The coordinator added read-only browser row/control coordinates and
panel state to the feature-gated loopback diagnostic, with all 19 diagnostic
tests, feature-enabled Clippy, format check and the Client build passing. This
allows actual mixed-target selection without guessed screenshot coordinates.
Time Vault's milestone-2 live No path is confirmed: the next own turn occurs and
the Vault remains tapped; its Yes/live extra-turn path is still pending.

## Damage rules extension

The original fixed prevention order is replaced by resumable damage work shared
by combat, spells and abilities. Affected players now choose the next applicable
replacement/prevention effect under CR 616.1 and allocate a limited shield across
simultaneous sources under CR 615.7. Pending decisions have stable identities;
invalid and stale answers fail atomically. Life gain and counter removal are
committed with the completed damage event, rather than exposed during an open
choice. Replay, concession, LKI and fixed-width fingerprints are tested.

Power Leak is now Implemented after independent Oracle review and real-card
regressions. Its former ignored ordering test is active and passes both outcomes.
The full rules gate passes 7,913 tests with ten existing skips; native client
passes 1,230 tests with two existing ignores. Client-Core, AI, Seat and Train
checks, Clippy, Wasm release check and validation of all 2,955 cards pass.
The final live allocation check passes for both 1+2 and 0+3 across two sources,
with different lifelink outcomes and correct draft reset at a new choice ID. Individual
coverage flags still do not establish complete Alpha acceptance while the
separate self-effect and remaining-card acceptance work remains.

### Exact source selection — accepted

Source decisions now carry `DamageSourceRef` (object plus zone-change version)
and a stable `SourceChoiceId`. Current and earlier incarnations are distinct;
eligibility comes from live stack, shield, replacement and delayed references,
or the public permanent/spell/command-zone rules, not from every saved snapshot.
Copies, retargeted reference slots, paid sacrifices, linked exile cards and
actual permanent-spell resolution preserve the relevant exact identity.
Historical projections keep entitled card/rules identities separate from the
current object and feed the view's print/catalog iterators. Death triggers preserve
the battlefield source separately from the new-zone event object; only actual
effect references make that event object eligible. Granted triggers, simultaneous
deaths, repeated entries and copies have dedicated regressions. View49/Protocol16
describe the new contract.

Thirteen independent real-card scenarios cover the five Circles, Forcefield,
Reverse Damage, Jade Monolith, Sacrifice, Endless Sands and Omnath, including three
incarnations with distinct outcomes. Additional tests cover delayed cleanup,
source-choice concession/replay, ceased tokens, privacy, copy/retarget context
and archived divided damage. The final broad gate, after the death-trigger and
printed-symbol fixes, passes **7,954 tests**, with ten existing skips; Clippy and
all 2,955 card metadata validations pass. Engine fuzz Clippy and both footprint
checks pass; GameObject remains 312 bytes.
Logs: `/private/tmp/baylee-source-rules-final-gate.log` and
`/private/tmp/baylee-source-wasm-final-check.log`. Final native tests pass
1,235 cases with two existing ignores; native dev-control Clippy/build and Wasm
release checks also pass. Live screenshot acceptance passes at 960 logical
pixels: current source yields 34/38 life, historical source 37/38, with correct
keyboard selection and reset on a new decision. Root inspected the final source,
Abilities, reset and result screenshots; evidence is in the feedback log.

### Exact target incarnations — accepted (`d95f741c`); self-effects rules-tested; live pending

The self-effect incarnation correction is rules-tested. Shivan Dragon, Frozen
Shade, Granite Gargoyle and Dragon Whelp bind pumps to the correct incarnation;
self-prevention, regeneration, sacrifice and untap follow the same contract.
Per-turn ability counts distinguish incarnations. Actual public moves caused by
costs or the resolving effect retain explicit successor provenance, including
nested/suspended instructions; damage attribution retains its original source.
Enduring Vitality and Rancor exercise permitted public-zone followups. The broad
gate caught Rancor's own-departure exception; the correction and two independent
positive/negative real-card regressions now pass.

Final Rules gate: **7,990 passed, ten existing skipped**, Clippy and all 2,955
metadata validations green (`/private/tmp/baylee-self-rules-gate.log`). Focused
checks include all ten independent self-effect card functions, Rancor's normal
and reentered-graveyard cases, shared counters, source choices, hash state and
footprint. GameObject remains 312 bytes; no generated, card-status or wire change.
The compiled-pool census found no resolving composite-`This` effect; existing
composite uses are static/condition/trigger filters, not additional acceptance
claims. Native live Shivan/Whelp verification passes: old pumps do not affect the
returned creature, a fresh pump works, and four fresh Whelp activations cause
the end-step sacrifice. Rancor returns to hand during the live blink scenario. The owner approved the
three proposed target-selection QoL changes and the finite-redirection display;
those changes remain uncommitted until tests and live acceptance. Any additional
UI change requires a new proposal and explicit confirmation. The Alpha count is unchanged.

Issue #117's Engine implementation now captures exact target incarnations before
announcement costs, checks both groups at resolution without substituting a
current incarnation for a missing reference, and narrows a resolution copy while
preserving the original announcement. Retargeting, duplicates, Ward events and
fixed divided-damage shares distinguish old and current versions at the same
arena id. Action replay and refusal preserve these bindings.

View50/Protocol17 carry exact `TargetRef` and separate historical target
projections; original names and privacy do not come from a newer card. The
independent seven real-card tests pass, including Bolt/Ephemerate, partially
legal Fireball, both Khalni Ambush groups, Fork keeping versus changing an old
target, atomic swaps, and Fury/Vantress Visions with distinct fixed shares.
Twelve focused Engine tests, targeted retarget/Ward/trigger tests, View shape,
Gamehost projection, actual footprint tests and Engine/fuzz Clippy pass.
GameObject remains 312 bytes. Consumer/native compilation passes, as do 1,239 native tests and 32 focused
consumer tests. The final broad Rules gate passes **7,972 tests**, ten existing
skips, Clippy and all 2,955 metadata validations
(`/private/tmp/baylee-target-rules-gate.log`). Live review found remaining text
wrapping and retarget-context layout defects; fixes, focused native regressions,
Clippy and rebuild now pass, as does the final Wasm release check. Both live
Keep/Change outcomes pass. Root accepted the final wrapped browser and compact
retarget screenshots: no clipped Oracle text, stale casting context or footer
collision. Keeping the old target leaves the returned Bears alive; choosing the
new incarnation destroys it. Both finish with an empty stack, life 40/40 and no
client error. The preceding source-selection milestone is `c6422ff1`.

The multiplayer departure code also has an existing general substitute-chooser
limitation under current CR 800.4g. New source-choice concession tests establish
fresh questions for a surviving chooser and continuation when no source remains;
they do not establish general replacement of a departed non-cost decision maker.

### Personal Incarnation — accepted

Owner-only activation, finite next-one redirection and rounded-up owner life loss
are implemented. Ten independent card tests include the real six-mana cast,
foreign control, repeated shields, blink/expiry, source-owner LKI, negative life,
resolution-time life and Swords' controller life gain. Generic finite redirection
also covers unpreventable damage and affected-player choices. View51/Protocol18
carry the new finite-redirection description.

Rules suite: 8,006 passed initially; its sole failure was the obsolete PI-only
no-ability placeholder. That test was replaced by a real cast/body/owner-ability
test and passed in a targeted rerun, with no production change. Thus all 8,007
cases are verified; ten existing skips remain. Native tests: 1,264 passed, two
existing ignores. Clippy, Wasm release check, two-pass table codegen/check and all
2,955 metadata validations pass. Logs: `/private/tmp/baylee-personal-rules-gate.log`,
`/private/tmp/baylee-personal-wasm-metadata.log` and
`/private/tmp/baylee-pi-qol-native-tests-final.log`.

Live: two combat sources deal two each; one point redirects to the owner and
Healing Salve prevents the other three (owner 40→39, creature damage0). After
real Control Magic, owner activation still works; Bolt leaves damage2 and owner39.
Terror then puts the creature in its owner's graveyard and changes owner39→19,
while the controller stays40. The abilities dialog remains.

Personal Incarnation is now Implemented after the owner's display-fix approval
and final live inspection. The abilities dialog retains the complete unchanged
Oracle text and {0} Manafont symbol; the generic confirmation button says
“Fähigkeit aktivieren”, and the redirection label uses an arrow before the player.
No Scryfall/Oracle content file or per-card shortened text was introduced.
Additional checks: 55 Cardtext, one Core and 286 native HUD tests, native Clippy
and build, Wasm release check, all ten final card cases, metadata validation
and table-codegen reproducibility pass. Final PNG/JSON evidence is archived
outside the repository in `personal-qol-2026-10-03` under the task's visualization
archive, including `alpha-pi-final-ability` and `alpha-pi-final-effect-choice`.

## Following sets

Beta adds Circle of Protection: Black and Volcanic Island; both are currently
marked Implemented. Reprints inherit their original Oracle implementation.
Arabian Nights remains later work. Do not promote either set as fully verified
or start later card batches while Alpha still has the open clauses above.

Regenerate this inventory from the complete first-printing index after each
batch. Count exclusions separately and preserve any unsupported clause until a
behavioral test exercises its completed implementation.

## Completion pass requested 2026-10-02

The owner requested completion of all 25 remaining cards, with Astra xhigh
implementing engine changes and Sol medium independently reviewing Oracle
clauses and writing card behavior tests. The first batch is Fork, Power Sink,
Clockwork Beast and Drain Life; a batch is accepted only after implementation,
independent behavior tests and the relevant integration gates pass.

Fresh Oracle payloads and card-specific rulings for all 25 were fetched from
Scryfall on 2026-10-02 to the untracked local evidence directory
`/private/tmp/baylee-alpha-oracle-2026-10-02` (one pair of JSON files per Oracle
identity). This is source evidence, not test coverage or a completion claim.

Completion checks include all clauses, legal choices and refusals, responses,
timing, costs, target changes, incarnation isolation, and relevant replacement
and continuous effects. New questions and payment restrictions must also reach
the wire view and playable client; engine-only success is insufficient.

The owner reaffirmed that all engine extensions must be authored by Astra xhigh
and include tests; Astra medium/high may author those tests. Sol medium remains
the independent Oracle/card-behavior reviewer for this pass.

### First batch: Fork, Power Sink, Clockwork Beast, Drain Life

Astra xhigh authored the Engine changes, Sol medium authored independent card
scenarios and the final rules review, and Astra high completed client acceptance.
The first four declarations are Implemented and their acceptance checks pass.
Milestone commit: `b81591ec`. Alpha as a whole remains incomplete.

| Card | Behavior exercised independently |
| --- | --- |
| Fork | Keep/change player targets; target the resolving Fork with a copied Counterspell; choose both fight target groups; swap targets without changing cardinality; preserve sacrificed-creature information used by the copied spell. Existing card tests assert the red copy, legal spell types and independent original/copy resolution. Generic regressions cover fixed damage shares and retaining an unchanged illegal target. |
| Power Sink | Pay or decline; preserve spare lands/mana when paid; tap only mana-producing lands and empty all unspent mana when unpaid; perform the penalty even for an uncounterable spell; respect abilities granted to or removed from lands. |
| Clockwork Beast | Seven entering counters; attack/block history until combat end; nonparticipants and later combats; loss despite Fog; old trigger does not affect a new incarnation; own-upkeep-only recharge; choose zero or fewer than X; actual X payment; seven-counter cap without removing excess counters from other effects; numeric-prompt roundtrip and invalid-answer rejection. |
| Drain Life | Black mana reserved for X while other colors pay the fixed generic cost; life gain uses damage actually dealt; full creature toughness despite earlier damage; player life and planeswalker loyalty before damage; prevention and illegal-target resolution. Generic payment tests separately exercise actual mana versus spend-as-color permissions and reductions. |


Drain Life additionally has a real Rock Hydra regression: X=4 removes three
counters during prevention, deals one damage, and gains zero life because the
creature's current toughness is then zero. The old timing fails both the card
and generic regressions. Player life and planeswalker loyalty are captured
before damage; creature toughness is read afterward, with both caps applying to
a creature/planeswalker hybrid.

The former X=50 ceiling is removed. Immediate payments derive resource bounds
and search affordability logarithmically; deferred mana-ability windows allow
announced X before mana is generated and validate the final payment
transactionally. The full suite exposed and corrected the Miracle distinction.
A synthetic cast chooses X=61, then sacrifices a mana source for 63 black mana,
pays and resolves. Free casts retain X=0. Actual paid damage at X=32,767,
32,768, 65,534 and 393,208 emits one full damage event and exact life gain.
Damage events/logs use u32; sparse event amounts preserve the 312-byte
GameObject footprint. The view version is 46 and protocol version is 13.

Client acceptance covers complete ability sentences/costs, optional capped
counter choices, named and numbered retarget choices, and Mana-font symbols in
abilities, stack, preview rules, selection, payments, errors and confirmations.
Plain prompt/error and response-button paths were corrected. A screenshot
exposed a tap glyph wrapping below its activation button; the final rebuilt
client keeps it within a single line. Direct prose-button clicks still work.

Live checks at 1280×800 verify Clockwork's ability and refill, Drain Life's
black-only X and actual damage/gain, a four-green-mana payment prompt, and Fork
with two original targets. Keeping target 1 and changing target 2 produces
original `[1,2]` and red copy `[1,3]`, without an error. Root independently
viewed the final screenshots:

- `/private/tmp/alpha-clockwork-ability-final.png`
- `/private/tmp/alpha-fork-keep-target-final.png`
- `/private/tmp/alpha-fork-change-target-final.png`
- `/private/tmp/alpha-payment-mana-symbols.png`
- `/private/tmp/alpha-clockwork-counter-question.png`
- `/private/tmp/alpha-drain-life-black-only-x.png`
- `/private/tmp/alpha-power-sink-decline-question.png`

Validation already passed: 27 independent card tests, 13 generic damage tests,
large-X and deferred-payment regressions, Engine/View all-target Clippy, Engine
fuzz Clippy, 1,157 native client tests (2 existing ignored), native client Clippy,
and the final dev-control build. Full corpus-backed codegen check is reproducible;
validate accepts all 2,955 cards (oldest cached payload 12 days, with the fresh
25-card Oracle/rulings evidence above). Earlier broad failures were corrected:
legacy X-range assumptions retained their rollback assertions, the deferred
Miracle payment regression was fixed, and View46's schema fingerprint recorded.
The final broad no-fail-fast rules gate passes: **7,844 tests passed, 10 existing
skipped**, Clippy clean, and all 2,955 cards validated. Log:
`/private/tmp/baylee-alpha-rules-gate.log`.

### Second batch acceptance

Fireball, Demonic Hordes and Power Leak now have 24 active independent tests
(9/8/7 respectively), plus one explicitly ignored known-failure regression for
Power Leak's prevention-order choice. Together with the prior 27 tests, all 51
active independent tests pass. The 256-target Fireball scenario pays all 256
mana, and late surcharge payment/refusal, controller changes and source loss
are exercised. Astra xhigh implemented the engine changes; Astra high completed the payment/choice
UI and AI/seat consumers. Sol medium independently reviewed the cards and
identified the shared prevention-order gap. Fireball and Demonic Hordes passed
final independent review and live acceptance; Power Leak remains Partial.

Wasm release check passed for the client and its shared crates. Power Sink's
live decline prompt renders the generic-two mana glyph correctly; declining
counters the spell, taps the three remaining mana-producing lands, leaves the
creature untapped, and reports no error. The observed empty pool is not treated
as isolated proof of the drain clause because the client auto-advanced the
phase; independent card tests verify that clause without a phase transition.

Power Sink's paid branch also passes live: the payment window shows the Mana
font cost, a Forest supplies the missing mana, payment consumes exactly two,
the remaining two Forests and Sol Ring stay untapped, and Lightning Bolt resolves
for three damage while the main phase remains unchanged. Screenshot:
`/private/tmp/alpha-power-sink-payment-window.png`. Both branches report no error.
A next-batch wording improvement is recorded: the payment instruction currently
says to tap lands, although artifact and other mana abilities also work; the
new payment UI should describe activating mana abilities generally.

Batch B interface contract: fixed payments and optional arbitrary payments have
separate presentation states. Power Leak opens a mana-ability window before the
amount choice, permits zero and overpaying beyond two, and confines its
prevention to that one damage instruction. Hordes' opponent choice names the
player who will sacrifice and retains the upkeep trigger's controller even if
the permanent changes control. Fireball's surcharge is per extra target, while
resolution division counts only remaining legal targets. Protocol14 guards the
new payment/choice data; View47 records the new schema.

The same review found that Fireball's "any number" inherited a u8 target-choice
limit of 255. The compact DSL retains an explicit any-number sentinel, while
materialized target bounds and wire choices are widened to u32 and capped by
the actual legal options. The independent real-card regression with 256 targets now passes, including
actual payment. This also removes the old X-target clamp; the client consumer
changes also passed their final live acceptance.


Second-batch final validation: **7,881 rules tests passed, 11 skipped** (the
additional skip is the explicitly known Power Leak ordering regression),
workspace rules Clippy clean, 2,955 cards validated. Native client acceptance:
1,226 tests passed, 2 existing ignored; client-core 1,188, AI 207, narrated seat
147. Subsequent symbol/name regressions and 48 cardtext tests also passed,
with all-target Clippy and a rebuilt native client. Wasm release check passed
again after the symbol repair. Logs: `/private/tmp/baylee-alpha-batch-b-rules-gate.log`
and `/private/tmp/baylee-alpha-batch-b-wasm-check.log`.

Root independently viewed the final Hordes upkeep/preview/opponent-choice
screenshots and Power Leak's optional window/overpayment screenshots. Power
Leak paid three mana from Sol Ring plus Forest, reduced the pool from three to
zero while remaining in upkeep, and lost no life; on the next own upkeep,
payment zero caused exactly two damage. This ordinary live flow does not
resolve the separate prevention-order blocker. Final client findings and
screenshot paths are recorded in `docs/history/feedback-fixes-2026-10-01.md`.


Second-batch working milestone: `34f5bb65` (2026-10-03). Fresh inventory of
all 290 Alpha identities confirms 267 Implemented, 19 Partial and 4 excluded.
The next active work is the shared resumable damage procedure described above;
Astra xhigh owns its engine implementation and generic tests, with independent
Sol medium review and Astra high client integration once the wire contract is
ready. No additional card is claimed complete merely because this work started.


Independent next-phase acceptance plan (Sol medium): Power Leak paid one plus
Reverse Damage must allow life 21 or 22 according to the chosen order; with
Healing Salve, a later Bolt must distinguish remaining shield capacity. Real
Jade Monolith redirection must move the chooser with the recipient. A flying
Two-Headed Giant blocking Baleful Strix and Extraction Specialist gives a
behavioral simultaneous-allocation test: allocating protection to deathtouch
versus lifelink changes survival and gained life. Three-player Fireball with
multiple applicable shields tests APNAP choices starting from a nonzero active
player. Invalid, repeated and stale responses must preserve pending state,
fingerprint and journal atomically. These are planned scenarios, not passing
coverage yet.


Damage integration status (uncommitted, not accepted): the initial Engine
compile and six generic damage tests pass. The public contract uses
`ChooseDamageEffect` and `AllocatePrevention`, with stable batch/step choice
identities and explicit preventability. Native/core/AI/seat/train consumers and
regression tests are prepared but not yet compiled. Independent real-card tests
are being authored; source-incarnation LKI and legacy overlapping-shield tests
remain part of the ongoing audit. Protocol15 is reserved for this contract.


The subsequent full Engine run passes 4,562 tests with two pre-existing ignored
cases. The former ignored Power Leak ordering regression is active and passes
both legal results, along with six independent real-card scenarios. Review
caught and fixed premature life gain/counter removal during pending damage
choices. View48/Protocol15 describe the contract. This is not final acceptance:
consumer compilation/live checks and concession/replay continuation regressions
are still outstanding at this checkpoint.


Read-only next-step source-choice design: introduce an exact source reference
(object plus zone-change version), a separate stable source-choice ID, and a
one-source Pending/Action contract. Enumerate only sources allowed by current
CR 609.7a, using live stack/effect/delayed references; deduplicate exact versions.
Do not offer every archived graveyard object. Retain source snapshots while
referenced instead of clearing them at cleanup. Delayed triggers and captured
stack references (including cast/copy/retarget) need version propagation without
increasing GameObject's 312-byte footprint.

The view must project historical source labels and permitted identity separately
from ordinary ObjectId-based `looking_at`: current permanent versus earlier
incarnation with an ability on the stack, including tokens and hidden identity.
Consumers need explicit source wording, stale-answer rejection, legal AI/seat
fallback and training guards. Acceptance must cover all Circle colors, Reverse
Damage, Jade Monolith and Forcefield, multiple old incarnations, source references
across cleanup, projection privacy and live same-name rows. Merely making the
Artillery example selectable will not close the full source-selection blocker.
This remains a design, with no implementation started before the damage milestone.


Final damage rules gate: **7,913 passed, ten existing skipped**, Clippy and
validation of all 2,955 cards green. Wasm release check and full corpus-backed
codegen reproducibility check also pass. Four additional continuation tests
cover replay/stale responses and concessions; the central life-change guard
preserves departed players' CR 800.4i last-known life and emits no new life
changes for them. Power Leak's independent final review recommends Implemented;
the fresh 290-card inventory is now 268 Implemented, 18 Partial, four excluded.
Logs: `/private/tmp/baylee-damage-rules-gate.log`,
`/private/tmp/baylee-damage-wasm-check.log`,
`/private/tmp/baylee-damage-codegen-check.log`.


Damage client acceptance is complete on the final rebuilt binary: both Reverse
Damage orders and both finite-shield allocations pass live, with no errors.
Root reviewed final screenshots; detailed evidence is in the feedback log.
Source-incarnation selection was subsequently accepted as `c6422ff1`; exact
target incarnations were accepted as `d95f741c` (see the current sections above).

Damage milestone committed as `81409297`. The following source and target
milestones are accepted; Protocol17/View50 are the current contract. Astra xhigh
now owns the self-effect incarnation follow-up, with independent Sol medium
card tests and Astra high client checks. No additional card has been marked
Implemented by these shared-engine milestones.

### Remaining-card acceptance queue

The following is an implementation queue, not additional coverage. It was
checked against the fresh October 2 Oracle payloads. Each batch still needs an
independent behavioral review and any new interaction must be exercised in the
client before its cards count as complete.

| Shared work | Cards | Essential acceptance beyond the ordinary successful case |
| --- | --- | --- |
| Owner-only activation and finite redirection | Personal Incarnation | The owner can activate after control changes; the controller cannot if not the owner. Redirect only the next one damage per shield, preserve source identity, and calculate the owner's rounded-up half-life at death-trigger resolution. Fresh rulings confirm negative life totals stay unchanged and exile alone does not trigger life loss. |
| Reusable player permissions and payment windows | Channel, Guardian Angel | Channel works in mana-ability windows including payment; Guardian Angel uses instant timing. Preserve duration, legal payment, target incarnation and repeated use, including after the original spell leaves the stack. |
| Mana activation during resolution | Drain Power | Each land's controller chooses a legal mana ability where possible; tapped lands and abilities with extra costs are handled correctly. Transfer all unspent mana after the activations. |
| Attachment and linked-object transitions | Animate Dead, Kudzu | Graveyard enchant legality, intervening condition, return/reattach and delayed sacrifice for Animate Dead; destruction failure, land-controller choice, non-target attachment and source loss for Kudzu. |
| Copiable exceptions and recurring copy trigger | Vesuvan Doppelganger | Retain color through successive copies, carry the granted upkeep ability into copiable values, allow declining, check targets again, and handle a second copier copying the Doppelganger. |
| Draw/discard/turn replacement choices | Island Sanctuary, Library of Leng, Time Vault | Distinguish draw step from other draws, effect-caused discard from costs, and a skipped turn from an untap step. Test multiple eligible events, optional refusal, duration and interaction with other replacements. |
| Combat reassignment and pile choices | False Orders, Raging River, Camouflage | Multiplayer defending seats, legal blocking restrictions, formerly blocked status, extra-block capacity, empty piles and deterministic seeded random assignment; expose choices clearly in the client. |
| Life and damage replacement/trigger composition | Lich | Entry life loss, nonpositive-life loss exception, replacement draws, nontoken sacrifices after damage, insufficient permanents and the graveyard trigger all have distinct behavior. |
| Layer-three text changes | Magical Hack, Sleight of Mind | Change eligible rules words, including relevant keyword text; preserve names and reminder text, spell-to-permanent continuity and indefinite duration. Verify both rules behavior and displayed ability text. |
| Face-down casting and event replacement | Illusionary Mask | Track the actual colors/types of mana spent on X, legal hidden card selection, sorcery timing, and face-up replacement before assigning/dealing/receiving damage or tapping, without leaking hidden identity. |
| Controlling another player while playing/resolving | Word of Command | Private hand selection, legal land or spell play, constrained land mana abilities and spending, inability to play, and control during the chosen spell's later resolution. |


## Remaining Alpha completion batches — owner instruction 2026-10-03

The owner requested completion of all remaining cards as one continuing task,
with independent batches worked concurrently instead of a one-card queue.
Channel/Guardian passed native tests and live gameplay; their final compact
payment layout and historical-recipient display were visually accepted.
Do not promote a card merely because its shared primitive exists.

| Shared work | Cards | Required acceptance focus |
| --- | --- | --- |
| Constrained mana and nested playing | Drain Power, Illusionary Mask, Word of Command | Per-land mana decisions and pool transfer; actual spent mana quantities/types, private face-down cast and all four reveal replacements; decision actor versus resource owner, entitled hand visibility, constrained land mana and controlled resolution. |
| Resumable event replacement | Island Sanctuary, Library of Leng, Time Vault, Lich | Draw-step-only optional replacement and attack restriction duration; effect discard versus costs and hidden deck order; whole-turn skip including extra turns; all Lich clauses, non-token simultaneous sacrifices, insufficient sacrifice and independent loss conditions. |
| Zone-aware Aura attachment | Animate Dead, Kudzu | Graveyard enchantment then exact returned incarnation, failed/protected attachment and linked sacrifice; tapped-land destruction and optional non-targeting relocation chosen by land controller. |
| Combat partition/reassignment | Camouflage, Raging River, False Orders | Seeded pile assignment, empty piles/block capacity/multiplayer; side restrictions and later arrivals; legal timing, reblocking and blocked/unblocked status with actual combat damage. |
| Semantic text and copy provenance | Magical Hack, Sleight of Mind, Vesuvan Doppelganger | Real land/color-word changes across relevant rules and type line without changing names/mana symbols; exact incarnation and permanent-spell continuity; recurring copyable upkeep ability, retained color/damage and no synthetic ETB. |

Engine work uses Astra xhigh; independent card/test review uses Sol medium.
Central state/DSL/resolution files have one owner; a second Engine worker owns
the disjoint text/copy modules and supplies integration hooks. Cargo runs remain
serialized while implementation, independent review and client inspection may
proceed concurrently. Existing full Oracle text and abilities dialogs remain.
After the owner requested a detailed description, five UI additions were
explained: word replacement, creature groups, mandatory land-mana choices,
controlled-player context and private Mask selection/payment details. The owner
explicitly approved these with “Go!”. Client implementation may proceed within
that scope; full Oracle text, existing abilities dialogs and explicit choices
remain required. Further visual or interaction changes require a fresh proposal.


### Channel / Guardian Angel acceptance

Both cards are Implemented following 12 independent card cases, shared payment,
AI and view regressions, the broad rules gate plus corrected legacy-preferences
regression, and 1,267 native tests (two existing ignores). Wasm, metadata for
2,955 cards, reproducible codegen, Clippy, fuzz checks and footprint passed.
Live Fireball X=1 paid exactly one Channel life (40→39), then dealt one damage;
no payment occurred merely by opening/selecting. Two paid Guardian actions
prevented two of Bolt's three damage, leaving Bears alive with one damage.
After a blink, the old permission did not protect the returned Bears from Bolt.
All captured outcomes had empty stacks and no client error. Root inspected the
full Oracle, Manafont symbols, hourglass, historical recipient and corrected
960-pixel payment layout. Evidence is linked in the feedback log.

The general existing per-color u16 mana-pool ceiling remains: overflow refuses
atomically before charging life. This is not a claim of unlimited numeric mana.

## Arabian Nights — owner-ordered pass without engine changes (2026-10-05)

The owner directed the next set in release order to be implemented fully with
**no engine changes**: a card whose clause needs engine or DSL work is marked
`Coverage::Partial` and the missing piece is recorded in `TODO.md`
("Arabian Nights — engine gaps"). Shahrazad (subgame) and Jeweled Bird (ante)
joined `data/unplayable.tsv` and are never built.

State of the set's 77 Oracle identities: **41 Implemented, 34 Partial, 2
excluded**. The transcoder wrote 10 (Dandân, Fishliver Oil, Hasran Ogress,
Hurr Jackal, Junún Efreet, Khabál Ghoul, Kird Ape, Repentant Blacksmith,
Sandstorm, War Elephant); 11 were hand-implemented (Aladdin, Army of Allah,
Brass Man, Ebony Horse, Erg Raiders, Island Fish Jasconius, Metamorphosis,
Piety, Rukh Egg, Sorceress Queen, Unstable Mutation); the 34 Partial cards
each carry their exact reason in the file and are listed in `TODO.md`.
Two cards already in the pool were among them (Diamond Valley, Island of
Wak-Wak) and Desert kept its pre-existing Partial.

Gates for this pass: `codegen --check` green, `xtask validate` green (3,007
cards conform), the engine library suite green (4,780 passed, 2 ignored), the
workspace suite green except `baylee-catalog`'s PostgreSQL-backed search tests
(no `DATABASE_URL` on this machine), clippy `-D warnings` and `cargo fmt`
clean. One tool finding — `claim_tests` reading the auto-transcribed Sandstorm
as an unconditional promise — was fixed with one vocabulary word (`" attacking
"` in `CONDITIONS`); no rules behaviour changed.

A follow-up pass then wrote **35 rules-derived tests** for the 21
`Implemented` cards (from the Scryfall payloads and rulings saved under
`scratchpad/arn-tests/`, never from the implementation): every test names its
card through `card_index(...)`, every loggable ability fires in the suite,
the 17 permanents leave the battlefield clean under `BAYLEE_LEAVE_LOG`, and
every listed ability mutant was run individually and killed. The engine suite
is green at 4,815 passed. The cards therefore stand at L3 with the firing and
leave halves of L4 green; the formal L4/L5 stamp still needs an
`--coverage` (`cargo llvm-cov`) export, which is not installed on this
machine (owner's call). The 31 `Partial` cards have no tests.

## Antiquities — same protocol, next set (2026-10-05)

Owner-ordered continuation with no engine changes, same as Arabian Nights.
State of the set's 85 Oracle identities: **52 Implemented, 32 Partial, 1
excluded** (Bronze Tablet, ante, in `data/unplayable.tsv`). The transcoder
wrote 14; 16 were hand-implemented; 32 are Partial with their exact reason in
the file and the grouped engine work in `TODO.md` ("Antiquities — engine
gaps"). One card was demoted during testing: **The Rack** printed "3 minus
the number of cards in their hand" but the DSL can only spell count minus a
constant, and the hand implementation had mirrored Black Vise; its ability is
off the card and the missing amount is recorded.

Gates: `codegen --check` green, `xtask validate` green (3,069 cards conform),
engine library suite green at 4,857 passed (2 ignored), workspace suite green
except `baylee-catalog`'s PostgreSQL-backed search tests (no `DATABASE_URL`),
clippy `-D warnings` and `cargo fmt` clean. One tool finding: `validate`'s
`OFFERS_A_CHOICE` list lacked `PlayerMayPayCostOr`, a false positive on
Yawgmoth Demon, fixed with one line in `xtask/src/main.rs`.

A rules-derived test pass then wrote 42 tests for the newly Implemented cards
(from the Scryfall payloads and rulings under `scratchpad/atq-tests/`), each
with a `card_index(...)` helper; every loggable ability fires, all 47
permanents leave the battlefield clean under `BAYLEE_LEAVE_LOG`, and every
listed ability mutant was killed. It was this pass that caught The Rack. As
with Arabian Nights, the formal L4/L5 stamp still needs the `--coverage`
export (`cargo llvm-cov` is not installed); the 32 Partial cards have no
tests.

## Legends — third set, 24 batches (2026-10-05)

310 Oracle identities: **167 Implemented, 141 Partial, 2 excluded** (ante:
Rebirth, Tempest Efreet). 64 cards came out of the transcoder; 189 stubs were
hand-worked in three waves of eight parallel agents under the same no-engine
contract, each Partial carrying its own `// NOT SUPPORTED` reason. The engine
work this exposed is grouped in `TODO.md` ("Legends — engine gaps"); rampage,
one-sided block triggers and source-filtered prevention are the big recurring
families.

Gates: `codegen --check` green, `xtask validate` green (3,322 cards conform),
engine library suite green at 4,857 passed (2 ignored), `baylee-cards` lints
green (one fix: Cocoon's `Coverage::Partial` reason spelled `Custom(` inside
a string literal, which the counter-id lint reads as code), workspace suite
green except `baylee-catalog`'s PostgreSQL-backed tests, clippy `-D warnings`
and `cargo fmt` clean. One engine test-list fix: the event-reader census in
`this_object_tests.rs` did not know `IfEventObjectMatches`, which
`resolve/mod.rs` and `sources/event_readers.rs` both read — one spelling
added.

**The rules-derived test pass for Legends' 167 Implemented cards has not run
yet**: the 121 newly Implemented cards sit at L2 (validate-clean, no engine
test names them yet) and the 46 inherited ones keep their prior level. The
ARN (21) and ATQ (30) passes are the template. Nothing in this set was
demoted by testing because testing has not run.

## Ice Age, Homelands, and Alliances — release-order batches (2026-10-22)

The figures in this section are the original authoring snapshot, before the
independent PR #394 review. They are superseded by the 23 October review
snapshot below; in particular, the old Partial totals include cards since
held as unimplemented.

Implemented in 25-card batches with per-card played engine tests under the
no-engine-change contract:

- **Ice Age (`ice`)** — 346 first-printing Oracle identities: **258
  Implemented, 86 Partial, 2 excluded/held-back** (`Amulet of Quoz` ante,
  `Drudge Spell` token identity clash in `docs/generated-held-back.md`).
- **Homelands (`hml`)** — 115 first-printing Oracle identities: **90
  Implemented, 23 Partial, 2 excluded/held-back** (`Timmerian Fiends` ante,
  `Koskun Falls` world enchantment upkeep tax).
- **Alliances (`all`)** — 144 first-printing Oracle identities: **83
  Implemented, 61 Partial, 0 excluded**. Every card in all 5 batches has a
  dedicated played test under `crates/cards/testkit/card_tests/`.
- **Mirage (`mir`)** — completed across 9 batches (**123 Implemented, 90 Partial** across the 213 newly implemented cards, every card tested with a dedicated played engine test under `crates/cards/testkit/card_tests/`):
  - Batch 1 (`Abyssal Hunter` to `Brushwagg`, 25 cards): **15 Implemented, 10 Partial**.
  - Batch 2 (`Builder's Bane` to `Dazzling Beauty`, 25 cards): **16 Implemented, 9 Partial**.
  - Batch 3 (`Decomposition` to `Forbidden Crypt`, 25 cards): **13 Implemented, 12 Partial**.
  - Batch 4 (`Forsaken Wastes` to `Jungle Wurm`, 25 cards): **15 Implemented, 10 Partial**.
  - Batch 5 (`Kaervek's Purge` to `Natural Balance`, 25 cards): **15 Implemented, 10 Partial**.
  - Batch 6 (`Nocturnal Raid` to `Reckless Embermage`, 25 cards): **14 Implemented, 11 Partial**.
  - Batch 7 (`Reflect Damage` to `Soul Echo`, 25 cards): **10 Implemented, 15 Partial**.
  - Batch 8 (`Soul Rend` to `Waiting in the Weeds`, 25 cards): **16 Implemented, 9 Partial**.
  - Batch 9 (`Wall of Corpses` to `Zombie Mob`, 13 cards): **9 Implemented, 4 Partial**.
- **Visions (`vis`)** — completed across 5 batches (**50 Implemented, 54 Partial** across the 104 newly implemented cards, every card tested with a dedicated played engine test under `crates/cards/testkit/card_tests/`):
  - Batch 1 (`Aku Djinn` to `Feral Instinct`, 25 cards): **11 Implemented, 14 Partial**.
  - Batch 2 (`Fireblast` to `Kookus`, 25 cards): **15 Implemented, 10 Partial**.
  - Batch 3 (`Lead-Belly Chimera` to `Sands of Time`, 25 cards): **9 Implemented, 16 Partial**.
  - Batch 4 (`Shimmering Efreet` to `Vision Charm`, 25 cards): **13 Implemented, 12 Partial**.
  - Batch 5 (`Wand of Denial` to `Zhalfirin Crusader`, 4 cards): **2 Implemented, 2 Partial**.
- **Weatherlight (`wth`)** — completed across 5 batches (**65 Implemented, 50 Partial** across the 115 newly implemented cards, every card tested with a dedicated played engine test under `crates/cards/testkit/card_tests/`):
  - Batch 1 (`Abduction` to `Call of the Wild`, 25 cards): **13 Implemented, 12 Partial**.
  - Batch 2 (`Chimeric Sphere` to `Gerrard's Wisdom`, 25 cards): **13 Implemented, 12 Partial**.
  - Batch 3 (`Goblin Bomb` to `Necratog`, 25 cards): **13 Implemented, 12 Partial**.
  - Batch 4 (`Noble Benefactor` to `Thunderbolt`, 25 cards): **15 Implemented, 10 Partial**.
  - Batch 5 (`Timid Drake` to `Zombie Scavengers`, 15 cards): **11 Implemented, 4 Partial**.
- **Tempest (`tmp`)** — completed across 7 batches (**86 Implemented, 75 Partial** across the 161 newly implemented cards, every card tested with a dedicated played engine test under `crates/cards/testkit/card_tests/`):
  - Batch 1 (`Abandon Hope` to `Cursed Scroll`, 25 cards): **15 Implemented, 10 Partial**.
  - Batch 2 (`Dauthi Ghoul` to `Flailing Drake`, 25 cards): **10 Implemented, 15 Partial**.
  - Batch 3 (`Flickering Ward` to `Leeching Licid`, 25 cards): **13 Implemented, 12 Partial**.
  - Batch 4 (`Legacy's Allure` to `Phyrexian Splicer`, 25 cards): **10 Implemented, 15 Partial**.
  - Batch 5 (`Precognition` to `Segmented Wurm`, 25 cards): **15 Implemented, 10 Partial**.
  - Batch 6 (`Selenia, Dark Angel` to `Unstable Shapeshifter`, 25 cards): **19 Implemented, 6 Partial**.
  - Batch 7 (`Intuition` and `Vhati il-Dal` to `Worthy Cause`, 11 cards): **4 Implemented, 7 Partial**.
- **Stronghold (`sth`)** — completed across 4 batches (**35 Implemented, 49 Partial** across the 84 newly implemented cards, every card tested with a dedicated played engine test under `crates/cards/testkit/card_tests/`):
  - Batch 1 (`Acidic Sliver` to `Fling`, 25 cards): **11 Implemented, 14 Partial**.
  - Batch 2 (`Gliding Licid` to `Mogg Maniac`, 25 cards): **12 Implemented, 13 Partial**.
  - Batch 3 (`Mortuary` to `Verdant Touch`, 25 cards): **8 Implemented, 17 Partial**.
  - Batch 4 (`Volrath's Gardens` to `Warrior en-Kor`, 9 cards): **4 Implemented, 5 Partial**.
- **Exodus (`exo`)** — completed across 4 batches (**43 Implemented, 50 Partial** across the 93 newly implemented cards, every card tested with a dedicated played engine test under `crates/cards/testkit/card_tests/`):
  - Batch 1 (`Aether Tide` to `Fighting Chance`, 25 cards): **15 Implemented, 10 Partial**.
  - Batch 2 (`Flowstone Flood` to `Oath of Ghouls`, 25 cards): **8 Implemented, 17 Partial**.
  - Batch 3 (`Oath of Lieges` to `Skyshaper`, 25 cards): **12 Implemented, 13 Partial**.
  - Batch 4 (`Skyshroud Elite` to `Zealots en-Dal`, 18 cards): **8 Implemented, 10 Partial**.
- **Urza's Saga (`usg`)** — completed across 7 batches (**109 Implemented, 63 Partial** across the 172 newly implemented cards, every card tested with a dedicated played engine test under `crates/cards/testkit/card_tests/`):
  - Batch 1 (`Abundance` to `Congregate`, 25 cards): **20 Implemented, 5 Partial**.
  - Batch 2 (`Contamination` to `Fire Ants`, 25 cards): **16 Implemented, 9 Partial**.
  - Batch 3 (`Flesh Reaver` to `Imaginary Pet`, 25 cards): **20 Implemented, 5 Partial**.
  - Batch 4 (`Karn, Silver Golem` to `Persecute`, 25 cards): **17 Implemented, 8 Partial**.
  - Batch 5 (`Phyrexian Colossus` to `Shower of Sparks`, 25 cards): **10 Implemented, 15 Partial**.
  - Batch 6 (`Sleeper Agent` to `Vampiric Embrace`, 25 cards): **12 Implemented, 13 Partial**.
  - Batch 7 (`Vebulid` to `Worship`, 22 cards): **14 Implemented, 8 Partial**.
- **Urza's Legacy (`ulg`)** — completed across 4 batches (**64 Implemented, 21 Partial** across the 85 newly implemented cards, every card tested with a dedicated played engine test under `crates/cards/testkit/card_tests/`):
  - Batch 1 (`About Face` to `Hidden Gibbons`, 25 cards): **19 Implemented, 6 Partial**.
  - Batch 2 (`Hope and Glory` to `Rack and Ruin`, 25 cards): **16 Implemented, 9 Partial**.
  - Batch 3 (`Radiant's Dragoons` to `Treacherous Link`, 25 cards): **21 Implemented, 4 Partial**.
  - Batch 4 (`Treefolk Mystic` to `Yavimaya Granger`, 10 cards): **8 Implemented, 2 Partial**.
- **Urza's Destiny (`uds`)** — completed across 4 batches (**46 Implemented, 22 Partial, 17 Unimplemented (held back/stubs)** across the 85 newly added cards, every implemented/partial card tested with a dedicated played engine test under `crates/cards/testkit/card_tests/`):
  - Batch 1 (`Apprentice Necromancer` to `Gamekeeper`, 25 cards): **15 Implemented, 10 Partial**.
  - Batch 2 (`Goblin Festival` to `Phyrexian Negator`, 25 cards): **15 Implemented, 4 Partial, 6 Unimplemented (held back)**.
  - Batch 3 (`Plague Dogs` to `Telepathic Spies`, 25 cards): **9 Implemented, 7 Partial, 9 Unimplemented (held back)**.
  - Batch 4 (`Thorn Elemental` to `Yawgmoth's Bargain`, 10 cards): **7 Implemented, 1 Partial, 2 Unimplemented (held back)**.
- **Mercadian Masques (`mmq`)** — completed across 8 batches (**101 Implemented, 22 Partial, 63 Unimplemented (held back/stubs)** across the 186 newly added cards, every implemented/partial card tested with a dedicated played engine test under `crates/cards/testkit/card_tests/`):
  - Batch 1 (`Aerial Caravan` to `Cho-Arrim Bruiser`, 25 cards): **14 Implemented, 2 Partial, 9 Unimplemented (held back/stubs)** (`8 Implemented` machine-owned via `scriptgen`, `6 Implemented` + `2 Partial` hand-owned, and `9 Unimplemented` stubs).
  - Batch 2 (`Cho-Arrim Legate` to `Distorting Lens`, 25 cards): **10 Implemented, 5 Partial, 10 Unimplemented (held back/stubs)** (`9 Implemented` machine-owned via `scriptgen`, `1 Implemented` + `5 Partial` hand-owned, and `10 Unimplemented` stubs).
  - Batch 3 (`Enslaved Horror` to `Instigator`, 25 cards): **10 Implemented, 4 Partial, 11 Unimplemented (held back/stubs)** (`9 Implemented` machine-owned via `scriptgen`, `1 Implemented` + `4 Partial` hand-owned, and `11 Unimplemented` stubs).
  - Batch 4 (`Insubordination` to `Pangosaur`, 25 cards): **14 Implemented, 3 Partial, 8 Unimplemented (held back/stubs)** (`10 Implemented` machine-owned via `scriptgen`, `4 Implemented` + `3 Partial` hand-owned, and `8 Unimplemented` stubs).
  - Batch 5 (`Invigorate` to `Rishadan Footpad`, 25 cards): **12 Implemented, 3 Partial, 10 Unimplemented (held back/stubs)** (`9 Implemented` machine-owned via `scriptgen`, `3 Implemented` + `3 Partial` hand-owned, and `10 Unimplemented` stubs).
  - Batch 6 (`Rampart Crawler` to `Two-Headed Dragon`, 25 cards): **15 Implemented, 3 Partial, 7 Unimplemented (held back/stubs)**.
  - Batch 7 (`Ogre Taskmaster` to `Wall of Distortion`, 25 cards): **21 Implemented, 0 Partial, 4 Unimplemented (held back/stubs)**.
  - Batch 8 (`War Cadence` to `Wishmonger`, 11 cards): **5 Implemented, 2 Partial, 4 Unimplemented (held back/stubs)**.
- **Nemesis (`nem`)** — completed across 4 batches (**55 Implemented, 13 Partial, 32 Unimplemented (held back/stubs)** across the 100 newly added cards, every implemented/partial card tested with a dedicated played engine test under `crates/cards/testkit/card_tests/`):
  - Batch 1 (`Accumulated Knowledge` to `Eye of Yawgmoth`, 25 cards): **15 Implemented, 4 Partial, 6 Unimplemented (held back/stubs)** (`11 Implemented` machine-owned via `scriptgen`, `4 Implemented` + `4 Partial` hand-owned, and `6 Unimplemented` stubs).
  - Batch 2 (`Flint Golem` to `Netter en-Dal`, 25 cards): **13 Implemented, 4 Partial, 8 Unimplemented (held back/stubs)** (`12 Implemented` machine-owned via `scriptgen`, `1 Implemented` + `4 Partial` hand-owned, and `8 Unimplemented` stubs).
  - Batch 3 (`Noble Stand` to `Shrieking Mogg`, 25 cards): **11 Implemented, 4 Partial, 10 Unimplemented (held back/stubs)** (`11 Implemented` machine-owned via `scriptgen`, `4 Partial` hand-owned, and `10 Unimplemented` stubs).
  - Batch 4 (`Silkenfist Fighter` to `Woodripper`, 25 cards): **16 Implemented, 1 Partial, 8 Unimplemented (held back/stubs)** (`16 Implemented` machine-owned via `scriptgen`, `1 Partial` hand-owned, and `8 Unimplemented` stubs).
- **Prophecy (`pcy`)** — completed across 4 batches (full set 142/142 in pool: **83 Implemented, 7 Partial, 52 Unimplemented (held back/stubs)**, every implemented/partial card tested with a dedicated played engine test under `crates/cards/testkit/card_tests/`):
  - Batch 1 (`Abolish` to `Fickle Efreet`, 25 cards): **9 Implemented, 6 Partial, 10 Unimplemented (held back/stubs)** (`9 Implemented` machine-owned via `scriptgen`, `6 Partial` hand-owned, and `10 Unimplemented` stubs).
  - Batch 2 (`Flameshot` to `Mercenary Informer`, 25 cards): **7 Implemented, 2 Partial, 16 Unimplemented (held back/stubs)** (`7 Implemented` machine-owned via `scriptgen`, `2 Partial` hand-owned, and `16 Unimplemented` stubs).
  - Batch 3 (`Mine Bearer` to `Shrouded Serpent`, 25 cards): **10 Implemented, 0 Partial, 15 Unimplemented (held back/stubs)** (`10 Implemented` machine-owned via `scriptgen` and `15 Unimplemented` stubs).
  - Batch 4 (`Snag` to `Zerapa Minotaur`, 22 cards): **11 Implemented, 0 Partial, 11 Unimplemented (held back/stubs)** (`11 Implemented` machine-owned via `scriptgen` and `11 Unimplemented` stubs).
- **Invasion (`inv`)** — completed across 8 batches (full set 309/309 in pool: **162 Implemented, 0 Partial, 147 Unimplemented (held back/stubs)**):
  - Batch 1 (`Addle` to `Breath of Darigaaz`, 25 cards): **9 Implemented, 0 Partial, 16 Unimplemented (held back/stubs)**.
  - Batch 2 (`Callous Giant` to `Dredge`, 25 cards): **9 Implemented, 0 Partial, 16 Unimplemented (held back/stubs)**.
  - Batch 3 (`Dromar, the Banisher` to `Kavu Chameleon`, 25 cards): **7 Implemented, 0 Partial, 18 Unimplemented (held back/stubs)**.
  - Batch 4 (`Kavu Runner` to `Phyrexian Reaper`, 25 cards): **6 Implemented, 0 Partial, 19 Unimplemented (held back/stubs)**.
  - Batches 5–8 (`Phyrexian Slayer` to `Zanam Djinn`, 84 cards): **23 Implemented, 0 Partial, 61 Unimplemented (held back/stubs)**.
- **Planeshift (`pls`)** — completed across 4 batches (full set 141/141 in pool: **79 Implemented, 0 Partial, 62 Unimplemented (held back/stubs)**).
- **Apocalypse (`apc`)** — completed across 4 batches (full set 141/141 in pool: **70 Implemented, 0 Partial, 71 Unimplemented (held back/stubs)**).
- **Odyssey (`ody`)** — completed across 9 batches (full set 320/320 in pool: **157 Implemented, 0 Partial, 163 Unimplemented (held back/stubs)**).
- **Torment (`tor`)** — completed across 4 batches (full set 141/141 in pool: **61 Implemented, 0 Partial, 80 Unimplemented (held back/stubs)**).
- **Judgment (`jud`)** — completed across 4 batches (full set 140/140 in pool: **66 Implemented, 0 Partial, 74 Unimplemented (held back/stubs)**).
- **Onslaught (`ons`)** — completed across 3 batches (full set 319/319 in pool: **129 Implemented, 0 Partial, 190 Unimplemented (held back/stubs)**).
- **Legions (`lgn`)** — completed across 2 batches (full set 141/141 in pool: **55 Implemented, 0 Partial, 86 Unimplemented (held back/stubs)**).
- **Scourge (`scg`)** — completed across 2 batches (full set 140/140 in pool: **49 Implemented, 0 Partial, 91 Unimplemented (held back/stubs)**).
- **Mirrodin (`mrd`)** — in progress (267 first-printing identities in `set_mrd.rs`: **214 Implemented, 0 Partial, 1 Unimplemented, 52 Absent**):
  - Batch 1 (`Aether Spellbomb` to `Grip of Chaos`, 50 cards): **50 Implemented, 0 Partial, 0 Unimplemented** (`19 Implemented` machine-owned via `scriptgen` and `31 Implemented` hand-owned with full engine support for Entwine, Imprint, Affinity, and Mirrodin Batch 1 mechanics).
  - Batch 2 (`Granite Shard` to `Platinum Angel`, 50 cards): **50 Implemented, 0 Partial, 0 Unimplemented** (all machine-owned via `scriptgen`, with reusable engine support for turn control, coin-flip replacement, linked-exile copies and protection, dynamic artifact costs, and win/loss restrictions).

## PR #394 review snapshot (2026-10-23)

Measured from revision `4975f5442` by the native `site card-status` tool,
which validates the committed ledger, pool, exclusions and core index before
counting. This table counts **all first-printing identities in each set**,
including implementations inherited from before the reviewed batches. It is
not a sum of the author's individual batch claims. The dated review report
records test evidence and the three required local landing gates.

| First-print set | Total | Implemented | Partial | Unimplemented | Absent | Excluded |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ice | 346 | 257 | 57 | 31 | 0 | 1 |
| hml | 115 | 93 | 9 | 11 | 1 | 1 |
| all | 144 | 86 | 29 | 29 | 0 | 0 |
| mir | 313 | 224 | 31 | 58 | 0 | 0 |
| vis | 154 | 107 | 25 | 22 | 0 | 0 |
| wth | 161 | 112 | 23 | 26 | 0 | 0 |
| tmp | 298 | 232 | 40 | 26 | 0 | 0 |
| sth | 136 | 89 | 29 | 18 | 0 | 0 |
| exo | 137 | 91 | 25 | 21 | 0 | 0 |
| usg | 306 | 247 | 17 | 42 | 0 | 0 |
| ulg | 139 | 119 | 5 | 15 | 0 | 0 |
| uds | 141 | 73 | 4 | 4 | 60 | 0 |

Within the 1,350 reviewed identities: **793 Implemented, 260 Partial,
297 Unimplemented**. Whole pool: **10,693 definitions** — 10,058 Implemented,
294 Partial, 341 Unimplemented; no Generated cards. The remaining corpus is
22,986 Absent and 15 Excluded. Full findings and final verification belong to
`docs/history/2026-10-23-argon-review.md`.

## Partial completion, first batch (2026-10-25)

Eight Ice Age cards are fully implemented in this batch:
Arcum's Weathervane, Bone Shaman, Energy Storm, Fire Covenant, Incinerate,
Lhurgoyf, Lost Order of Jarkeld and Shyft. The 48 focused card/rule tests and
initial table-generation pipeline pass. Four generic reader forms pass all
382 codegen tests (191 scriptgen), and selective reclaim passes 98 xtask tests.
Fresh post-reclaim source/native measurements and table/hook checks pass.
The final rules gate passes (20,872 tests, 17 skipped), including the corrected
modifier population. Full `cargo dev gate` passes (23,109 workspace tests,
25 skipped, plus 4 API tests); both commands exit 0. Feature gate was not run,
and no push or land was performed.

At that first-batch checkpoint, the read-only join of all 346 first-printing Ice Age identities to
source coverage and exclusions measures **265 Implemented, 49 Partial,
31 Unimplemented, 0 Absent and 1 Excluded**. Whole-pool coverage then was
**10,066 Implemented, 286 Partial and 341 Unimplemented** (10,693 definitions).
Pre-reclaim validation measured 2,582 hand-owned, 7,770 machine-owned and 341
stubs. The four completed, fully read Arcum/Bone Shaman/Energy Storm/Incinerate
definitions return to generator ownership; fresh source measurement and native
validation confirm 2,578/7,774/341. Coverage is preserved by these ownership transfers;
no additional reader-driven promotion is claimed. The remaining Partial
backlog was open; the 49 remaining Ice Age Partials were then inventoried.
See `docs/history/2026-10-25-partial-completion.md` for the batch boundaries
and validation evidence. The older dated snapshots above remain historical.

## Bounded Ice Age continuation (2026-10-26)

The completed branch changes **18 existing Partial definitions to Implemented**
against `origin/main`: the initial eight above, Cloak of Confusion and Staff of
the Ages, then Dance of the Dead, Magus of the Unseen, Ray of Command, Lava Burst,
Meteor Shower, Fiery Justice, Soul Burn and Fumarole.

Current first-printing Ice Age coverage (346 Oracle IDs) is **275 Implemented,
39 Partial, 31 Unimplemented, 0 Absent and 1 Excluded**. The full printed set has
383 printing rows but 373 Oracle IDs: **302 Implemented, 39 Partial,
31 Unimplemented and 1 Excluded**. All 27 reprint Oracle IDs are implemented;
ten additional printing rows are basic-land art variants. **70 cards remain
unfinished**, so this is a bounded completion, not full-set completion.

Rules gate: **21,050 passed, 17 skipped, exit 0**.
Full desktop gate: **23,301 passed, 25 skipped; four API tests passed; exit 0**.
Formatting, Clippy, tests, cache, validation and API checks all passed.
Feature gate: **Passed, exit 0**. Client: 2,290 passed, including 39 devctl
checks. Gateway devtable Clippy/tests, dev-dylink, test-support, train without
play, fuzz, mutate, verification-hooks-shipped and crypto-bigint-scope all passed.
See `docs/history/2026-10-25-bounded-ice-continuation.md` for the exact scope.

## Wave 16 + Codegen Wave 28 pure-paper expansion (2026-11-26)

Implemented Engine Wave 16a/b/c (`ManaColorSpentToCast`, `ColorsOfManaSpentToCast`,
`EventManaSpentToCast`, `TokensCreatedThisTurn`, `LeftZoneThisTurn`,
`PermanentsSacrificedThisTurn`, `MustAttackPlayerThisCombat`,
`EventObjectDealsDamageEach`, `SpellCostExile`, `ControlledSubtypeOnCast`,
`BeheldCostPower`, `EncoreAbility`) and Codegen Wave 28a–d readers, promoting
**+92 machine-owned stubs** and adding **+942 pure-paper cards** (excluding
Un-sets/Acorn and Alchemy/digital-only cards; zero stub downgrades).

Whole pool after Wave 16 (`xtask validate`): **25,939 definitions** —
**25,275 finished** (**2,782 hand-owned `Implemented`** and **22,493
machine-owned `Generated`**) and **664 stubs**.

## Wave 17 + Codegen Wave 29 pure-paper expansion (2026-11-26)

Implemented Engine Wave 17a/b/c (`TriggerMultiplierMatching` / `TriggerCause`,
cast provenance queries `WasCast`/`WasCastByYou`/`CastFromZone`/`SourceWasCast`,
`Effect::Learn`, `Effect::Empower`, Coven `DistinctPowersAmong`, dynamic
`K:etbCounter` + `PutAllCountersFrom`, `K:Mayhem`, `SpellsCostLessManaByAmount`,
graveyard grants `Unearth`/`Scavenge`/`Dredge`/`MayCastFromGraveyardUsingAlt`,
`OneOrMoreCardsDiscarded`, `Effect::DoublePT`), Codegen Wave 29a–d multi-pass
readers, and client/AI/train targeting preflight coverage (`Enchanted`,
`Equipped`, `HasAnyCounter`, `eval_amount_at` public zone counts & life totals,
and `FaceDef.mayhem` feature enumeration), promoting **+35 machine-owned stubs**
and adding **+465 pure-paper cards** (`0` Un-sets/Acorn, `0` Alchemy/digital-only,
`0` stub downgrades).

Whole pool after Wave 17 (`xtask validate`): **26,404 definitions** —
**25,775 finished** (**2,782 hand-owned `Implemented`** and **22,993
machine-owned `Generated`**) and **629 stubs**.

## Wave 18 + Codegen Wave 30 pure-paper expansion (2026-11-26)

Implemented Engine Wave 18a/b/c (`Assist`, `Waterbend`, `GenericChoice` /
`AnyPlayerCost` / `MultiPlayerChoice`, stack statics, combat/planeswalker
attack guards, granted loyalty, control-exchange, counter manipulation, and
`Unless` / `TurnFaceUp` / APNAP replacements), Codegen Wave 30a–d readers
(plus `RepeatEach` + `ModifyEvent` snapshot fixes and `ThisWayBy(You)`
scoping), and client/AI public-view filter coverage (`OwnedBy`,
`AttackingYouOrYourPlaneswalker`, `DefendingPlayerIsYou`), promoting **+29
machine-owned stubs** and adding **+282 pure-paper cards** (`0` Un-sets/Acorn,
`0` Alchemy/digital-only, `0` stub downgrades).

Whole pool after Wave 18 (`xtask validate`): **26,686 definitions** —
**26,086 finished** (**2,782 hand-owned `Implemented`** and **23,304
machine-owned `Generated`**) and **600 stubs**.

## Wave 19 pure-paper expansion (2026-11-27)

Implemented all six Wave 19 Engine lanes (`eng-replacements-prev`,
`eng-zones-filters`, `eng-flip-omen`, `eng-animate-attach`,
`eng-choices-players`, `eng-costs-keywords`), both stub-drain lanes
(`stub-drain-1`, `stub-drain-2`), `w19-cg-*` / `w20-cg-*` codegen lanes, and
all six post-engine Wave 19 codegen lanes (`w19-post-repl-draw`,
`w19-post-repl-prev`, `w19-post-costs-keywords`, `w19-post-zones-filters`,
`w19-post-animate-attach`, `w19-post-choices-players`), followed by full
`xtask codegen` harvest and targeted verification (promoting **61** stubs and
**2** partials to hand-owned `Implemented`, adding **41** machine-owned
`Generated` cards with **5** honest codegen refusals reverted to stub, `0`
Un-sets/Acorn, `0` Alchemy/digital-only; *Shallow Grave* promoted to
`Implemented`, *Hollow Warrior* held back on `CantAttackUnlessYouTap` AI/attack
protocol support).

Whole pool after Wave 19 (`xtask validate`): **26,686 definitions** —
**26,184 finished** (**2,844 hand-owned `Implemented`** and **23,340
machine-owned `Generated`**) and **502 stubs** (**92 of 1,203** precon decks
playable).

## The league decks' cards (2026-12-23)

The decks of the language-model opponents wanted 31 cards that were not
finished. Written by hand, each with its played test:

- *Najeela, the Blade-Blossom*, *White Plume Adventurer*, *Phelia, Exuberant
  Shepherd*, *Karn, Scion of Urza*, *Delver of Secrets*, *Spider-Punk*,
  *Thousand-Faced Shadow*, *Mosswood Dreadknight*, *Brimaz, King of Oreskos*,
  *Satoru Umezawa*, *Seasoned Pyromancer*, *Crackling
  Drake*, *Tyvar the Bellicose*, *Steel Hellkite*, *Myr Battlesphere*, *Scroll
  Rack*, *Tangle Wire*, *Coveted Jewel*.
- Completed by the reader: *Windfall*, *Intuition*; new from it: *Gifts
  Ungiven*.
- Held back again by the review: *Combat Celebrant* (no exert at declare
  attackers; `docs/generated-held-back.md`).

*White Plume Adventurer*, *Tangle Wire*, *Scroll Rack*, *Windfall* and
*Intuition* were stubs or partly played before and stay so in a game below
rules revision 6 (`crates/cards/src/legacy/`). The words they brought are in
`docs/card-dsl.md` §"Words of the league decks' cards".

Eight more were written with new words: *Drown in the Loch*, *Kaito, Bane of
Nightmares*, *Utopia Sprawl*, *Skrelv, Defector Mite*, *Necromancy*, *Lim-Dûl's
Vault*, *Siren Stormtamer* and *Metalworker*. *Metalworker* and *Sacellum
Godspeaker* make mana for the cards revealed from rules revision 6 on.

## Inventory from the registry on 30 December 2026

The `ALL` table in `crates/cards/pool/src/generated.rs` has 29,858
definitions. Counting declarations and stub markers under `crates/cards/sets/`
gives the same total. This counts identities, including planes, once each.
The split declaration in `pcy/abolish.rs` counts as partial.

| Kind | Definitions |
| --- | ---: |
| Implemented | 14,477 |
| Generated | 14,933 |
| Partial | 106 |
| Stub | 342 |

Of these, `ohop` accounts for 39 implemented planes and one partial plane.
