# Card batches in November 2026

## 2026-11-26 — Wave 18 public-view combat/owner filters (`OwnedBy`, `AttackingYouOrYourPlaneswalker`)

- **Combat defender & owner filters are public-view readable**: `PublicObject.owner`
  and `CombatView.attackers` carry enough state to evaluate `Filter::OwnedBy`,
  `Filter::AttackingYouOrYourPlaneswalker`, and `Filter::DefendingPlayerIsYou`
  in both `baylee-client` targeting and `baylee-ai`, returning `None` only when
  a defending planeswalker left the battlefield mid-combat or a battle protector
  would be needed.
- **`Gang Up` (`PowerAtMostAmount(X)`) belongs in `EXPECTED_BLIND`**: like other
  unannounced-X spells, its legal targets depend on chosen X (`EXPECTED_BLIND: 28`).

## 2026-11-26 — Wave 17 targeting preflight, `FaceDef` schema pins, and trailer hygiene

- **Client targeting must match every view-readable `Filter` before merging card waves**:
  `baylee-client`'s `the_pools_targets_are_a_population_this_client_can_read`
  fails whenever new cards emit filters that `client/src/targeting.rs` or
  `baylee-ai/src/filter.rs` leave unhandled (`Enchanted`, `Equipped`,
  `HasAnyCounter`, and public `Amount` bounds like `LifeTotal` or
  `CountOf(Battlefield | Graveyard)`). Only genuinely non-view-readable filters
  (such as `DealtDamageThisTurn`, `EnteredThisTurn`, unannounced `X`, or stack
  abilities) belong in `EXPECTED_BLIND` with explicit documented reasons.
- **Keep `baylee-train/build.rs` synced with `FaceDef` fields and stamp commit trailers early**:
  adding `FaceDef.mayhem` requires registering `"mayhem"` in
  `baylee-train/build.rs`'s optional `FaceDef` child list so `cardstructure`
  tests stay aligned; every card/DSL/engine commit must also carry
  `Card-Author: <model>` and `Review: pending` trailers before opening or
  updating a PR.

## 2026-11-26 — Wave 16 + Codegen Wave 28 pure-paper expansion

- **Gate new per-turn tracking fields behind explicit enablement flags**: adding
  `mana_types_spent` / `event_mana_spent` unconditionally to `PerTurn` hash
  state invalidated existing replay snapshots; gating hash inclusion on
  non-default `PerTurnTrackedFlag` state preserved byte-identical replays while
  still hashing whenever the mechanic is active.
- **Token scripts, `Station$` Spacecraft, and `TypeSet::PRINTED_ORDER`**:
  Codegen Wave 28 restored ~50 `Station$` Spacecraft cards and `Blood Tribute`
  (`AFLifeLost`), and `validate` required adding `Enchantment Artifact` order in
  `TypeSet::PRINTED_ORDER`, `RemoveAnyCounterX` / `Behold` / `EachOpponent+Recipient`
  recognizers in `xtask/src/check_text`, and Bird/Pirate/Moloid token sentences
  in `crates/cards/src/tokens/generated_sentences.rs`.

## 2026-11-23 — Optional additional costs that grant flash

`FaceDef.optional_cost_grants_flash` reuses `CastModeKind::OptionalCost`: the
ordinary cast keeps its printed timing and price, while paying the optional
mana adds instant timing through the existing total-cost pipeline. The reader
accepts `K:MayFlashCost` only as a fixed mana cost on the ordinary front-face
hand cast and refuses duplicates, conflicting optional modes, non-mana costs
and X costs. Ghitu Fire, Saproling Symbiosis, Rout and Twilight's Call now have
played tests on the opponent's turn, covering X and full payment, the creature
count, a purchased regeneration shield, and creature returns for both owners.

The card tests caught an integration gap that a direct wizard test did not:
`casting::has_priced_ways` must include `optional_cost`, or `LegalActions` never
publishes the route in `cast_ways` for a hand cast. The house AI, language-model
seat, trained planner and desktop client all consume that public route; their
ordinary timing checks keep the normal sorcery cast free of the surcharge.
Breaking Wave remains unread because `UntapAll.RememberUntapped` is still an
unclaimed parameter, not because of the optional flash reader.

## 2026-11-21 — Independent review of the final PR 439 card batches

Reviewed the Wave 16 unholds (`34b765a07`), E11 (`a7f3822e9`) and E12
(`04b837211`) against the printed abilities. Dai Li Indoctrination needs a
permanent-card filter in the revealed hand. Grim Giganotosaurus must survive
its own ability even when it is also an artifact. Infernal Captor and Caught
Red-Handed take control before they untap the permanent. Each correction is
covered by a reader regression. Artist's Talent exposed the use of counters
for Class levels. The engine now records a permanent's class level separately,
and the nine generated Classes and three hand-authored Classes use it.

Review of earlier batches also found that Lost Isle Calling needs the verse
counter count from before its exile cost, and Six must still offer a payable
Disturb cast when its granted Retrace cost cannot be paid. Teachings of the
Kirin checks for a card exiled from a graveyard. Those Old Scientists uses
different graveyard owners in chapters II and III. Astral Confrontation and
Apothecary White count the players currently under direct attack. The nine
newly read cards that damage a permanent and its controller now make one
damage event: Assembled Alphas, Burn the Accursed, Carnival // Carnage,
Chandra's Outrage, First Volley, Judgment Bolt, Neonate's Rush, Shocker,
Unshakable, and Unleash Shell. The same reader handles Kamahl's Sledge by
checking threshold before either amount is dealt. A subsequent instruction
such as Burn the Accursed's death replacement stays after the damage. Two
instructions joined by "then" still cause separate events. If Pariah
redirects the controller's damage to the same creature, enrage triggers
once for the combined damage (CR 120.4b, CR 614.9, CR 603.2c).

Play a copy effect with the same card on different faces in successive zones.
Grist can die to its own ultimate and then be copied as the creature card
in its graveyard. Soul Exchange needs the creature type of its additional
cost immediately before exile. Desculpting Blast needs the target's combat
status immediately before the bounce, including whether Reconnaissance
already removed it from combat. At a three-player table, Icingdeath's
Equipment trigger targets a creature of the player its bearer attacked.
The other opponent's creatures distinguish this from a generic opponent
filter. Wake the Dragon and Rekindling Phoenix also have played regressions
for control and temporary haste on the exact object their tokens affect.

## 2026-11-21 — Beat 17: Engine Waves 9a–10b, Codegen Wave 17a–17c, Unholds, Passes E11–E12 & Full 13-Crate Gate (`21,807` Conforming / `20,639` Playable)

