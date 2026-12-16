# Generated cards held back from the pool

The full-corpus run (14.–15.10.2026, corpus `b6f135e649de`) took every script
the reader takes in full, except the cards below. `xtask batch` knows nothing
of this list and offers them again: leave them out until their cause is fixed,
then let them in and play them. Each cause is a reader, engine or fixture gap,
never a reason to edit a card by hand.

## Reader gaps

- **Kate Stewart** uses the actual time-counter placer. The generated trigger also creates a Soldier when an opponent adds time counters to a permanent Kate's controller controls (CR 603.2).
- Bloodhall Ooze, Graceful Antelope: optional "may" semantics the reader drops.
- Disembowel, Molder, Repeal: the target preview for X (its ceiling stays 6; the owner declined an exception list).
- Cogwork Spy, Deal Broker, Illusionary Informant, Myr Kinsmith: `validate`: the printing says "you may" and the code never asks.
- Rage-Scarred Berserker: `validate`: "you control" with no `Filter::ControlledByYou`.
- Lotus Ring: its granted mana ability has no printed line, and it is a priced granted mana ability with no board test.
- Demonmail Hauberk, Murderer's Axe: mana sheet row with neither printed sentence nor cost.
- Orzhov Locket, Letter of Acceptance: a written row that cannot name its printed sentence.
- Found by the review of PR #410 (01.11.2026), whose full run finished them wrong. Hand-owned since (`codegen --adopt-stub`, then written and played as printed in the same review, so a full run no longer writes over them); each reader rule is still wrong and still finishes any other card that prints the sentence the same way:
  - Hazy Homunculus: "can't be blocked as long as defending player controls an untapped land" comes out as plain unblockable (the condition is dropped in `scriptgen/statics.rs::cant_block_by`).
  - Wall of Vipers: "Destroy this creature and target creature it's blocking" loses "destroy this creature" (two +0/+0 pump links accepted, `scriptgen/effects.rs::pump_effect`; the `Destroy` link emits only the target).
  - Opalescence: `AddType$ Creature` with mana-value P/T is read as `Modifier::AnimateNoncreatureArtifact`, which also adds the artifact type (`scriptgen/statics.rs::pt_modifiers`; right only for artifacts). The card now uses `Modifier::CreatureWithManaValuePT`, which that rule could emit for a non-artifact filter.
  - Mercenary Informer: "target nontoken Mercenary" loses "nontoken" (the script's valid-string carries none; nothing holds the printed word against `Filter::IsToken`).
- Sarkhan's Dragonfire (corpus gap, found in the review of the Dig reader, 19.11.2026): its card prints "the rest on the bottom of your library in a random order", and the reference script's dig line carries no random order, so the reader writes `LookAtTopFind { …, random: false }`, an order the player chooses. Leave it out until the script says so.
- Diviner's Wand: its dual-grant sentence (`Equipped creature has "..." and "{4}: Draw a card."`) leaves both `GrantActivated` and `GrantTriggeredDefinition` without printed lines in `generated_lines.rs` (`lines::tests::every_grant_is_found_on_its_own_face`).
- Eladamri, Lord of Leaves Avatar: Vanguard card prints `{G}{G}` in its mana trigger while Scryfall carries an empty `color_identity`, tripping `lints::tests::faces::no_card_hides_a_color_it_prints`.
- Dune Mover: `validate`: optional `"you may"` is dropped (`SearchLibrary { ..., optional: false }`).
- Invasion of Vryn // Overloaded Mage-Ring: reference `CopySpellAbility` script omits `MayChooseTarget$ True`, so codegen writes `may_choose_new_targets: false` for `"You may choose new targets for the copy."` (`#326`).
- Bolshack Dragon: `Armored` subtype missing from `subtypes.rs` in `xtask validate`.
- Omenpath to Naya: `Omenpath` subtype missing from `subtypes.rs` in `xtask validate`.
- Psychic Whorl: lowers `"Target opponent"` to `TargetSpec::AnyPlayer` instead of an opponent target, flagged by `xtask validate`.
- Wildfire Awakener, Neutralize the Guards: `check_text` rejects the generated token's player target and `PumpFilter.controlled_by` lowering respectively.
- Osgood, Operation Double: cast trigger (`"When you cast this spell, create a token that's a copy of it, except it isn't legendary."`) lowers to stack `Effect::CopySpellOrAbility` instead of creating a token copy on the battlefield when resolved (CR 111.10 / CR 111.13).
- Dion, Bahamut's Dominant, Jill, Shiva's Dominant: Chapter III (`"Exile ..., then return it to the battlefield (front face up)."`) lowers `ExileSelfReturnAsFace { owner_control: true }` despite omitting `"under its owner's control"`, tripping `entries::every_self_return_comes_back_under_the_control_its_sentence_prints`.
- Hog-Monkey Rampage: `"creature an opponent controls"` lowers to `Filter::Not(&Filter::ControlledByYou)` instead of `Filter::ControlledByOpponent` (`xtask validate`).
- Feast of Worms: `Sacrifice` excluding the targeted permanent is currently refused by `scriptgen`.
- Forked-Branch Garami: dual `Soulshift 4` lowers as two single-target `Dies` triggers instead of one `"up to two target"` trigger matching its combined reminder text (`xtask validate`).
- Swashbuckler's Whip: its compound Equipment grant leaves `Modifier::GrantActivated` (`Discover 10`) without a printed line in `generated_lines.rs` (`lines::tests::every_grant_is_found_on_its_own_face`).
- Reroute: `scriptgen` emits nonexistent `TargetSpec::ActivatedAbility` instead of `TargetSpec::AbilityOnStack` for `"target activated ability with a single target"`.
- Rikala, Homarid King: corpus script erroneously marks its mandatory upkeep tide-counter trigger optional (`OptionalDecider$ You`), wrapping the entire trigger in `Effect::MayDo`.
- Furnace Scamp: `DealsCombatDamageToPlayer` lowers sacrifice-then-damage recipient as `TargetSpec::EventObject` instead of `DamagedPlayer`. Stale since a later reader fix: on 15.12.2026 the reader writes `TargetSpec::Player(PlayerRel::DamagedPlayer)` for it, as for Sword of War and Peace, which left this list that day with its card test; the Scamp still waits for its own.
- Temporal Firestorm: `DealDamageEach` is emitted inside `ChooseCard.then` (`max: TimesKicked`) instead of after `ChooseCard`, dealing 0 damage unkicked and duplicated damage when kicked twice.
- Taborax, Hope's Demise: `MayDo` wraps an unconditional `draw(1)` outside `IfCondition(Cleric)`, letting the controller draw when a non-Cleric dies.
- Durkwood Tracker: `TargetPower` fight-back lowers `Durkwood Tracker` (`ThisObject` damage) as the source dealing damage to itself instead of the target creature dealing damage to `Durkwood Tracker`.
- Batch drain holds (39 cards in `data/held-back.tsv` — 15 reader gaps, 16 lint gaps, 8 engine gaps including 2 lore/time-counter AI-guard holds):
  - `Sekki, Seasons' Guide`: `RemoveCounterSelf` emits `Amount::ThisWay` into `u16` field `n`.
  - `Cerebral Eruption`, `Specter's Shriek`, `The Kami War // O-Kagachi Made Manifest`: `ForEachRemembered` omits its required `filter` field.
  - `Corrupted Resolve`, `Anoint with Affliction`, `Bring the Ending`: emits nonexistent `PlayerRel::TargetController` instead of `ControllerOfTarget`.
  - `Titania, Voice of Gaea`, `Vanille, Cheerful l'Cie`: meld `TokenDef` emits `ManaColor` instead of `Color` in `ColorSet::from_slice`.
  - `Arni Brokenbrow`: Boast `SetDynamicPT` omits `"you may"` optionality wrapper (`xtask validate`).
  - `Knight Rampager`: `"target opponent chosen at random"` emits `ChoosePlayerAtRandom` without targeting (`xtask validate`).
  - `Flanking Licid`: MB2 pre-revision `"Summon Licid"` type line parses as `TypeSet::EMPTY` (`xtask validate`).
  - `Glaring Spotlight`, `Kaya, Bane of the Dead`: `xtask validate` `check_text` requires `Filter::ControlledByYou`/`Filter::ControlledByOpponent` beside `Modifier::IgnoreOpponentsHexproofMatching` (`lint-gap`).
  - `Gremlin Mine`: `xtask validate` `check_target_counts` misreads `"up to four charge counters from target"` as a target count (`lint-gap`).
  - `Cavern-Hoard Dragon`: `xtask validate` `check_text` requires `Filter::ControlledByOpponent` beside `HighestControlledCount(EachOpponent)` (`lint-gap`).
  - `Kumano Faces Kakkazan // Etching of Kumano`: `xtask validate` `check_text` requires `Filter::ControlledByYou` beside `DamagedByScope::SourceControllerThisTurn` (`lint-gap`).
  - `Onakke Oathkeeper`: `xtask validate` `check_text` requires `Filter::ControlledByYou` beside `AttackTaxTarget::PlaneswalkersYouControl` (`lint-gap`).
  - `Draugr Necromancer`, `Glimpse the Cosmos`, `Maestros Ascendancy`, `Serra Paragon`, `Intrepid Paleontologist`, `Noctis, Prince of Lucis`, `The Eighth Doctor`: `xtask validate` `check_optional` flags `"you may"` on `ZonePlayGrant` (`lint-gap`).
  - `Aetheric Amplifier`: `xtask validate` activation-cost check misses `modal_activated!` cost (`lint-gap`).
  - `Revival of the Ancestors`: `lints::tests::abilities::every_divided_damage_has_an_announcement_stage` flags `AbilityDef::Chapter` `PutCountersDivided` (`lint-gap`).
  - `Graf Rats`: meld card defines inline `TokenDef {` which fails `tokens::tests::no_card_file_defines_its_own_token` (`reader-gap`).
  - `Valleymaker`, `Victory Chimes`: `mana::sheet` row cannot name its printed sentence (`reader-gap`).
  - `Captive Audience`: `departed_control_tests` flags `"enters under the control of an opponent"` as player control (`lint-gap`).
  - `Cytoshape`, `Geier Reach Bandit // Vildin-Pack Alpha`, `Rhuk, Hexgold Nabber`, `Unexpected Request`: `EventObject` field unread by engine in `this_object_tests` (`engine-gap`). (Sigarda's Aid and Hammer of Nazahn left on 15.12.2026: the engine always read `AttachObject { object: EventObject }`; the census lacked its spelling.)
- Phase 2 Tier-1 drain holds (27 cards in `data/held-back.tsv` — 10 reader gaps, 11 lint gaps, 6 engine gaps including 1 lore/time-counter AI-guard hold; plus 3 readable stubs left uncompleted: `Mesmeric Fiend`, `Tayam, Luminous Enigma`, and `Dodecapod`):
  - `Brine Comber // Brinebound Gift`, `Silence the Believers`: emits nonexistent `Filter::AURA` (`reader-gap`).
  - `Thunderous Debut`: emits nonexistent `Condition::WasBargained` instead of `Bargained` (`reader-gap`).
  - `Emeria Shepherd`: emits nonexistent `Effect::IfObjectMatches` instead of `IfTargetMatches` (`reader-gap`).
  - `Fearsome Awakening`: `Effect::AddCounter` emits nonexistent `target` field (`reader-gap`).
  - `Lost in the Woods`: emits nonexistent `Effect::RemoveFromCombat` (`reader-gap`).
  - `The Sea Devils`: emits nonexistent `TargetSpec::Target` (`reader-gap`).
  - `Talara's Bane`: `Effect::ForEachRemembered` omits required `filter` field (`reader-gap`).
  - `Overflow Submatrix`: `xtask validate` `check_optional` flags omitted `"you may"` (`reader-gap`).
  - `Slimefoot's Survey`: spells basic land search as five subtypes instead of `SupertypeSet::BASIC` (`reader-gap`).
  - `Endrider Catalyzer`, `Gas Guzzler`, `Howlsquad Heavy`, `Kickoff Celebrations`, `Starting Column`: `every_grant_is_found_on_its_own_face` flags Max speed `Static` grant missing printed line (`lint-gap`).
  - `Littjara Kinseekers`, `Synchronized Eviction`: `xtask validate` `check_text` requires `Filter::ControlledByYou` (`lint-gap`).
  - `Loxodon Smiter`, `Nullhide Ferox`, `Obstinate Baloth`, `Wilt-Leaf Liege`: `xtask validate` `check_text` requires `Filter::ControlledByOpponent` beside `PutOntoBattlefieldOnOpponentDiscard` (`lint-gap`).
  - `Heaven Sent`: `Effect::ExileWithPermission { target: TargetSpec::ThisObject }` unread by resolver in `this_object_tests` (`engine-gap`).
  - `Brudiclad, Telchor Engineer`: `BecomeCopy { subject: This, original: EventObject }` unread by engine in `this_object_tests` (`engine-gap`).
  - `Jace Reawakened`, `Kellan Joins Up`, `Make Your Own Luck`: `Effect::Plot { target: TargetSpec::EventObject }` unread by engine in `this_object_tests` (`engine-gap`).
  - `The Moment`: upkeep time-counter trigger requires `#166` AI regression guard (`engine-gap`).
- Stage 2 drain (`PR #528` + `PR #529` -> `agy/goal-drain-w1-mema`) unblocked **21** previously held cards (`Aetheric Amplifier`, `Anoint with Affliction`, `Bring the Ending`, `Cavern-Hoard Dragon`, `Cerebral Eruption`, `Corrupted Resolve`, `Draugr Necromancer`, `Glaring Spotlight`, `Glimpse the Cosmos`, `Gremlin Mine`, `Intrepid Paleontologist`, `Kaya, Bane of the Dead`, `Maestros Ascendancy`, `Noctis, Prince of Lucis`, `Onakke Oathkeeper`, `Serra Paragon`, `Specter's Shriek`, `The Eighth Doctor`, `The Kami War // O-Kagachi Made Manifest`, `Valleymaker`, `Victory Chimes`), leaving **5** re-checked holds under updated blockers and **2** new Stage 2 holds in `data/held-back.tsv`:
  - `Charitable Levy`: `xtask validate` `check_optional` flags omitted `"you may"` on `SearchLibrary` (`reader-gap`).
  - `Construct a Cosmic Cube`: `departed_control_tests` flags player control sentence without known departure rule (`lint-gap`).
  - `Sekki, Seasons' Guide`: `DamageRider::is_valid_op` rejects `Effect::RemoveCounters` (`engine-gap`).
  - `Kumano Faces Kakkazan // Etching of Kumano`: `xtask validate` `check_text` requires `Filter::ControlledByYou` beside `DamagedByScope::SourceControllerThisTurn` (`lint-gap`).
  - `Titania, Voice of Gaea`, `Vanille, Cheerful l'Cie`: meld card defines inline `TokenDef {` which fails `tokens::tests::no_card_file_defines_its_own_token` (`reader-gap`).
  - `Talara's Bane`: `DiscardDefined { cards: Spec(EventObject) }` unread by engine in `this_object_tests` (`engine-gap`).

## Engine gaps

- **Ascendant Acolyte** can have its old upkeep trigger double counters on the permanent that returned after a blink. The doubling effect checks the source object ID without its incarnation (CR 400.7).
- **Hydra Trainer** allows exert as an attack cost before the linked targeted trigger is put on the stack. The generated body waits until an attack trigger resolves to ask about exerting (CR 508.1g, 607.2h, 701.43d).
- **Last March of the Ents** permits any number of creature cards from hand. The generated choice rejects selections larger than 255 in games that can legally hold more eligible cards (CR 107.1c).
- **Abzan Monument** reveals a basic land and puts it into hand before the shuffle. The generated search puts the shuffle first (CR 608.2c).
- **Abzan Beastmaster**, **Deepwood Denizen**, and **Last March of the Ents** use draw instructions that need the owner decision when the drawn card is a commander (CR 903.9b).
- **Eiganjo Dynastorian // Replenish** can offer another enchantment returning in the same event as an Aura’s host. For example, when Holy Strength and Courser of Kruphix return to an empty battlefield, Holy Strength must remain in the graveyard (CR 303.4f–g).
- **Grave Researcher // Reanimate**: when a legal target is prevented from entering the battlefield, `CaptureAffected` records no moved object, so the spell loses no life instead of life equal to that graveyard card's mana value.
- **Mimeofacture** shuffles the searched library after the found card enters. The search resolver shuffles first. This can change a publicly visible top card before Aura host selection and miss shuffle triggers from the entering permanent.
- **Night Dealings** (`9d52641e-b9ad-4781-a374-1d2868eb32a8`) and **Studious First-Year // Rampant Growth** (`58b0c737-0a84-4f9a-b3b7-300c5de43874`) shuffle before the found card moves when the printed order puts the move first. Night Dealings reveals and moves its find to hand. Rampant Growth moves its find to the battlefield tapped. The current public event order reverses the move and shuffle in both cases.
- **Encouraging Aviator // Jump** and nine other cards with self-preparing abilities remain held in `data/held-back.tsv`. From rules revision 1 the engine gap is closed: an attack trigger of an Aviator that was blinked before it resolved no longer prepares the new object (CR 400.7). They join the pool with a card batch, not with the engine fix (09.12.2026): a card added to the pool shifts the training vocabulary, so every converted shard changes.
- **Pack Hunt** (`3ee41993-9d14-43a8-bf92-433c4f3aab01`) stays a stub. Its search must reveal and put the finds into hand before shuffling. A found commander still needs its owner's choice to move it to the command zone instead of their hand (CR 903.9b).
- Clash of the Eikons, Maelstrom Djinn: lore/time counters; the AI guard wants a regression first (#166).
- All 12 previously listed pure-paper engine-gap cards (`Comet Storm`, `Strength of the Tajuru`, `Zethi, Arcane Blademaster`, `Kolaghan's Command`, `Silumgar's Command`, `Behold the Beyond`, `Keldon Warcaller`, `Mind Unbound`, `Cruel Sadist`, `Geistflame Reservoir`, `Ayula, Queen Among Bears`, `Hourglass of the Lost`) are now resolved and promoted to `Coverage::Implemented` via `TargetReq::count_is_times_kicked`, `Effect::ExileTargetsWithCounters`, `counters::KICK`, non-mana/targeted `RemoveCounterSelfX` (CR 601.2b–c), `#166` lore-counter AI regressions, and full behavioral card tests.

## Identity clashes

- **No Alchemy / digital-only or Un-set / Acorn exclusions** enter the pure-paper waves: the 26 Alchemy rebalanced cards (`A-*`), funny/Acorn sets, and digital-only mechanics remain outside pure-paper harvests until a dedicated Alchemy pass.
- **Wave 16 (2026-11-26)**: restored **51** previously held-back/downgraded cards (`Blood Tribute` via `AFLifeLost` fallthrough and ~50 Spacecraft `Station$` cards via `SetPower`/`SetToughness` threshold lowering), promoted **92** stubs to `Generated`, and added **942** pure-paper cards (leaving **664** stubs held by unmodelled mechanics, Un-set/Draft/Conspiracy rules, or the corpus/fixture gaps listed above).
- **Wave 17 (2026-11-26)**: promoted **35** machine-owned stubs (`664 -> 629` stubs) and added **465** pure-paper cards (`26,404` total definitions, `25,775` finished) via Engine Wave 17a/b/c + Codegen Wave 29a–d, with `0` stub downgrades and `0` Un-set/Acorn or Alchemy entries. On the client targeting side, **27** cards remain in `EXPECTED_BLIND` (`baylee-client`) where legal-target prediction genuinely depends on hidden/unannounced/engine-internal state (`X`, `DealtDamageThisTurn`, `EnteredThisTurn`, stack abilities, `CastFromZone`, or hidden counters).
- **Wave 18 (2026-11-26)**: promoted **29** machine-owned stubs (`629 -> 600` stubs) and added **282** pure-paper cards (`26,686` total definitions, `26,086` finished — `2,782` hand-owned, `23,304` machine-owned) via Engine Wave 18a/b/c + Codegen Wave 30a–d, with `0` stub downgrades and `0` Un-set/Acorn or Alchemy entries. On the client targeting side, **28** cards remain in `EXPECTED_BLIND` (+1: `Gang Up`, whose `PowerAtMostAmount(X)` depends on unannounced X).
- Hollow Warrior: `Pending::ChooseAttackers` does not yet expose cross-creature `CantAttackUnlessYouTap` non-attacking tap-cost constraints, so the house AI declares Hollow Warrior alongside the last untapped creature and is refused in `every_implemented_card_survives_a_game_6`.
- **Wave 19 (2026-11-27)**: promoted **61** stubs + **2** partials to `Implemented` (including *Shallow Grave*) and unlocked **41** stubs to `Generated` (with **5** honest-refusal reverts to stub and **1** hold on *Hollow Warrior*), bringing the pool to **26,686** total definitions (**26,184** finished — **2,844** hand-owned, **23,340** machine-owned — and **502** stubs, **92/1,203** precons playable; `0` Un-set/Acorn or Alchemy entries). On the client targeting side, **29** cards are in `EXPECTED_BLIND` (+1: *Backslide*, whose `Filter::HasMorph` checks face-down state intentionally hidden from client targeting).
- **Batch Drain (0.3.0 playable papers & stubs)**: completed **11** readable pool stubs (`-11` stubs, bringing the post-PR-#516 pool from `497` to **486** stubs; the remaining 6 readable stubs are `Hollow Warrior` plus 5 Conspiracy `Draft:`-only cards whose rules `scriptgen` reads as empty) and drained **524** pure-paper cards across Waves 1–3 (excluding **39** reader/lint/engine holds into `data/held-back.tsv` and **1** silver-bordered Un-set card `Mise` into `data/unplayable.tsv`), bringing the pool to **27,276** total definitions (**26,790** finished — **2,864** hand-owned, **23,926** machine-owned — and **486** stubs, **303/1,203** offered and **107/1,203** playable in training). On the client targeting side, **31** cards are in `EXPECTED_BLIND` (+2: *Grim Return* via `EnteredCurrentZoneThisTurn` and *Lullmage's Domination* via `CmcExactlyX`).
- **Phase 2 Tier-1 Immediate Free Drain (`agy/goal-drain-tier1` -> `agy/goal-all-paper-cards`)**: completed **20** newly readable pool stubs (`482 -> 462` stubs, `Coverage::Generated`; leaving `Hollow Warrior`, 5 Conspiracy `Draft:`-only stubs, and 3 held stub candidates *Mesmeric Fiend*, *Tayam, Luminous Enigma*, and *Dodecapod*) and drained **505** readable pure-paper cards (**525** total unlocked, holding **27** cards in `data/held-back.tsv` and **1** `mb2` playtest card *Common Black Removal* in `data/unplayable.tsv`), bringing the pool to **27,817** total definitions (**27,355** finished — **2,865** hand-owned, **24,490** machine-owned — and **462** stubs, **308/1,203** offered and **112/1,203** playable in training; `0` Un-set/Acorn or Alchemy entries). On the client targeting side, **32** cards are in `EXPECTED_BLIND` (+1: *Combo Attack* via `Filter::ControlledByYourTeam`). On the gamehost side, *Goldspan Dragon* (added in PR #520) is recorded in `priced_grants.rs` alongside real-board *Mimic* Treasure coverage in `view::tests::grants`.
- **Stage 2 Drain (unlocked by PR #528 + PR #529, `agy/goal-drain-w1-mema` -> `main`)**: completed **9** newly readable pool stubs (`462 -> 453` stubs, `Coverage::Generated`: *Angel's Trumpet*, *Aurification*, *Cephalid Vandal*, *Coral Reef*, *Delaying Shield*, *Mercadian Lift*, *Mine Layer*, *Temporal Distortion*, *Trap Digger`; leaving `Hollow Warrior`, 5 Conspiracy `Draft:`-only stubs, *Dodecapod*, *Mesmeric Fiend*, and *Tayam, Luminous Enigma*) and drained **97** newly readable pure-paper cards plus **21** unblocked entries from `data/held-back.tsv` (**118** newly drained cards, **127** total unlocked including stubs; **2** new holds and **5** updated re-holds leaving **114** total entries across `data/held-back.tsv`), also aligning `Effect::AddManaChoiceFor` with CR 605.1 (`Spectral Searchlight` `activated!` -> `mana_ability!`) and extending the `manasources` multi-add bundle window to `20..=35` (31 measured including *Arixmethes, Slumbering Isle*), bringing the pool to **27,938** total definitions (**27,485** finished — **2,865** hand-owned, **24,620** machine-owned — and **453** stubs, **347/1,203** offered and **112/1,203** playable in training; `0` Un-set/Acorn or Alchemy entries). On the client targeting side, **32** cards remain in `EXPECTED_BLIND` (`+0`).