- **Exhaustive Pool & Zero Remaining Unattempted Readable Scripts (`xtask reach-list --count 0 == 0`)**:
  - Cherry-picked **Codegen Wave 17a–17c** (`e91a05143`, `ad86ab2ce`, `d76e13cd1`: `Retrace`, `Riot`, `Unleash`, `Monstrous`/`Suspected`/`Scried` filters/triggers/conditions, `Radiation`/`ExchangeControlOfEventAndTarget`/`LoseGame`/`SkipNextCombatPhase`), **Unholds** (`34b765a07`, `+7`: *Abyssal Lotus* + 6 `PlayersOrTheirPermanents(Opponent)` damage-replacement cards), **Pass E11** (`a7f3822e9`, `+207`), and **Amended Pass E12** (`04b837211`, `+110` new + *Patriarch's Desire* stub upgrade `-1`, holding back *Rikala, Homarid King* `45284633-8aab-4078-ae5c-7b0d75efe2f5` for corpus `OptionalDecider$` defect).
  - During the unfiltered `baylee-engine --lib` `this_object_tests` audit, held back 5 additional Fall-C defective `Coverage::Generated` cards (`b10ad415-0aae-4d70-82e6-a4055a40cbe4` *Sword of War and Peace*, `d0868a52-5b19-4429-acf1-399f3ae8308c` *Furnace Scamp*, `a0f25ffa-0e53-4e38-8001-d595fd2c2045` *Temporal Firestorm*, `955abada-aba2-41c2-96ff-58e3679ad7e5` *Taborax, Hope's Demise*, `9216c2e5-4cfe-4945-b45f-20a1e0d308a0` *Durkwood Tracker*) in `data/held-back.tsv` & `docs/generated-held-back.md`, and *Death's Shadow* promoted automatically to `Coverage::Implemented` via `deaths_shadow_survives_below_thirteen_life_and_matches_unshielded_fields`.
  - Converged `xtask codegen --scripts` idempotently (`PASS3_IDEMPOTENT=OK`): **`21,807` conforming cards** (**`20,902` finished / `20,639` playable** = `11,017` `Implemented` + **`9,622` `Generated`**, `263` `Partial`, `905` stubs; `21,717` lines in `data/card-pool.txt`; `91` active held-back rows skipped in `data/held-back.tsv`; `1,245` tokens; `67 / 1,203` precons playable; **`0` remaining unattempted readable scripts** in `reach-list`; `transcode-report` **`20,218 / 34,482` = `58%`**).
- **Unified Engine Waves 9a + 9b + 9c + 10a + 10b (`a5db08b73`, `VIEW_VERSION = 107`, `PROTOCOL_VERSION = 64`, `OBJECT_BUDGET = 296`)**:
  - Landed `Umbra armor`, `Mobilize`, toughness combat damage / as-though-unblocked, `Detain`, `PlayersCantGainLife`, `CantBeSacrificed`, `Commit a Crime`, `Expend N`, `Clash`, `AdditionalCombatPhase`, `Transmute`, `Scavenge`, `CostPart::Either`, Opening-Hand Leylines/Chancellors, `The Ring Tempts You` (4 tiers), `Strive`, `Firebending N`, `Freerunning`, `Sneak`, `Sunburst`, `Ravenous`, `Graft`, `Outlast`, `Afterlife`, `Afflict`, `Reinforce`, `Endure`, `Splice`, `Awaken`, `Conspire`, `Cipher`, `Champion`, and `Tribute`, plus per-face back-face mandatory additional-cost capacity gating (`My Precious // Allure of Power` fix across all 8 `every_implemented_card_survives_a_game` shards).
- **Engine, Seat, Client & Commander Guard Fixes (`CR 702.124k/m`)**:
  - Fixed `leader_of` in `crates/cards/src/decks.rs` so legendary Backgrounds are pair-eligible (`!l.background` solo check kept) and `"the Doctor"` enforces `CR 702.124m` legendary `Time Lord Doctor` with no other creature types (excluding `Human Doctor` *Doctor Jane Foster*). Closed both remaining `ai_coverage_guards` `mechanic_debt` rows (`42` non-plain-Partner + `60` Infect/Wither) and `REACHABLE_CLOCKS` (`5` untargeted clock arrivals).
  - Closed all 14 unfiltered `baylee-engine --lib` failures across 3 audited slices (`2ac628f8e`, `632b65672`, `b9c6e531e`): payable Kicker/Waterbend test boards, `state.battlefield_seen()` in `crime::any_own_ability` (`CR 702.26b`) + phasing bookkeeping reasons in `state/objects.rs`, `StepBegin(PlayerRel::EachOtherPlayer)`, `EnterModifier::WithCountersIf` printed shielding + *Death's Shadow* `CR 704.5f` projection, CR 711.2a leveler strips + `attached_aura_board` + `KYREN_TOY` / `FULL_CORPUS_OTHER_PERMANENTS` + `TargetPrompt::Targets` convoke gating in `target_tests.rs`, `ThisObject`/`EventObject` pool censuses + `resolve/tokens.rs` / `resolve/immediate.rs` LKI + `resolve/zones.rs` `GraveyardToHand` card/zone guard.
  - Updated `baylee-ai` `activation_census` `(5065, 6476)`, blessed `baylee-seat` `prefix_precon_*.txt` (*Shipbreaker Kraken*, *Spitting Image*, ceiling `5,600 -> 5,700`), taught `baylee-client` `Filter::InZone` over public `PlayerView` zones (unblocking *Bilbo's Gambit*, *Reprieve*, *Spellscorn Coven*, *Unsubstantiate*; `EXPECTED_BLIND` = `24`), and updated `baylee-client::cardart` for shared FRA Prepared secondary spell faces (`Seed Suture`, `Peer Review`).
- **Full 13-Crate Verification Gate Green (`task-6622`, `task-6627`, `task-6636`, `task-6647`, `task-6720`, `task-6738`)**: `baylee-engine --lib` `2,908/2,908` (`3` ignored) + `footprint` `1` + `hostile_actions` `2` ignored, `baylee-ai` `434/434`, `baylee-cards-dsl` `99+1`, `baylee-view` `112/112` + `hostile_frames` `9/9`, `baylee-protocol` `52+17`, `baylee-gamehost --lib` `441/441` + `integration` `99/99`, `baylee-cards-codegen` `730/730`, `baylee-cards --lib` `169/169`, `baylee-card-tests-verification` `58/58`, `baylee-seat --lib` `563/563`, `baylee-client-core --lib -- --skip music::` `2,603/2,603`, `baylee-client --lib` `2,779/2,779`, `baylee-train --lib` `228/228`, `xtask` `151/151`, 13-crate `clippy --all-targets -- -D warnings` + `baylee-cards --lib` `clippy` (`0` warnings), `cargo fmt --all -- --check`, `codegen --tables --check`, `validate`, `reach-list --count 0`, and `git diff --check origin/main..HEAD` ALL PASS.

## 2026-11-21 — Beat 16: Engine Wave 8b, Codegen Wave 16a–16c, Unholds & Pass E10 (`21,488` Conforming / `20,321` Playable)

- **Cherry-picked 6 `PASS` commits cleanly onto Beat 15 `c3a065f41`**:
  - **Engine Wave 8b (`a117b9d8d` -> `e452fd3eb`, `Reviewed-by: gemini-4-argon-high (#446), pass`)**: `Retrace` (`KeywordSet::RETRACE = 86`), `Trigger::Scried`, `Monstrosity` (`Effect::Monstrosity`, `Rider::Monstrous` `211`, `Trigger::BecomesMonstrous`), `Suspect` (`Rider::Suspected` `212`, `PublicObject::suspected`, `VIEW_VERSION = 103`, `PROTOCOL_VERSION = 60`), `Riot` (`KeywordSet::RIOT = 87`, `Rider::RiotHaste` `213`), and `Unleash` (`KeywordSet::UNLEASH = 88`).
  - **Codegen Wave 16a (`fd824cb24` -> `692f32ccc`, `PASS` `#475`), Wave 16b (`b9f2b7ccb` -> `6d1942993`, `PASS` `#469`), Wave 16c (`db35e13b7` -> `6806f861d`, `PASS` `#470`)**: lowered Engine Wave 7b (`Exploit`, `Evolve`, `Bloodthirst`, `Craft`, `Incubate`) & Wave 8a (`Warp`, `Devour`, `Spree`, `{S}` snow mana & conditions), `Fabricate`, `Hideaway`, `Earthbend`, `MultiplyCounter`, `ChangeTargets`, `AffectedZone$ Stack`, graveyard target owners/static abilities, and `#436` *Abyssal Lotus* Descend threshold inference.
  - **Unholds (`9325dbd57` -> `6a7fe07c0`, `PASS` `#460`, `+29` cards) + Pass E10 (`314853bb1` -> `3d50c3766`, `PASS` `#473`, `+481` net)**: restored `22` Star Trek creature subtype cards + `Ambassador K'Ehleyr` + `Curse of Oblivion` + `Nimble Obstructionist` + `Lithoform Engine` + `Evasive Maneuvers` + `The Master, Mesmerist` + `Grakk the Pacifist`, held back `10` new defects (`Forked-Branch Garami`, `Swashbuckler's Whip`, `Blight Grenade`, `For the Common Good`, plus `6` `DamageRecipients::PlayersOrTheirPermanents(Opponent)` cards), and updated `activation_census` to `(4999, 6400)`.
  - **`xtask/src/check_text/mod.rs` fix (`026b0c809`)**: `format!("{def:?}")` prints `PlayersOrTheirPermanents(Opponent)` / `EachOpponent` / `You` without `PlayerRel::`, unblocking those 6 damage-replacement cards for Pass E11; `2x codegen --scripts` reconvergence upgraded `+3` more pool stubs (`divert`, `ground_seal`, `willbender`; `909 -> 906` stubs).
- **Verified (`task-5805`, `task-5809`)**: `validate` (**`21,488` conforming = `20,582` finished [`11,017` `Implemented` + `9,304` `Generated` = `20,321` playable + `261` `Partial`] + `906` stubs**; `67 / 1,203` precons playable), `codegen --tables --check` PASS, `transcode-report`: **`20,096 / 34,482` (`58%`)** (`758 / 864` tokens, `140 / 188` rules-bearing), `fmt --check` & `git diff --check` PASS, `baylee-cards-dsl` `97+1`, `baylee-view` `112/112` + `hostile_frames` `9/9`, `baylee-protocol` `52+17`, `baylee-engine` `155/155` + `footprint` `2/2` + `hostile_actions` `15/15`, `baylee-gamehost --lib` `191/191` + `integration` `53/53`, `baylee-cards-codegen` `723/723`, `baylee-cards --lib` `169/169`, `baylee-card-tests-verification` `58/58`, `baylee-ai --lib` `432/432`, `baylee-seat` `narrator::tests::` `138/138`, `baylee-client-core --lib -- --skip music::` `2,603/2,603`, `baylee-client --lib` `212/212`, `baylee-train --lib` `92/92`, `xtask` `151/151`, and 13-crate `clippy --all-targets -- -D warnings` (`0` warnings).

## 2026-11-21 — Beat 15: Codegen Wave 15a–15c, Pass E9 & Star Trek Subtypes (`20,978` Conforming / `19,808` Playable)

- **Codegen Wave 15a (`602ca57ca`, cherry-picked as `556ee124f`, `PASS` `#441`), Wave 15b (`e851feabc`, `e84bbb5a2`, `PASS` `#432`), Wave 15c (`9d3ced455`, `49f0cd6bd`, `PASS` `#443`) + Pass E9 (`4fc216528`, `63c9ddad4`, `PASS` `#438`)**:
  - Landed `Impending`, all 6 `GiftKind` variants + `Trigger::GaveGift` + `Condition::GiftWasPromised`, conditional `K:etbCounter:` (`EnterModifier::WithCountersIf`), `ChooseMove::ExileLinked`, `Effect::RegisterDelayedTrigger`, `Effect::CreateEmblem`, dual-target chains, `#421` *Curse of Oblivion*, `#425` *Nimble Obstructionist*, `#436` *Ambassador K'Ehleyr*, plus commit `5d73d9027` supplementing 16 Star Trek creature subtypes in `baylee-cards-codegen/src/scryfall.rs` and allowing `"can't attack or block"` for `KeywordSet::CANT_BLOCK` in `xtask/src/check_text`.
  - Ran `2x xtask codegen --scripts` reconvergence atop `63c9ddad4`, **upgrading `+22` existing pool stubs** (`931 -> 909` stubs) and bumping `crates/baylee-ai/src/tests/worth_tests/activation_census/mod.rs` `(4865, 6209) -> (4865, 6210)` (`+1` contextual activation).
- **Verified (`task-5492`, `task-5511`, `task-5556`, `task-5589`)**: `validate` (**`20,978` conforming = `20,069` finished [`11,017` `Implemented` + `8,791` `Generated` = `19,808` playable + `261` `Partial`] + `909` stubs**), `codegen --tables --check` PASS, `transcode-report`: **`19,867 / 34,482` (`57%`)** (`758 / 864` token scripts, `140 / 188` rules-bearing), `fmt --check` PASS, `git diff --check` PASS, `baylee-cards-codegen` `710/710`, `baylee-cards --lib` `169/169`, `baylee-card-tests-verification` `58/58`, `baylee-ai --lib` `432/432`, `baylee-seat` `narrator::tests::` `138/138`, `baylee-client --lib -- choices::` `54/54`, `baylee-train --lib -- features4:: features7::` `38/38`, `xtask` `151/151`, and 13-crate `clippy --all-targets -- -D warnings` (`0` warnings).

## 2026-11-21 — Beat 14: Engine Wave 8a (`3dbcb6055`) & `VIEW_VERSION = 102` Foresight Pin (`828d6ea29`)

- **Engine Wave 8a (`fee525383`, cherry-picked as `3dbcb6055`, `Reviewed-by: gemini-4-argon-high (#437), pass`)**:
  - Landed `Warp [cost]` (`KeywordSet::WARP = 81`, `FaceDef::warp`, `CastModeKind::Warp`, `Rider::WarpedSpell` tag `201`, `WARP_EXILE`, `Rider::WarpedInExile` tag `202`, `PublicObject::warped`, `Filter::WarpedInExile`, `Trigger::SpellWarped`, `Condition::WarpCostPaid`, `Condition::SpellWarpedThisTurn`, `Amount::SpellsWarpedThisTurn`), Snow Mana `{S}` completeness (`ManaPool::snow_total`, `ManaPoolView::snow`, `PaidRecord::snow_mana_spent`, `Rider::SnowManaSpent` tag `203`, `Amount::SnowManaSpentToCast`, `Condition::SnowManaWasSpent`, `Filter::CmcAtMostSnowManaSpent`, floating snow preservation in `manaplan.rs`), `Devour N` (`KeywordSet::DEVOUR = 82`, `EnterModifier::Devour`, `ChoicePrompt::Devour`, `Amount::EntrySacrifices`), and `Spree` (`KeywordSet::SPREE = 83`, `ExtraTargetInstance`, `WizardStage::ExtraTargets`, `ModalTargetStep`, 3+ target clauses across modes, within-mode `second_targets`, `Plot` + `Spree`).
  - **Combined-merge catches**: Restored `first_ref` (`Slot::Second(0)`) in `crates/baylee-engine/src/engine/progress/stack.rs::target_legality` for `Filter::SharesCreatureTypeWithOtherTarget` (+ regression test in `wave8a_warp_snow_devour_spree.rs`), defaulted `clause_idx.unwrap_or(0)` in `crates/baylee-engine/src/engine/decision.rs::asked_mode` on non-target wizard stages, and kept `#[allow(clippy::too_many_lines)]` on exhaustive `redeal.rs::rider_object`. Bumped `VIEW_VERSION = 102` (`wire_shape` `(102, 17_762_471_742_051_875_900)`), `PROTOCOL_VERSION = 59`, and `narrator::KEYWORDS` (`70`).
  - **Foresight generation-7 pin (`828d6ea29`)**: `ManaPoolView::snow` and `PublicObject::warped` changed `baylee_core::wire::encode` bytes hashed by `stall::position(&view)` -> `world_seed` (`foresight-generation-7.json` updated for both tuples while leaving `foresight-generation-7-pool.txt`, `generation_pins` (`generation=6`), and `sharp-2026-11` untouched, `53/53` integration PASS).
  - Verified (`task-5300`, `task-5442`, `task-5269`): `fmt --check` PASS, `git diff --check` PASS, `baylee-cards-dsl` `97+1`, `baylee-view` `112/112` + `hostile_frames` `9/9`, `baylee-protocol` `52+17`, `baylee-engine` (`offer_tests::`, `keyword_tests::`, `vocabulary_tests::`, `state::tests::`, `choice::choice_tests::`, `wave8a::`) `157/157` + `footprint` `2/2` + `hostile_actions` `15/15`, `baylee-gamehost --lib` (`record::seen::`, `view::`, `foresight::`) `191/191` + `integration` (`generation_pins::`, `reference_profile::`, `ai_decisions::`, `ai_target_sides::`) `53/53`, `baylee-cards --lib` `169/169`, `baylee-cards-codegen --lib -- lines::` `65/65`, `baylee-ai --lib` `432/432`, `baylee-seat` `138/138`, `baylee-client-core --lib -- --skip music::` `2,603/2,603`, `baylee-client --lib` `212/212`, `baylee-train --lib` `84/84`, `xtask` `150/150`, and 13-crate `clippy --all-targets -- -D warnings` (`0` warnings).

## 2026-11-21 — Beat 13: Engine Wave 7b (`0d141c6f6`)

- **Engine Wave 7b (`e9ad29e1d`, cherry-picked as `0d141c6f6`, `Reviewed-by: gemini-4-argon-high (#433), pass`)**:
  - Landed `Incubate N` + double-faced tokens (`TokenDef::back_face`, `INCUBATOR_TOKEN` // `PHYREXIAN_TOKEN`, `Effect::Incubate`, `Rider::AbilitySourceFace(u8)` hash tag `191`, `CR 701.51`), `Exploit` (`KeywordSet::EXPLOIT = 76`, `Effect::Exploit`, `AwaitingOp::Exploit = 151`, `Trigger::Exploited`, `CR 702.110`), `Craft` (`CostPart::CraftMaterials`, `Rider::CraftMaterial(DamageSourceRef)` hash tag `192`, `Effect::ReturnCraftedTransformed`, `CR 702.167a–c`), `Evolve` (`KeywordSet::EVOLVE = 77`, `Condition::EvolveFromEvent`, `CR 702.100`), `Bloodthirst N` (`KeywordSet::BLOODTHIRST = 78`, `Condition::OpponentDealtDamageThisTurn`, `Amount::DamageDealtToOpponentsThisTurn`, `EnterModifier::Bloodthirst`, `CR 702.54`), and stack `RemoveCounterSelfX` (`eval::announced_x`, `Condition::XAtLeast`).
  - Preserved `a_plain_face_keeps_its_41_children == 41`, resolved `KEYWORDS` array length (`64 -> 67`) in `baylee-seat/src/narrator/words.rs`, and extracted conditional state/object replay hashing.
  - Verified (`task-5034`): `fmt --check` PASS, `baylee-cards-dsl` `97+1` PASS, `baylee-view` `112/112` + `hostile_frames` `9/9`, `baylee-protocol` `52+17`, `baylee-engine` (`offer_tests::`, `keyword_tests::`, `vocabulary_tests::`, `state::tests::`, `choice::choice_tests::`, `wave7a::`, `wave7b::`) `165/165` + `footprint` `2/2` + `hostile_actions` `15/15`, `baylee-gamehost --lib` `191/191` + `integration` `53/53`, `baylee-cards --lib` `169/169`, `baylee-cards-codegen --lib -- lines::` `65/65`, `baylee-ai --lib` `432/432`, `baylee-seat --lib -- narrator::tests::` `138/138`, `baylee-client-core --lib` `2,680/2,680`, `baylee-client --lib` (`abilities::`, `reach::`, `input::`, `choices::`) `194/194`, `baylee-train --lib` (`cardstructure::`, `features4::`, `features7::`, `encoder_contract::`) `84/84`, `xtask` `150/150`, and 13-crate `clippy --all-targets -- -D warnings` (`0` warnings).

## 2026-11-21 — Beat 12 (Part 2): Pass E8 + Wave 14 Reconvergence (`20,796` Conforming / `19,620` Playable)

- **Pass E8 (`09addf2e0`, `PASS` `#427`) + Commit 1 (`ac52f60c3`, `PASS` `#417`) Reconverged with Codegen Wave 14a–14c**:
  - Merged `+7` unheld Wave 13 cards, `+5` completed pool stubs, and `+989` generated cards (`20,796` conforming cards total, `+996` over Beat 10's `19,800`), then ran `2x xtask codegen --scripts` atop Codegen Wave 14a–14c (`cd2051977`), **automatically upgrading `+18` more existing pool stubs** (`blazing_salvo`, `blessed_wind`, `chill_haunting`, `dwarven_driller`, `dwarven_scorcher`, `form_of_the_dragon`, `gratuitous_violence`, `krosan_vorine`, `lava_blister`, `molten_influence`, `nostalgic_dreams`, `recoup`, `restless_dreams`, `sickening_dreams`, `skeletal_scrying`, `skullscorch`, `turbulent_dreams`, `vengeful_dreams`), reducing remaining pool stubs from `936` down to **`913`**.
  - Updated `crates/baylee-ai/src/tests/worth_tests/activation_census/mod.rs` `(4808, 6142) -> (4810, 6144)` (`+2` read activations from *Dwarven Driller* + *Dwarven Scorcher*).
  - Verified (`task-4857` + `task-4881`): `2x codegen --scripts` (`20,796` cards, `1,229` tokens), `codegen --tables --check`, `validate` (**`20,796` conforming = `19,883` finished [`11,015` `Implemented` + `8,605` `Generated` = `19,620` playable + `263` `Partial`] + `913` stubs**), `fmt --check` PASS; `baylee-engine --lib -- offer_tests:: keyword_tests:: vocabulary_tests::` `55/55`; `baylee-cards --lib` `169/169`; `baylee-card-tests-verification` `58/58`; `baylee-ai --lib` `432/432`; `baylee-seat` `narrator::tests::` `138/138`; `baylee-client --lib -- choices::` `54/54`; `baylee-train --lib -- features4:: features7::` `38/38`; `xtask` `150/150`; `clippy --all-targets -- -D warnings` (`baylee-cards`, `baylee-ai`, `baylee-seat`, `baylee-client`, `xtask`) `0` warnings.

## 2026-11-21 — Beat 12 (Part 1): Codegen Wave 14a–14c (`19,751 / 34,482` = `57%`) & `check_text` / `pt_fault` Fixes

- **Codegen Wave 14a–14c (`Reviewed: a8bb6673e, 518e04a7d, 746f0f400`, `Reviewed-by: gemini-4-argon-high (#406, #413, #418), pass`)**:
  - Merged zero-conflict across `mana.rs`/`targets.rs`/`statics.rs`/`prevention.rs`/`protection52.rs` (`e77c4f904`), `chains.rs`/`effects.rs`/`triggers.rs` (`84625fe38`), and `stubgen.rs`/`tokengen.rs`/`keywords.rs`/`activated.rs`/`atoms.rs`/`constants.rs` (`e32a19e5b`).
  - Added combine-time fixes: `activated.rs` `spec.contains("Ctrl")` guard + `filter_expr_in_zone(..., true)` on `Discard<X/...>` / `ExileFromGrave<X/...>` (harmonizing Wave 14a/14b against `CR 109.4`), `tests/blocks_and_conditions.rs` positive `UnlessCost$ DamageYou<2>` check, `xtask/src/check_text/mod.rs::filters_theirs` (`ObjectOfEachOpponent(`, `PlayersOrTheirPermanents(Opponent)`, `TargetSpec::AnyOpponent` + `controlled_by: Chosen` for *Wail of War* / *Omega* / *Torbran* / *Solphim*), and `crates/cards/src/lints/faces.rs::pt_fault` + `becomes_creature_on_self` allowing non-animating Spacecraft (*The Eternity Elevator*) with `power: None, toughness: None`.
  - Verified (`task-4808`): `fmt --check` PASS, `baylee-cards-codegen` `699/699` PASS, `baylee-cards --lib -- lints::` `50/50` PASS, `xtask` `150/150` PASS, `clippy --all-targets -- -D warnings` `0` warnings; `transcode-report`: **`19,751 / 34,482` (`57%`, `+445` over Beat 10)** full corpus scripts read in full, **`756 / 864` token scripts (`139 / 188` rules-bearing, `756` names, `0` collisions)**, **`34 / 935` pool stubs** readable.

## 2026-11-21 — Beat 11: Engine Wave 7a (`a2bb95d64`), `SearchLibrary` `CR 701.23b` Fix & Client `join_rules`

- **Engine Wave 7a (`5c00a087c`, merged as `a2bb95d64`, `Reviewed-by: gemini-4-argon-high (#410), pass`)**:
  - Landed `ChooseMove::ExileLinked` (`CR 610.3a–b`, unblocking `#349`/`#350` linked exile without triggering `#349` on unlinked `Exile`), `EnterModifier::WithCountersIf` (`Condition`, conditional ETB counters for `105` `etbCounter` scripts), `KeywordSet::IMPENDING` + `FaceDef::impending` + `Rider::ImpendingPaid` (hash tag `181`, `CR 702.176`), and `FaceDef::gift` + `GiftKind` + `Rider::GiftPromisedTo` (hash tag `182`) + `Condition::GiftWasPromised` + `Effect::DeliverGift` + `Trigger::GaveGift` (`CR 702.174`), bumping `PROTOCOL_VERSION = 58` (`VIEW_VERSION = 101`).
- **Two pool/client invariants caught and closed on `19,800`-card merge**:
  - `crates/baylee-cards-codegen/src/scriptgen/effects.rs::resolve_search_optional`: enforced `CR 701.23b` / `CR 701.23d` uniformly across both `Count$Threshold.<hi>.<lo>` and plain-count `SearchLibrary` paths, regenerating `crates/cards/sets/2002/src/tor/far_wanderings.rs` (`optional: false` -> `true` on the 3-card `then` branch) and passing `baylee-engine` `vocabulary_tests::only_a_quantity_only_search_may_require_an_exact_count`.
  - `crates/baylee-client-table/src/cardtext.rs::join_rules`: shared rule-block joiner stripping mid-sentence reminder blocks without inserting a space before punctuation (`choices.rs`, `hud/stack/sentence.rs::ability_line`), fixing `choices::tests::every_mode_in_the_pool_is_a_row_in_the_card_s_words` for MH3 *Inspired Inventor* (`"You get {E}{E}{E}."`).
- **Verified (`task-4609`, `task-4642`, `task-4723`, `task-4735`)**: `2x codegen --scripts` (`19,800` cards, `1,203` tokens), `codegen --tables --check`, `validate`, `fmt --check`, `baylee-cards-dsl`, `baylee-view` + `hostile_frames` (`9/9`), `baylee-protocol`, `baylee-engine` (`offer_tests::`, `keyword_tests::`, `vocabulary_tests::`, `wave7a_impending_gift_linked_counters::` `60/60`, `footprint` `2/2`, `hostile_actions` `15/15`), `baylee-gamehost --lib` (`191/191`) + `integration` (`generation_pins:: reference_profile:: ai_decisions:: ai_target_sides::` `53/53`), `baylee-cards --lib` (`169/169`), `baylee-cards-codegen` (`687/687` + integration), `baylee-ai --lib` (`432/432`), `baylee-seat` `narrator::tests::` (`138/138`), `baylee-client-core --lib` (`2,679/2,679`), `baylee-client --lib` (`230/230`), `baylee-train --lib` (`84/84`), `xtask` (`150/150`), and 13-crate `clippy --all-targets -- -D warnings` (`0` warnings).

## 2026-11-21 — Beat 10: Codegen Wave 13a–13c (`36f7fa3a8`) & Pass E6 + E7 (`19,800` Conforming / `18,601` Playable)

- **Pass E6 + E7 + Wave 13 Reconvergence (`d59a1c2ea`, `4f94eb054`, `d75ec6f2f`, `95c3d9ff6`, reviewed `PASS` `#352/#377/#391`)**:
  - Merged `+1,976` new pool cards through `2026-q2` (`17,824 -> 19,800` conforming cards), reconverged `2x codegen --scripts` with Wave 13 (upgrading `+23` additional pool stubs automatically), and added `Filter::{INSTANT, SORCERY}` + `NAMED` + `docs/card-dsl.md` for `targets.rs` (`warping_wail.rs`, `arcane_infusion.rs`).
  - Verified (`task-4376` + `task-4422`): **`19,800` conforming** (`18,864` finished = `11,015` `Implemented` + **`7,586` `Generated`** [`18,601` playable] + `263` `Partial`; **`936` stubs** remaining; `67 / 1,203` retail precons playable), `baylee-ai` `432/432` (`activation_census` `(4664, 5953)`), `baylee-seat` `138/138` (narrator goldens clean with *Dance of the Elements* +7 precon cards), `baylee-cards` `169/169`, `baylee-card-tests-verification` `58/58`, `clippy --all-targets -- -D warnings` `0` warnings.
- **Codegen Wave 13a–13c (`Reviewed: fb701e17c, 558182c5d, 3ed9976b9`, `Reviewed-by: gemini-4-argon-high (#392, #395), pass`):**
  - Merged zero-conflict across `targets.rs`/`mana.rs` (Wave 13b `f27808e6a`), `chains.rs`/`effects.rs`/`triggers.rs` (Wave 13c `b01df558b`), and `body.rs`/`stubgen.rs`/`tokengen.rs`/`keywords.rs`/`activated.rs`/`constants.rs`/`atoms.rs` (Wave 13a `b07c34397`), plus resolved `tests/saga_ward_convoke.rs:2087` coordination (`AB$ Mana` + explicit non-mana `SubCounter<X/CHARGE>` refusal test).
  - Lowered Wave 6b **`Plot`**, **`Casualty N`**, **`Backup N`**, fixed `#374` (`Archmage of Echoes` `Permanent` type filter on `SpellCast` + `Osgood, Operation Double` token-copy refusal) and `#370` (`CardBody::prune_unused_statics()` for `TARGET1`, non-mana `RemoveCounterSelfX` guard), and widened stack targeting/zone changes, *Brainstorm*-style `Hand -> Library` puts, bite damage, player targets/relations, and `with/without<Keyword>` atoms.
  - Verified (`task-4279`): `baylee-cards-codegen` `686/686` unit + all integration suites PASS, `xtask` `150/150` PASS, `clippy --all-targets -- -D warnings` `0` warnings; `transcode-report`: **`19,306 / 34,482` (`55%`, `+120`)** full corpus scripts read in full, **`754 / 864`** token scripts (`137 / 188` rules-bearing, `0` collisions).

## 2026-11-21 — Beat 9: Engine Wave 6a (`f069dcb75`) & Gamehost Pin Re-Record (`33cdb39fc`)

- **Engine Wave 6a (`Reviewed: b764cb8ab`, merged as `f069dcb75`, `Reviewed-by: gemini-4-argon-high (#384), pass`)**: Landed `SpellMode::second_targets` on `ModalTriggered`/`ModalActivated`, `CostPart::{DealDamageToYou, DiscardX, ExileFromGraveyardX, Forage}` + counted-`X` parity, `KeywordSet::MODULAR = 62` (`EnterModifier::modular`, `Departure::modular_instances`), and `KeywordSet::SOULBOND = 63` (`Rider::PairedWith` tag `151`, `Condition::{IsPaired, SoulbondSelfCanPair, SoulbondEventCanPair}`, `Effect::SoulbondPair`, `Filter::PairedWithSource`, `PublicObject::paired_with`).
- **Generation-7/reference pin discipline**: Gated `crates/baylee-ai/src/optional.rs` `target_side::effects_side` check behind `self.aims_by_side()` (`AIProfile::TARGET_SIDES`, generation 11), and re-recorded `sharp-2026-11.json`, `generation-6.json`, and `foresight-generation-7.json` (preserving frozen `foresight-generation-7-pool.txt`) in dedicated commit `33cdb39fc` for `652970e6f`'s `WizardStage::Kicker` `announced_cost_payable` omission of unpayable Kicker prompts.
- Also noted 2 pre-existing `ai_coverage_guards` items (`mechanic_debt` Commander pairings, `time_counters` *Lavacore Elemental*/*Scroll of the Masters*/*Soultether Golem*) to address alongside Pass E6+E7 integration.

## 2026-11-21 — Beat 8: Engine Wave 6c (`079d573b0`) & `check_text` UTF-8 Fix (`07b4050ed`)

- **Engine Wave 6c** (`079d573b0`): Landed `Modifier::MaxBlockers(u8)`, noncombat damage prevention (`PreventNoncombatDamageFrom`, `PreventNoncombatDamageToPlayers`), `DamageRecipients` + `MultiplyDamageFrom` / `AddDamageFrom`, `KeywordSet::RENOWN = 66`, `Rider::Renowned = 171`, `Condition::IsRenowned`, and `Effect::BecomeRenowned(u8)` (`PROTOCOL_VERSION = 57`). Extracted `hash_expansion_acquired_rider` in `crates/baylee-engine/src/state/hash.rs` to stay under `clippy::too_many_lines` (`<= 100` lines).
- **Pre-existing client test collision**: Fixed `crates/baylee-client-table/src/choices/tests.rs` where `"pith"` matched Pass E4a `"Pith Driller"` before `"Pithing Needle"` (`"pithi"` now asserts `"Pithing Needle"`).
- **UTF-8 slicing in `xtask check-text`**: Fixed byte-index slicing before em-dash `'—'` in `xtask/src/check_text/mod.rs::up_to_target_phrase` triggered by *Atraxi Warden* (`07b4050ed`).

## 2026-11-21 — Beat 7 (Part 1): Engine Wave 6b (`27f4e0494`) & Codegen Wave 12a–12c (`fa5c83ea4`, `efb98e98c`, `de336fb5f`)

- **Engine Wave 6b — `Plot`, `Casualty N`, & `Backup N` (`Reviewed: 7cfe7952d`, merged as `27f4e0494`, `Reviewed-by: gemini-4-argon-high (#357), pass`):**
  - Landed **`Plot`** (`CR 702.170a–f`, `FaceDef::plot`, special action `PLOT_CARD = u32::MAX - 12`, `Rider::Plotted` + `Rider::PlottedOnTurn(u32)` tag `161`, `GameEvent::CardPlotted`, `Trigger::Plotted`, `Effect::{Plot, PlotTop}`, `CastModeKind::Plot` / `SpellForm::Plot`, `{X} = 0`, static cost increases preserved), **`Casualty N`** (`CR 702.153`, `FaceDef::casualty`, `YesNoPrompt::Casualty`, `WizardStage::Casualty`, `Rider::CasualtyPaid` tag `162`, non-double-sacrifice with `Bargain`), and **`Backup N`** (`CR 702.165`, `Effect::Backup`, self-vs-other layer-6 UOT grant persistence), bumping `VIEW_VERSION = 100` (`11_305_914_789_443_822_192`), `PROTOCOL_VERSION = 56`, while keeping `a_plain_face_keeps_its_41_children == 41`.
  - Verified full 12-crate suite (`task-3697`): `baylee-cards-dsl` `97/97`, `baylee-view` `111/111` + `hostile_frames` `9/9`, `baylee-protocol` `52+17`, `baylee-engine` `168/168` (`wave6b` `5/5`) + `footprint` `2/2` + `hostile_actions` `15/15`, `baylee-gamehost` `173/173` + `ai_decisions` `38/38`, `baylee-ai` `430/430`, `baylee-seat` `138/138`, `baylee-train` `75/75`, `baylee-client-core` `2,679/2,679`, `baylee-client` (`abilities:: reach:: input::`) `147/147`, `clippy --all-targets -- -D warnings` `0` warnings.
- **Codegen Wave 12a–12c (`Reviewed: dba550784 607eb5eb2 8909cc4d0`, merged as `fa5c83ea4`–`de336fb5f`, `Reviewed-by: gemini-4-argon-high (#362, #366, #369), pass`):**
  - **Wave 12a (`fa5c83ea4`)**: Wired `Wither`/`Horsemanship`/`Skulk`/`Enlist`/`AttacksAloneOnly`, added `CardBody::{behold_or_pay, mutate}`, `CommanderRule::ExplicitlyAllowed` (`"can be your commander."`), `Count$LifeOppsLostThisTurn`, exact `CheckSVar` bounds, and identified remaining `etbCounter:` engine gaps (`EnterModifier::WithCountersIf`).
  - **Wave 12b (`de336fb5f`)**: Lowered `PersistentMana$ True`, split `Spell`/`Activated` mana spend restrictions, `ValidBattlefield,Graveyard` sums, `Emblem` companion subsumption, targeted cost modifiers (`SpellTargetingAffected`, `TargetsPermanentYouControl`), `Modifier::{GrantStatic, BuybackCostsLess, BoastTwice, OpponentsSearchTop(4)}`, self-cast-from-graveyard / granted `Flashback` / `Escape` statics, and broadened `CreateToken` replacements.
  - **Wave 12c (`efb98e98c`)**: Lowered `pump_keyword_bits` for Wave 5b keywords (flipping `tests/reader_unlocks.rs:1367` unblocking Wave 12a), `Trigger::HEROIC` / `SpellCastTargeting` (`80` scripts), `Trigger::Enlisted`, `Effect::Bolster`, `Event$ DamageDone` prevention statics, `AttacksDespiteDefender`, `ExtraLandDrops`, `ExchangeControl` `Defined$ ParentTarget`, remembered zone-change follow-ups, `ExileTopFaceDownLinked`, PLUS `#349`/`#350` `has_linked_exile_reader` guard rejecting `ChooseMove::Exile` when `ExiledWith` is read.
  - Fixed `xtask/src/check_text/mod.rs::up_to_target_phrase` UTF-8 char-boundary panic on `'—'` (`Atraxi Warden`).
  - Combined `baylee-cards-codegen` **`673/673` PASS**, `xtask` **`149/149` PASS**, `clippy` `0` warnings; `xtask transcode-report`: **`19,186 / 34,482` (`55%`, `+282` over Wave 11 / `+754` over Beat 4)** full corpus scripts read in full, **`754 / 864`** token scripts (`137 / 188` rules-bearing, `0` collisions), **`40 / 969`** pool stubs readable!

## 2026-11-21 — Beat 6 (Part 1): Codegen Wave 11a (`2d057b189`), Wave 11b (`f45a482c1`), & Wave 11c (`dec339acf`)

- **Codegen Wave 11a (`Reviewed: f4ad85a93`, merged as `2d057b189`, `Reviewed-by: gemini-4-argon-high (#340), pass`):**
  - Added `CardBody::{disturb, escape, squad, offspring, fuse}` (`crates/baylee-cards-codegen/src/body.rs`), lowered `K:Squad:<cost>`, `K:Offspring:<cost>`, `K:Fuse`, `K:Disturb:<mana>`, `K:Escape:<mana> ExileFromGrave<N/Card.Other>`, `K:Enchant:{Player,Opponent,Player.Opponent,Player.OppCtrl,Player.You,You}`, and extended `activated.rs` combat windows (`Upkeep->Declare Attackers`/`Blockers`), graveyard `.YouOwn`/`Above`/`AtMost`, and `PresentCompare$ EQ1`.
- **Codegen Wave 11b (`Reviewed: 080f6bbbb`, merged as `f45a482c1`, `Reviewed-by: gemini-4-argon-high (#346), pass`):**
  - Lowered `ChangesZoneAll`, `Sacrificed`, and `PlayerAttacked` triggers + `EventPlayer` / `ControllerOfEvent` / `EventObject` / `EventAmount` / `EventPower` / `EventLastToughness` bindings (`triggers.rs`, `effects.rs`, `chains.rs`); lowered `Manifest`, `ManifestDread`, `SetState` `TurnFaceUp`/`Transform` `Optional$ True`, resolution-bound `Effect` spell/attack/life locks, `Condition::{ObjectMatches, AmountCompare}`, `DamageEqualToPower` `First -> This`, and generalized untargeted graveyard `ChooseCard`.
  - Fixed `#326` *Invasion of Vryn* (`CopySpellAbility` absent `MayChooseTarget$` Oracle fallback), Pass E5 *Dune Mover* optional ETB search, and `ChangesZone`-scoped `wasCastFromYourHandByYou`.
- **Codegen Wave 11c (`Reviewed: ef4ea3f54`, merged as `dec339acf`, `Reviewed-by: gemini-4-argon-high (#337), pass`):**
  - Fixed Pass E4b/E5 Oracle scope mismatches on `!card_zone && !has_controller` (`Baloth Packhunter`, `Charmed Stray`, `Norn's Choirmaster`); lowered `EnchantedPlayer` / `EnchantedPlayerCtrl` Curse filters, relations, statics, cost taxes, and replacements; wired `Filter::{Historic, AnyCountersAtLeast(n)}`, `Condition::AmountCompare` `NotEqual`, `Modifier::MatchingSpellCastLimitPerTurn`, `Modifier::AbilitiesCostMore(n)`, `StrictlySelf`, `Count$YourTurns`, and `Wave 11b` `ChangesZoneAll`/`Sacrificed` `PlayerRel` & `Amount` hooks.
  - Combined Wave 11a+11b+11c verification: `fmt --check` PASS, `baylee-cards-codegen` **`659/659`**, `xtask` **`149/149`**, `clippy --all-targets -- -D warnings` `0` warnings; `xtask transcode-report`: **`18,904 / 34,482` (`54%`, `+472`)** full corpus scripts, **`753 / 864`** tokens (`0` collisions), **`29 / 969`** pool stubs.

## 2026-11-20 — Beat 5: Engine Wave 5b (`cece6d440`), Pass E5 (`50b1377c6`–`5dcba1293`), & Non-Deck Vanguard Exclusion (`0d1e3d5b2`)

- **Engine Wave 5b — Keyword Enforcement, Heroic, Enlist & Bolster (`Reviewed: 2c945f78d`, merged as `cece6d440`, `Reviewed-by: gemini-4-argon-high (#333), pass`):**
  - Enforced `KeywordSet::WITHER` (`CR 702.80`), `KeywordSet::HORSEMANSHIP` (`CR 702.31b`), `KeywordSet::SKULK` (`CR 702.118`), and `KeywordSet::READ_AHEAD` (`CR 702.155a`) in `keyword_tests::ENFORCED`.
  - Landed `Trigger::SpellCastTargeting { caster, filter }` / `Trigger::HEROIC` (`CR 207.2c`), `KeywordSet::ENLIST` (`bit 61`) + `Trigger::Enlisted` (`CR 702.154`), and `Effect::Bolster(Amount)` (`AwaitingOp::Bolster` tag `116`, `CR 701.39a`) across `baylee-engine`, `baylee-ai`, `baylee-seat`, `baylee-train`, `baylee-client-core`, `baylee-client`, and `baylee-cards-codegen`.
  - Extracted `step_begin_words(StepKind)` in `crates/baylee-cards-codegen/src/lines.rs` (`0d1e3d5b2`) to keep `trigger_words` under `clippy::too_many_lines`.
- **Pass E5 (`+996` generated cards) & Non-Deck Vanguard Exclusion (`50b1377c6` + `5dcba1293` [`PASS` `#334`]; `0d1e3d5b2`):**
  - Landed Pass E5 (`2021-q2..2023-q2`, holding back *Dune Mover*, *Norn's Choirmaster*, *Geistflame Reservoir*, and *Invasion of Vryn* pending Wave 11b/11c reader fixes).
  - Caught via `engine::offer_tests::a_face_with_no_mana_cost_has_another_way_out_of_the_hand` that Pass E4b (`6d8713a4b`) had admitted 45 `pvan`/`pmoa` `TypeSet::VANGUARD` cards (`castable_from_hand: true`, no mana cost). Removed all 45 non-deck Vanguard cards (`crates/cards/sets/{1997/src/pvan,2003/src/pmoa}`, `data/card-pool.txt`), reconciled `activation_census` (`(4154, 5326)`), and added `xtask/src/batch.rs::is_non_deck_card_type` so `xtask reach-list`/`batch` skip `Vanguard`, `Plane`, `Scheme`, `Conspiracy`, `Phenomenon`, non-Planeswalker `Dungeon`, `Attraction`, and `Stickers` scripts up front (`docs/mechanics-roadmap.md` §C4/§E1).
  - Blessed `baylee-seat` precon goldens for *Foundation Breaker* (`5,114` estimated tokens; budget ceiling `5,260 -> 5,300`), leaving `xtask validate` at **`17,824` conforming cards** (**`16,854` finished**: `11,015` `Implemented` + `5,576` `Generated` = **`16,591` playable**, `+ 263` `Partial`, `970` stubs), `fmt --check`, `codegen --tables --check`, `offer_tests` `58/58`, `footprint` `2/2`, `hostile_actions` `15/15`, `gamehost` `9/9 + 38/38`, `cards` `170/170`, `card-tests-verification` `58/58`, `ai` `430/430`, `seat` `138/138`, `train` `84/84`, `codegen lines::` `65/65`, `xtask` `149/149`, and `clippy --all-targets -- -D warnings` `0` warnings.

## 2026-11-20 — Beat 4: Codegen Wave 10a–10c (`c8b315fd9`, `cc2c50edb`, `5c9deac78`), Wave 9 Stubs (`e29437c24`), & Pass E4b (`6d8713a4b`)

- **Codegen Wave 10a–10c (`Reviewed: ce38954fd 8df62d4de 5d6efb43d`, `Reviewed-by: gemini-4-argon-high (#314, #319, #324), pass`):**
  - **Wave 10a (`c8b315fd9`)**: `K:Ninjutsu` & `K:CommanderNinjutsu` -> `CostPart::ReturnUnblockedAttacker` + `Effect::PutNinjutsuOntoBattlefield` (`Condition::InCombatAfterBlockers`), `K:Myriad` & `K:Extort` (`tokengen` + duplicate `Modifier::AddKeyword`), `Exert<1/NICKNAME>`, `Equip` `:Flavor` & `ActivationLimit$`, `OpponentTurn$ True`, `Activation$`, and `ActivationPhases$`.
  - **Wave 10b (`5c9deac78`)**: `T:Mode$ Exerted` -> `Trigger::Exerted` + `EventObject`, `MoveCounter`/`MoveCounterToEvent`, `DestroyTargetSlots`/`TapTargetSlot`/`UntapTargetSlot`/`DealDamageToBothTargetInstances`, `TargetsForEachPlayer$ True` (`TargetSpec::ObjectOfEachOpponent`), `Pump` `KWChoice$`/`KW$` preventions/`Defined$ Valid`, `TriggeredCard$CardCounters.<kind>`, hidden multi-card `ChooseCard`, `TriggerZones$ Command` combat/targeting/Exerted, and `Phase.CheckSVar` sweeps.
  - **Wave 10c (`cc2c50edb`)**: Exert `S:Mode$ OptionalAttackCost` (`Effect::ExertSource` + `ReflexiveEvent::ExertedThis`), static `AddKeyword$ Ward:<cost>`, pure AI-hint `AddSVar$` stripping, `IgnoreLandWalk`, generalized cast-self ETB (`wasCastByYou`), `SpellCast` hand provenance atoms, `CastWithFlash` extensions, inline `CheckSVar$`, `/DivideEvenly{Down,Up}` & `/Thrice`.
  - Combined `xtask transcode-report`: **`18,432 / 34,482` (`53%`)** corpus scripts read in full (**`+316`** net), **`752 / 864`** tokens (`0` collisions).
- **Wave 9 Stubs & Pass E4b (`Reviewed: 87f2178ce b313bd168`, `Reviewed-by: gemini-4-argon-high (#311, #316), pass`; `baylee-seat` goldens blessed in `73cd01e6f`):**
  - Completed `3` Wave 9 stubs + `8` upgrades (`e29437c24`) and landed **Pass E4b** (`6d8713a4b`, `+994` generated cards through `2019/war..2021-q2`, holding back `6` cards and updating `activation_census` to `(3942, 5056)`), bringing `xtask validate` to **`16,873` conforming cards** (**`15,903` finished**: `11,015` `Implemented` + `4,625` `Generated` = **`15,640` playable**, `+ 263` `Partial`, `970` stubs).
  - Blessed `baylee-seat` Commander precon goldens for *Elder Deep-Fiend* (`Emerge`) and *Omnath, Locus of the Roil* (`73cd01e6f`, budget `5,140 -> 5,260`, `138/138` PASS).
  - Verified Beat 4 gate: `baylee-cards-codegen` `644/644`, `xtask` `148/148`, `baylee-cards --lib` `170/170`, `baylee-card-tests-verification` `58/58`, `baylee-ai --lib` `429/429`, `triggerorder::` `51/51`, `baylee-seat` `138/138`, `keyword_tests::` `20/20`, `clippy` `0` warnings.

## 2026-11-20 — Beat 3: Engine Wave 4c (`d4ded4751`) & Engine Wave 5 (`0ec03dc3d`)

- **Engine Wave 4c — Triggers, Player Auras, Filters & Locks (`Reviewed: ac5b48d2f`, merged as `d4ded4751`, `Reviewed-by: gemini-4-argon-high (#296), pass`):**
  - Landed `Trigger::ChangesZoneAll { origin, destination, filter, exclude_self }` (`ZoneKind` alias, `CR 603.2c`, `CR 603.10a` batched zone-change look-back and `Amount::EventAmount`), `Trigger::Sacrificed { who, filter }` (`CR 701.21a`, `CR 715.4` Saga completion SBA), **Enchant Player / Curses** (`Rider::AttachedToPlayer` tag `121`, `Rider::SourceAttachmentPlayerLki` tag `122`, `PlayerRel::EnchantedPlayer`, `Filter::ControlledByEnchantedPlayer`, `Trigger::PlayerAttacked`, untargeted `CR 303.4f–g` entry, `PublicObject::attached_player()`), `Filter::{Historic, HasCounters, AnyCountersAtLeast}`, `Condition::{ObjectMatches, AmountCompare}`, and `Modifier::MatchingSpellCastLimitPerTurn`.
- **Engine Wave 5 — Squad, Offspring, Fuse, Manifest & Manifest Dread (`Reviewed: 01df75326`, merged as `0ec03dc3d`, `Reviewed-by: gemini-4-argon-high (#299), pass`):**
  - Landed `Squad` (`CR 702.157`, `FaceDef::squad`, `NumberPrompt::Squad`, `Rider::SquadPaid`), `Offspring` (`CR 702.175`, `FaceDef::offspring`, `YesNoPrompt::Offspring`, `Rider::OffspringPaid`), `Fuse` (`CR 702.102`, `CardDef::fuse`, `CastModeKind::Fused`, `Rider::Fused`, `VIEW_VERSION = 99`, `PROTOCOL_VERSION = 55`), and `Manifest` / `Manifest Dread` / `Effect::TurnFaceUp` (`CR 701.40`, `CR 701.62`, `ChoicePrompt::ManifestDread`, `AwaitingOp::ManifestDread` tag `114`, `Rider::Manifested` tag `134`), plus `baylee-train/build.rs` `a_plain_face_keeps_its_41_children` guard and `baylee-client-core::triggerorder::facts` coverage.
  - Cross-wave integration fixes: added `fuse: false` to `commander_ninjutsu_bench`, `R::BattlefieldOrCommand` to `trigger::event_groups::zone_ref_matches`, extracted `trigger::build_off_battlefield_trigger` (`clippy::too_many_lines`), and raised `xtask::mechanics::the_engine_is_read_to_a_plausible_number_of_sites` ceiling `3000 -> 3600` (`3050` sites).
  - Verified full Beat 3 gate: `baylee-cards-dsl` `97/97`, `baylee-view` `111/111` + `hostile_frames` `9/9`, `baylee-protocol` `52+17`, `baylee-engine` `709/709` + `trigger::` `33/33` + `footprint` `2/2` + `hostile_actions` `15/15`, `baylee-gamehost` `193/193` + `ai_decisions::` `38/38`, `baylee-cards` `170/170`, `baylee-ai` `429/429`, `baylee-client-core` `292/292`, `baylee-seat` `138/138`, `baylee-train` `90/90`, `baylee-cards-codegen` `631/631`, `xtask` `148/148`, `clippy --all-targets -- -D warnings` `0` warnings.

## 2026-11-20 — Engine Wave 4b (`93a5c0c66`, `ef2044086`), Codegen Wave 9a–9c (`0ba5ed7ac`, `42d334b9e`, `1a1751dc5`), & Wave 8 Stubs (`a7f177044`)

- **Replay Contract & Keyword Guard (`Reviewed: ef2044086 93a5c0c66`, `Reviewed-by: gemini-4-argon-high (#277, #303), pass`):**
  - `Attempt` (`crates/baylee-engine/src/entry/mod.rs`) and `PaidRecord` (`crates/baylee-engine/src/object.rs`) now implement manual `Hash` so `saga_chapter` and `ninjutsu_defender` fold into snapshots only when `Some`, and `YesNoPrompt::Bargain` (`crates/baylee-engine/src/choice/prompts.rs`) appends at enum tail (`record::seen::tests::` `29/29` PASS on `acceptance-seed3.jsonl`).
  - Landed **Engine Wave 4b** (`93a5c0c66`): `Ninjutsu` & `Commander Ninjutsu` (`CR 702.49`), `KeywordSet::MYRIAD` (`CR 702.116`, bit `59`), `KeywordSet::EXTORT` (`CR 702.101`, bit `60`), `Exert` (`CR 701.43`, `Trigger::Exerted`, `ReflexiveEvent::ExertedThis`), plus extended `baylee-client-core::triggerorder::facts` (`51/51`, `>= 84%` pool trigger coverage) and `ControlYourCommander` in `xtask/src/check_text/mod.rs`.
  - Gated unenforced `pump_keyword_bits` (`Wither`, `Horsemanship`, `Skulk`) in `scriptgen/effects.rs` (`keyword_tests` caught pre-existing `Fang Skulkin` / `Riding Red Hare`, both restored to canonical stubs pending Engine Wave 5b).
- **Codegen Wave 9a–9c & Wave 8 Pool Stubs (`Reviewed: 0ba5ed7ac 1a1751dc5 a7f177044`, `Reviewed-by: gemini-4-argon-high (#283, #289, #291, #293), pass`):**
  - Landed Wave 9a (`0ba5ed7ac`: `ExileFromGrave<1/CARDNAME>`, `ActivationZone$ Hand`, `AB$`/`Charm` `ReduceCost$`, `Bargain`/`Emerge`/`Prototype` lowering, `{X}`-kicker `etbCounter`), Wave 9b (`42d334b9e`: `ExileTopWithPermission`, `ExileWithPermission`, `GrantLinkedExilePermission`, `Bargained`/`Prototyped` conditions & splitting + `chains.rs` `self.body.bargain` guard, `Scent of Ivy` `PumpTarget`/`PumpFilter` fix, Top-25 sweeps), and Wave 9c (`1a1751dc5`: `Historic`/`Outlaw`/`hasABasicLandType`, `ManaForColorsAmong`/`BasicLandTypesAmong`, `Converge`/`ManaPool:All` CMC filters, destruction prevention shields, replacement flags) -> `xtask transcode-report`: **`18,116 / 34,482` (`52%`)** scripts read in full, **`752 / 864`** tokens (`0` collisions).
  - Completed `15` Wave 8 stubs + refreshed `8` graveyard/commander cards (`a7f177044`, reconciling `activation_census` to `(3717, 4783)`) -> verified `baylee-cards-codegen` (`631/631`), `xtask` (`148/148`), `xtask validate` (`15,879` conform: `11,015` `Implemented` + `3,628` `Generated` = **`14,643` playable**, `+ 263` `Partial` = `14,906` finished, `973` stubs), `baylee-cards --lib` (`170/170`), `baylee-ai --lib` (`429/429`), `baylee-seat --lib -- narrator::tests::` (`138/138`), `baylee-card-tests-verification` (`58/58`), `keyword_tests::` (`20/20`), and `clippy` (`0` warnings).

## 2026-11-20 — Amass token-stem fix (`75aa4169d`) & Passes E3–E4a (`31b657790`, `4aeaffb8b`, `f99b00a86`, `a5930da2d`)

- **Amass implicit token stem fix (`Reviewed: 75aa4169d`, `Reviewed-by: gemini-4-argon-high (#270), pass`):**
  - `amass_effect` emits `&generated_tokens::<TYPE>_ARMY_0_0_BLACK` without a `TokenScript$` line, so `scriptgen::atoms::collect_token_stems` omitted `b_0_0_<type>_army` from `tokens_the_pool_reaches_for` (`generated_tokens::ARMY_0_0_BLACK` in `crates/cards/src/tokens.rs` is `Orc Army`, not `Zombie Army`). Collecting `Amass` `Type$` stems alongside `Investigate` unblocks War of the Spark (`war`) Amass cards cleanly.
- **Pool Passes E3 + E4a (`+1,225` generated cards; `Reviewed: 31b657790 4aeaffb8b f99b00a86`, `Reviewed-by: gemini-4-argon-high (#263, #274), pass`; `a5930da2d` posted to `@reviewer-2`):**
  - Landed Pass E3 (`31b657790`, `1,000` cards), held back `Undercity Uprising` (`4aeaffb8b`, `target_reuse` lint false positive), and landed Pass E4a (`f99b00a86`, `225` pre-WAR cards, plus `16` DFC back faces) -> `15,879` conforming pool cards (`11,015` `Implemented` + `3,615` `Generated` = `14,630` playable, plus `263` `Partial` = `14,893` finished, `986` stubs remaining).
  - Blessed `baylee-seat` Reap the Tides precon goldens (`Growth Spiral`, `Sharktocrab`, `Slinn Voda, the Rising Deep`, `Verdant Sun's Avatar`; ceiling bumped `5,100 -> 5,140`) in `a5930da2d` and verified `baylee-cards-codegen` (`617/617`), `baylee-seat` (`138/138`), `xtask validate` (`15,879` conform), `baylee-cards --lib` (`170/170`), `baylee-ai --lib` (`429/429`), `baylee-card-tests-verification` (`58/58`), and `clippy` (`0` warnings).

## 2026-11-20 — Mechanic 2 (Storm: 11 `Coverage::Implemented` promotions & audit of `5d0a32b51`)

- **11/11 `Coverage::Implemented` promotions (`Reviewed: 5d0a32b51 da10e6147 a78570408`, `Reviewed-by: gemini-4-neon-xhigh, pass`):**
  - Audited `5d0a32b51` (43 Dual Kicker tests and promotions), `da10e6147` (`layers::keyword_instances` for separate Storm instances per CR 702.40b), and `a78570408` (`scriptgen` Storm, duplicate Storm via `ZoneRef::Stack` static ability, `ExileTopToPlay` lowering, and 11 Scourge Storm definitions) with zero defects found.
  - Authored 12 blind independent behavioral tests from Scryfall Oracle text across all 11 Scourge Storm cards (`Astral Steel`, `Dragonstorm`, `Hindering Touch`, `Hunting Pack`, `Mind's Desire`, `Reaping the Graves`, `Scattershot`, `Sprouting Vines`, `Temporal Fissure`, `Tendrils of Agony`, `Wing Shards`), including both free creature casting and land play plus EOT expiration for `Mind's Desire`, basic-only vs. nonbasic exclusion for `Sprouting Vines`, attacking-only sacrifice for `Wing Shards`, and independent per-copy `{2}` taxing for `Hindering Touch`.
- **Testkit note for Storm / mana-pool tests:**
  - `mana_pay` spends colored mana in WUBRG order for generic costs before colorless `{C}`, so tests that expect exact leftover mana across sequential casts should seed each spell's mana cleanly or keep exact colors separated.

## 2026-11-20 — Mechanic 1 (Dual Kicker: 11 `Coverage::Implemented` promotions)

- **11/11 `Coverage::Implemented` promotions (`Reviewed: 3dfb0ea89 890e08339`, `Reviewed-by: gemini-4-hydrogen-xhigh, pass`):** Promoted all 5 Invasion/Planeshift Battlemages (`Sunscape Battlemage`, `Stormscape Battlemage`, `Nightscape Battlemage`, `Thunderscape Battlemage`, `Thornscape Battlemage`), `Illuminate`, and all 5 Apocalypse Volvers (`Anavolver`, `Cetavolver`, `Degavolver`, `Necravolver`, `Rakavolver`) after writing 43 independent card tests across all four kicker combinations (`unkicked`, `kicker 0 only`, `kicker 1 only`, `both`), intervening-`if` suppression (CR 603.4), permanent continuous keyword/ability grants (CR 611.2e), counter replacement interaction (CR 614.16), combat+noncombat damage triggers (`Necravolver`/`Rakavolver`), and `Illuminate` controller LKI.
- **Consumer & testkit notes for multi-kicker cards:**
  - `Modifier::GrantActivated` assigns `crate::choice::granted_ability(id)` ability indices rather than `0`, so tests should resolve `(source, ability_index)` from `priority_offer(engine).abilities`.
  - `YesNoPrompt::KickerOption { parts, .. }` uses `BuybackParts::default()` for plain kickers; `Effect::DiscardForPlayers` asks via `Pending::ChooseCards`, and `TargetSpec::AnyPlayer` via `Pending::ChooseTargets { player_options, .. }`.
  - Preserving Oracle kicker prompt order (`Sunscape Battlemage`: `{1}{G}` index 0 before `{2}{U}` index 1) ensures prompt order matches printed text.

## 2026-11-20 — Mechanic 1 (Resolution-time creature-type choice: 31 `Coverage::Generated` promotions)

- **31/31 `Coverage::Generated` promotions (`Reviewed: 074f14e58 3d3237522 fae856cd5`, `Card-Author: gemini-4-hydrogen-xhigh`, `Review: pending`):**
  - Audited engine (`074f14e58`), `scriptgen` (`3d3237522`), and all 31 generated card definitions (`fae856cd5`) against Scryfall Oracle text and Comprehensive Rules, wrote independent Oracle behavioral tests for all 31 cards, promoted via `xtask codegen --promote-generated` (`10965 implemented, 10965 of them tested`), converged `codegen --tables` in two passes, and verified all 12 affected card-test shards (`9,598` tests passed, `0` failed) plus `baylee-engine`, `baylee-cards-codegen`, `xtask`, `baylee-card-tests-verification`, `xtask validate`, `require-card-tests`, `xtask cr-check`, and workspace `clippy --all-targets`.
- **Key card-test and resolution patterns verified:**
  - `Effect::BecomeChosenCreatureType { filter: &Filter::This, .. }` on a targeted spell or ability (`Imagecrafter`, `Mistform Mutant`, `Unnatural Selection`, `Trickery Charm` mode 1) affects the target permanent because `subjects::this(state, res)` resolves to `res.targets.objects[0]` when `res.targeted` is set, while `Filter::AttachedToBySource` handles Auras (`Mistform Mask`) and `bound_now_with_context` freezes the affected set at resolution per CR 611.2c (`Standardize`, `Tribal Unity`, `Defensive Maneuvers`, `Mistform Wakecaster`, `Karona, False God`).
  - `TargetSpec::Player` (`Tsabo's Decree`) suspends on `Pending::ChoosePlayer` (answered with `PlayerAction::ChoosePlayer`), not `Pending::ChooseTargets`; `PlayerAction::Arrange` puts `pile[0]` shallowest/topmost on a library pile; `legal.abilities` indexes abilities across all `CardDef::abilities` entries (so permanents with a leading `static_ability!` like `Mistform Wall` or `spell!` like `Mistform Mask` put their first `activated!` ability at index `1`).

## 2026-11-14 — Swiss benchmark bug sweep, observed-faults #53/#67/#68/#71/#76/#77/#80/#81, and 50 Generated promotions

- **50/51 `Coverage::Generated` promotions (`Card-Author: gemini-4-hydrogen-xhigh`, cross-model reviewed on `gemini-4-carbon-high`):**
  - All 50 promoted card files (`22` creatures, `14` instants/enchantments, `14` sorceries) passed sentence-by-sentence Oracle comparison and behavioral test verification without hand-editing any machine-owned `CardDef`.
  - **1 genuine CR defect uncovered by testing and fixed in the engine (`Coffin Purge`):** `Coffin Purge` (`"Exile target card from a graveyard. / Flashback {B}"`, held at `Coverage::Generated` in the card batch) exposed that `CastWizard` keeps a proposed spell in `ZoneLocation::Graveyard` until `commit_cast_wizard`, and neither `eval::targets::spell_target_options_relative` nor `baylee-client::targeting` excluded `source` when enumerating graveyard targets. Under CR 601.2a + CR 601.2c and CR 115.5, a proposed spell moves to the stack before targets are chosen and is an illegal target for itself; both paths now exclude `source`.
- **Two-pass `xtask codegen --tables` rule when `baylee-cards` is linked into `xtask`:**
  - `xtask` compiles `baylee-cards` into its own binary, so running `xtask codegen --tables` once after changing card definitions regenerates `generated_lines.rs` from the *previously compiled* `baylee-cards` pool. Always run `xtask codegen --tables` twice so the second invocation links the newly updated pool before writing `generated_lines.rs` and `generated_oracle.rs`.
- **Claude Stop-hook CLI gotcha (`baylee-tools hooks require-card-tests`):**
  - `hooks require-card-tests` reads a JSON event payload from `stdin` until EOF (`io::stdin().take(1 << 20).read_to_string()`). Invoking it bare in a non-EOF shell or PTY hangs indefinitely; pass `echo '{}' | ...` whenever calling it directly from a command line.

## 2026-11-02 — Landing review of PR #410 and the unfinished vote work

- **A new special action needs every action consumer.** Foretell's casting
  mode was mapped, but its initial hand-to-exile action was missing from the
  LLM menu, the wake filter and the neural candidate encoder. A legal offer
  must survive both automatic passing and action encoding/decoding. Append
  new neural candidates to preserve existing candidate indices.
- **Public decisions need observable state while the next player decides.**
  Council's Judgment needs the voter and choice in the journal immediately,
  plus the live ballots in every seat and spectator view. A hash alone does
  not tell a neural policy the tally; its candidate features must include it.
- **Rebase integration reaches simulation code too.** The newer simulation
  transcript and redeal walkers must handle the vote event, the chosen card
  type and Foretell's turn-bearing rider. A clean textual rebase does not
  prove the merged enum consumers compile.
- **A zero placeholder is not a counter placement.** Giada's entry
  replacement creates the first +1/+1 counters; Doubling Season cannot be
  used up on zero before that happens. Recheck applicability after each
  choice (CR 616.1f), and do not let an ordinary additive replacement create
  a new counter kind. Additions can need ordering even without a doubler
  when one introduces a new kind. The decision must name that kind rather
  than claim every replacement adds counters of every kind.

## 2026-11-01 — Review of the requested cards (PR #410, Kimi)

One reviewer and four read-only sub-reviews read e6844a069 against its oracle
text and the brief. What the author got wrong, so the brief can learn it:

1. **A full codegen run is a pool-wide change, and it rewrote review holds.**
   The run dropped the 287 `// Held back:` findings the Argon review had
   written and finished ten held cards nobody judged (all ten turned out
   fixed by now, but by luck), and finished 67 other stubs from main's
   readers, four of them wrong: Hazy Homunculus lost its condition, Wall of
   Vipers lost "destroy this creature", Opalescence made enchantments
   artifacts, Mercenary Informer lost "nontoken". Codegen now keeps a held
   stub held (`stubgen::render_full_run`). After a full run, read every card
   whose coverage changed, not only the ones the batch meant to touch; a
   generated card is played by every game the next day.
2. **"Until this creature leaves the battlefield" is `exile_until`.** Angel
   of Sanctions and Angel of Condemnation were written as `exile_linked`
   plus a leaves trigger, the shape docs/card-dsl.md names as the one that
   never gives its prisoner back. The tests killed the Angel after the exile,
   never before it resolved, so the gap (CR 610.3a) never showed.
3. **An "if" after the trigger event is an intervening "if"** (CR 603.4),
   the trigger's `condition`, not a check inside the effect. Resolute
   Archangel and Gisela checked only on resolution; Knight of the White
   Orchid did it right. The tests had the condition true every time.
4. **"You may" on a targeted trigger is still a `MayDo`.** Angel of
   Serenity's "up to three" let the controller choose none, but not decline
   at resolution.
5. **A new enum variant reaches every crate that matches it.** The PM's
   `cargo check` on the touched crates passed; `baylee-train` did not
   compile (`Pending::ChooseCardType`, `CastModeKind::Foretell`), and its v4
   encoder offered land names to "choose a nonland card name". Map a new
   variant onto existing trained slots rather than widen them, and build
   the workspace before calling a batch done. `cargo check` is not the
   lint either: the gate's `clippy -D warnings` failed on eight more
   places in the batch's client, xtask and test code (functions past 100
   lines, identical match arms, a hand-written `Option::as_slice`).
6. **A rider kept "while in exile" must be dropped on every other move.**
   `Rider::Foretold` survived stack → exile, so a foretold spell countered
   into exile could be cast for its foretell cost again (CR 400.7).
7. **Look CR numbers up.** Starting life is CR 103.4, not 103.3; CR 205.2a
   lists fifteen card types, and Attraction is an artifact type (205.3g),
   not one to offer. The `cr-check` report against the current rules finds
   these in seconds.
8. **The boards still let the wrong reading pass** (as on 31.10): libraries
   of nothing but Plains under a "basic Plains" search (The Birth of
   Meletis, Knight of the White Orchid, Loyal Warhound), a condition that is
   always true, a control spell that costs a colour the board cannot make
   (Herald of War), `>= 1` where exactly one is meant. Twenty-one new
   pieces had no docs/card-dsl.md entry and most engine pieces only a card
   test, against §3.
9. **Still open: three pieces are one card's sentence.**
   `Effect::ExileAttackingForThenMaySearchBasicLands` (Settle the
   Wreckage), `Effect::ExileMostVotedNotControlledByYou` (Council's
   Judgment) and `Effect::SacrificeEventDealDamageToEachBlocker` (Ib
   Halfheart) play right but are named for, and usable by, one card each
   (§3). The general sentences are "exile all [filter] the chosen player
   controls, then that player may search for that many" (`Amount::ThisWay`
   and the basic-land search exist), a vote verb with its outcome as data,
   and "sacrifice the event object; if you do, [effects]". Left for a
   follow-up; the review fixed behaviour, not names.

## 2026-11-01 — Owner-requested cards and cross-surface casting modes

1. **Treat a new casting mode as one vertical rules slice, not only an engine flag.**
   Foretell needs consistent offer, pricing, payment, reversal, public prompt and desktop selection behavior. The engine, Seat narrator and desktop client must agree on the same `CastModeKind`, while replay and per-turn cleanup retain deterministic state.
2. **Keep alternative costs composable and reversible.**
   Pitch spells can require more than one hand card and can combine different payment parts. Offered legality and committed payment must use the same cost calculation, with atomic rollback when a later choice or payment cannot complete.
3. **Represent choice-derived rules as data, not card-specific conditionals.**
   Chosen card types and colors feed shared protection, cast restrictions and prompt code. This keeps Serra's Emissary, Iona and Chrome Mox on the same choice lifetime and prevents stale projections after zone changes.
4. **Play both acceptance and refusal paths for optional clauses.**
   Bruna's cast trigger, Goblin Matron's search and similar `may` abilities need yes/no scenarios plus illegal-target controls. A trigger that merely appears on the stack does not demonstrate that the printed option resolves correctly.

## 2026-11-01 — The four cards PR #410's full run finished wrong, and public votes

- Hazy Homunculus, Wall of Vipers, Opalescence and Mercenary Informer are
  hand-owned and played as printed now; their reader rules are still wrong
  (`docs/generated-held-back.md`). Each was `Generated`, green and stronger
  than printed, because the reader dropped one clause it did not refuse.
- A borrowed modifier carries its whole sentence. `AnimateNoncreatureArtifact`
  also adds the artifact type and asks "noncreature"; Opalescence's sentence
  is neither, so it got `Modifier::CreatureWithManaValuePT` and its own rule
  tests rather than a second static beside an `AddType`.
- The discriminating board for a condition is the one where the wrong reading
  answers differently: a *tapped* land for "untapped land", a token copy for
  "nontoken", an unblocked attacker for "it's blocking", an Aura for
  "non-Aura". Rite of Replication is the pool's way to make a token of any
  creature type a test needs.
- A vote was a `Generic` card choice nobody else could see. Each ballot is
  announced as it is cast (CR 608.2d), so it is a journaled event, a log line
  and a public view field at once; the in-progress resolution is on the
  `Engine`, not in the hashed state, so no replay hash moved.

## 2026-11-04 — Buyback and multikicker

- An optional cost is not a way of casting. Kicker's `Kicked` mode exists for a
  kicker with its own targets; a cost that sits on top of every way, a flashback
  and a free cast included (CR 118.9d), is a question, and a `CastModeKind` for
  it would have needed one per way.
- `Duel::battlefield` replaces the seat's list. Calling it twice looked like a
  board of six lands and a Familiar and was a board of one Familiar, and the
  failure read as a rules bug in the reduction.
- `grep -h` over several named files does not keep their order here, and four
  oracle ids went into a test against the wrong names. The test said so at
  once, because the wrong "Counterspell" asked for no target: read an id beside
  its file name.
- Thunderscape Familiar is black and green. A card remembered is a card to open.
- Adding a field to `FaceDef` adds a child to every face in `cardstructure`'s
  generated tree, so every card drifts for every older export. `build.rs` now
  writes the two new fields only where a card prints one. Check that visitor
  before the next face field.
- `kicked` was never cleared on arrival: no pool permanent read it. A reader of
  a spell-shaped field on a permanent has to normalise it where the X is.
- `Engine` holds its `CastWizard` by value and tests hold arrays of `Engine`: an
  `Option<ManaCost>` on the wizard pushed two of them past clippy's 16 KiB, in
  files nobody had touched. A number beside the printed cost did the same job.
- A spell whose only target a copy bounced loses it: the copy's Capsize aimed
  where the original did made the original fizzle, which is the rule and looked
  like buyback failing.
- The state hash is a format: every written game record holds its values, and
  `replay_exact` must go on matching them. Two ways to break it, both met here.
  A new hashed field has to write nothing while it is unset (`hash_times_kicked`,
  `TextChangeEntry`'s `Hash`, the wizard's fingerprint). A new variant goes at
  the END of its enum, because `derive(Hash)` writes the discriminant: a variant
  in the middle of `Amount` or `Modifier` renumbers all that follow, and the
  record first diverged at an innocent `PlayLand`, 46 inputs in. Do not
  re-capture the fixture to silence that: `capture_acceptance_record` is for a
  rule that changed, and a green test would hide every real record now broken.

## 2026-11-05 — Review of the buyback and multikicker batch

Twenty-nine buyback cards read sentence by sentence against the cached
Scryfall oracle text (every `//! Oracle:` header equals it); all 29 are right as
written. The engine rules (`b58b4279a`, `a931801e8`, `00d097a09`, `36d97ecc6`)
hold against CR 702.27a, 702.33c–d, 616.1e, 702.34a and 702.88a. What the author
got wrong was in the tests, not in the cards:

- **A test helper that did the setup hid a rule.** `cast_from_hand` taps every
  land into the pool before the cast, so all the "sacrifice a land" buyback tests
  met a land that was already tapped. The cast a player makes, off untapped
  lands, puts the sacrifice question before the mana and pays the cost after the
  payment window (CR 601.2g then 601.2h); nothing played that. When a cost names
  a permanent that also makes mana, cast with `cast_with_floating` after tapping
  by hand, or not at all, and sacrifice the land that is still untapped.
- **A card with two branches was played at one.** Whim of Volrath has "one color
  word … or one basic land type"; only the colour word was driven. Searing Touch
  says "any target" and was aimed at a creature. Read a "or" in the oracle text
  as two tests.
- **A delayed "next end step" has a case where the current step is the one.**
  Corpse Dance can be cast in an end step; the exile then belongs to the
  following turn's. It was right, and unplayed.
- **Five copies of the same engine test per card.** Each of the 28 buyback files
  carries a countered, a lost-target and a declined test that prove the engine's
  rule (`buyback_tests`, `spell_endings`) again with that card's name on it. They
  pass for the rule and would pass for a wrong card; the sentence of the card is
  what a card file is for (§4 "Test the card, not its neighbours").
- **A client string that is shorter than the cost.** `BuybackParts` carries a
  count of sacrifices and not what is sacrificed, so the question for Reaping the
  Rewards, Constant Mists and Pegasus Stampede reads "sacrifice a permanent" for
  a printed "sacrifice a land". The sacrifice question that follows offers only
  lands, so no wrong play is possible, but the price is misnamed. Not changed
  here: it widens a wire struct and `VIEW_VERSION`.

## 2026-11-02 — Barbarian Guides and context-safe landwalk choices

- "Choose a land type" is not "choose a basic land type". Barbarian Guides
  offers every entry in `ALL_LAND_TYPES`; its snow Desertwalk test proves both
  the nonbasic choice and the additional snow filter in an actual block.
- During resolution, `DecisionContext::effects` starts at the current program
  counter. Its first effect identifies the exact landwalk clause asking for a
  subtype, so the house can improve that choice without changing creature-type
  or other subtype decisions.
- Landwalk is evaluated per defending player. Model the granted evasion as
  unblockable only against a defender controlling a visible land with both the
  chosen subtype and the effect's additional properties; a global unblockable
  pump overvalues it at multiplayer tables. Unknown land filters stay unread.
- The shared reader also covers delayed source-only landwalk. The activation
  census moves from 2978 to 2979 of 3781: Barbarian Guides remains readable and
  Giant Slug becomes readable, with the existing delayed-effect discount.
- Illusionary Presence reuses the unrestricted choice with
  `TargetSpec::ThisObject`; no card-specific resolver or seat action is needed.
  Its played test checks the complete subtype offer, rejects a submitted illegal
  Desert block, and retains the ordinary landwalk and cumulative-upkeep cases.

## 2026-11-02 — Battle Cry and untargeted event-object pumps

- `PumpTarget` reads only `res.targets`; an untargeted "whenever a creature
  blocks ... it gets" trigger must not invent a target requirement to feed it.
  `PumpEventObject` binds the exact triggering incarnation through the shared
  subject reader and does nothing if that object left and returned. Both cases
  have direct resolver tests, alongside real combat and turn-expiry card tests.
- A creature blocking two attackers is one blocking event for that creature,
  not one event per pair. Exercise this with Two-Headed Giant of Foriys or
  another card that can legally make both blocks; ordinary Grizzly Bears fail
  during the declaration before the rule under test can run.
- The event-object Debug census cannot assume `target` is the first printed
  field. `ChooseLandwalk` prints `lands` first; count its event-object target by
  examining the effect rather than changing the card or field order for a test.

## 2026-11-03 — General Jarkeld's attacker-blocker exchange

- `ExchangeBlockersOfTargetAttackers` is General Jarkeld's exchange of the
  blockers of two attackers. `SwapBlockers` is Sorrow's Path's different exchange
  of two blocking creatures; using it for Jarkeld made the paid ability a no-op.
- Play both outcomes through the real activated ability: a legal exchange changes
  the combat casualties, while one illegal resulting block prevents the whole
  exchange. The combat unit tests also cover a creature blocking both attackers.
- Client and LLM targeting reuse the existing exact-two object choice. The house's
  single-target worth model leaves this pair-dependent activation unread rather
  than inventing independent values for two targets whose effect only exists as
  a pair; it does not make an unsupported activation or an illegal target answer.

## 2026-11-03 — Fylgja's untargeted attached-object shield

- `PreventNextDamageToAttached` already expresses an Aura's untargeted shield on
  its exact enchanted permanent. Replacing `PreventNextDamage` removes Fylgja's
  invented target without adding another engine or decision mechanism.
- A Shroud creature cannot be enchanted by a newly cast targeted Aura spell. The
  regression therefore enchants Serra Angel first, grants Shroud with Mage's
  Guile, and then activates Fylgja. Untargeted Pyroclasm damage proves that one
  damage is prevented and one remains; asserting only activation legality would
  not test the finite shield.
- Client and LLM activation reuse the ordinary no-target path. The house's
  contextual prevention valuation remains honestly unread, so the activation
  census is unchanged rather than gaining a speculative damage prediction.

## 2026-11-03 — Kjeldoran Guard's defender condition and linked departure

- `SomeDefendingPlayerControlsNone` already evaluates the defender for the
  current combat, including multiplayer. Only that player's snow lands restrict
  Kjeldoran Guard; a snow land controlled by its own controller does not.
- `ModifyTargets` and `WhenTargetLeavesBattlefieldThisTurn` express the pump and
  delayed sacrifice without a new mechanism. Play a non-death departure and a
  later-turn departure so both the trigger and its expiry are actually tested.
- Client and LLM activation reuse the ordinary single-creature target choice.
  The house leaves the linked pump/future-sacrifice exchange contextually unread
  rather than valuing the pump while ignoring its eventual cost; the exact
  activation census therefore adds one unread row.

## 2026-11-03 — Leshrac's Sigil and private hand discard

- `PlayerMayPayManaThen` nests the hand-discard effect, so the event reader must
  find `ControllerOfEvent` through the whole effect tree. Five played tests cover
  both abilities, accepting and declining the payment, the opponent/green filter,
  and the source returning to hand before its trigger resolves.
- `ChoicePrompt::LookAtHand` distinguishes by its limits: zero is inspection only;
  a positive maximum selects cards for their owner to discard. The desktop client
  uses its ordinary bounded object selection and names the discard in both
  languages, while the LLM menu states that distinction explicitly.
- The house answers a required private discard by ranking the offered cards rather
  than taking the first one. Its test reverses the menu order and respects the
  existing castability-aware valuation; no card-specific policy was added. The
  activation census stays at 2979 of 3782 because this card adds a trigger, not
  another activation.

## 2026-11-03 — Chaos Lord's parity trigger and narrow attack permission

- `Condition::AmountIsEven(Amount::CountOf { zone: Battlefield, .. })` expresses
  the permanent-count intervening-if without new engine state. Play both the odd
  non-trigger and a real response that changes an even count to odd before
  resolution; checking only the initial condition would miss CR 603.4.
- `AttacksAsThoughHaste` on `This && !EnteredThisTurn` is not the Haste keyword:
  it relaxes only the attack restriction after a same-turn control change and
  never enables a fresh creature's activated {T} abilities.
- Six played tests cover first-strike combat, the targeted opponent and unchanged
  owner, both parity checks, refusal of a newly entered attacker, and an actual
  unblocked attack after Dominate changes control. The latter uses no effect that
  independently grants haste.
- Client and LLM targeting reuse the existing player-target prompt; no new choice
  or seat action is needed. AI, LLM-seat and desktop decision/interaction suites
  pass unchanged, and the activation census stays at 2979 of 3782 because Chaos
  Lord has no activated ability.

## 2026-11-03 — Flooded Woodlands and chosen attack sacrifices

- Attack declarations determine every mana, life and sacrifice cost before paying
  any of them. Each `CantAttackUnlessYouSacrifice` cost now reuses the ordinary
  `CostSacrifice` card choice, with exactly the controller's matching permanents
  offered and earlier choices excluded from later costs. No attacker taps and no
  permanent moves before the final answer.
- The suspended declaration carries its chosen payments through a mana window
  and validates them again before payment. Checkpoint, snapshot hash, simulation
  fork refusal and player departure all include that continuation; a short
  `PayWindow` and an invalid choice are atomic. A deliberate omission of chosen
  payments from the continuation hash made the snapshot regression fail.
- Played tests cover a non-first Forest, an opponent's land refused atomically,
  two distinct lands for two green attackers, no-land illegality, Leviathan's two
  chosen Islands and Exalted Dragon's existing generic choice. Engine tests also
  combine Brainwash's mana window with the sacrifice choice. House AI, LLM seats
  and desktop use the existing choice without card-specific policy.

## 2026-11-03 — Chaos Moon's resolution-time parity

- Chaos Moon always triggers at each upkeep; its odd/even choice belongs in
  `Effect::IfCondition`, not an intervening-if on the trigger. A real Lightning
  Bolt response changes the count before resolution and selects the other branch.
- `Amount::NegXFixed(1)` is the signed `-1` input for `PumpFilter`; `Fixed` is
  unsigned. The odd Mountain rider reuses High Tide's delayed mana trigger, while
  the even branch applies the five existing `ReplaceTappedMana` colors until end
  of turn. Neither branch needs card-specific engine or seat policy.
- Played tests cover both pumps, both players' Mountains, an unaffected Forest,
  end-of-turn expiry and the changed count on resolution. Client and LLM seats
  reuse the ordinary no-choice trigger presentation; no new decision is exposed.

## 2026-11-03 — Gaze of Pain's global unblocked-attacker watch

- `WheneverCombatEventThisTurn` with `AttacksAndIsntBlocked` is the resolution-
  created observer for Gaze of Pain. Granting the trigger only to creatures on
  resolution misses later arrivals; the global filter reads `ControlledByYou`
  when each attack becomes unblocked and remains independent of the sorcery card.
- A global observer's source is Gaze of Pain, not its attacker. Use `ModifyEvent`
  rather than `ModifySource` for "it assigns no combat damage"; the accepted-damage
  test distinguishes these because the sorcery is already in the graveyard.
- Play a Raging Goblin cast after Gaze to cover both later arrival and immediate
  attack. The target offer must include the attacker itself because Oracle says
  "a target creature", not "another". Existing target, yes/no and combat choices
  serve desktop, house AI and LLM seats without a new decision type.

## 2026-11-03 — Ghostly Flame's damage-only source projection

- `DamageFromColoredSourcesIsColorless` is a rules effect, not a layer-five color
  change. Only filters evaluating a source for a damage event use the temporary
  colorless projection; targeting, blocking, recipient filters and every ordinary
  characteristic read retain the source's actual colors. Protection therefore
  loses only the damage-prevention part of DEBT (CR 702.16b).
- Protection, prevention, redirection and damage-trigger source filters share
  `matches_damage_source_with_context`. Its effect-table hint skips the scan in
  ordinary games, and the matching effect's own filter still scopes the rule.
  Play both a red spell and Skirk Fire Marshal's real activation with and without
  Ghostly Flame; do not assert a damage marker after lethal damage moved the
  recipient to the graveyard, because the zone change clears that marker.
- Played tests also prove Shock still cannot target a creature with protection
  from red. Engine tests cover black, red, red-green and unaffected green sources
  plus damage-trigger filters. This static effect exposes no new client, house-AI
  or LLM choice and needs no card-specific seat policy.

## 2026-11-03 — Brand of Ill Omen's attached-controller cast lock

- `PlayersCantCast { who: ControllerOfAttached, filter: CREATURE }` already
  expresses Brand of Ill Omen's final clause. Reuse that relation rather than an
  opponent-only lock: the Aura's controller and the enchanted creature's
  controller can differ, and branding one's own creature restricts oneself.
- Play both the offer and the direct cast action, with enough mana to make the
  prohibition the only obstacle. A real Disenchant proves noncreature spells
  remain legal and that the lock ends when its source leaves the battlefield;
  the engine's player-lock test separately covers a change of host control.
- The static effect adds no decision type. Existing cast offers serve desktop,
  house AI and LLM seats without card-specific policy.

## 2026-11-03 — Chromatic Armor's defined-X recoloring

- `ActivationX::Defined(Amount::CountersOnSource(SLEIGHT))` locks the current
  counter count before activation costs; it is not a free `ChooseNumber`
  question. `AddCounter` followed by `ChooseSourceColor` then replaces the
  source's last chosen color during resolution, without a new engine mechanism.
- Play the first and second activations for exactly one and two mana, inspect
  the added counter while the color question is pending, and refuse an empty-
  pool third activation both in the offer and by direct action. A blue ping
  followed by a red Lightning Bolt proves that prevention follows the last
  chosen color rather than the enters-the-battlefield choice.
- Desktop and LLM seats reuse the existing activated-ability and color-choice
  flows. The house may activate without guessing a defined-X price; the worth
  table deliberately leaves the future prevention value contextual, so the
  exact activation census adds one unread row, to 2979 of 3783.

## 2026-11-03 — Drought's symbol-counted sacrifice costs

- Keep externally imposed non-mana costs in an owned ordered part list. A spell
  appends them after its selected face's costs; an `ActivationPrice` carries
  them with its mana and allowance through object choices, mana windows and
  continuations. Do not manufacture a temporary `Cost` from a static slice.
- Count matching symbols through `ManaCost::symbols`, so hybrid, two-or-color,
  Phyrexian and hybrid-Phyrexian symbols each contribute one sacrifice. Freeze
  the external spell parts before payment, and use one matching/answer stream
  so a permanent cannot satisfy two costs.
- Ten played tests cover the upkeep payment, Dark Ritual, Carrion's printed
  plus imposed sacrifices, Mire Shade, Order of the Ebon Hand, both players,
  insufficient Swamps, two Droughts, Disenchant and a real mana window. Desktop,
  house AI and LLM seats reuse the ordinary cast, activation and `CostSacrifice`
  decisions; no card-specific choice or policy is needed.
- Replay compatibility is a wire contract, not merely a determinism property:
  retain legacy field order when enriching continuation data and hash only a
  genuinely new suffix. Append variants to enums whose derived `Hash` feeds a
  snapshot; inserting one renumbers every later variant. The finished-table
  replay and the zero-imposed-cost hash regression test pin both rules.

## 2026-11-03 — Call to Arms' unique color plurality

- Reuse `ChosenColorIsUniqueMostCommon` for both the conditional anthem and the
  negated state trigger. Its filter scopes the entire counted population, not
  only the chosen color: multicolored nontoken permanents contribute once to
  each of their colors, and the chosen color must lead every other strictly.
- Six played tests cover entry choices, a positive plurality, an initial tie,
  multicolor contributions, the chosen opponent rather than another player,
  the bonus ending before the state trigger resolves, and a real Saproling
  token not breaking the nontoken plurality. Existing color/player choices,
  state-trigger presentation and automatic pass policy serve desktop, house AI
  and LLM seats without a new decision or card-specific policy.

## 2026-11-03 — Demonic Consultation's ordered reveal and exile

- Compose `ChooseCardName`, `ExileTop` and `RevealUntilNamed` rather than adding
  a card-specific effect. The initial six move without reveal events; only the
  subsequent misses and first match are revealed, with misses exiled and the
  match put into hand. A name among the initial six cannot stop the later search.
- Four played tests cover an immediate and a deeper match, an absent name and
  libraries of exactly zero, five and six cards. For exact short-library tests,
  remove the harness's backing deck before stacking the desired cards: stacking
  zero cards does not itself make the library empty. The existing card-name
  choice and automatic resolution serve desktop, house AI and LLM seats without
  a new decision type or card-specific policy.

## 2026-11-03 — Diabolic Vision's private pick and top-library order

- Reuse `LookAtTopPickThenReorder { count: Fixed(5), pick: 1 }`: it privately
  offers the available top cards, then uses the existing `Arrange` continuation
  for the unchosen cards. No reveal or draw event belongs to either instruction.
  Three played tests cover an arbitrary returned order and untouched suffix,
  one- and three-card libraries, an empty library, and the opponent's unchanged
  library. The shared `replace_library` harness helper now supplies exact decks
  to both this card and Demonic Consultation instead of duplicating fixture code.
- Desktop and LLM seats reuse the existing private choice and arrangement
  decisions; this sorcery adds no activation-census row. The house AI's generic
  top-pick valuation now includes the reorder variant: its regression was red
  with zero instead of the picked card's value before the fix and passes with
  the full 313-test AI suite afterwards. No card-specific policy was added.

## 2026-11-03 — Dreams of the Dead's bound reanimation modifiers

- Reuse `GraveyardToBattlefield` followed by two target-bound continuous
  effects. `GrantTriggered` supplies cumulative upkeep {2} through one age
  counter and `Amount::Times`; `ExileInsteadOfLeavingBattlefield` replaces every
  later departure. Both last indefinitely and remain attached to the returned
  creature rather than to Dreams of the Dead.
- Three played tests cover white and black targets, green and opposing-cards'
  exclusion, the first {2} and second {4} upkeep questions, payment, refusal,
  and exile instead of either that sacrifice or an Unsummon bounce. Desktop and
  LLM seats reuse the ordinary target, activation and payment decisions; no new
  decision type or card-specific policy is needed.
- The house AI now prices `ModifyTargets` on its actual subject. Cumulative
  upkeep and a later destination add no immediate value, while conditional
  delayed zone-change exchanges remain unread. `Destroy ThisObject` also binds
  the origin rather than a delayed trigger's remembered target; the Goblin
  Sappers regression distinguishes those objects. The reanimation regression
  was red before the reader change, and the full 314-test AI suite is green.
  The reviewed activation census is 2995 of 3783: eighteen rows become readable
  and Kjeldoran Elite Guard loses one formerly context-free reading.

## 2026-11-03 — Forgotten Lore's opponent-directed repeated choice

- Reuse `RechooseGraveyardCard { owner: You, chooser: Chosen, cost: {G} }`
  rather than targeting a graveyard card. The spell targets only an opponent;
  that opponent makes every public graveyard choice. Exact selected
  incarnations are excluded on later passes, nothing moves during repetition,
  and only the last selection goes to hand after the optional payment ends.
- Four played card tests cover the target restriction, two paid repetitions,
  exclusion of earlier picks, refusal, insufficient repeat mana and an empty
  graveyard. Four direct engine tests also cover payment after choices are
  exhausted and reject returning an incarnation that left and re-entered the
  graveyard. The existing commander-replacement continuation remains shared.
- Desktop and LLM seats use the existing target, public-card and mana-payment
  decisions. The house AI now evaluates `FromGraveyard` choices relative to the
  public card owner: it takes the best card for itself but offers the worst to
  an opponent. The regression was red before that policy change; no
  card-specific policy or hidden information is involved.

## 2026-11-04 — Freyalise's Winds and turn-based untap replacement

- Compose `Filter::HasCounter(WIND)` with the existing
  `RemoveCountersInsteadOfUntapping(WIND)` static rather than adding a card-specific
  replacement. Only a permanent already determined to untap enters the replacement
  batch, so ordinary untap effects and restrictions that keep it tapped preserve
  its counters. A sole applicable replacement is automatic; competing replacements
  retain the existing affected-player choice.
- Three played tests cover both players' tapped permanents, an ordinary untap that
  preserves wind counters, accumulation of multiple wind counters, removal of all
  of them instead of the first turn-based untap, preservation of charge counters,
  normal untapping on the following turn, and the tapped permanent's controller.
  The general untap-rule suite independently covers replacement composition.
- The card adds no new pending shape or view data. Desktop, house AI and LLM seats
  already render and answer the shared replacement choice when more than one
  replacement applies, so no card-specific interface or seat policy is needed.

## 2026-11-04 — Game of Chaos reuses the winner-controlled coin contest

- Replace the partial one-flip branches with the existing
  `FlipCoinLifeExchangeRepeat { opponent: Chosen, initial: 1, multiplier: 2 }`.
  The caster flips every time, the latest winner makes the optional repeat choice,
  and the stake doubles only after that player agrees. No new card-specific engine
  effect or continuation is needed.
- Three played card tests cover both initial outcomes, the opponent's repeat
  decision, both players stopping, and three consecutive wins at stakes 1, 2 and
  4. The general coin tests independently cover replacement flips, zero-life
  intermediate states, numeric bounds and substitute choosers after departure.
- Desktop and LLM seats use the existing `YesNoPrompt::MayDo` flow; there is
  no new pending shape or hidden information. The house AI now recognizes the
  general unbounded contest effect and declines its optional repeat rather
  than accepting until the doubled stake overflows. Its focused regression was
  red before the fix, ordinary optional gains are still accepted, and the
  six-seat implemented-card harness now completes the card's games without a
  refused answer. No card-specific policy was added.

## 2026-11-04 — Gargantuan Gorilla remembers an optional sacrifice's snow supertype

- Compose the existing optional `PlayerMayPayCostOr` with a following
  `IfCondition` on `SacrificedForCost`. The payment continuation already records
  the sacrificed incarnation on the resolving source; the condition reads that
  last-known battlefield object instead of inspecting its current graveyard card.
  A `PumpFilter` on `This` supplies trample until end of turn without a new
  card-specific effect or engine mechanic.
- Five played tests cover the Forest-only offer, ordinary and snow Forest
  payments, refusal with self-sacrifice and 7 damage, the opponent's upkeep,
  another-creature targeting and mutual power damage, and actual excess combat
  damage. The snow grant expires at end of turn, while an ordinary Forest grants
  no trample.
- Desktop, house AI and LLM seats reuse the existing optional object payment,
  layered keyword projection and combat decisions. No new pending shape, wire
  data, client presentation or card-specific seat policy is needed.

## 2026-11-04 — Fyndhorn Druid's death-time block condition

- Reuse `PerTurn::blocks` through `Condition::SourceWasBlockedThisTurn`. The
  condition compares the source's exact event-time incarnation, not the reusable
  handle or its current card, when the trigger is collected and again when it
  resolves (CR 400.7, CR 603.4).
- A death event's destination-zone identity and its departed source identity
  serve different readers. Changing the shared event-object reader to prefer the
  battlefield departure fixed the new card but regressed Rancor, Weatherseed
  Treefolk, Ojer Taq and Mortuary in the first full test partition. Keep that
  reader unchanged and pass the source version through event-condition evaluation
  instead. The direct rule test pins both identities and was red before the
  source-aware condition existed.
- Four played tests cover lethal combat after a block, an unblocked attack
  followed by a later death, dying while blocking another creature, and a block
  from an earlier turn. The positive test separately asserts that the trigger
  reaches the stack before its life gain resolves. The direct condition test
  covers the destination successor, an incarnation mismatch and the turn-history
  boundary at resolution.
- The automatic trigger and ordinary life gain add no pending shape, hidden
  information or client rendering requirement. Desktop, house AI and LLM seats
  already play the combat and priority decisions; no card-specific seat policy
  is needed.

## 2026-11-05 — Icy Prison's table-wide upkeep payment

- Reuse `AnyPlayerMayPayManaOr` with `SacrificeSelf` rather than restricting the
  offer to the controller. The shared continuation asks in APNAP order, stops at
  the first payment and runs the sacrifice fallback exactly once when everybody
  declines. Existing linked exile returns only the card exiled with Icy Prison,
  under its owner's control, whenever the enchantment leaves the battlefield.
- Four played tests cover the ETB target choice, refusal by every player, payment
  by the controller, payment by a later player before the third player is asked,
  and destruction with an unrelated exiled card present. The multiplayer test was
  red against the controller-only card: it asked only player 0 instead of players
  0 and 1. The general any-player payment and linked-exile suites remain green.
- Desktop and LLM seats reuse the ordinary mana-payment question; no new pending
  shape or client mechanism is needed. The house AI now reads the fallback through
  `payment_unpaid_effects`, with a regression that was red before that reader
  change. The full 363-test AI suite passes; no card-specific seat policy exists.

## 2026-11-05 — Infernal Darkness's combined cumulative-upkeep payment

- Reuse `PlayerMayPayManaAndLifeEachThenElse` with the age-counter count and a
  `SacrificeSelf` fallback. The existing resolver already treats the repeated
  `{B}` and life as one optional, atomic price and recognizes the effect as
  cumulative upkeep; no new engine or DSL mechanic is needed.
- Six card tests cover the first three upkeeps, refusal without spending mana or
  life, an unpayable life component without a partial mana payment, every unit of
  Ancient Tomb's colorless mana, ordinary land types on either side, Sol Ring's
  unchanged artifact mana and cumulative-upkeep recognition. All six were red
  against the old separate-mana-only payment and pass against the combined one.
- Desktop, house AI and LLM seats already understand `PayManaAndLife`; their
  shared payment suites remain green. No card-specific prompt, policy or hidden
  information is needed.

## 2026-11-05 — Krovikan Sorcerer's drawn-only discard

- Reuse `Effect::DrawThenDiscardDrawn { draw: Fixed(2), discard: 1 }` for the
  black-card activation. Its instruction-local object/version ledger already
  excludes cards held before the draw, replacement draws and later incarnations;
  no new engine or DSL mechanic is needed.
- Two played tests cover both colored discard costs, both activation offers, the
  exact one- and two-card draws, and a free choice between only the two cards
  drawn by the second ability. Direct actions reject a nonblack cost card and an
  old hand card at the drawn-only discard. Both tests were red against the old
  one-ability card and pass against the completed card. All 15 general
  draw-memory tests and five affected house-AI consumer tests also pass.
- Desktop and LLM seats reuse the existing private `ChooseCards` decision and
  its exact options. The house AI already values and answers the shared effect;
  no card-specific presentation, policy or hidden information is needed. The
  activated/loyalty reader census now counts 2,996 readable rows out of 3,784.

## 2026-11-05 — Krovikan Vampire's damage-linked return

- Reuse `ForEachCreatureDamagedBySourceThatDiedThisTurn` at each player's end
  step, guarded by `CreatureDamagedBySourceDiedThisTurn`. The existing return
  effect moves the exact qualifying graveyard incarnation under the Vampire
  controller's control; an independent `YouLoseControl` observer sacrifices that
  returned permanent when the original Vampire changes control or leaves the
  battlefield. No new engine or DSL mechanic is needed.
- Five played regression tests join the existing cast-and-combat test. They
  cover lethal blocking damage followed by the opponent's end-step return,
  unrelated deaths, damage from an earlier turn, a later control change, and the
  Vampire leaving play. All three positive ability tests were red against the
  old ability-less card. The shared return and control-observer suites remain
  green.
- Desktop and LLM seats require no new pending shape or hidden information. The
  house AI uses the existing generic triggered-ability and effect readers, with
  the five Ice Age consumer regressions still green; no card-specific policy or
  client presentation is needed.

## 2026-11-05 — Mind Warp's X-card private discard

- Reuse `LookHandDiscard { player: Chosen, count: X, filter: Any }` rather than
  composing separate inspection and discard instructions. The existing
  continuation privately exposes the whole hand only to the resolving
  controller, limits the choice to the available cards and discards the selected
  incarnations into their owner's graveyard. No new engine or DSL mechanic is
  needed.
- Three played tests cover exactly two choices from a three-card hand, refusal
  of a short answer without moving a card, preservation of the unchosen card,
  X = 0 inspection without discarding, and X greater than a two-card hand. The
  two positive-discard tests were red against the old acknowledgement-only card.
  The five general private-hand tests and five Leshrac's Sigil card tests remain
  green.
- Desktop and LLM seats reuse the existing private `ChooseCards` question and
  its exact options; no new pending shape or hidden information is introduced.
  The house AI's existing forced private-discard policy chooses from the offered
  cards, and the full 363-test AI suite passes without a card-specific policy.

## 2026-11-05 — Orcish Farmer's affected-controller untap expiry

- Reuse `Effect::continuous` with `SetLandType(SWAMP)` and
  `Duration::UntilStartOfAffectedNextUntap` on an ordinary targeted activation.
  The existing duration follows the affected incarnation's current controller and
  ends before that player's next actual untap determination; the stale Partial
  reason was wrong, so no engine or DSL change is needed.
- Two played tests cover lands on either side, rejection of a creature target,
  the tap cost, replacement of Forest by Swamp and its intrinsic {B} mana. The
  second activates during the affected player's turn, proves persistence through
  cleanup and the intervening turn, then verifies that Choke sees the restored
  Island and keeps it tapped at the next untap determination. Both were red
  against the ability-less stub. The general 13-test untap suite and Choke's card
  test remain green.
- Desktop and LLM seats reuse ordinary activation, target and intrinsic-mana
  actions with projected land subtypes; no new pending shape is needed. The house
  AI leaves the land-type change's contextual value unread rather than guessing,
  with the activation census now at 2,996 readable rows out of 3,785. Its full
  363-test suite passes without a card-specific policy.

## 2026-11-05 — Sulfuric Vortex's complete life-gain replacement

- Add `Modifier::LifeGainNoLifeInstead { who }` beside Lich's
  `LifeGainDrawsInstead`, rather than treating a replacement as a general
  life-total prohibition. With both complete replacements present, the affected
  player chooses one source under CR 616.1; either consumes the whole gain, so
  there is no life-gain event, tally or second replacement. Repeated equivalent
  effects apply once without an unnecessary question. Lich's draws finish their
  own replacements before the next queued life gain (CR 616.2).
- The generic queue preserves contested and subsequent gains in instruction
  order across resolution and machine continuations. It participates in hashes,
  fingerprints and fork audits. Replaced gains cannot enlarge a damage-floor
  loss allowance. Source choices have no first-effect fallback: a pool lint and
  a runtime invariant reject different replacement kinds hidden behind one
  source, since `ChooseCards` cannot distinguish them.
- Five direct rule tests cover no-life alone, either affected-player choice,
  equivalent replacements and a later player's queued gain. Three played card
  tests cover the {1}{R}{R} cost, both upkeeps, gains on either side and normal
  life gain returning after a real Disenchant. Deliberately making no-life draw
  cards turned the direct test red but initially not the card test; adding a
  library-length assertion exposed the gap, after which both tests were red
  against the mutation and green after exact restoration. The focused
  life-gain filter passes 22 tests, and the damage-floor and uniqueness tests
  also pass.
- Desktop uses the shared object choice with localized replacement wording;
  LLM seats narrate the same prompt. The house AI chooses the first legal source
  deterministically through its general replacement-answer helper, without a
  card-specific policy. Their focused prompt, choice and narration tests pass.

## 2026-11-05 — Orcish Librarian's seeded top-eight exile

- Reuse `Effect::LookAtTopExileRandom { count: 8, exile: 4 }` for the ordinary
  {R}, {T} activation. The existing resolver privately inspects up to eight top
  cards, exiles a seeded random subset into their owner's public exile and asks
  only the controller to order the remainder on top. No new engine or DSL
  mechanic is needed.
- Two played tests cover the printed body and the complete activation. The
  ability test pays both cost parts, uses eight distinct top cards above a
  two-card suffix, distinguishes the seeded sample from simply exiling the top
  four, and compares two independently built games with the same seed. It also
  verifies the chosen top-to-bottom order, the untouched suffix and refusal of
  the opponent's answer. The ability test was red against the old stub; all six
  general private-library tests remain green.
- Desktop and LLM seats reuse the existing private `Pending::Arrange` flow and
  its order-on-top presentation; no new pending shape or hidden information is
  introduced. Their combined 2,977-test suite passes. The house AI leaves this
  self-exiling activation's contextual value unread rather than guessing, with
  the census now at 2,996 readable rows out of 3,786; its full 363-test suite
  passes without a card-specific policy.

## 2026-11-05 — Malevolent Rumble's public filtered top-four choice

- Add `Effect::RevealTopFind { found, count, filter, otherwise }` beside the
  private `LookAtTopFind`, with one shared `resolve::dig` implementation.
  `RestDestination` distinguishes bottom-of-library ordering from moving the
  remainder to another zone. Public reveals are recorded before any choice;
  no match completes the remainder without an empty question. The reader accepts
  only the exactly read optional reveal-to-hand/rest-to-graveyard `Dig` shape and
  rejects targets, alternate destinations, unread counts and unknown parameters.
  Its library-zone filter reading makes `Permanent` the six permanent card types
  rather than silently accepting every card.
- The shared completion plans selected and unselected moves before its first
  mutation, so every applicable hand/library commander replacement is answered
  before any card moves. A commander sent to the graveyard is not part of that
  pre-move question: its owner gets the later CR 903.9a state-based choice. The
  first version of the card test confused those two rules; the corrected test
  now plays both in order instead of demanding a nonexistent graveyard
  replacement prompt.
- Five played card tests cover exact mana payment, the top-four reveal and legal
  permanent choices, declining, empty and short libraries, the untouched suffix,
  both commander paths and the exact Eldrazi Spawn with its one-{C} sacrifice
  ability. Direct resolver regressions cover public selection/no-match and retain
  private reveal and ordering semantics; Dig Through Time and Goblin Ringleader
  remain green. Both reader regressions, all 90 DSL unit tests and the optional-
  clause validator regression pass. `validate` initially caught the missing
  `RevealTopFind` registration in the validator itself; after that fix it accepts
  all 12,543 cards, the affected Clippy run is clean and `require-card-tests`
  passes with its required JSON stdin.
- Desktop and LLM seats use the existing filtered `Pending::ChooseCards` view and
  reveal journal, with no new pending type or hidden-information exception. The
  house AI uses the same offered-card values. Their focused private-inspection,
  long-list narration and valuation regressions pass without a card-specific
  presentation or policy.
## 2026-11-05 — Review of PR 415 (Ice Age to Icy Prison, author Kimi)

Read by Claude Opus 5.5, with a second reader's ten findings checked by test.
What the author got wrong, so the brief can learn it:

- **A failing replay test is the contract speaking, not noise.** The first
  commit of the batch added an unconditional step to `Engine::snapshot_hash`,
  so every hash of every game moved, and three refresh commits rewrote
  `acceptance-seed3.jsonl` until the tests went green. Nothing justified that:
  with five mechanical repairs main's record replays exactly, 842 of 842, on
  the same rules. One author commit even wrote the rule down ("append variants
  to enums whose derived `Hash` feeds a snapshot") and the batch went on
  inserting them. The last commits moved the hash again and did not refresh, so
  at the branch's head its own fixture failed at the header, two modifier counts
  in `effects::tests` were one short and Sulfuric Vortex had no line-table row:
  eight tests red on the commit the PR asked to merge. Run the whole crate
  before saying a batch is done (brief §5), `record::seen` after any engine
  change, and read a red `replay_exact` as "a new rule wrote into a game that
  never met it".
- **`Hash` of an empty collection is not nothing.** A `VecDeque` writes its
  length, so a new field hashed plainly moves every game. Write it only when set.
  Unconditional `wrapping_mul(31)` steps do the same, and so does widening an
  input to a fingerprint (`(81u8, cast)` for `81u8`) or folding new fields into
  an old continuation. The acceptance game reaches neither of those last two: a
  green fixture says nothing about a path it never plays.
- **New enum variants go at the end, every time**, of `Modifier`, `Effect`,
  `Trigger` and `Condition` too. Grouping a variant beside its relatives is what
  renumbered them. `a_dsl_variant_keeps_the_number_a_written_record_holds` now
  pins the tail of each.
- **A question must be answerable.** Three defects in one flow came from asking
  before knowing an answer exists: a mana tax out of reach found only on the last
  sacrifice answer, a greedy walk that let "a land" strand "two Islands", and a
  check that refused payable declarations. `Engine::apply` restores the question
  on `Err`, so a refused last answer hangs the table. Settle everything that can
  refuse before the first question, and match rather than walk when several
  costs share permanents (`distinct_answers_exist`).
- **A refactor can delete a recheck.** Replacing `declare_attackers_paying(..,
  false)` with a direct call dropped the validation as the window closes: a
  creature tapped for its own tax was declared, one sacrificed for mana was
  declared from the graveyard, and life was paid down to -1. Before replacing a
  call, list what the old path checked.
- **Costs from outside are not the card's costs.** Drought's Swamps ran through
  the printed-cost loop and overwrote "the sacrificed creature": Carrion made no
  Insects under it. They also paid in a different order than they were asked, so
  answers went to the wrong parts. Payment order and question order are one list.
- **"If" after the effect is not an intervening if** (CR 603.4 names only "When/
  Whenever/At [trigger event], if [condition], [effect]"). Chaos Lord's test
  pinned the wrong reading while Chaos Moon, in the same batch, had it right. A
  test decided from the card, not the Oracle, confirms the mistake.
- **A panic is a leaver away.** `expect` on a menu answer forgets the empty
  answer `decline_for_the_departed` sends. Every new `AwaitingOp` needs a test of
  its asked player conceding.
- **"It" names the object of the event.** `PumpFilter` read the Aura's host at
  resolution while `sweep_filter` read the event subject; two readers of one
  filter must agree.
- **The house AI read whose card it was only for the cases it was shown.** An
  "any player may pay" reaches seats that do not control the source. The test
  added with it asserted only that the effect was read, which passes while the
  answer is wrong.

Tests that passed by accident during this review are worth repeating: a board
naming Propaganda or Windborn Muse has no tax at all, because both are stubs, so
a test that never checks the window opened proves nothing. Assert the mechanism
fired before asserting its result. The card batch itself read well: every printed
sentence has a named test, and no card text reached the engine.

## 2026-11-05 — Second read of PR 415's tests, Malevolent Rumble and the house-AI tests

What the author (Kimi) got wrong, for the brief to learn. No defect reached the
engine or a card in this pass; every finding is a boundary a sentence draws that
no test of the batch played. All the tests added for them pass on the author's
code.

- **The sentence's subject was tested on one side only.** Kjeldoran Guard's
  "defending player" was played only on the Guard's own turn, where the
  opponent is the defender. On the opponent's attack the defender is the Guard's
  controller and only their snow lands count. Gaze of Pain asserted "an
  unblocked attacker" but never a blocked one, the opponent's, or a later turn
  ("a creature you control", "isn't blocked", "until end of turn"). Enduring
  Renewal drew with Divination only, never in the draw step, and never an
  opponent's draw. Call to Arms chose White every time, so a card that read
  "white" instead of the chosen color would have passed.
- **A damage rule must be played in combat too.** Ghostly Flame's tests dealt
  damage with a spell and an ability, but the batch edited `ice_combat.rs`; the
  combat path had no card test until now.
- **"Repeat this process" repeats the question.** Forgotten Lore asks "you may
  pay {G}" again after the last card has been chosen. That is the printed text
  (the repeat includes the payment) and not a leak: assert the question that
  must not appear (the empty card choice), not one that must.
- **Count creatures in a group, not in a pair.** General Jarkeld's exchange
  was played with one blocker each; "each creature that's blocking exactly one"
  is only visible with a double block.
- **A test named for a count has to fail on the wrong count.** Krovikan
  Vampire's "returns at each players' end step" played the opponent's only.
- **Census numbers in a test are a ledger, not a check.** The activation census
  moved from 3782 to 3783, 2995 and then 2996 with three commits, each with a
  prose reason; the number is right only as long as the prose is. Prefer the
  per-card assertion (as the Kjeldoran Guard, Heart Wolf and War Barge rows now
  have) over the total.
- **A numeric AI assertion pins an implementation.** The Goblin Sappers test
  asserts `activation_worth(0) == activation_worth(1) + midpoint(source_loss,
  0)`; it fails the day the halving changes, not the day the delayed trigger
  counts the source twice. Say which of the two it is guarding.
- **Malevolent Rumble read well.** `RevealTopFind` is named for the rule, the
  whole reveal precedes every move, the commander question is asked for the
  hand-bound card before anything moves and for the graveyard-bound one only as
  the later state-based action (CR 903.9a), an empty library reveals nothing and
  still makes the token, and the reader refuses every Dig variant it does not
  read. A private `LookAtTopFind` with no match no longer asks an empty
  `ChooseCards` (it did before, with `max` 0); nothing the player could see
  changed and the replay record is byte-identical.

## 2026-11-06 — Goblin Goon and Mogg Toady's comparative combat counts

- Add two small text-layer modifiers for "can't attack/block unless you control
  more creatures than defending/attacking player" (CR 508.1c, 509.1b). One
  `CreatureCounts` helper counts each player's projected battlefield creatures
  once per declaration. The comparison is strict and includes creatures outside
  the declaration; blocks read the particular attacker's controller. That is the
  active player, the attacking player of CR 506.2: a creature that changes
  controllers leaves combat (CR 506.4), and only a shared team turn, which no
  game here has, could part the two (CR 805.10c). Both are rules-only modifiers
  and lock no characteristic set. Block offers and direct declarations share the
  non-mana predicate, while the existing payment window remains independent.
- The reader accepts only the two confirmed script spellings, including the
  block form's exact counted SVars and comparison. Altered filters, counts,
  conditions, comparisons and unknown parameters remain honest stubs. Codegen
  completed both Goblin Goon and the text-identical Mogg Toady with no skipped
  clause; the scope validator recognizes these modifiers as counting the effect
  controller's creatures instead of demanding a redundant filter.
- Four played card tests were red against the old stubs and now pass. They cover
  each defender in a three-player attack, ties, a third seat on either side of
  the count, and both directions of a block after a Ray of Command cast in the
  declare attackers step. The first version wrote the controller straight into
  the object, which skips the refresh that takes a stolen creature out of
  combat: no played game reaches that board (corrected in review, 7 November).
  Eight direct requirement tests cover both offers and direct
  declarations at the 1:0, 1:1, 2:1 and 2:2 boundaries. The final focused runs
  also pass 465 combat tests, 13 effect tests, both reader regressions and the
  three DSL static-ability tests; all 90 DSL unit tests passed as well.
- Desktop and LLM seats consume the existing per-defender attack limits and
  blocker/attacker pairings, with no new pending shape or card-specific policy.
  All 363 house-AI tests, 101 seat-narrator tests and 151 desktop interaction
  tests pass, and the desktop client including its tests compiles. `validate`
  accepts all 12,543 cards, `require-card-tests`, affected Clippy with warnings
  denied, formatting and `git diff --check` pass. The full gates remain
  deliberately deferred at the owner's request.

## 2026-11-06 — Daze and returns as an alternative spell cost

- `CostPart::ReturnToHand` now participates in the casting wizard's alternative
  costs through the existing `cost_wizard` question and payment path. A return
  does not populate the spell's sacrificed-permanent receipt. The existing
  augmenting-path assignment supplies the offer and successive choices, so
  overlapping filters and repeated returns do not need a second implementation.
- The two synthetic rule tests failed before the change: one returned nothing,
  while one creature was incorrectly sufficient for two return parts. They now
  cover payment before stack placement, rejection of duplicate answers, and
  returning a controlled permanent to its owner's rather than its controller's
  hand. A direct controller change in a test needs `refresh_offer` before the
  cached legal-action list can demonstrate the new payment.
- Daze has four played tests covering its alternative and ordinary costs,
  payment and nonpayment of the counter tax, and refusal of an opponent's
  Island. Its filter states both "Island" and "you control" for the scope
  validator; the cost's independent controller check remains the legality
  boundary. Existing desktop and seat `CostReturn` flows required no new
  pending shape. The 364 house-AI tests, full seat suite, 151 interaction
  tests, `record::seen`, affected Clippy, `validate` and formatting checks pass;
  the full gates remain deferred at the owner's request.

## 2026-11-06 — Gush reuses the alternative return payment

- Gush needs no new engine, reader, desktop or seat code: two
  `CostPart::ReturnToHand` parts use Daze's alternative-cost path and the
  existing distinct-object matching. Its three played tests cover the ordinary
  mana cost, two distinct controlled Islands returned before the spell resolves,
  exactly two cards drawn, and rejection of a Forest or an opponent's Island.
- A no-legal-cast assertion must account for `LegalActions::payable`: it means
  every non-mana rule passes and the seat still has a mana source, not that the
  complete cost is already payable. Tap the available sources before requiring
  both `castable` and `payable` to omit the card. The shared cost tests, Daze,
  house AI, full seat suite, desktop interaction tests, `record::seen`,
  `validate`, affected Clippy and formatting checks pass.

## 2026-11-06 — Weathered Wayfarer's conditional land search

- Weathered Wayfarer combines the existing `OpponentControlsMore(Filter::LAND)`
  activation condition, `{W}` plus `TapSelf` costs and `SearchLibrary` into no
  new engine, reader, desktop or seat path. Three played tests cover a nonbasic
  land, exclusion of nonlands, reveal and shuffle, strict inequality at one land
  each, the white pip and the tapped-source restriction.
- A mandatory search for a stated quality still permits failing to find, so its
  `ChooseCards` has `min = 0` even with `optional: false`; `optional` only
  controls choosing fewer in an unrestricted search. An activated ability must
  resolve before its search question appears: pass priority to reach it rather
  than expecting the search immediately after `ActivateAbility`.
- The house already reads the land-to-hand activation; its exact census rises
  by one activation and one readable row. The full house-AI and seat suites,
  analogous Greenseeker and Knight tests, desktop interaction tests,
  `record::seen`, `validate`, affected Clippy and formatting checks pass. The
  full gates remain deferred at the owner's request.

## 2026-11-06 — Cataclysm's reusable multi-type keep choices

- `KeepOneOfEachAndSacrificeRest`, appended to `Effect` to preserve recorded
  variant numbers, takes a controlled-permanent snapshot and asks in APNAP
  order. A multi-type permanent may satisfy several categories; permanents of
  unlisted types are not offered. Every choice finishes before all unchosen
  permanents are sacrificed together. Empty categories need no invented answer,
  and a departing chooser skips only their own remaining choices. The pending
  continuation and the public `CardsKept` events participate in replay hashes.
- The engine mutation check initially used a fixture too weak to prove reuse:
  excluding an already chosen multi-type permanent still passed with only one
  creature. A second creature made that deliberate defect fail, after which the
  correct implementation was restored. Five rule tests and five played card
  tests now cover empty filters, reuse, invalid answers, APNAP, simultaneous
  sacrifice, departure and continuation fingerprints.
- Independent per-category winners are the wrong AI objective. Choosing a
  valuable artifact creature for both categories can kill a second creature
  unnecessarily. The house now optimizes the whole retained set with bounded,
  deterministic dynamic programming, charges each retained identity once and
  treats an empty category as no choice rather than no solution. A forced menu
  candidate survives same-signature deduplication; ambiguous menus retain the
  generic fallback. The 50,000-state cap is enforced while states are built,
  not only after a potentially unbounded expansion.
- Desktop and seats reuse `KeepPermanents`, `CardsKept` and `DecisionContext`;
  no protocol variant was added. All 366 house-AI tests, the full seat suite,
  151 desktop interaction tests, `record::seen`, affected Clippy, the desktop
  test build, `require-card-tests` and formatting checks pass. `validate`
  accepts 12,543 cards (11,157 finished, 1,386 stubs). The full gates remain
  deferred at the owner's request.

## 2026-11-06 — Nantuko Vigilante's face-up destruction trigger

- Nantuko Vigilante composes the existing face-level `morph` cost,
  `Trigger::TurnedFaceUp`, `Effect::Destroy` and
  `Filter::ARTIFACT_OR_ENCHANTMENT`; it needs no engine, reader, desktop or
  seat addition. `TargetReq::one` keeps the destruction mandatory and permits
  either player's artifacts and enchantments, never an arbitrary permanent.
- Four played tests cover the face-down 2/2 and face-up 3/2 characteristics,
  exact morph payment, the special action versus the stacked trigger, both
  target types, illegal creature targets, no legal target, and a target removed
  before resolution without a substitute. A fixture with extra mana sources
  must assert the mana delta across morph rather than an empty remaining pool.
- All 367 house-AI tests, the full seat suite, 151 desktop interaction tests,
  `record::seen`, affected Clippy, the desktop test build, `require-card-tests`
  and formatting checks pass. `validate` accepts 12,543 cards (11,158 finished,
  1,385 stubs). The full gates remain deferred at the owner's request.


## 2026-11-06 — Meddling Mage's restricted entry name

- `EnterModifier::ChooseCardNameExcept(TypeSet::LAND)` reuses the existing
  `Pending::ChooseCardName`, answer validation, remembered rider and desktop,
  seat and LLM presentation. `PlayersCantCast { who: EachPlayer, filter:
  NamedBySource }` supplies the second sentence without a new modifier. The
  unrestricted Pithing Needle path remains unchanged; no reader was taught a
  sentence it cannot safely recognize.
- Two played tests cover nonland-only naming, invalid faces and respondents,
  the stored choice, the offer and direct-cast prohibition for both players,
  differently named spells, a real land play, and forgetting and rechoosing
  after a zone change. The house's separate nonland-answer test guards its
  existing filter. Fixtures must leave mana for each differently named control
  spell after paying for the Mage, or a true prohibition is indistinguishable
  from an unpayable spell.
- Both card tests, 13 Needle-related engine tests, all 368 house-AI tests, the
  full seat suite, 151 desktop interaction tests, `record::seen`, affected
  Clippy, the desktop test build, `require-card-tests` and formatting checks
  pass. `validate` accepts 12,543 cards (11,159 finished, 1,384 stubs). The
  full gates remain deferred at the owner's request.

## 2026-11-06 — Lava Dart's non-mana flashback cost

- The reader now carries supported `PayLife`, `Sacrifice` and `ReturnToHand`
  parts from `K:Flashback` into `CardBody.flashback_parts`, rendering them
  beside the mana cost. A non-mana-only cost is `ManaCost::ZERO`; an empty or
  unsupported cost remains an honest stub. The pool-wide cost-list test now
  covers these parts as well as ordinary alternative costs, and the DSL
  contract documents the shared payment path.
- Codegen completed only the explicitly selected Lava Dart stub. Its four
  played tests were red against the old stub and now cover the exact red mana
  cost, damage to both a player and a creature, a controlled Mountain sacrificed
  after targeting, no mana paid for flashback, exile afterwards, refusal of a
  Forest or an opposing Mountain, and no replacement when the target leaves.
  After a dev-state move changes the zone a spell is cast from, a priority
  fixture must call `refresh_offer()` before inspecting its cached legality.
- All 442 reader tests, 22 flashback tests, the pool cost-list test, all 370
  house-AI tests and all 587 seat tests pass. The existing target and
  `CostSacrifice` questions serve desktop and LLM seats without a new pending
  shape: 151 desktop interaction tests and 9 `record::seen` tests pass, and
  the desktop client including tests compiles. `validate` accepts 12,543 cards
  (11,160 finished, 1,383 stubs); `require-card-tests`, affected Clippy,
  formatting and `git diff --check` pass. The full gates remain deferred at
  the owner's request.

## 2026-11-06 — Withered Wretch and mixed-cost flashback validation

- Withered Wretch already had its append-only index (6095), cached printing and
  corpus identity, so only the pool addition was needed: no index or
  `corpus-keep` change. The existing activated target and exile effects read
  the whole card. The full codegen run also made the earlier non-mana flashback
  reader extension visible on Acorn Harvest, Crippling Fatigue and Deep
  Analysis. Their token creation, pump, chosen-player draw, mixed alternative
  costs and flashback exile all reuse existing engine and DSL pieces.
- Eight played card tests cover both graveyards, exact generic mana payment,
  no tap cost, no legal target and no replacement target, Squirrel identity and
  count, -2/-2 until end of turn, either player drawing exactly two cards, the
  exact 3-life payment, insufficient life and exile after flashback. The
  focused 24-test flashback run also passes. No new pending shape or
  card-specific desktop, seat or house policy was needed.
- `validate` initially rejected the three mixed costs because its printing
  reader recognized only `Flashback {…}`, not `Flashback—{…}`, and tried to
  parse `, Pay 3 life` as mana. It now accepts either printed spelling and
  compares the mana prefix before the first non-mana part. Two xtask regression
  tests cover both spellings, non-mana-only flashback, and rejection of wrong,
  missing or additional mana rather than weakening the comparison.
- All 370 house-AI tests pass, including the per-card Withered Wretch reader
  assertion and the reviewed 2,998-of-3,788 activation census. All 587 seat
  tests, 151 desktop interaction tests and 9 `record::seen` tests pass; the
  desktop client including tests compiles. `validate` accepts 12,544 cards
  (11,164 finished, 1,380 stubs); `require-card-tests`, affected Clippy,
  formatting and `git diff --check` pass. The full gates remain deferred at
  the owner's request.

## 2026-11-06 — Madness as a discard replacement and a real cast

- The reader now puts a fully understood madness price in `FaceDef.madness`,
  including mana, an explicit zero, X and life payments. Unknown costs remain
  honest stubs rather than silently becoming free casts. Codegen carries the
  face field through stub and generated rendering without inventing effects.
- A discard is one shared `GameState::discard_card` transition for effects,
  chosen activation costs, `DiscardSelf` and cleanup. Ordinary cards emit one
  `Discarded` event and receive exactly one graveyard incarnation. Madness
  replaces only that discard's destination with exile, remembers the card's
  version, and puts a counterable synthetic trigger on the stack (CR 702.35a).
  Directly casting from the discard routine would skip both the trigger and
  an opponent's response. The two activation paths used to book a second
  graveyard successor in addition to the real move; red tests exposed both
  duplicate receipts before the duplicated bookkeeping was removed.
- Declining the trigger or failing to cast uses a version-checked graveyard
  fallback. It neither revives an old incarnation nor records a second
  discard. Countering the trigger and countering the resulting spell remain
  different outcomes, and a departing player's trigger and pending decisions
  are handled by the ordinary departure machinery.
- Madness shares the cast wizard's modal preflight with alternative costs,
  but `cast_mode` (which rules text is used) and `alternative_cost` (which
  price replaces the mana cost) remain separate. Legal targets and every
  non-mana part must be available before the trigger offers the cast; X,
  targets, additional costs and a later mana-payment window then use the
  ordinary wizard. An accepted cast that cannot complete produces the same
  journaled `CastCancelled` outcome as its neighbouring effect casts.
- The public decision context carries the visible alternative-cost choice to
  the desktop, house and LLM seats without exposing hidden cards. The house
  plans and pays that cost, including X; the narrator prints a mana-empty
  madness price as `{0}`, not as an omitted price. The real-game integration
  test drives the choice through the gamehost rather than only a policy mock.
  A timeout delegates the choice to the house rather than treating the
  graveyard move as inaction, and a life payment uses the activation reserve.
- `codegen --promote-generated` is the narrow transition for a selected,
  already reviewed generated card whose canonical test is now accepted. It
  preserves identity and placement, preflights the whole selection and writes
  no tables or unrelated cards. Basking Rootwalla was promoted this way: its
  own tests play the pump and once-per-turn reset, a free madness cast during
  the opponent's turn, and decline followed by the graveyard fallback.
- Before the final rebase, the complete engine suite passed 16,825 tests (two
  ignored) plus two footprint tests. The three focused house-policy tests,
  the real gamehost game and seven coverage guards passed. `validate` accepted
  12,544 cards (11,165 finished, 1,379 stubs), `codegen --tables --check`,
  `require-card-tests`, `cargo dev gate touched`, formatting and
  `git diff --check` passed. The full gates remain deferred at the owner's
  request.

## 2026-11-06 — Prosperous Innkeeper and newly readable Madness cards

- Prosperous Innkeeper composes the existing ETB token creation and
  `Trigger::EntersBattlefield` filter for another controlled creature. The
  ordinary reader transcoded both printed sentences, so no engine, DSL,
  protocol, desktop or seat addition was needed. Its canonical tests cast the
  card, inspect the artifact Treasure, prove that its own entry gives no life,
  and play a later creature, an artifact and a second Innkeeper. An opposing
  creature also gives no life. Removing either ability with `BAYLEE_MUTATE`
  kills its corresponding test.
- The full corpus run also materialized nine other cards already supported by
  the Madness reader: Arrogant Wurm, Circular Logic, Fiery Temper, Frantic
  Purification, Obsessive Search, Psychotic Haze, Violent Eruption, Strength of
  Isolation and Strength of Lunacy. They remain `Coverage::Generated` until
  their canonical tests are accepted; this batch does not claim them as fully
  tested. Obsessive Search legitimately joined the house's exact cantrip
  census, whose expected list now includes it.
- Three Innkeeper tests, all 373 house-AI tests, the full seat suite (494 unit
  tests and every integration target), 152 desktop interaction tests and nine
  `record::seen` tests pass. The desktop client including tests compiles.
  `codegen --tables --check`, `require-card-tests`, formatting and
  `git diff --check` pass. `validate` accepts 12,545 cards (11,175 finished,
  1,370 stubs). The full gates remain deferred at the owner's request.

## 2026-11-07 — Violent Eruption's played damage division

- Violent Eruption already composes the shared divided-damage spell shape with
  the face-level madness cost; it needs no engine, DSL, protocol, desktop or
  seat addition. Its three canonical tests pay the ordinary {1}{R}{R}{R},
  distribute all four damage across two creatures and a player, reject a zero
  share, remove one target with a real Lightning Bolt without redistributing
  its share, and cast the discarded incarnation for exactly {1}{R}{R}. Prying
  Eyes supplies the real discard rather than moving the card directly to exile.
- `Duel::battlefield` replaces that seat's previous starting battlefield; it
  does not append. Combining every land and creature for a seat in one call is
  necessary when a test asserts an exact mana total. Removing ability zero with
  `BAYLEE_MUTATE=5554:0` kills the ordinary distribution test, and the restored
  card passes all three tests plus the eight shared divided-spell tests.
- All 373 house-AI tests, the full seat suite (494 unit tests and every
  integration target), 152 desktop interaction tests and nine `record::seen`
  tests (two ignored) pass. The desktop client including tests compiles.
  `codegen --tables --check`, `require-card-tests`, formatting and
  `git diff --check` pass. `validate` accepts 12,545 cards (11,175 finished,
  71 of the machine-owned cards untested, and 1,370 stubs). The full gates
  remain deferred at the owner's request.

## 2026-11-07 — Fiery Temper's ordinary and Madness casts

- Fiery Temper composes the existing any-target damage effect with the shared
  face-level madness cost; it needs no engine, DSL, protocol, desktop or seat
  addition. Its two canonical tests pay the ordinary {1}{R}{R} twice, hit a
  player and then a creature, and cast the exact discarded incarnation for {R}
  during an opponent's turn. Prying Eyes supplies a real discard and leaves
  exactly one red mana; the resolved Madness spell reaches the graveyard and
  does not change the active player.
- Wall of Stone is the damage fixture because it survives three damage and
  therefore retains its damage marker. A lethal creature fixture would move
  zones and reset that marker, making a correct damage effect look absent.
  Removing ability zero with `BAYLEE_MUTATE=5463:0` kills the ordinary cast
  test, and the restored card passes both tests after promotion.
- All 373 house-AI tests, the full seat suite (494 unit tests and every
  integration target), 152 desktop interaction tests and nine `record::seen`
  tests (two ignored) pass. The desktop client including tests compiles.
  `codegen --tables --check`, `require-card-tests`, formatting and
  `git diff --check` pass. `validate` accepts 12,545 cards (11,175 finished,
  70 of the machine-owned cards untested, and 1,370 stubs). The full gates
  remain deferred at the owner's request.

## 2026-11-07 — Circular Logic's dynamic tax and Madness counter

- Circular Logic composes the shared `PlayerMayPayOr` resolution with a count
  of its controller's graveyard and the face-level madness cost; it needs no
  engine, DSL, protocol, desktop or seat addition. Three canonical tests prove
  that the count comes from Circular Logic's controller rather than the target
  spell's controller, that paying the exact tax lets the target resolve, and
  that declining counters it. The ordinary cast spends exactly {2}{U}.
- The Madness test leaves an opposing Grizzly Bears on the stack while Prying
  Eyes supplies a real discard. The discarded incarnation is cast for exactly
  {U}, targets that spell, and asks for a tax of two after Prying Eyes and the
  other discarded card reach the graveyard. Declining counters the Bears; the
  resolved Circular Logic itself reaches the graveyard without changing turns.
- Removing ability zero with `BAYLEE_MUTATE=5447:0` kills the paid-tax test.
  All 373 house-AI tests, the full seat suite (497 unit tests and every
  integration target), 152 desktop interaction tests and nine `record::seen`
  tests (two ignored) pass. The desktop client including tests compiles.
  `codegen --tables --check`, `require-card-tests`, formatting and
  `git diff --check` pass. `validate` accepts 12,545 cards (11,175 finished,
  69 of the machine-owned cards untested, and 1,370 stubs). The full gates
  remain deferred at the owner's request.

## 2026-11-07 — Obsessive Search's ordinary and Madness draw

- Obsessive Search composes the existing one-card draw with the face-level
  madness cost; it needs no engine, DSL, protocol, desktop or seat addition.
  Its two canonical tests pay the ordinary {U}, draw exactly the former top
  card, and cast the exact discarded incarnation for {U} during an opponent's
  turn. Prying Eyes supplies the real discard and leaves exactly one blue mana.
- The Madness test records the library and hand after the discard, then proves
  that exactly one further card left the library, the hand grew by one and the
  former top card is there. The resolved Madness spell reaches the graveyard
  and does not change the active player. Removing ability zero with
  `BAYLEE_MUTATE=5505:0` kills the ordinary draw test.
- The card was already in the exercised card pool for the preceding integration
  run: all 373 house-AI tests, the full seat suite (497 unit tests and every
  integration target), 152 desktop interaction tests and nine `record::seen`
  tests (two ignored) pass. The desktop client including tests compiles.
  `codegen --tables --check`, `require-card-tests`, formatting and
  `git diff --check` pass. `validate` accepts 12,545 cards (11,175 finished,
  68 of the machine-owned cards untested, and 1,370 stubs). The full gates
  remain deferred at the owner's request.

## 2026-11-07 — Arrogant Wurm's cast, Madness and actual trample damage

- Arrogant Wurm composes the printed 4/4 trample body with the face-level
  madness cost; it needs no engine, DSL, protocol, desktop or seat addition.
  Its three canonical tests pay the ordinary {3}{G}{G}, cast the exact
  discarded incarnation for {2}{G} during an opponent's turn, and attack into
  Grizzly Bears. The blocker dies, exactly two damage tramples through and the
  Wurm survives with two damage marked.
- Prying Eyes spends the fixture's six Islands and leaves all three Forest
  mana for the Madness cast; assuming that it leaves only one green mana was a
  fixture error, not an engine fault. There is no ability-zero mutation target
  because trample is keyword data and Madness is face data. The played combat
  assertion and both cast paths cover the card without inventing an AbilityDef.
- The card was already in the exercised card pool for the preceding integration
  run: all 373 house-AI tests, the full seat suite (497 unit tests and every
  integration target), 152 desktop interaction tests and nine `record::seen`
  tests (two ignored) pass. The desktop client including tests compiles.
  `codegen --tables --check`, `require-card-tests`, formatting and
  `git diff --check` pass. `validate` accepts 12,545 cards (11,175 finished,
  67 of the machine-owned cards untested, and 1,370 stubs). The full gates
  remain deferred at the owner's request.

## 2026-11-07 — Frantic Purification's targeted destruction and Madness

- Frantic Purification composes the existing enchantment target and destroy
  effect with the face-level madness cost; it needs no engine, DSL, protocol,
  desktop or seat addition. Its two canonical tests spend the ordinary {2}{W},
  offer the enchantment but not a neighbouring creature as a target, and destroy
  only that enchantment. A real Prying Eyes discard exiles the exact incarnation,
  which is then cast for {W} during the opponent's turn and resolves to its
  owner's graveyard.
- Prying Eyes costs {4}{U}{U}; its automatic payment uses white mana for the
  generic portion before spending the two blue symbols. Five Plains and two
  Islands therefore leave exactly one white mana, and the Madness payment empties
  the pool. This was a fixture correction, not an engine change. Removing ability
  zero with `BAYLEE_MUTATE=5467:0` kills the ordinary targeted-destruction test.
- The card was already in the exercised card pool for the preceding integration
  run: all 373 house-AI tests, the full seat suite (497 unit tests and every
  integration target), 152 desktop interaction tests and nine `record::seen`
  tests (two ignored) pass. The desktop client including tests compiles.
  `codegen --tables --check`, `require-card-tests`, `cargo dev gate touched
  origin/main`, formatting and `git diff --check` pass. `validate` accepts 12,545
  cards (11,175 finished, 66 of the machine-owned cards untested, and 1,370
  stubs). The full gates remain deferred at the owner's request.

## 2026-11-07 — Psychotic Haze's symmetrical damage and Madness

- Psychotic Haze composes the existing untargeted creature-and-player damage
  pair with the face-level madness cost; it needs no engine, DSL, protocol,
  desktop or seat addition. Its two canonical tests spend the ordinary {2}{B}{B},
  hit both players and 1/1 Elves on both sides, and leave a larger Wall with one
  damage marked. A real Prying Eyes discard exiles the exact incarnation, which
  is then cast for {1}{B} during the opponent's turn and deals the same damage.
- The damage fixture initially used 2/2 Bears: one damage is correctly nonlethal
  to them, so the lethal assertion belonged on 1/1 Elves instead. The Elves also
  produce mana; `tap_mana_except` keeps the creature under test out of the
  ordinary four-land payment. Six Swamps and two Islands leave exactly two black
  mana after Prying Eyes, which the Madness cast then spends completely. These
  were fixture corrections, not engine changes.
- Removing ability zero with `BAYLEE_MUTATE=5521:0` kills the ordinary damage
  test. The card was already in the exercised card pool for the preceding
  integration run: all 373 house-AI tests, the full seat suite (497 unit tests
  and every integration target), 152 desktop interaction tests and nine
  `record::seen` tests (two ignored) pass. The desktop client including tests
  compiles. `codegen --tables --check`, `require-card-tests`, `cargo dev gate
  touched origin/main`, formatting and `git diff --check` pass. `validate`
  accepts 12,545 cards (11,175 finished, 65 of the machine-owned cards untested,
  and 1,370 stubs). The full gates remain deferred at the owner's request.

## 2026-11-07 — Strength of Isolation's Aura attachment, protection and Madness

- Strength of Isolation composes the existing creature-targeted Aura attachment,
  attached-only +1/+2 and protection-from-black modifiers with its face-level
  madness cost. It needs no engine, DSL, protocol, desktop or seat addition. Six
  canonical tests spend the ordinary {1}{W}, offer creatures on both sides, attach
  to exactly the chosen Bears and change only that 2/2 into a 3/4. Hero's Downfall
  and Unholy Strength cannot target the protected creature, black combat damage
  is prevented and black creatures cannot block it; unprotected controls retain
  the opposite behaviour.
- The shared protection helpers now provide enough white mana for a two-mana
  Ward and its white control Aura. Their damage assertion checks zero marked
  damage rather than survival alone, so a toughness bonus cannot masquerade as
  prevention. All five existing Black Ward tests still pass. A real Prying Eyes
  discard exiles Strength of Isolation, which is cast for exactly {W} during the
  opponent's turn and resolves attached to the opposing Bears.
- Removing ability one with `BAYLEE_MUTATE=5540:1` kills both pump assertions;
  removing ability two with `BAYLEE_MUTATE=5540:2` kills the targeting, Aura,
  blocking and zero-damage protection assertions. The card was already in the
  exercised card pool for the preceding integration run: all 373 house-AI tests,
  the full seat suite (497 unit tests and every integration target), 152 desktop
  interaction tests and nine `record::seen` tests (two ignored) pass. The desktop
  client including tests compiles. `codegen --tables --check`,
  `require-card-tests`, `cargo dev gate touched origin/main`, formatting and
  `git diff --check` pass. `validate` accepts 12,545 cards (11,175 finished, 64
  of the machine-owned cards untested, and 1,370 stubs). The full gates remain
  deferred at the owner's request.

## 2026-11-07 — Strength of Lunacy's white protection and black Madness

- Strength of Lunacy composes the existing creature-targeted Aura attachment,
  attached-only +2/+1 and protection-from-white modifiers with its face-level
  madness cost. It needs no engine, DSL, protocol, desktop or seat addition. Six
  canonical tests spend the ordinary {1}{B}, offer creatures on both sides, attach
  to exactly the chosen Bears and change only that 2/2 into a 4/3. Swords to
  Plowshares and Holy Armor cannot target the protected creature, damage from
  Savannah Lions is prevented and white creatures cannot block it; unprotected
  controls retain the opposite behaviour.
- The shared Aura-protection helper now takes its differently coloured control
  Aura explicitly instead of assuming Holy Armor. That matters for protection
  from white: Unholy Strength is the legal control while Holy Armor is the Aura
  that must be refused. White and black mana in the shared fixtures support both
  Strength Auras without duplicating their combat and targeting scenarios. All
  five Black Ward, five Blue Ward, five Red Ward and six Strength of Isolation
  regression tests pass. A real Prying Eyes discard casts Strength of Lunacy for
  exactly {B} during the opponent's turn and attaches it to the opposing Bears.
- Removing ability one with `BAYLEE_MUTATE=5541:1` kills both pump assertions;
  removing ability two with `BAYLEE_MUTATE=5541:2` kills the white spell, Aura,
  blocking and damage assertions. The card was already in the exercised card pool
  for the preceding integration run: all 373 house-AI tests, the full seat suite
  (497 unit tests and every integration target), 152 desktop interaction tests and
  nine `record::seen` tests (two ignored) pass. The desktop client including tests
  compiles. `codegen --tables --check`, `require-card-tests`, `cargo dev gate
  touched origin/main`, formatting and `git diff --check` pass. `validate` accepts
  12,545 cards (11,175 finished, 63 of the machine-owned cards untested, and 1,370
  stubs). The full gates remain deferred at the owner's request.

## 2026-11-07 — Smokestack's optional soot and each-upkeep sacrifice

- Smokestack composes the existing optional source-counter effect with the
  simultaneous per-player sacrifice effect; it needs no engine, DSL, protocol,
  desktop or seat addition. Four canonical tests pay the ordinary {4}, decline
  the counter and preserve every permanent at zero, accept a counter before the
  sacrifice trigger and sacrifice exactly one permanent in each player's upkeep,
  and sacrifice exactly two permanents with two counters. Lands and creatures
  are both legal choices, and only the active player's permanents are offered.
- The trigger-order scenario checks the actual stack from top to bottom. Its
  house rule must be enabled before `keep_mulligans`: the opening upkeep queues
  both abilities as soon as the game starts, and enabling the rule afterwards
  lets the walking helper accept the default optional trigger before the intended
  arrangement question. This was a fixture correction, not an engine change.
- Removing the sacrifice ability with `BAYLEE_MUTATE=3363:0` and removing the
  optional counter with `BAYLEE_MUTATE=3363:1` each kill the three upkeep tests;
  the ordinary cast remains a useful control. The card was already in the
  exercised card pool for the preceding integration run: all 373 house-AI tests,
  the full seat suite (497 unit tests and every integration target), 152 desktop
  interaction tests and nine `record::seen` tests (two ignored) pass. The desktop
  client including tests compiles. `codegen --tables --check`,
  `require-card-tests`, `cargo dev gate touched origin/main`, formatting and
  `git diff --check` pass. `validate` accepts 12,545 cards (11,175 finished, 62
  of the machine-owned cards untested, and 1,370 stubs). The full gates remain
  deferred at the owner's request.

## 2026-11-07 — Firebolt's ordinary damage and exact Flashback cost

- Firebolt composes the existing two-damage any-target spell with its face-level
  flashback cost; it needs no engine, DSL, protocol, desktop or seat addition.
  Three canonical tests pay {R} for ordinary spells aimed separately at a player
  and a creature, verify exactly two damage and the graveyard destination, then
  cast the graveyard incarnation for {4}{R} and verify the repeated damage and
  exile. Four red mana make the graveyard card neither castable nor payable.
- Removing ability zero with `BAYLEE_MUTATE=5211:0` kills both damage tests;
  the insufficient-mana test remains a green control. Flashback is face data and
  therefore has no separate ability mutation target.
- The card was already in the exercised card pool for the preceding integration
  run: all 373 house-AI tests, the full seat suite (497 unit tests and every
  integration target), 152 desktop interaction tests and nine `record::seen`
  tests (two ignored) pass. The desktop client including tests compiles.
  `codegen --tables --check`, `require-card-tests`, `cargo dev gate touched
  origin/main`, formatting and `git diff --check` pass. `validate` accepts
  12,545 cards (11,175 finished, 61 of the machine-owned cards untested, and
  1,370 stubs). The full gates remain deferred at the owner's request.

## 2026-11-07 — Reckless Charge's immediate attack and Flashback

- Reckless Charge composes the existing targeted +3/+0 and haste modification
  with its face-level flashback cost; it needs no engine, DSL, protocol, desktop
  or seat addition. Three canonical tests offer creatures on either side but no
  player, pay {R}, turn a newly cast 2/2 into a 5/2 with haste, and actually
  attack for five on its entry turn. The opposing creature is unchanged, and
  both modifications expire in cleanup.
- A second play casts the exact graveyard incarnation for {2}{R}, repeats the
  pump and haste assertions and verifies exile. Two red mana offer neither a
  castable nor a payable graveyard spell. Removing ability zero with
  `BAYLEE_MUTATE=5319:0` kills both effect tests; the insufficient-mana test
  remains a green control.
- The card was already in the exercised card pool for the preceding integration
  run: all 373 house-AI tests, the full seat suite (497 unit tests and every
  integration target), 152 desktop interaction tests and nine `record::seen`
  tests (two ignored) pass. The desktop client including tests compiles.
  `codegen --tables --check`, `require-card-tests`, `cargo dev gate touched
  origin/main`, formatting and `git diff --check` pass. `validate` accepts
  12,545 cards (11,175 finished, 60 of the machine-owned cards untested, and
  1,370 stubs). The full gates remain deferred at the owner's request.

## 2026-11-07 — Volcanic Spray's ground-only damage and repeated Flashback

- Volcanic Spray composes the existing untargeted ground-creature and each-player
  damage effects with its face-level flashback cost; it needs no engine, DSL,
  protocol, desktop or seat addition. The canonical play spends {1}{R}, hits
  both players and 3/3 ground creatures on either side for exactly one, and
  leaves both Storm Crows at zero damage. The ordinary spell goes to the
  graveyard without a target choice.
- The same incarnation then flashes back for another {1}{R}. Both players fall
  from 19 to 18 life, both ground creatures reach two marked damage, both fliers
  remain untouched, and the spell exiles. One red mana offers neither a castable
  nor a payable graveyard spell. Removing ability zero with
  `BAYLEE_MUTATE=5401:0` kills the damage play; the insufficient-mana test stays
  green as a control.
- The card was already in the exercised card pool for the preceding integration
  run: all 373 house-AI tests, the full seat suite (497 unit tests and every
  integration target), 152 desktop interaction tests and nine `record::seen`
  tests (two ignored) pass. The desktop client including tests compiles.
  `codegen --tables --check`, `require-card-tests`, `cargo dev gate touched
  origin/main`, formatting and `git diff --check` pass. `validate` accepts
  12,545 cards (11,175 finished, 59 of the machine-owned cards untested, and
  1,370 stubs). The full gates remain deferred at the owner's request.

## 2026-11-07 — Chainer's Edict's chosen-player sacrifice and Flashback

- Chainer's Edict composes the existing chosen-player creature sacrifice with
  its face-level flashback cost; it needs no engine, DSL, protocol, desktop or
  seat addition. The canonical play offers either player, targets the opponent
  for {1}{B}, and asks that opponent to choose exactly one of their two
  creatures. The caster's creature is absent from the sacrifice offer and stays
  on the battlefield.
- The exact graveyard incarnation then flashes back for {5}{B}{B}, asks the
  opponent to sacrifice their remaining creature and exiles. Six black mana
  offer neither a castable nor a payable spell. A targeted player spell asks
  `Pending::ChoosePlayer`, not the general `Pending::ChooseTargets`; correcting
  that fixture assumption was not an engine change. `Duel::battlefield` also
  replaces rather than appends a seat's fixture, so the nine Swamps and control
  creature are built as one board list.
- Removing ability zero with `BAYLEE_MUTATE=5444:0` kills the sacrifice play;
  the insufficient-mana test remains green. The card was already in the
  exercised card pool for the preceding integration run: all 373 house-AI tests,
  the full seat suite (497 unit tests and every integration target), 152 desktop
  interaction tests and nine `record::seen` tests (two ignored) pass. The desktop
  client including tests compiles. `codegen --tables --check`,
  `require-card-tests`, `cargo dev gate touched origin/main`, formatting and
  `git diff --check` pass. `validate` accepts 12,545 cards (11,175 finished, 58
  of the machine-owned cards untested, and 1,370 stubs). The full gates remain
  deferred at the owner's request.

## 2026-11-07 — Moment's Peace's played Fog and Flashback

- Moment's Peace composes the existing all-combat-damage prevention effect with
  its face-level flashback cost; it needs no engine, DSL, protocol, desktop or
  seat addition. The ordinary {1}{G} play blocks a 3/3 with a 2/2 and leaves
  both creatures at zero marked damage and the defending player at 20 life.
  Lightning Bolt still deals three noncombat damage, while an unblocked attack
  next turn deals its normal three.
- The flashback play rejects two mana, pays all of {2}{G}, repeats the zero-
  damage block and exiles the exact graveyard incarnation. The first version of
  this play survived `BAYLEE_MUTATE=5265:0` despite its combat assertions. An
  additional assertion that flashback resolves one all-combat shield, rather
  than merely exiling the card, closes that observed test gap. Both plays now
  die under the mutation; the ordinary play fails with two damage marked on
  the attacker.
- The card was already in the exercised card pool for the preceding integration
  run: all 373 house-AI tests, the full seat suite (497 unit tests and every
  integration target), 152 desktop interaction tests and nine `record::seen`
  tests (two ignored) pass. The desktop client including tests compiles.
  `codegen --tables --check`, `require-card-tests`, `cargo dev gate touched
  origin/main`, formatting and `git diff --check` pass. `validate` accepts
  12,545 cards (11,175 finished, 57 of the machine-owned cards untested, and
  1,370 stubs). The full gates remain deferred at the owner's request.

## 2026-11-07 — Roar of the Wurm's two distinct tokens and Flashback

- Roar of the Wurm composes the shared green 6/6 Wurm token with its face-level
  flashback cost; it needs no engine, DSL, protocol, desktop or seat addition.
  The canonical play spends {6}{G}, creates exactly one token under the caster's
  control, verifies its power, toughness, colour and Wurm subtype, and retains
  four of eleven green mana. The normal spell goes to the graveyard.
- The exact graveyard incarnation then flashes back for {3}{G}, consumes all
  four remaining mana, leaves the first token in play and creates a distinct
  second green 6/6 Wurm. It finishes in exile with no copy left in the
  graveyard. Three green mana make the graveyard card neither castable nor
  payable; direct casting fails without spending mana or creating a token.
- Removing the token ability with `BAYLEE_MUTATE=5328:0` kills the token play;
  the insufficient-mana test remains a green control. The card was already in
  the exercised card pool for the preceding integration run: all 373 house-AI
  tests, the full seat suite (497 unit tests and every integration target), 152
  desktop interaction tests and nine `record::seen` tests (two ignored) pass.
  The desktop client including tests compiles. `codegen --tables --check`,
  `require-card-tests`, `cargo dev gate touched origin/main`, formatting and
  `git diff --check` pass. `validate` accepts 12,545 cards (11,175 finished, 56
  of the machine-owned cards untested, and 1,370 stubs). The full gates remain
  deferred at the owner's request.

## 2026-11-07 — Chatter of the Squirrel's two casts and exact costs

- Chatter of the Squirrel composes the shared green 1/1 Squirrel token with its
  face-level flashback cost; it needs no engine, DSL, protocol, desktop or seat
  addition. The ordinary play pays {G}, verifies one Squirrel's controller,
  power, toughness, colour and subtype and leaves two of three green mana.
  Flashback then pays exactly {1}{G}, preserves the first token and creates a
  distinct second Squirrel before exiling the graveyard incarnation.
- One green mana makes the graveyard card neither castable nor payable. Direct
  casting is rejected without spending that mana or creating a token. Removing
  the token ability with `BAYLEE_MUTATE=5156:0` kills the token play; the
  insufficient-mana test remains a green control.
- The card was already in the exercised card pool for the preceding integration
  run: all 373 house-AI tests, the full seat suite (497 unit tests and every
  integration target), 152 desktop interaction tests and nine `record::seen`
  tests (two ignored) pass. The desktop client including tests compiles.
  `codegen --tables --check`, `require-card-tests`, `cargo dev gate touched
  origin/main`, formatting and `git diff --check` pass. `validate` accepts
  12,545 cards (11,175 finished, 55 of the machine-owned cards untested, and
  1,370 stubs). The full gates remain deferred at the owner's request.

## 2026-11-07 — Sylvan Might's played trample and Flashback

- Sylvan Might composes the existing targeted +2/+2 and trample modification
  with its face-level flashback cost; it needs no engine, DSL, protocol, desktop
  or seat addition. The ordinary {1}{G} play offers either player's creature
  and no player, then pumps only its chosen target. A 4/4 attacker blocked by
  a 2/2 assigns lethal to the blocker and tramples exactly two damage over to
  the defending player (CR 702.19b); the attacker takes two in return.
- Both modifications and combat damage clear in cleanup. The exact graveyard
  incarnation then flashes back for {2}{G}{G}, repeats the pump and trample
  assertions and exiles. Three green mana offer neither a castable nor a
  payable spell, and a rejected direct cast leaves the card and pool untouched.
- Removing the pump ability with `BAYLEE_MUTATE=5373:0` kills both effect
  plays; the insufficient-mana test remains green. The card was already in the
  exercised card pool for the preceding integration run: all 373 house-AI tests,
  the full seat suite (497 unit tests and every integration target), 152 desktop
  interaction tests and nine `record::seen` tests (two ignored) pass. The desktop
  client including tests compiles. `codegen --tables --check`,
  `require-card-tests`, `cargo dev gate touched origin/main`, formatting and
  `git diff --check` pass. `validate` accepts 12,545 cards (11,175 finished, 54
  of the machine-owned cards untested, and 1,370 stubs). The full gates remain
  deferred at the owner's request.

## 2026-11-07 — Morgue Theft's own-graveyard target and Flashback

- Morgue Theft composes the existing targeted own-graveyard creature-to-hand
  effect with its face-level flashback cost; it needs no engine, DSL, protocol,
  desktop or seat addition. The ordinary {1}{B} play offers only our creature
  card, not an opposing creature or our instant, and returns that exact object
  to hand rather than the battlefield. Both excluded cards stay in graveyard.
- The graveyard incarnation flashes back for {4}{B}, returns the chosen
  creature again and finishes in exile with no copy left in graveyard. Four
  black mana offer neither a castable nor a payable spell despite the legal
  creature target; a rejected cast changes neither zone nor the mana pool.
- Removing the return ability with `BAYLEE_MUTATE=5267:0` kills both effect
  plays; the insufficient-mana test remains green. The card was already in the
  exercised card pool for the preceding integration run: all 373 house-AI tests,
  the full seat suite (497 unit tests and every integration target), 152 desktop
  interaction tests and nine `record::seen` tests (two ignored) pass. The desktop
  client including tests compiles. `codegen --tables --check`,
  `require-card-tests`, `cargo dev gate touched origin/main`, formatting and
  `git diff --check` pass. `validate` accepts 12,545 cards (11,175 finished, 53
  of the machine-owned cards untested, and 1,370 stubs). The full gates remain
  deferred at the owner's request.

## 2026-11-07 — Syncopate's announced X, payment and counter-to-exile

- Syncopate composes the existing target-controller payment choice with the
  counter-to-exile effect; it needs no engine, DSL, protocol, desktop or seat
  addition. The casting helper answers the X announcement and stack target in
  their actual order and checks that the requested X was offered. With X = 2,
  {2}{U} leaves one of four Islands, the creature's controller is taxed two,
  and declining counters that exact spell into exile rather than graveyard.
- With X = 1, {1}{U} leaves one of three Islands. The targeted creature's
  controller pays the separate one-mana tax out of their remaining pool, the
  creature resolves onto the battlefield and is neither exiled nor in
  graveyard. Syncopate itself goes to its owner's graveyard in both plays.
- Removing the payment-or-counter ability with `BAYLEE_MUTATE=5374:0` kills
  both response plays. The card was already in the exercised card pool for the
  preceding integration run: all 373 house-AI tests, the full seat suite (497
  unit tests and every integration target), 152 desktop interaction tests and
  nine `record::seen` tests (two ignored) pass. The desktop client including
  tests compiles. `codegen --tables --check`, `require-card-tests`, `cargo dev
  gate touched origin/main`, formatting and `git diff --check` pass. `validate`
  accepts 12,545 cards (11,175 finished, 52 of the machine-owned cards
  untested, and 1,370 stubs). The full gates remain deferred at the owner's
  request.

## 2026-11-07 — Engulfing Flames' regeneration prohibition and Flashback

- Engulfing Flames composes the existing targeted one-damage and
  cannot-be-regenerated-this-turn effects with its face-level flashback cost;
  it needs no engine, DSL, protocol, desktop or seat addition. Its ordinary
  {R} play offers either player's creature and no player. A Drudge Skeletons
  regeneration shield activated before resolution does not save the targeted
  1/1 creature, while the other creature and both players stay unharmed and
  one red mana remains unspent.
- The graveyard incarnation flashes back for exactly {3}{R}, deals one damage
  to the same chosen creature and finishes in exile with no copy left in
  graveyard. Three red mana offer neither a castable nor a payable spell; a
  rejected cast preserves the graveyard object, mana pool and target.
- Removing the spell ability with `BAYLEE_MUTATE=5201:0` kills both positive
  plays while the mana-boundary test still passes. All three played tests pass
  before and after promotion. `codegen --tables --check`,
  `require-card-tests`, `cargo dev gate touched origin/main`, formatting and
  `git diff --check` pass. `validate` accepts 12,545 cards (11,175 finished,
  51 of the machine-owned cards untested, and 1,370 stubs). The full gates
  remain deferred at the owner's request.

## Review of Kimi's wishlist and Odyssey batch (PR #418), 7 November 2026

The 31 card commits were read sentence by sentence against the oracle text; the
seven engine commits against the rules. One card was wrong, and that was the rule
beneath it. What the author missed, for the next brief:

- **A new variant reaches past the crates you built.** `CastModeKind::Madness` broke
  the exhaustive matches in `baylee-train`. `--workspace` is not optional for an
  engine enum, whatever the gate's deferral says.
- **A new door to casting asks every question the old doors ask.** Madness cast through
  split second, because `LegalActions` was the only reader of it and a resolving
  ability never goes there. The check now stands in `may_begin_casting`.
- **A new block rule belongs everywhere blocks are decided.** The creature count
  comparison reached declaration and not Camouflage's piles or `exchange.rs`.
- **A lock reads the face being cast.** Meddling Mage asked the front face only, so
  naming Ice left Ice castable and naming Fire stopped Ice. A projection has to carry
  the face's own name.
- **A test proves the clause only if the clause can fail it.** Moment's Peace asserted
  `life == 20` behind a block and `damage == 0` on creatures that had died. Mono-coloured
  exact pools cannot tell {4}{R} from {5}. Lethal damage cannot show "this turn".
- **A wire note ages with its branch.** "Pending choices travel as JSON" was true when
  written and false after the rebase. The rule numbers moved too: Handling Illegal
  Actions is 734 in the rules of 6 November 2026.

## 2026-11-11 — Glissa Sunslayer and Mutated Cultist

- Bounded counter removal is a distribution, not N independent removals and
  not removal of N counters of one implicitly selected kind. The reusable
  engine operation asks once per present kind with a zero-to-remaining range,
  then asks a separate continue/stop question. That makes zero legal while
  preventing an endless series of empty answers. Synthetic engine tests cover
  distribution across three kinds, zero, early stopping, exact object identity,
  player counters, the next-spell payment boundary and reset; Glissa's five
  card tests play first strike/deathtouch and all three modal branches.
- `RemoveAllCountersTarget` now handles both object and player targets. Its
  companion `ThisWay::CountersRemovedFromTargets` counts actual journal
  reductions only, including different player counter kinds. Mutated Cultist's
  four tests play Devoid against Doom Blade, deathtouch in combat, permanent /
  opponent / no target, unaffected counters, exact reduced payment, one-use
  consumption and expiry on the following turn.
- A next-spell reduction belongs to the successful cast commit, not to opening
  the cast wizard. The same amount reaches ordinary and alternative-cost
  pricing, `LegalActions::spell_reductions`, the house AI and the narrator;
  the desktop names the target and remaining maximum for the continuation
  question in English and German. Cancelling a cast preserves the grant and
  the next successful spell consumes it even when no generic mana remains.
- Test fixtures must respect the game's own timeline. Unattached Auras placed
  by the development fixture are gone by the first main phase, so Glissa's
  destruction test uses ordinary non-Aura enchantments. After choosing a
  combat trigger's target, its ability still has to resolve before the
  numeric counter question appears. Turn-advance assertions likewise wait
  for the requested seat's next first-main priority rather than stopping at
  the opponent's declare-attackers question. These were test-sequencing
  defects, not engine changes.
- Focused verification after the corrections: all five Glissa tests and all
  four Mutated Cultist tests pass; the four counter-removal engine tests,
  seventeen choice tests and the localized desktop prompt test pass. Full
  validation remains for the completed wishlist batch.

## 2026-11-12 — Vraska's modified return and failed-entry rollback

- Characteristic changes printed on a return belong to the entering object's
  exact new version. The shared modified-return operation serves Vraska and
  Assimilate, including tapped entry, owner/controller selection and entry
  counters. Its granted Treasure ability uses the same central definition as
  ordinary Treasure tokens; replacing other card types does not remove the
  card's other abilities.
- A failed return must roll back every change made in preparation for entry,
  not just its continuous effects. The synthetic blocked-entry test caught the
  card remaining tapped and its controller changed in the graveyard. The helper
  now restores tap status, kind and both controller fields only when the same
  graveyard incarnation is still there.
- A rule-modifier lookup is only as complete as the hint guarding it.
  `CantEnterBattlefield` was absent from `CAST_TIMING_OR_LOCK`, so the movement
  code skipped its own lock scan entirely. Adding the modifier to that hint
  made the new blocked-entry test reach the intended rollback; the test failed
  before both fixes and passes afterward. Vraska's five played tests and the
  existing Assimilate regression also pass.

## 2026-11-13 — Wishlist review: played keywords and optional costs

- `Coverage::Implemented`, an Oracle-ID somewhere in a test, and a canonical test
  filename are not coverage evidence. Review the exact combat, payment, target
  and resolution assertions. Unstoppable Slasher now plays deathtouch against a
  larger blocker as well as its life-halving and counter-sensitive return.
- The older Batch 53 tests now prove Tinybones' nonland-permanent target offer
  and any-type mana payment (two red for green Bears), both Serpent Society
  ward answers, real deathtouch combats for three creatures, Aphelia's exact
  Snake token, Innkeeper's Talent's actual ward question, and Professor
  Dellian Fel's 0 ability. The shared combat helper declines optional attack
  payments while advancing to blockers instead of letting a passing helper
  stall on that question.
- Match test sequencing to the rules timeline: Ward's generic tax uses
  `YesNoPrompt::PayTax`, and a planeswalker with zero loyalty is already in
  the graveyard, so Dellian's 0 ability must be exercised before his -3 takes
  the last three. All 35 Batch 53 tests and all four Slasher tests pass;
  full-wishlist and gate verification remain pending.
- A behavioral test generated from `TriggeredCreatureSpec` may prove only the
  cast and printed values; its name is not evidence that the trigger fired.
  Black Widow now plays two deathtouch attackers beside an ordinary attacker
  (two draws and two life lost, not three) and a lethal deathtouch block.
  Ophiomancer plays own and opposing upkeeps, the no-Snakes condition, exact
  token identity and controller. Glissa plays both answers to her may-return
  trigger with only an own artifact as a legal target.
- Search test names beyond the apparent canonical file before adding a new
  scenario. Fanatic of Rhonas's four-mana ability and Questing Beast's positive
  planeswalker trigger were already played in tests filed beside other cards;
  duplicating those scenarios adds maintenance without evidence. The actual
  gaps were Deathrite Shaman's green life-gain branch and Questing Beast's
  power-based blocking rule (with vigilance), now played and passing.
- Sheoldred's Edict has real token and planeswalker sacrifice choices in
  addition to the existing multiplayer nontoken test. Heroic Intervention now
  proves both hexproof and indestructible, Legolas's Quick Reflexes rejects a
  response under split second, and Marit Lage checks every printed type,
  colour and supertype. All four of these focused instant-test filters pass.
- Delayed "whenever one or more" combat triggers need more than one source in
  the same damage event to distinguish one trigger from one trigger per source.
  Aphelia now attacks with herself and her Snake: two combat damage, then one
  rounded-up half-life loss. Her second attack's optional Snake payment must be
  answered before blockers rather than treated as an engine failure.
- Numeric ability costs need numeric assertions too. Dellian's four abilities
  now check loyalty 5 -> 7 -> 1 -> 3 -> 3 -> 0 and the planeswalker's death at
  zero, in addition to their life, draw, destruction and emblem effects.
- Innkeeper's Talent's third level covers players as well as permanents: a
  played Aether Hub now resolves its one-energy trigger into two energy, while
  the ordinary +1/+1 trigger doubles on a creature. A shared two-color land
  helper plays both mana choices for Blooming Marsh and Undergrowth Stadium;
  Golgari Rot Farm's simultaneous black-green and Command Tower's commander
  identity are separate tests because their answers differ.

## 2026-11-13 — Wishlist review: effect expiry and exact ordering

- Shadowspear's test must retain both keywords on the controller's permanents,
  remove both from opposing permanents, then prove that an opposing permanent
  can be destroyed. Both keywords return at the cleanup step; a test of only
  the attack trigger leaves the continuous effect and its duration unchecked.
- Mirri's Guile now seeds three known library cards, restricts the choice to
  those exact cards and verifies that the chosen answer reverses their order.
  An unchanged library size proves neither the look nor the rearrangement.
- Land tests need actual mana production, not merely an entry assertion.
  Bojuka Bog enters tapped and produces black mana after its next untap;
  Temple of Malady plays both colours after its scry. Mutavault produces
  colourless mana, has every creature type while remaining a land and loses
  the animation and added types at the cleanup step.
- For a shockland-style test, answer `PayLifeOrEnterTapped` before advancing
  to the main phase. The helper must not mistake an already completed entry
  choice for a later untap or mana prompt.
- The focused land suites passed 815/815 and 607/607 tests, Batch 53 passed
  35/35, the six Vivien tests passed and Mirri's Guile's focused test passed.

### Encoder contracts and validation

- An engine enum variant is not seat support until the trained encoders can
  represent it without moving established feature slots. `LibraryTopLife` uses
  the existing permission cast-mode slot and carries its life price in the
  existing scalar; `mode_kind` classifies it as a permission. `Deathtouch`
  counters share encoder 4's dense keyword-counter channel, while encoders 7
  through 10 add a distinct discriminator without changing previous values.
  Their canonical grouping key appends the new kind, preserving old ordering.
- The shared real-table scene declares Gwenom's attack and resolves its trigger
  before reading the visible library top. All five encoders encode, decode and
  play that Dark Ritual onto the stack for one life, and encode the life-priced
  cast mode. Twin counter-bearing permanents prove the old dense encoding,
  distinct discriminator and lossless grouping: all 35 mechanics contract tests
  pass. The test initially stopped in the first main phase rather than at the
  declare-attackers question; that was a fixture sequencing defect.
- Validator exceptions must describe the actual semantics. Removing up to N
  counters targets one permanent, not N counters; optional life payments use
  real yes/no questions, but a permission to play a library-top card is already
  optional and needs no extra question. Slagwurm Armor's Oracle comment follows
  its pinned printing rather than adding a later universal Equipment reminder.
- All 134 `xtask` tests, `codegen --tables` and `validate` pass. Validation
  accepts 12,568 cards (11,197 finished, 51 machine-owned cards untested, and
  1,371 stubs). At the owner's explicit request, the final handoff skips both
  complete gates and further tests; the stopped desktop gate is not a passing
  result and the feature gate was not run.

### Final contract review and replay reconciliation

- A pending choice must round-trip through `Pending::answer_fault` rather than
  merely compile at its consumers. `RemoveUpToCountersTarget` now has the same
  guard as the other object-and-number answers, and the focused counter-removal
  and Clockwork tests exercise that route.
- Preserve append-only wire and encoder discriminants. The new library-top,
  counter-removal and deathtouch-counter values leave the established values at
  `[Some(187), Some(484), Some(72), Some(80)]`. The event-reader census covers
  every event object in the implemented pool; the wire-shape pin is
  `(91, 16_786_315_376_172_572_296)`.
- The next-spell reduction is real state and therefore belongs in
  `snapshot_hash`, but writing its zero vector would move every historical
  digest. Hash only a nonzero value. Refreshing the public `seen` fixture
  through `refresh_fixture_hashes` preserved its public `seen` digests and game
  result; its new SHA-256 is
  `6ebc204d3c827c575f26ca4630cce338222909e8c298d84c9f2012830609fe68`.
- A foresight pin compares object IDs only within the same dealt world. At the
  first differing action, `main`'s object 320 was Drown in Shapelessness while
  the branch's was Nine-Tail White Fox. The public position and world seed were
  identical; the eligible fair-prior pool had grown from 2,376 to 2,382 cards
  as newly completed cards entered the registry. That changed the weighted
  deal, not timing legality or the frozen policy. Re-record only after such a
  concrete diagnosis and run the pin again without its recording variable.
- Focused contract checks pass for the DSL nesting pins, the structured mana
  payment scan, the Vraska mana population, the activation census, replay
  `seen`, the wire shape and the generation-7 foresight pin. The final desktop
  gate was stopped and the feature gate was not run because the owner requested
  PR creation without further gates or tests.

## 2026-11-13 — PR #425 independent review

- Nowhere to Run grants every player's spells and abilities permission to
  target its controller's opposing creatures as though they lacked hexproof.
  The controller-scoped `IgnoreOpponentsHexproof` also opens player targets,
  so it cannot implement this sentence. The new filtered modifier preserves
  player hexproof, shroud and the creature's keyword. A three-player played-card
  test and a synthetic source-lifetime test failed before this correction.
- Ward is represented both by the generic-mana keyword and by `Trigger::Ward`
  for non-mana costs. Suppression must reach both readers without removing the
  ability. Phyrexian Fleshgorger now tests life ward with and without Nowhere.
- Replacement-cost offers must preserve kicker separately from the face and
  modal choice. Count and pay its non-mana parts through the shared cost reader,
  together with mandatory, entwine and buyback costs. Reserve the combined life
  before optional payments, Phyrexian choices and pay-X-life. Regression tests
  demonstrated an unaffordable kicked route, a back-face route losing its kicker
  cost and a cast paying only three of the five life owed. The cost readers were
  extracted in a move-only commit before changing them.
- Validate a selected exiled card directly against its current zone, owner and
  counters. Rebuilding every exile pile's candidate list for both validation and
  payment performed two unnecessary scans and allocations per answer. A
  counter-kind query likewise needs no intermediate vector of counts.
- An implemented hand-written Vivien definition still carried `GENERATED STUB`,
  allowing future codegen to overwrite it. Adopt it with `codegen --adopt-stub`
  before changing its ownership marker. `codegen --tables --check` and `validate`
  pass: all 12,568 cards conform, with 11,198 finished and 1,370 stubs.
- Played-card assertions now distinguish Mari's combat-damage trigger from an
  attack trigger, Mutated Cultist's cast trigger from an enters trigger and
  Thornbite Staff's damage/death from an unrelated untap. No broad gate or merge
  is part of this review; the owner reserves both complete gates for final merge.
- Cardgen's new `DealsDamageToObject` line matcher recognized the event but
  omitted its source from `whose_trigger_fits`. A negative test showed that a
  trigger for this creature incorrectly accepted another creature's sentence.
  Include the source predicate in the existing shared matcher. The deathtouch
  counter regression now transcodes a complete synthetic ability and rejects
  misspelled counter kinds and an unknown rule parameter, rather than merely
  testing the constants lookup.
- Validation after the fixes: all 835 selected non-desktop cases pass, with the
  exact-zero-life test corrected to assert the casting journal and life-based
  loss rather than dereference an eliminated player's removed card. The added
  synthetic Ward test also passes. All 442 cardgen tests and 134 xtask tests
  pass; regenerating tables and checking them again produces no drift.
- The final six-test engine selection includes the updated supported-cost
  census; all seven focused desktop tests pass. Scoped Clippy passes for the
  engine, DSL and cardgen libraries with `-D warnings`. The tests used the
  `gate` compilation profile only; neither `cargo dev gate` command ran.

### Follow-up review before the rebase merge

- Audit the house's semantic readers beside its exhaustive answer handlers.
  Vivien's private exile and Grist's token clauses were legal to answer but
  still fell back during loyalty valuation. Generation 18 reads all three,
  preserves created-token context through conditions, applies copy exceptions,
  and prefers a privately inspected card whose prospective face can actually
  be cast. Decision tests distinguish useful and empty libraries/graveyards;
  frozen generations retain their prior evaluation and selection.
- A fixed-cost reservation is not a total after X has been chosen. Optional
  buyback could be offered after pay-X-life had already consumed its budget.
  Offers and the final library payment now use one total-life reader; the X
  question still reserves only the fixed costs. The regression checks both an
  unaffordable buyback and an exact affordable payment.
- Oracle headers must use the same pinned printing as their Set line. CI's
  name-keyed Scryfall payload for Slagwurm Armor carried a reprint's longer
  reminder while the live pinned TD2 payload still matched the source. Comparing
  against the reprint produced a false failure, and `refresh-oracle` could write
  that mismatch itself. Both now resolve the pinned payload; a missing one is
  reported without substituting the default. Offline two-printing tests cover
  preservation, correction, rejection and a missing pinned cache.
- Keep the exact pool census and per-card wishlist expectations as separate
  tests. Combining both had pushed the AI test beyond the all-targets Clippy
  limit, missed by the earlier library-only lint selection. The directory
  module moves precede these changes in their own commits.

## 2026-11-15 — original Tower life workshop

- Catalog generation, native revision and AI settings must be frozen together.
  Reading today's constants while validating an old cohort invalidates saved
  runs; including today's native revision in its catalog hash changes receipts.
  Retained generation one now explicitly uses revision 2 / policy 19; new
  generation two uses revision 3 with unchanged frozen Expert settings.
- An original artifact can use the existing token ability registry without an
  invented Oracle identity. Append its IDs through `codegen --tables` and extend
  both the source reader and ledger-coverage test for its small source modules.
  Sixteen life-workshop definitions append; no original token ID is renumbered.
- A bare `player_view` intentionally lacks targeting context. It is not a valid
  harness for testing the house's ability targeting: the initial Amber probe
  chose its own token under that incomplete view. The replacement drives the
  real hosted Expert echo, including origin enrichment and exact record replay.
  No AI policy or normal engine rule was changed for these four families.
- Test the saved run through an actual `Buy` command, including its ledger.
  Replacing only `run.economy` correctly fails the run's finance validation.
  The original-contract and new-family injection tests now use valid receipts.
- Life-gain triggers count events, not life points. Separate Plant entries
  produce separate Hearthstone gains and Amber charges. Removing the source
  stops future upkeep gains but does not erase its already-stacked ability.
  Paying the last two life for Life Coil remains legal and loses before its
  draw resolves; Expert avoids that payment while using a safe paid draw.

### Independent life-workshop review

- A draw test that floats the mana for the house skips the actual funding
  decision. In the hosted regression, the original Expert left its Life Coil
  unused for 192 decisions. Policy 20 reads the repriced unpaid-activation
  hint for fixed mana-and-life costs, then uses the existing valuation and mana
  planner. The accepted house actions now show the mana tap and the payment.
  The exact-life test also proves policy 20 declines to fund the lethal cost.
- `Session::house_action` uses a fresh default-profile agent. Read accepted
  recorded house actions after pumping the configured chair when testing its
  actual target. The Amber test now checks its one chosen opposing target.
- Replay and resume must authenticate the profile through the compiled native
  pack before using its generation in the exact artifact identity. Standard
  and retained Tower stay on policy 19. The gateway's current-variant projection
  also reads policy 20 from the Tower contract. The two retained PostgreSQL fixtures
  now publish an explicit revision-two/policy-19 artifact. Both previously
  failed at package setup because their synthetic identities came from the
  current revision-three constructor.

## 2026-11-15 — original Tower token workshop, authoring pass

- Freeze the expanded generation-two stream before admitting a third catalog.
  The new digest includes owned-family affinity, pins and every paid refresh
  over 32 seeds and twelve visits; it was captured from the previous code.
- The four new original families use existing optional payment, creature-token
  filters, static modifiers, charge costs and mana-ability vocabulary. They add
  no DSL variant or engine callback. Their sixteen append-only token identities
  are generated through `codegen --tables`.
- A renewable optional combination needs a played test and a real hosted house
  policy test. Native legality alone does not prove the policy will stop building
  a board and resume combat. That acceptance remains pending at this authoring
  commit; it is not a balance or merge-ready claim.

### Token-workshop played acceptance

- A legal optional renewable chain can still trap a deterministic house policy.
  The real hosted Cradle/Hearthstone/Root scenario failed its bounded test under
  policy 20: Expert kept producing Plants instead of finishing the turn. Policy
  21 declines pure optional creature-token rewards at an ample own token board.
  The same hosted regression now finishes the turn and replays exactly. This
  changes neither manual rules nor the prior frozen policy generations.
- Token identity uses the shared public reader, including anonymous token flags
  and the melded-card exception. Opposing, phased-out and actual card creatures
  must not prematurely satisfy the policy's target. Draw and mixed rewards keep
  their ordinary price valuation.
- A deterministic played fixture must actually draw its required cards. The
  Harvest sweep initially stalled waiting for four Plains; changing deck ratios
  then lost its opening creature. A bounded seed search now selects a genuine
  opening hand with the required cards and lands, then plays every turn and
  payment normally. No native preset or opening-resource bypass was added.
- All four rarities are played through their triggers, payments and removals:
  Cradle can be declined; Banner changes real combat and trample damage; Harvest
  excludes exile and nontoken deaths; Root excludes creature-card entries. The
  mana artifacts really remove charges and honor their tier's tap requirement.

### Independent token-workshop review

- A yes/no price arrives before the engine offers legal mana abilities. The
  house's earlier estimate counted a dry Root Reservoir as a source, and counted
  a charged no-tap Reservoir only once. The new policy's pure token purchase
  now checks the counter cost, reads no-tap counter sources even when tapped,
  and counts funded activations through the shared mana planner. The regression
  failed on the empty Reservoir before the fix; older policies and mixed rewards
  retain their previous decisions.
- Check the resulting tap flag and mana color alongside total output and
  whether another activation is legal. Common Root cannot afford a second
  activation with four starting charges even if its tap cost is accidentally
  removed. Harvest's total alone would also pass if it made the wrong color.
- The manual renewable scenario plays 40 cycles and declines through the normal
  prompt. Crossing Expert's 32-token target demonstrates that it is a policy
  decision, not a gameplay limit. The two hosted token scenarios use accepted
  decisions and replay to the same snapshot.
- The new families match the existing native token, offer, payment and view
  paths; they add no new engine or wire choice. The append-only token registry
  carries their abilities into the client, language-model menu and trained
  features. Earlier shop streams and engine identities remain generation-bound.

## 2026-11-15 — independent Tower opening and inventory review

- Live command zones alone are insufficient for redacting a fair fork. A
  departing seat loses its command objects, but the engine retains last-known
  objects and the journal still names their charge changes. The fix limits
  concealed supplies to two-seat Custom games and refuses fair forks after any
  seat loses, before copying state or projecting the journal. It also covers a
  surviving seat subject to a win-prevention effect.
- Review traced the native pack admission, ordinary 9/9/7 opening bounds, and
  owner and controlled-seat access. Paid effects and their source names remain
  public. The host withholds exact source inspection and counter log lines
  from other seats, including delayed log projection after concession.
- The author ran a negative control that failed after fork redaction was
  removed and passed when restored. The follow-up run passed its three focused
  privacy tests, covering two-seat admission, fork fingerprints and refusal
  after concession, and host projection. The independent review was static
  and checked the recorded results. Full gates, hosted replay and UI acceptance
  were outside this review.

## 2026-11-15 — independent Tower equipment review

- Matched the 72 command-zone sources against their rarity descriptions and
  table ability text. Checked setup-only bonuses against the loadout, and
  compared Gilded Acorn's per-rarity income and Mythic victory bonus with
  settlement. The native pack checks Commander admission before creating
  objects. Retained generations keep their artifact definitions and family
  pools. The 72-source matrix checks admission, identity and ability text
  coverage. Played fixtures cover the main rules and payment paths.
- Setup redraws were recorded as draws and collected by the new emblems
  at the first upkeep. With the fix removed, a single mulligan put seven
  charges on Tideglass Lens. The restored fix kept the journal entry for
  replay, left Lens empty after the mulligan, and let the first real draw
  charge Lens and trigger Life Coil. Retained native resume and replay
  passed its exact-continuation test.
- The earlier Expert estimated optional token payments from battlefield
  objects and counted charge-funded activations without reading turn limits.
  Policy 22 reads the payer's actual upcoming mana offer through in-process
  context. The focused AI tests cover available and spent turn caps and
  repeatable sources. In a real RunPack duel, policy 22 accepted Seed
  Cradle's price and paid it with the common command-zone Root Reservoir.
  Policy 21 kept its previous decision. Generic seat plans now also limit
  repeated command-zone activations.
- This closes review of the native content commit. Production executor
  selection, localization and rendered UI acceptance require separate review.
  Full repository gates and an exhaustive played assertion for every ability
  and tier were outside the focused verification.

## 2026-11-16 — independent review of Tower review corrections

- Reviewed all thirteen files of `29ed8a3c7` separately from its author.
  The optional payment preview uses the decision actor and the engine's actual
  mana-window legality; it is borrowed in process and never serialized. Empty
  legal offers remain empty rather than falling back to a fabricated source.
  Hosted policies before generation 22 keep their former planning path.
- Limited command sources contribute one activation to generic seat plans;
  unlimited sources retain their counter-funded repetitions. The genuine
  Seed Cradle fixture exercises a command-only payment, alongside the focused
  spent-cap and legacy-policy assertions. The mulligan fix preserves journal
  records and skips only draw events preceding the first turn in their collected
  batch. Its negative-control result and restored played regression were read.
- No further defect found in this correction scope. This review does not certify
  production activation, balance, UI acceptance or full gates.

## 2026-11-19 — training-deck cards, batch 1 part 1 (Carbon author, Claude review)

- Cards chosen by how many unseen TRAIN decks they complete (greedy cover over
  the precons and the MTGO near-complete lists, against main's working pool);
  owner permission of 19 Nov: release order (§E8) does not apply to them.
- `AltCondition::If(&Condition)` replaces a per-card condition list for
  alternative costs: the offer and the wizard both ask `eval::condition_holds`.
  The desktop client's pre-tap list can judge only `ControlCount` from the
  view and refuses the rest, the same rule as for unreadable cost parts.
- Gemini 4 Carbon (High) wrote the piece, its rule test (red when the variant
  is read as `true`) and Snuff Out. Its first pass left a test that did not
  compile (`{3}{B}` in an `assert!` format string): it had not run the card
  tests. The second round added the integration cases the first lacked:
  countered after paying 4 life (no refund, CR 701.6b), a nonbasic Swamp, a
  target turned black or bounced in response (608.2b), indestructible.
- `cargo tools hooks require-card-tests` reads a Claude Code hook event on
  stdin; run by hand it waits forever. Pipe `{"cwd": "<worktree>"}` into it.
- Mutation hook per card (`BAYLEE_MUTATE=<index>:<ability>`) is a cheap,
  objective check that a card's tests actually depend on its abilities;
  ask for it in every task.
- Reader rule (owner, 19 Nov): a mechanic added to the DSL is also taught to
  the reader with codegen tests. `AltCondition::If` is not yet emitted by the
  reader (the corpus's alternative-cost static is still refused); that reader
  work follows with Foil, which needs the same static.

## 2026-11-19 — reader-1: 25 training-deck pool cards and the Morph reader (Carbon author, Claude reviews)

- 25 cards that real training decks need joined the pool through the
  documented two-phase codegen against the pinned corpus: 5 read in full
  (Generated), 20 stubs whose first refusal names the reader gap (Delve, Dig,
  TypeCycling, Dredge, …).
- The Morph reader (Gemini 4 Carbon High): `K:Morph:<mana>` becomes the face's
  `morph`, a self `TurnFaceUp` trigger `Trigger::TurnedFaceUp`; 60 morph stubs
  became Generated. The three hand-written morph cards reproduce through
  reclaim previews. Non-mana and X morph costs, Megamorph and face-up
  replacements stay refused.
- Skirk Commando, Snapping Thragg and Spark Mage print "you may have it …"
  with no `OptionalDecider$`; `validate` caught them coming out mandatory. The
  printed "may" is now read only where it opens the effect clause, so a "may"
  after a mandatory clause never makes the whole chain optional (review,
  with a test).
- The gate on Linux found two pins that move with the pool rather than with
  code: the activation census (a batch states its rows: the Morph cards add
  eleven activations, ten read) and the generation-7 foresight pin. The fair
  search's hidden-card prior reads every finished card of the pool, so 65
  newly finished cards changed one land drop from an identical game state.
  The pin now plays against the finished-card list it was recorded with.
- A Scryfall cache filled on another day re-pins about 315 headers in a full
  codegen run; reader flips go in through `codegen --complete-stub`, and
  Scryfall's text changes through `xtask refresh-oracle`, both of which keep
  the pinned printing.
- The "60 morph cards read in full…" commit names the pre-rebase SHAs of the
  Morph reader and the printed-may fix, 57f04e1bc and 03599e646; they mean the
  commits titled "feat(codegen): the reader reads Morph…" and "fix(codegen): a
  printed "you may have it …" trigger asks on resolution" on main.

## 2026-11-19 — reader-gap audit: mechanics written by hand, never taught to the reader

- Against the corpus pinned at 811ea082 (the revision `data/script-index.json`
  was written from; `b6f135e649de` in generated-held-back.md is older), the
  reader reads 11,128 of 34,129 scripts in full; 23,001 are refused under
  2,549 first causes.
- Many refusals name mechanics the DSL and engine already play, used by
  hand-written `Implemented` cards from earlier batches (several by Kimi):
  Delve (Treasure Cruise), Morph (Nantuko Vigilante), Kicker (Tear Asunder),
  Dredge (Golgari Thug), Chapter (The Birth of Meletis), Storm (Brain Freeze),
  Crew, Convoke, Partner, Escape, TypeCycling. The mechanic was added for one
  card and the reader never learned to emit it, so every later card with it
  stayed a stub (Morph alone blocks 89 pool stubs, Kicker 64).
- Owner rule since 19 Nov: a mechanic added to the engine or DSL is taught to
  the reader in the same piece of work, with codegen tests on a synthetic
  script, so the next card comes out Generated.
- Ranked by TRAIN decks completed and pool stubs freed, the reader order is:
  conditional alternative costs, Morph, Kicker, look-at-top-N (`Dig`),
  "when you cycle", TypeCycling, Dredge, Delve (with Murktide's pieces), then
  Storm, granted triggers and coin flips. The data (per-cause counts, deck
  unlocks, verdicts) is kept outside the repository with the training data.

## 2026-11-19 — reader: conditional alternative costs (Carbon) and Kicker (Neon), Claude review

- Two reader tasks ran on agy in worktrees of their own: the alternative-cost
  static (Gemini 4 Carbon High, 58 min, one pass) and Kicker (Gemini 4 Neon
  XHigh, 54 min, one pass). Both passes compiled, passed their codegen tests,
  kept every refusal named (the reader's "no reason recorded" count stayed at
  81 corpus / 14 pool scripts) and moved no finished card. Integrating them
  conflicted only in the four hand-copied `Tx` literals, which the Kicker pass
  replaced with `Tx::new`.
- Alternative costs: corpus read in full 11,224 → 11,285; 3 pool stubs became
  Generated (Rushwood Legate, Sivvi's Ruse, Submerge). The pass accepts exactly
  the parts `cast_wizard::paid_as_an_alternative_cost` pays and refuses the
  rest (a discard alternative cost — Foil's, Snag's — keeps its card a stub
  until the engine pays it; the Masteries stay refused on their branch over
  the paid cost). Reclaim previews of the 14
  hand-written alternative-cost cards it now reads in full reproduce their
  costs and conditions; Snuff Out differs only by a named filter static.
  Three condition shapes it maps (threshold, life total, graveyard count) have
  no alternative-cost script in the pinned corpus; they are tested on
  synthetic scripts.
- Kicker: corpus 11,285 → 11,405; 26 pool stubs (Invasion block) became
  Generated, each read against its oracle text in review. Two shapes no
  hand-written kicker card had played — a target that exists only when kicked
  (Probe) and "when this enters, if it was kicked" as an enters trigger
  filtered on `Filter::Kicked` (the Emissaries, Waterspout Elemental) — now
  have engine tests on made-up cards (`kicker_shapes_tests`). A plain kicker is
  asked as yes/no; a face with `kicked_targets` is offered as two cast modes.
- The pass also fixed an old reader rule: `SVar:X:Targeted$CardManaCost` put a
  "mana value X or less" bound on a graveyard target of any spell, so a non-X
  spell (Sheoldred's Restoration) could target only mana value 0. It now
  needs `{X}` in the mana cost; no pool card moved.
- Tooling: a full `codegen` run against a Scryfall cache filled on another day
  re-pins about 315 headers to newer default printings (and adds new subtype
  names). Reader flips therefore go in with `codegen --complete-stub "<name>"`,
  which keeps each card's pinned printing, followed by `codegen --tables`
  twice; Scryfall's text changes go in with `xtask refresh-oracle`, which
  keeps the printing too (Slagwurm Armor's reminder text, the same day).
- The final review (baylee-81) found no card read wrong and three small reader
  gaps, fixed before landing: a target behind a kicked condition spelled
  through `ConditionCheckSVar$` or `ConditionPresent$` is refused (CR 702.33g:
  it is chosen only if the spell was kicked), while an unkicked-only line
  (Rona's Vortex) and a condition on the target's own kicker (Ertai's
  Trickery) stay read; an alternative cost's label reads its condition in the
  permission's own sentence only; the target-replacement reader cites
  702.33g. The Legates' free cast needed the desktop client's pre-tap list to
  read `Condition::All` and `OpponentControlCount`; the latter counts only at
  a duel, because a view carries no teams. Above two seats the list leaves
  the free cast off conservatively while the engine still offers it, and no
  hidden information is read.

## 2026-11-19 — reader-3: Dig, the look-at-the-top-N line (Claude)

- `Dig` was read in two shapes; it now reads every knob with the
  reference's defaults and writes one existing library effect per sentence
  (`scriptgen/dig.rs`): corpus read in full 11,405 → 11,494, "effect `Dig`"
  as first cause 494 → 51, pool stubs read in full 6 → 16. Ten pool stubs
  became Generated (Prophetic Bolt, Sleight of Hand, Worldly Counsel, the
  five Apocalypse tribal "reveal four" creatures, Zoologist,
  Raven Guild Master); a full discovery codegen changed no card body beyond
  the known printing re-pins.
- The old arm refused a dig whenever the *chain* had a target. The chain's
  target is the one an earlier line declared (Prophetic Bolt's damage);
  whether the dig is in another player's library is the dig line's own
  `ValidTgts$`/`Defined$`. Gate a sub-line on `targets_here`, not on
  `target.is_some()`.
- Every refusal now names its shape ("a `Dig` pick whose rest goes to the
  graveyard or exile", "a `Dig` that reveals and moves every card matching
  to the hand, the rest into the graveyard", …), so the ranking shows the
  tail. Its head: `Dig.RememberChanged` (122, the impulse-draw exiles with a
  play permission), `DigUntil` (82), a destination other than hand,
  battlefield or exile (34), and a pick whose rest leaves the library (32:
  Ancestral Memories, Rakshasa's Bargain, Browse, Eye of Yawgmoth). The last
  needs a rest destination on `LookAtTopPick` (the engine's
  `dig::RestDestination::Move` already exists) and an engine test.
- Reclaim previews of the hand-written Impulse, Raven Familiar, Goblin
  Ringleader, Diabolic Vision and Call of the Wild reproduce their effects;
  they were not reclaimed here.
- Review (baylee-81, Claude Opus 5.5): no card read wrong. Fixed after it:
  `Dig` was missing from `SUPPORTED_APIS`, so a value the reader could not
  read reported "effect `Dig`"; three refusals named the wrong shape (a
  tapped destination, a random order back on top, every player's library);
  an exile of a line that targets an object fell back to "you"; three test
  fixtures were corpus lines verbatim. Sarkhan's Dragonfire is a corpus gap
  (its script lacks the printed random order) and is held back. A test
  fixture is written, never copied, even when it is one line.

## 2026-11-19 — reader-4: the cycling triggers, typecycling and dredge (Claude)

- Three audit gaps in one batch, because they are one rule (CR 702.29) and
  one keyword line: "when you cycle this card" (`Trigger::CycledThis`
  existed, the reader never wrote it), "whenever a player cycles a card"
  (new `Trigger::Cycles(PlayerRel)` on the cycled event the activation
  already journals), typecycling (the search Ash Barrens writes by hand)
  and dredge (`ReplacementRule::Dredge`, Golgari Thug's). Corpus read in
  full 11,494 → 11,607; 26 pool stubs became Generated (Life from the Loam
  among them, whose "up to three target lands" the reader already read).
- Typecycling is a cycling ability (702.29f). `AbilityDef::is_cycling` read
  only "discard: draw a card", so a landcycled card was not "cycled" and a
  Lightning Rift beside it would not have fired. It now reads the
  typecycling shape too (one mandatory search for the hand), which also
  makes Ash Barrens' basic landcycling a cycling, as the rules say. When a
  predicate is a shape-reading of a keyword, check every keyword variant
  the rules fold into it before a reader starts writing that variant.
- `synthetic::tap_every_land` presses the first untapped ability it is
  offered, which is a card's hand ability when one is in hand: a test about
  a hand ability taps its lands through `legal.mana_abilities` instead.
- Still refused among the cycling cards: Astral Slide (an exile returned at
  the next end step), Complicate (`Counter.Optional`), the five Decrees
  (X tokens on a cycle trigger, `DestroyAll.RememberDestroyed`,
  `PutCounterAll`, `ChangeZoneAll`, `Counter`), Withering Hex (plague
  counters), and "whenever you cycle another card".

When this batch was merged on 20 November, main already handled cycling
triggers with `Trigger::Cycled { by, filter }` and had finished 18 of these
26 cards. The combined reader uses that trigger for both filtered and
unfiltered cards. The eight additional cards come from typecycling and dredge.

## 2026-11-20 — Wave 1 & Wave 2 Mechanics + Scriptgen Unlocks (Gemini Swarm)

- **`CostPart::ExileTopOfLibrary` library indexing (`cast_wizard/commit.rs`)**:
  in `baylee-engine`, `ZonePosition::Top` is `.last()` of
  `state.zones.list(ZoneLocation::Library(player))` while `.first()` is the
  bottom. Cross-model review (`#52`) caught `commit.rs` reading `.first()`
  instead of matching `abilities/costs.rs` (upfront `.len() < count` check,
  `.last()` pop, `ZoneLocation::Exile(owner)`). Always add a distinct-top-vs-bottom
  fixture whenever touching library-exile costs.
- **Digital `A-*` Alchemy rebalances & twin deduplication (`xtask/src/batch.rs`)**:
  216 `A-*` Alchemy rows in the expanded 34,240-card ledger collide on paper
  card paths via Scryfall fuzzy-name fallback (`"A-Mentor's Guidance"` ->
  `"Mentor's Guidance"`), and twin front-face slugs across `acceptance-decks.txt`
  or within one batch can trip `refuse_twin_names`. `reach_measure` now skips
  `is_alchemy_rebalance` and deduplicates against `acceptance::all_names` +
  `front_face_slug` while keeping `xtask validate` strict.
- **LKI freeze on chosen-source prevention shields (`CR 609.7b`, `CR 400.7`)**:
  `ChosenSource` freezes `chosen_color` and `chosen_subtype` when the filter
  reads them, and `Resolution` reads the originating stack/permanent LKI so
  destruction or blink-and-rechoose in response never mutates or erases an
  active prevention shield (`Story Circle`, `Prismatic Circle`).
- **`Trigger::LastCounterRemoved` & `Effect::Blink`/`ExileLinked`/`TapTarget` gaps**:
  `scriptgen` Wave 2 kept `K:Vanishing` refused (engine `LastCounterRemoved`
  currently checks `*remover == you` rather than any removal per CR 702.63a) and
  guarded `Effect::Blink` to single targets (`resolve/zones.rs:242` uses
  `first()`, matching `ExileLinked` at `:787`). `Effect::TapTarget` in
  `resolve/immediate.rs:2714` also unconditionally taps `res.second_targets` for
  `Arena`, which mis-taps targets of `Spirit Flare`/`Deadshot`. All queued for
  engine `resolve/` cleanup.

## 2026-11-20 — Wave 3 & Wave 4 Scriptgen, Tokens, Triggers, Sagas & B9/Morph/Bestow (Gemini Swarm)

- **Content-addressed token names (`crates/baylee-cards-codegen/src/tokengen.rs`)**:
  adding ability-bearing token rules caused 14 constant-name collisions
  (`SPIRIT_1_1`, `GOBLIN_1_1_RED`, etc.) against existing pool cards, which
  stopped `xtask codegen` (`two_tokens_at_one_name`). Keeping the 18 legacy
  ability-bearing constants unsuffixed via exact `(constant, fnv1a_32_bare)`
  matching and appending deterministic `_A<8HEX>` suffixes to new rules-line
  tokens resolved all 14 collisions (`0 claimed by two definitions` across
  727 tokens).
- **Single-clause trigger optionality (`scriptgen/triggers.rs` & `OFFERS_A_CHOICE`)**:
  cards whose trigger omits both `OptionalDecider$` and `Optional$` (e.g.
  `Mighty Emergence`) carry `", you may ..."` directly in `TriggerDescription$`.
  Handling explicit `Optional$ Yes|True|No|False` plus single-clause prose
  `", you may ..."` wrapping (refusing ambiguous multi-clause/conditional prose)
  fixed `xtask validate`, and hoisting `OFFERS_A_CHOICE` to module scope kept
  `xtask/src/check_text/mod.rs` under Clippy's line-count cap while covering
  all `PlayerMay*` and copy-target variants.
- **Disjoint `Rider` hash tags across parallel engine branches (`state/hash.rs`)**:
  merging parallel engine features (`SyntheticCondition` tag `96` and
  `Bestowed` / `MustAttackPlayerThisTurn` tags `101`/`102`) without collision
  requires reserving disjoint snapshot-hash tags explicitly in branch briefs.
- **Layer/resolution catches queued from card audits (`#84`, `#109`)**:
  `Amount::EventLastToughness` in `resolve/mod.rs:803-813` only read
  `Rider::EventDeparture` (returning `0` on ETB triggers like `Angelic Chorus`),
  and `count_controlled` in `layers/counts.rs:8-33` only rebound
  `context.source = obj.id` for `Filter::AttachedToSource`, missing
  `Filter::SharesCreatureTypeWith(Filter::This)` (`Coat of Arms`, `Alpha Status`).

## 2026-11-20 — P5 Granted Triggers, P10/P11/P12, Card Lints & Wave 5 Scriptgen (Gemini Swarm)

- **Always gate card batches with `cargo test -p baylee-cards --lib`**:
  `xtask validate` does not execute `baylee-cards` library lint tests
  (`every_equip_ability_is_sorcery_speed_untapped_and_targets_your_own`,
  custom-counter & self-return ceiling tests, etc.). Running
  `cargo test -p baylee-cards --lib` caught `Nether Traitor` dies-line matching
  (`"put into your graveyard"` pre-M10 wording in `lines.rs`), Fifth Dawn
  non-Equip `: Attach` wording, and pool ceiling bumps before pushing; keep
  `baylee-cards --lib` in every batch gate.
- **Wave 2 resolution/layer fixes & Wave 5 reader unlocks (`b98b93212`, `d3945a51e`)**:
  resolved multi-target `ExileLinked`/`Blink`, isolated `TapTarget` from
  `second_targets` (`TapTargetSlot`/`UntapTargetSlot`), added live/LKI
  `Amount::EventLastToughness` fallback, rebound `context.source` inside
  `count_controlled` for `SharesCreatureTypeWith(&Filter::This)`, generalized
  `LastCounterRemoved { kind, by }` + SBA counter-annihilation journalling,
  updated `Modifier` census (`209 = 57 locking + 152 rules-only`), preserved
  trailing Oracle text in `triggers.rs::prose_you_may` (`Riptide Crab`), switched
  blocked-attacker triggers to `Filter::BlockingReference`, and added
  `"ChooseOne"` to `OFFERS_A_CHOICE`, bringing `transcode-report` to
  `16,171 / 34,482` (`46%`) scripts and `733 / 864` (`0` collisions) tokens.

## 2026-11-20 — Wave 3 Alternate Casting, Token Ledger Fixes & Wave 6/6b Scriptgen (Gemini Swarm)

- **`tokenledger` round-trip traps (`PHYREXIAN_MITE_...` & `WOLVES_OF_THE_HUNT_...`)**:
  `rustfmt` wraps multi-element `TokenDef::abilities` slices across lines with
  trailing commas (`,]` / `,)` / `,}`), and wraps very long `pub static <NAME>:`
  declarations onto a second line (`TokenDef = TokenDef {`). Both broke
  subsequent `xtask codegen` runs with false collision or orphan errors until
  `tokenledger::same_definition` stripped pre-delimiter commas outside string
  literals and `tokenledger::parse` joined 2-line wrapped `pub static` headers.
- **`Effect::MayDo` vs `Effect::MayDoFor` on optional spell copies (`Chain of Acid` / `Chain of Smog`)**:
  optional `CopySpellAbility` whose `Controller$` is not `PlayerRel::You`
  must emit `Effect::MayDoFor { player: <controller>, ... }` rather than
  `Effect::MayDo` (which prompts only the spell's controller).
- **Wave 3 Alternate Casting & Wave 6/6b Codegen Reach (`c43425dfb`, `30b8130d9`)**:
  landed Creature `Suspend` Haste (`Rider::SuspendHaste`), `Blitz`, `Dash`,
  `Miracle`, `Spectacle`, `Surge`, and `Prowl` (`VIEW_VERSION = 97`,
  `PROTOCOL_VERSION = 53`), blessed `baylee-seat` Reap/Dance precon goldens,
  and raised `transcode-report` to **`17,047 / 34,482` (`49%`)** scripts and
  **`747 / 864` (`0` collisions)** tokens while clearing `44` pool stubs
  (`1,078 -> 1,034` stubs remaining).

## 2026-11-20 — Engine Wave 3 (Eminence/Goad/RepeatEach/PeekAndReveal) & Codegen Wave 7 (`d7a8edc35`)

- **Command-Zone/Eminence, Goad, Combat Attack Keywords & Narrator Sync (`027bf3beb`)**:
  landed `TriggerZone::{Command, BattlefieldOrCommand}`, `ZoneRef::BattlefieldOrCommand`,
  `ActivationZone::BattlefieldOrCommand`, `Condition::{ControlYourCommander, SourceInZone}`,
  `Effect::{Goad, GoadAll}`, `Modifier::Goaded`, `KeywordSet::{BATTLE_CRY, DETHRONE, MELEE, MENTOR, TRAINING}`,
  and `Amount::OpponentsYouAttackedThisCombat` (`Modifier` census updated to `210 = 57 + 153`),
  alongside extending `baylee-seat/src/narrator/words.rs::KEYWORDS` (`53 -> 58`) so
  `every_keyword_a_card_prints_has_a_name` stays closed across upcoming batches.
- **Chosen-Color Protection, Re-Entrant `RepeatEach`, `ChooseCard`, `PeekAndReveal`, `Reveal` (`e1950952a`)**:
  added `Filter::ChosenColor`, `Effect::GrantProtectionFromChosenColorUntilEot`,
  re-entrant `Effect::RepeatEach` (`RepeatFrame`), `Effect::ChooseCard`, `Effect::PeekAndReveal`,
  and `Effect::{RevealFromHand, RevealTop}` across engine, AI, train, seat, and client.
- **Codegen Wave 7 (`8eb2473a9`, `38acd5fb0`, `d7a8edc35`) & Pass E0c (`40f4d7a02`, `0eedca2f1`)**:
  lowered `Prepare` + single-hop `CopyFaceFrom:`, extended `etbCounter`, non-source/implicit
  `Animate`, `Amass`, `AlterAttribute` (`Prepared`/`Saddled`), `BecomeMonarch`, Wave 6b
  alt-cost conditions, zoneless self-cast `SpellCast`, `UnlessPayer$ Player`, and
  `Mill`/`Sacrifice`/`ChangeZone`/`DigUntil`/`GainControl` sweeps; fixed Populate
  `Filter::IsToken` (`effects.rs:3653`), `Prepare` back-face `generated_tokens::` import
  (`stubgen/render.rs:196`), and `xtask` optional-clause face-cost checks; and landed 32
  newly readable Wave 6/6b pool stubs (`Spoils of Evil` kept as stub pending
  `ZoneSel::GraveyardOf(PlayerRel::Chosen)` fix in `mana.rs`), plus **Pass E1 (`608bc2bfe`,
  `55f0da5eb`)** adding **+319** pre-`zen` generated cards (`12,652` finished / `13,654`
  pool cards; `Smokebraider` precon golden blessed in `a9bbf86ea`) and **Wave 7c (`4b645d21b`)**
  raising `transcode-report` to **`17,515 / 34,482` (`50%`)** scripts and
  **`750 / 864` (`0` collisions)** tokens (`+2` tokens, `22` additional stubs immediately readable).

## 2026-11-20 — Engine Wave 4 (`@engine-costs`), Codegen Wave 8a/8b/8c (`17,780`), & Passes E1c–E2 (`13,405` Playable Cards)

- **Impulsive Draw (`MayPlay` `CR 609.4`), `Bargain`, `Emerge`, & `Prototype` (`41688c134`, `PASS` `#247`)**:
  landed `PlayWindow::{WhileExiled, WhileSourceOnBattlefield}`, `ExileMana::{Exact, AnyColor, AnyType}`,
  `ExilePermission`, `Effect::{ExileTopWithPermission, ExileWithPermission, GrantLinkedExilePermission}`,
  `FaceDef::bargain` (`Rider::Bargained` hash tag `105`, `Condition::Bargained`),
  `Emerge::{creature, from}` (`CastModeKind::Emerge`, `WizardStage::EmergeSacrifice` w/ distinct fodder isolation),
  `Prototype::new` (`Condition::Prototyped`, copy/clone inheritance), `O(1)`-stack `WizardStep` loop,
  and all-seat/locale support (`VIEW_VERSION = 98`, `PROTOCOL_VERSION = 54`).
- **Codegen Wave 8a/8b/8c (`a70080544`, `f4707ec88`, `223e4b4d7`, `72929dc2d`, `PASS` `#244/#250/#256/#259`)**:
  lowered Wave 3 Combat Keywords (`Battle cry`, `Dethrone`, `Melee`, `Mentor`, `Training`) across `constants.rs` and
  `tokengen.rs`, Command-Zone/Eminence statics/activations/triggers (`TriggerZone`/`ZoneRef`/`ActivationZone::{Command, BattlefieldOrCommand}`,
  `Condition::{ControlYourCommander, SourceInZone}`), `Modifier::Goaded`, `Effect::{Goad, GoadAll}`,
  resolution `ChooseColor`/`ProtectionAll`, `Effect::RepeatEach`, `Effect::ChooseCard`, `Effect::{PeekAndReveal, RevealTop, RevealFromHand}`,
  `LibraryPosition$ 0` (`Find::TOP_OF_LIBRARY`), `Moved` replacements (`ChooseShape`, `SacrificeOthers`, `TappedUnlessCondition`),
  and aligned `blocks_and_conditions.rs:1494` (`CantBlock | ValidCard$ Creature.YouCtrl`) with `Amount::Difference`.
  Combined `transcode-report`: **`17,780 / 34,482` (`51.6%`)** scripts and **`752 / 864` (`0` collisions)** tokens,
  clearing `RepeatEach`, `ChooseCard`, `PeekAndReveal`, `Reveal`, `Goad`, and `ChooseColor` non-`Animate` from `--stubs` Top 15.
- **Pass E1c (`d217b8c39`, `PASS` `#241`) & Pass E2 (`691630d82`, `cbdb61794`, `7f18684b9`, `39ba036e7`, `PASS` `#254/#261`)**:
  completed `16` Wave-7 pool stubs (holding back `Cruel Sadist` / `Bident of Thassa` / `Bow of Nylea` / `Worst Fears`)
  and landed **+1,000** generated cards across `zen`–`m15` + DFC back faces (`13,405` playable = `11,015` `Implemented` + `2,390` `Generated`,
  `263` `Partial`, `986` stubs across `14,654` conform pool cards), blessing `baylee-seat` Reap the Tides goldens (`5_060` reference ceiling).

## 2026-11-22 — Paper admission and promotion in Passes E13–E16

- Check paper availability by Oracle ID across printings. The release set in
  the ledger determines the card's path, and the reference printing can be a
  separate set. Tsagan, Raider Warlord has a paper printing in Mystery Booster
  Commander Edition, and the Through the Omenpaths ledger rows can have paper
  printings in Marvel Super Heroes. An `A-*` name filter alone missed nine
  digital-only cards in this batch. The Scryfall printing feed verified paper
  availability for all 2,755 remaining additions.
- The pool holds 24,562 definitions, including 11,034 Implemented,
  12,456 Generated, 263 Partial and 809 stubs. The new paper entries add
  Everquill Phoenix as Implemented, 2,753 Generated cards and one stub,
  Thief of Existence. The retained
  pool gains 96 Generated cards and one Implemented promotion.
- Check the activated costs of tokens against their paper printing. A tapped
  Feather from Everquill Phoenix can still be sacrificed for one mana to
  return a Phoenix from its controller's graveyard tapped. The card test
  taps the Feather with Relic Barrier before activating it.
- All 100 new Unfinity exclusions match ledger rows absent from the pool.
  Saw in Half remains outside this batch and has sanctioned paper reprints.
  Scope decisions and the ledger's first-print location answer different
  questions.
- Inspect what the existing test actually plays when generation promotes a
  stub. Invasion of Ikoria had a passing color-indicator test on a manually
  transformed battle. That fixture never cast the front face or searched either
  zone, so it could not catch the forced private library search and shuffle.
  Play the cast with a nonzero X, both search choices, and the real defeat
  trigger before accepting its coverage.
- Harvest commits `c4104302a`, `17aa17deb`, `02a11b77e` and `d3263eee5`
  lacked the author and pending-review trailers.
  A pool admission audit and sample rules review do not attest to a
  sentence-by-sentence review of the full generated population.

## 2026-11-22 — Rules and reader review of Waves 11–14 and 18–26

- Check when a player makes a choice. Restricted modal triggers reserve their
  mode when they go on the stack. A damage-prevention rider can create a
  replacement-order decision for the affected player. The resolving engine
  must preserve that decision.
- Model the searcher, the owner of each zone, and the decision to search each
  zone separately. Extract and Life's Finale search an opponent's library.
  Verdant Crescendo searches both zones and shuffles once. Kaho's cast ability
  requires the exact cards exiled by that incarnation.
- Use printed wording to distinguish the second main phase from every
  postcombat main phase, a single player's graveyard from the combined
  graveyards, and a strict mana-value threshold from an inclusive one.
- Exercise costs through the legal-action offer and the actual payment.
  Hinata counts distinct targets across selected modes. A variable mana
  payment can open a mana-ability window, and a failed payment skips the
  dependent instructions. Behold may require a card or offer a mana surcharge.
- Hash the frozen characteristics used by sacrifice payoffs after a card
  leaves play. Record simultaneous excess damage once per recipient while
  retaining the ordinary damage events for each source.

## 2026-11-23 — Simultaneous tap/untap sweeps

- Read `UntapAll` plus its remembered complementary `TapAll` and technical
  cleanup as one `Effect::ToggleTapAll`, not as two sequential effects. The
  resolver captures every match and its old tapped state once, so a newly
  untapped permanent is not tapped again. Breaking Wave is Implemented and its
  card test exercises both players' creatures, a noncreature and the optional
  flash route.
- Set tapped fixtures after walking past the opponent's untap step. Otherwise
  the fixture measures ordinary untapping instead of the spell under test.
  Fresh worktrees also need the local Scryfall cache for `complete-stub`,
  `codegen --tables` and `validate`; the cache is not regenerated by codegen.


## 2026-11-24 — A targeted permanent as the damage source

- “That creature deals damage … to its controller” needs the targeted
  creature as the damage source, not the spell carrying the effect. Resolve it
  through the same live-creature path as a fight, read its current controller,
  and keep the amount as `Amount::TargetPower`; this preserves lifelink and
  other source characteristics. Backlash's card test checks the tap, the life
  loss and the noncombat damage event's source.
- In scriptgen, claim `Defined$` only after the `DamageSource$ Targeted` or
  `ParentTarget` shape and its power SVar have matched. Keep the existing
  targeted-self damage forms separate from `TargetedController` and
  `ParentTargetController`, so broadening the reader cannot retarget older
  cards.


## 2026-11-24 — Targeted battlefield pile destruction

- For direct battlefield `TwoPiles`, distinguish the two roles: the resolving
  spell's controller separates the targeted player's matching permanents, and
  the targeted player chooses the pile to destroy. The reader composes the
  existing `SeparateIntoTwoPiles` and `RepeatEachObject` effects; no new pending
  or protocol type is needed, so every seat and the client already answer both
  questions.
- `TargetSpec::EventObject` is singular even while `SubjectContext::found`
  holds a whole pile. A chosen-pile `Destroy` therefore needs a per-object loop.
  Do or Die's card test chooses a two-creature pile and checks both deaths, a
  real regeneration shield, the unchosen creature and the caster's own creature.
- A pure player target is answered through `Pending::ChoosePlayer` and
  `PlayerAction::ChoosePlayer`, not `ChooseTargets` with an empty object list.

## 2026-11-24 — Any-player life payments for captured discards

- Generalize the existing APNAP payment resumption to carry either mana or a
  fixed life amount. Skip players who cannot pay the life, stop after the
  first payer, and resolve the unpaid branch exactly once when nobody pays.
  The existing `YesNoPrompt::PayLife` already serves the client and every
  seat, so no new pending or protocol shape is needed.
- A condition on a remembered zone change can gate the payment question as
  well as the move. Keep that condition outside the any-player payment when
  lowering the chain; otherwise even a discarded noncreature would ask for
  life. Aether Rift's tests cover an unpaid return, APNAP order and the first
  payment, and the absence of a question for a noncreature.
- Forge's omitted `NumCards` on a one-card random discard still means one
  captured object. Preserve that default when deriving `CaptureScope`; the
  remembered condition can then become a single-object `ForEachRemembered`.

## 2026-11-24 — Chosen-color revealed-hand damage

- Read `ChooseColor` followed by a remembered public `RevealHand` and an
  immediate `DealDamage` as the existing color choice, hand reveal and
  `Amount::CountOf` over that same hand. No player acts between the reveal and
  the count, so the technical remembered-object cleanup needs no engine state,
  pending question or protocol shape; every seat and the client already answer
  the existing payment and color choices.
- `Filter::OfSourceChosenColor` counts each multicolored card once whenever it
  contains the chosen color. Darigaaz's tests cover a monocolored and a
  red-green card together, declining the mana payment, zero matching cards,
  and Darigaaz as the source of the noncombat damage event.

## 2026-11-24 — Void

- A `ChooseNumber` without `Max$` is a nonnegative choice bounded only by
  `u32::MAX` when a `Count$ChosenNumber` consumer binds it. Void's battlefield
  and hand filters share `Amount::ResolutionChosenNumber`, so one choice drives
  both mana-value comparisons.
- The existing `Pending::ChooseNumber` and `Pending::ChoosePlayer` questions
  need no protocol extension. Void's played test chooses one, checks artifacts,
  creatures and other mana values on both sides, then checks the nonland
  discards, retained land and reveal event for only the targeted player's hand.

## 2026-11-24 — Unpreventable kicked direct damage

- `NoPrevention$ True` forbids prevention only; do not add the separate
  no-redirection flag. The damage work must retain ordinary redirection and
  other replacement effects, and its test should prove both halves.
- Kicker's “instead” damage can use `Count$Kicked.0.3` with the kicked damage
  in a subability. Only when that subability exists may the reader discard the
  zero-damage main arm as a placeholder; the same zero arm without a
  subability remains unread and refused.

## 2026-11-25 — A source exchanging control with its target

- `ExchangeControl | Defined$ Self` plus one object target is a two-sided
  exchange, not a one-sided control gain. Resolve both battlefield subjects
  against the same pre-exchange board, leave their owners unchanged, and use
  the existing indefinite layer-2 control effects. Phyrexian Infiltrator's
  tests cover activation and payment, both controllers, persistence across a
  full turn, and an only target leaving the battlefield before resolution.

## 2026-11-25 — A same-name condition belongs to resolution

- Forge's `Count$Valid Permanent.sharesNameWith Targeted` includes the targeted
  permanent itself, so `GE2` means that another permanent shares its name. On
  Winnow this gates only the destruction during resolution; it must not narrow
  the nonland target requirement, and the following draw still happens when no
  twin exists. `Filter::SharesNameWithAnotherPermanent` excludes the object
  itself and nameless objects while accepting a twin of any type or controller.

## 2026-11-24 — Per-player chosen-color damage counts

- A scoped `RepeatEach` count can place `RememberedPlayerCtrl` between the
  object type and another qualifier. Strip that control qualifier without
  losing the surrounding filter separator, then let the ordinary filter
  reader handle the remaining conjunction. Searing Rays consequently uses
  the existing simultaneous `DealDamage` operation with a `Recipient` count.
- The engine and all choice consumers already support resolution-time color
  choices and per-player damage counts. The card tests exercise different
  counts for both players, a multicolored creature counted once, and a player
  with no matching creatures receiving zero damage.

## 2026-11-25 — Lands with non-mana activated abilities

- Read `Land.hasNonManaActivatedAbility` as a filter over the object's current
  abilities, not as a cached printed-card fact. Activated, conditional, modal,
  loyalty, unearth and encore abilities count when they are not mana abilities;
  granted abilities count too, while pure mana abilities and lost abilities do
  not. Reading `Object::abilities` keeps copies, active faces and CR 305.7 text
  loss aligned with the abilities the engine actually offers.
- A `doesn't untap` replacement reader needs `ValidStepTurnToController$ You`
  in addition to `ValidCard$` and `Layer$ CantHappen`. Its synthetic reader test
  must include that key or it refuses before reaching the new filter atom.

## 2026-11-25 — Conditional life with a persistent chosen-source shield

- A turn-long prevention shield with an immediate life-gain trigger is not a
  one-shot `gain_life` shield. Keep the shield after each damage event and test
  the trigger's `ReplacedSource$Valid` filter separately when damage would be
  dealt. Samite Ministration therefore prevents a newly white chosen source's
  damage without gaining life, while red or black damage also gains life.
- Claim the complete `ImmediateTrigger`, its damage-amount SVar and its
  condition before emitting the effect. The existing `ChooseDamageSource`
  protocol already covers resolution, so the reader and engine need no new
  client or seat question.

## 2026-11-24 — Countering a land-targeting spell or ability

- Read the stack item's current target incarnations, not only the permanent's
  present characteristics: `TargetsYouControl` checks every target instance,
  including secondary and additional targets, for a matching permanent under
  the responding player's control. Target legality on resolution therefore
  follows CR 608.2b and skips the whole effect list, including its card draw,
  when the target no longer matches.
- A counter rider that destroys an ability's source needs memory from the
  counter effect itself. `CounterTargetSpellOrAbility` now routes abilities
  through `counter_ability`, and `DestroyCounteredAbilitySource` acts only on
  that recorded source if it remains on the battlefield; spells, uncounterable
  abilities and sources that already left do not qualify.

## 2026-11-27 — Wave 19 integration, prelude re-exports, and `check_text`

- Any new DSL enum or helper type emitted directly by `xtask codegen` (such as
  `MoveCounterSource`, `MoveCounterDest`, `MoveCounterCount`, `MiracleGrant`,
  and `ZonePlay*`) must be re-exported from both `baylee-cards-dsl` root
  **and** `baylee_cards_dsl::build::prelude`, because generated card modules
  only `use baylee_cards_dsl::prelude::*;`.
- When adding new DSL permission or combat-tax variants that stand in for
  printed "you may" or "you control" clauses (e.g.
  `GrantRememberedExilePermission`, `CantAttackUnlessYouTap`,
  `CantBlockUnlessYouTap`, `CantAttackUnlessYouReturn`), update
  `xtask/src/check_text/mod.rs` (`OFFERS_A_CHOICE` / `filters_you`) alongside
  the DSL/codegen changes so `xtask validate` recognizes them.
- Running `baylee-tools hooks require-card-tests` non-interactively over SSH
  requires closing/feeding stdin (`echo "{}" | ...`) because the hook reads
  stdin to EOF.
- `Modifier::CantAttackUnlessYouTap` needs cross-creature constraint exposure
  in `Pending::ChooseAttackers` before the house AI can safely declare attacks
  alongside the last untapped creature (*Hollow Warrior* held back until then).

