//! Engine rule tests for Wave 28 mechanics:
//! - `Amount::TreasureManaSpent` (`CR 107.4h` / `CR 608.2h`, cast vs activation isolation)
//! - `Effect::RollDiceEx` (`DiceRollMode::{Sum, Highest, Difference}`, `CR 706.2`, `CR 706.6`,
//!   `LastDiceEvenCount`, `LastDiceOddCount`, `LastDiceMaxFaceCount`, `LastDiceDistinctCount`)
//! - `EnterModifier::WithDiceRollCounters` (`X = 0` vs `X > 0` + `RollAdditionalDieIgnoreLowest`)
//! - `Trigger::{DiceRolledOnce, DieRolledInRange, DieRolledHighestNatural}`
//! - `Modifier::{MustBeBlockedByAtLeastIfAble, CantAttackUnlessCoAttackers,
//!   CantBlockUnlessCoBlockers, CantAttackUnlessGreaterPowerAttacks,
//!   CantBlockUnlessGreaterPowerBlocks}` (`CR 508.1b`, `CR 508.1d`, `CR 509.1b`, `CR 509.1c`).
#![allow(clippy::too_many_lines)]

use super::*;
use baylee_cards_dsl::{
    Amount, AmountCmp, Condition, CounterKind, DiceRollMode, EnterModifier, Filter, ManaColor,
    Modifier, PlayerRel, Trigger, activated, cost, mana_ability, static_ability, triggered,
};
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes;
use baylee_core::ids::Defender;

const TREASURE_ARTIFACT: u32 = 99_810;
const HOUSE_RIG: u32 = 99_811;
const DICE_EX_RIG: u32 = 99_812;
const BATCH_SUM_OBS: u32 = 99_813;
const BATCH_MAX_OBS: u32 = 99_814;
const SINGLE_DIE_OBS: u32 = 99_815;
const D6_SIX_OBS: u32 = 99_816;
const HIGHEST_NAT_OBS: u32 = 99_817;
const ADVANTAGE_PIXIE: u32 = 99_818;
const DICE_HYDRA: u32 = 99_819;
const GORM_ATTACKER: u32 = 99_820;
const PRIDE_ATTACKER: u32 = 99_821;
const VANILLA_BEAR_A: u32 = 99_822;
const VANILLA_BEAR_B: u32 = 99_823;
const PUMA_CREATURE: u32 = 99_824;
const WHITE_ALLY: u32 = 99_825;
const GREEN_ALLY: u32 = 99_826;
const FLUNKIES_REQ: u32 = 99_827;
const CO_BLOCKER_CREATURE: u32 = 99_828;
const OKK_CREATURE: u32 = 99_829;
const GIANT_5_5: u32 = 99_830;

fn counters(engine: &Bench, id: ObjectId, kind: CounterKind) -> u32 {
    u32::from(engine.state().object(id).unwrap().counters.get(kind))
}

fn treasure_card() -> &'static CardDef {
    static TREASURE_ABILITIES: &[AbilityDef] = &[mana_ability!(
        cost!(TapSelf, SacrificeSelf),
        &[Effect::mana(ManaColor::Colorless, 1)]
    )];
    card(
        TREASURE_ARTIFACT,
        FaceDef {
            subtypes: &[subtypes::artifact::TREASURE],
            ..face("Test Treasure", "{0}", TypeSet::ARTIFACT)
        },
        KeywordSet::EMPTY,
        TREASURE_ABILITIES,
    )
}

#[test]
fn treasure_mana_spent_isolates_permanent_cast_from_later_ability_activations() {
    static HOUSE_ABILITIES: &[AbilityDef] = &[
        triggered!(
            Trigger::ETB,
            &[Effect::IfCondition {
                condition: Condition::TreasureManaWasSpent,
                then: &[Effect::GainLife {
                    amount: Amount::TreasureManaSpent,
                }],
                otherwise: &[],
            }],
        ),
        activated!(
            cost!("{1}"),
            &[Effect::GainLife {
                amount: Amount::Plus {
                    base: &Amount::TreasureManaSpent,
                    offset: 10,
                },
            }],
        ),
    ];

    let house = card(
        HOUSE_RIG,
        face("House Probe", "{2}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        HOUSE_ABILITIES,
    );

    let mut engine = bench(
        810,
        vec![treasure_card(), house],
        [
            Seat::with(&[
                TREASURE_ARTIFACT,
                TREASURE_ARTIFACT,
                TREASURE_ARTIFACT,
                forest(),
            ])
            .holding(&[HOUSE_RIG]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let start_life = life(&engine, me());

    // Tap & sacrifice two Treasures to float {C}{C}, then cast House Probe ({2}).
    let treasures = objects(&engine, ZoneLocation::Battlefield, TREASURE_ARTIFACT);
    assert_eq!(treasures.len(), 3);
    activate(&mut engine, me(), treasures[0], 0);
    activate(&mut engine, me(), treasures[1], 0);
    let spell_id = the(&engine, ZoneLocation::Hand(me()), HOUSE_RIG);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell_id })
        .unwrap();
    settle(&mut engine, me());

    // ETB trigger reads the 2 Treasure mana spent to cast House Probe.
    assert_eq!(life(&engine, me()) - start_life, 2);

    // Now tap the Forest ({G}) and activate House Probe's `{1}` ability WITHOUT Treasures:
    // it MUST read 0 Treasure mana spent on this activation (+10 offset = +10), NOT 2!
    let forest_id = the(&engine, ZoneLocation::Battlefield, forest());
    engine
        .apply(
            me(),
            PlayerAction::ActivateManaAbility { source: forest_id },
        )
        .unwrap();
    let house_bf = the(&engine, ZoneLocation::Battlefield, HOUSE_RIG);
    activate(&mut engine, me(), house_bf, 1);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()) - start_life, 12);

    // Finally sacrifice the 3rd Treasure to pay `{1}` on the same ability: reads 1 (+10 = +11).
    activate(&mut engine, me(), treasures[2], 0);
    activate(&mut engine, me(), house_bf, 1);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()) - start_life, 23);
}

#[test]
fn roll_dice_ex_modes_stats_modifiers_and_batch_vs_per_die_triggers() {
    static RIG_ABILITIES: &[AbilityDef] = &[
        // 0: Roll 4d6 (Sum) and record EvenCount, OddCount, DistinctCount, MaxFaceCount as counters.
        free(
            &[
                Effect::RollDiceEx {
                    count: Amount::Fixed(4),
                    sides: 6,
                    add_modifier: Amount::Fixed(0),
                    sub_modifier: Amount::Fixed(0),
                    mode: DiceRollMode::Sum,
                },
                Effect::AddCounter {
                    kind: CounterKind::Charge,
                    amount: Amount::LastDiceEvenCount,
                },
                Effect::AddCounter {
                    kind: CounterKind::Time,
                    amount: Amount::LastDiceOddCount,
                },
                Effect::AddCounter {
                    kind: CounterKind::Loyalty,
                    amount: Amount::LastDiceDistinctCount,
                },
                Effect::AddCounter {
                    kind: CounterKind::Lore,
                    amount: Amount::LastDiceMaxFaceCount,
                },
            ],
            None,
        ),
        // 1: Roll 2d20 Highest ("ignore lower roll"): CR 706.6 emits only 1 DiceRolled!
        free(
            &[Effect::RollDiceEx {
                count: Amount::Fixed(2),
                sides: 20,
                add_modifier: Amount::Fixed(0),
                sub_modifier: Amount::Fixed(0),
                mode: DiceRollMode::Highest,
            }],
            None,
        ),
        // 2: Roll 1d6 - 50 (clamped at 0): LastDieRoll == 0 triggers IfCondition(EQ 0).
        free(
            &[
                Effect::RollDiceEx {
                    count: Amount::Fixed(1),
                    sides: 6,
                    add_modifier: Amount::Fixed(0),
                    sub_modifier: Amount::Fixed(50),
                    mode: DiceRollMode::Sum,
                },
                Effect::IfCondition {
                    condition: Condition::AmountCompare {
                        left: &Amount::LastDieRoll,
                        op: AmountCmp::Equal,
                        right: &Amount::Fixed(0),
                    },
                    then: &[Effect::GainLife {
                        amount: Amount::Fixed(77),
                    }],
                    otherwise: &[],
                },
            ],
            None,
        ),
    ];

    static SUM_OBS: &[AbilityDef] = &[triggered!(
        Trigger::DiceRolledOnce {
            who: PlayerRel::You,
            capture_max: false,
        },
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::EventAmount,
        }],
    )];
    static MAX_OBS: &[AbilityDef] = &[triggered!(
        Trigger::DiceRolledOnce {
            who: PlayerRel::You,
            capture_max: true,
        },
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::EventAmount,
        }],
    )];
    static DIE_OBS: &[AbilityDef] = &[triggered!(
        Trigger::DieRolled {
            who: PlayerRel::You,
            min_result: None,
        },
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
    )];
    static D6_SIX: &[AbilityDef] = &[triggered!(
        Trigger::DieRolledInRange {
            who: PlayerRel::You,
            min: 6,
            max: 6,
            sides: Some(6),
            natural_only: true,
        },
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
    )];
    static HIGH_NAT: &[AbilityDef] = &[triggered!(
        Trigger::DieRolledHighestNatural {
            who: PlayerRel::You,
        },
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
    )];

    let mut engine = bench(
        42,
        vec![
            card(
                DICE_EX_RIG,
                face("Dice Ex Rig", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                RIG_ABILITIES,
            ),
            card(
                BATCH_SUM_OBS,
                creature_face("Batch Sum Watcher", "{0}", 1, 1),
                KeywordSet::EMPTY,
                SUM_OBS,
            ),
            card(
                BATCH_MAX_OBS,
                creature_face("Batch Max Watcher", "{0}", 1, 1),
                KeywordSet::EMPTY,
                MAX_OBS,
            ),
            card(
                SINGLE_DIE_OBS,
                creature_face("Single Die Watcher", "{0}", 1, 1),
                KeywordSet::EMPTY,
                DIE_OBS,
            ),
            card(
                D6_SIX_OBS,
                creature_face("Six on d6 Watcher", "{0}", 1, 1),
                KeywordSet::EMPTY,
                D6_SIX,
            ),
            card(
                HIGHEST_NAT_OBS,
                creature_face("Natural Max Watcher", "{0}", 1, 1),
                KeywordSet::EMPTY,
                HIGH_NAT,
            ),
        ],
        [
            Seat::with(&[
                DICE_EX_RIG,
                BATCH_SUM_OBS,
                BATCH_MAX_OBS,
                SINGLE_DIE_OBS,
                D6_SIX_OBS,
                HIGHEST_NAT_OBS,
            ]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let rig = the(&engine, ZoneLocation::Battlefield, DICE_EX_RIG);
    let sum_obs = the(&engine, ZoneLocation::Battlefield, BATCH_SUM_OBS);
    let max_obs = the(&engine, ZoneLocation::Battlefield, BATCH_MAX_OBS);
    let die_obs = the(&engine, ZoneLocation::Battlefield, SINGLE_DIE_OBS);
    let d6_obs = the(&engine, ZoneLocation::Battlefield, D6_SIX_OBS);
    let nat_obs = the(&engine, ZoneLocation::Battlefield, HIGHEST_NAT_OBS);

    // 1) Activate 4d6 Sum:
    activate(&mut engine, me(), rig, 0);
    settle(&mut engine, me());

    let rolls_4d6: Vec<u32> = engine
        .journal()
        .entries()
        .iter()
        .filter_map(|e| match e.event {
            crate::event::GameEvent::DiceRolled {
                sides: 6, result, ..
            } => Some(result),
            _ => None,
        })
        .collect();
    assert_eq!(rolls_4d6.len(), 4);
    assert_eq!(
        triggered(&engine, sum_obs),
        1,
        "DiceRolledOnce fires once for 4d6"
    );
    assert_eq!(
        triggered(&engine, max_obs),
        1,
        "DiceRolledOnce(max) fires once for 4d6"
    );
    assert_eq!(
        triggered(&engine, die_obs),
        4,
        "DieRolled fires 4 times for 4d6"
    );

    let expected_sum: u32 = rolls_4d6.iter().sum();
    let expected_max: u32 = rolls_4d6.iter().copied().max().unwrap();
    let expected_even = u32::try_from(rolls_4d6.iter().filter(|&&r| r % 2 == 0).count()).unwrap();
    let expected_odd = u32::try_from(rolls_4d6.iter().filter(|&&r| r % 2 == 1).count()).unwrap();
    let mut uniq = rolls_4d6.clone();
    uniq.sort_unstable();
    uniq.dedup();
    let expected_distinct = u32::try_from(uniq.len()).unwrap();
    let expected_sixes = u32::try_from(rolls_4d6.iter().filter(|&&r| r == 6).count()).unwrap();

    assert_eq!(counters(&engine, sum_obs, CounterKind::P1P1), expected_sum);
    assert_eq!(counters(&engine, max_obs, CounterKind::P1P1), expected_max);
    assert_eq!(counters(&engine, rig, CounterKind::Charge), expected_even);
    assert_eq!(counters(&engine, rig, CounterKind::Time), expected_odd);
    assert_eq!(
        counters(&engine, rig, CounterKind::Loyalty),
        expected_distinct
    );
    assert_eq!(counters(&engine, rig, CounterKind::Lore), expected_sixes);
    assert_eq!(counters(&engine, d6_obs, CounterKind::P1P1), expected_sixes);
    assert_eq!(
        counters(&engine, nat_obs, CounterKind::P1P1),
        expected_sixes
    );

    // 2) Activate 2d20 Highest: CR 706.6 ignores the lower roll -> exactly 1 d20 DiceRolled event!
    activate(&mut engine, me(), rig, 1);
    settle(&mut engine, me());
    let rolls_d20: Vec<u32> = engine
        .journal()
        .entries()
        .iter()
        .filter_map(|e| match e.event {
            crate::event::GameEvent::DiceRolled {
                sides: 20, result, ..
            } => Some(result),
            _ => None,
        })
        .collect();
    assert_eq!(rolls_d20.len(), 1, "CR 706.6: lower d20 roll is ignored");
    // d6_obs only watches 6-sided dice, so its count never changes on d20 rolls!
    assert_eq!(counters(&engine, d6_obs, CounterKind::P1P1), expected_sixes);

    // 3) Activate 1d6 - 50: clamped to 0, granting +77 life!
    let before_clamp = life(&engine, me());
    activate(&mut engine, me(), rig, 2);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()) - before_clamp, 77);
}

#[test]
fn with_dice_roll_counters_skips_rolls_when_x_is_zero_and_rolls_with_advantage_when_positive() {
    static PIXIE_ADV: &[AbilityDef] = &[static_ability!(
        Filter::This,
        Modifier::RollAdditionalDieIgnoreLowest
    )];
    static ONCE_WATCH: &[AbilityDef] = &[triggered!(
        Trigger::DiceRolledOnce {
            who: PlayerRel::You,
            capture_max: false,
        },
        &[Effect::GainLife {
            amount: Amount::EventAmount,
        }],
    )];

    let hydra_face = FaceDef {
        enter_modifiers: &[EnterModifier::WithDiceRollCounters {
            kind: CounterKind::P1P1,
            count: Amount::X,
            sides: 6,
        }],
        ..creature_face("Dice Hydra", "{X}", 0, 0)
    };

    let mut engine = bench(
        77,
        vec![
            card(DICE_HYDRA, hydra_face, KeywordSet::EMPTY, &[]),
            card(
                ADVANTAGE_PIXIE,
                creature_face("Pixie", "{0}", 1, 1),
                KeywordSet::EMPTY,
                PIXIE_ADV,
            ),
            card(
                BATCH_SUM_OBS,
                face("Roll Watcher", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                ONCE_WATCH,
            ),
        ],
        [
            Seat::with(&[ADVANTAGE_PIXIE, BATCH_SUM_OBS, forest(), forest()])
                .holding(&[DICE_HYDRA, DICE_HYDRA]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let watcher = the(&engine, ZoneLocation::Battlefield, BATCH_SUM_OBS);

    // Cast first Hydra with X = 0: zero dice rolled, zero triggers, dies as 0/0.
    let hydras = objects(&engine, ZoneLocation::Hand(me()), DICE_HYDRA);
    engine
        .apply(me(), PlayerAction::CastSpell { card: hydras[0] })
        .unwrap();
    engine.apply(me(), PlayerAction::ChooseNumber(0)).unwrap();
    settle(&mut engine, me());
    assert_eq!(triggered(&engine, watcher), 0, "X=0 must roll zero dice");
    assert!(objects(&engine, ZoneLocation::Battlefield, DICE_HYDRA).is_empty());

    // Float {G}{G} and cast second Hydra with X = 2 alongside Pixie (rolls 3d6, keeps 2):
    float_all(&mut engine, me());
    let start_life = life(&engine, me());
    engine
        .apply(me(), PlayerAction::CastSpell { card: hydras[1] })
        .unwrap();
    engine.apply(me(), PlayerAction::ChooseNumber(2)).unwrap();
    settle(&mut engine, me());

    assert_eq!(triggered(&engine, watcher), 1);
    let hydra_bf = the(&engine, ZoneLocation::Battlefield, DICE_HYDRA);
    let kept: Vec<u32> = engine
        .journal()
        .entries()
        .iter()
        .filter_map(|e| match e.event {
            crate::event::GameEvent::DiceRolled { result, .. } => Some(result),
            _ => None,
        })
        .collect();
    assert_eq!(
        kept.len(),
        2,
        "3d6 with ignore-lowest emits 2 kept DiceRolled events"
    );
    let total: u32 = kept.iter().sum();
    assert_eq!(counters(&engine, hydra_bf, CounterKind::P1P1), total);
    assert_eq!(
        life(&engine, me()) - start_life,
        i32::try_from(total).unwrap()
    );
}

#[test]
fn must_be_blocked_by_at_least_if_able_and_exact_one_blocker_obey_cr_509_1c() {
    static GORM_RULES: &[AbilityDef] = &[static_ability!(
        Filter::This,
        Modifier::MustBeBlockedByAtLeastIfAble(2)
    )];
    static PRIDE_RULES: &[AbilityDef] = &[
        static_ability!(Filter::This, Modifier::MustBeBlockedByAtLeastIfAble(1)),
        static_ability!(Filter::This, Modifier::MaxBlockers(1)),
    ];

    let cards = || {
        vec![
            card(
                GORM_ATTACKER,
                creature_face("Two-Block Taunter", "{0}", 2, 7),
                KeywordSet::HASTE,
                GORM_RULES,
            ),
            card(
                PRIDE_ATTACKER,
                creature_face("Exact-One Stalker", "{0}", 3, 3),
                KeywordSet::HASTE,
                PRIDE_RULES,
            ),
            card(
                VANILLA_BEAR_A,
                creature_face("Bear A", "{0}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                VANILLA_BEAR_B,
                creature_face("Bear B", "{0}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
        ]
    };

    // Case A: Gorm attacks into 2 ready blockers -> 0 or 1 blocker is illegal, 2 is legal!
    let mut engine = bench(
        501,
        cards(),
        [
            Seat::with(&[GORM_ATTACKER]),
            Seat::with(&[VANILLA_BEAR_A, VANILLA_BEAR_B]),
        ],
    );
    let gorm = the(&engine, ZoneLocation::Battlefield, GORM_ATTACKER);
    let b1 = the(&engine, ZoneLocation::Battlefield, VANILLA_BEAR_A);
    let b2 = the(&engine, ZoneLocation::Battlefield, VANILLA_BEAR_B);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(gorm, Defender::Player(them()))],
            },
        )
        .unwrap();
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        engine
            .apply(them(), PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err()
    );
    assert!(
        engine
            .apply(
                them(),
                PlayerAction::DeclareBlockers {
                    blockers: vec![(b1, gorm)],
                },
            )
            .is_err()
    );
    engine
        .apply(
            them(),
            PlayerAction::DeclareBlockers {
                blockers: vec![(b1, gorm), (b2, gorm)],
            },
        )
        .expect("blocking Gorm with 2 creatures obeys CR 509.1c");

    // Case B: Gorm attacks into ONLY 1 ready blocker -> >=2 requirement is unsatisfiable, so 0 blockers is legal!
    let mut engine2 = bench(
        502,
        cards(),
        [Seat::with(&[GORM_ATTACKER]), Seat::with(&[VANILLA_BEAR_A])],
    );
    let gorm2 = the(&engine2, ZoneLocation::Battlefield, GORM_ATTACKER);
    walk_until(&mut engine2, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine2
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(gorm2, Defender::Player(them()))],
            },
        )
        .unwrap();
    walk_until(&mut engine2, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine2
        .apply(them(), PlayerAction::DeclareBlockers { blockers: vec![] })
        .expect("0 blockers is legal when fewer than 2 creatures can block Gorm");

    // Case C: Exact-One Stalker (MustBeBlockedByAtLeastIfAble(1) + MaxBlockers(1)) into 2 blockers:
    // 0 blockers is illegal, 2 blockers is illegal, 1 blocker is legal!
    let mut engine3 = bench(
        503,
        cards(),
        [
            Seat::with(&[PRIDE_ATTACKER]),
            Seat::with(&[VANILLA_BEAR_A, VANILLA_BEAR_B]),
        ],
    );
    let pride = the(&engine3, ZoneLocation::Battlefield, PRIDE_ATTACKER);
    let pb1 = the(&engine3, ZoneLocation::Battlefield, VANILLA_BEAR_A);
    let pb2 = the(&engine3, ZoneLocation::Battlefield, VANILLA_BEAR_B);
    walk_until(&mut engine3, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine3
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(pride, Defender::Player(them()))],
            },
        )
        .unwrap();
    walk_until(&mut engine3, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        engine3
            .apply(them(), PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err()
    );
    assert!(
        engine3
            .apply(
                them(),
                PlayerAction::DeclareBlockers {
                    blockers: vec![(pb1, pride), (pb2, pride)],
                },
            )
            .is_err()
    );
    engine3
        .apply(
            them(),
            PlayerAction::DeclareBlockers {
                blockers: vec![(pb1, pride)],
            },
        )
        .expect("blocking Exact-One Stalker with exactly 1 creature succeeds");
}

#[test]
fn co_attacker_color_filter_required_flunkies_and_co_blocker_restrictions() {
    static BG_FILTER: Filter =
        Filter::HasColor(ColorSet::from_slice(&[Color::Black, Color::Green]));
    static PUMA_RULES: &[AbilityDef] = &[static_ability!(
        Filter::This,
        Modifier::CantAttackUnlessCoAttackers {
            min_others: 1,
            filter: &BG_FILTER,
        }
    )];
    static FLUNKIES_RULES: &[AbilityDef] = &[
        static_ability!(
            Filter::This,
            Modifier::CantAttackUnlessCoAttackers {
                min_others: 1,
                filter: &Filter::Any,
            }
        ),
        static_ability!(Filter::This, Modifier::AttacksEachCombat),
    ];
    static CO_BLOCK_RULES: &[AbilityDef] = &[static_ability!(
        Filter::This,
        Modifier::CantBlockUnlessCoBlockers {
            min_others: 1,
            filter: &Filter::Any,
        }
    )];

    let cards = || {
        vec![
            card(
                PUMA_CREATURE,
                creature_face("Green Puma", "{G}", 2, 1),
                KeywordSet::HASTE,
                PUMA_RULES,
            ),
            card(
                WHITE_ALLY,
                creature_face("White Ally", "{W}", 2, 2),
                KeywordSet::HASTE,
                &[],
            ),
            card(
                GREEN_ALLY,
                creature_face("Green Ally", "{G}", 2, 2),
                KeywordSet::HASTE,
                &[],
            ),
            card(
                FLUNKIES_REQ,
                creature_face("Forced Flunkies", "{0}", 3, 3),
                KeywordSet::HASTE,
                FLUNKIES_RULES,
            ),
            card(
                CO_BLOCKER_CREATURE,
                creature_face("Timid Blocker", "{0}", 2, 3),
                KeywordSet::EMPTY,
                CO_BLOCK_RULES,
            ),
        ]
    };

    // 1) Green Puma does NOT count itself, cannot attack with White Ally, CAN attack with Green Ally!
    let mut engine = bench(
        601,
        cards(),
        [
            Seat::with(&[PUMA_CREATURE, WHITE_ALLY, GREEN_ALLY]),
            Seat::default(),
        ],
    );
    let puma = the(&engine, ZoneLocation::Battlefield, PUMA_CREATURE);
    let white = the(&engine, ZoneLocation::Battlefield, WHITE_ALLY);
    let green = the(&engine, ZoneLocation::Battlefield, GREEN_ALLY);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    assert!(
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: vec![(puma, Defender::Player(them()))],
                },
            )
            .is_err()
    );
    assert!(
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: vec![
                        (puma, Defender::Player(them())),
                        (white, Defender::Player(them())),
                    ],
                },
            )
            .is_err()
    );
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (puma, Defender::Player(them())),
                    (green, Defender::Player(them())),
                ],
            },
        )
        .expect("Puma attacks alongside another green creature");

    // 2) Forced Flunkies alone on board: requirement cannot be obeyed, so empty attack is legal;
    //    Forced Flunkies with White Ally on board: empty attack is REJECTED because [flunkies, white] obeys!
    let mut solo_flunkies = bench(602, cards(), [Seat::with(&[FLUNKIES_REQ]), Seat::default()]);
    walk_until(&mut solo_flunkies, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    solo_flunkies
        .apply(me(), PlayerAction::DeclareAttackers { attackers: vec![] })
        .expect("alone required Flunkies cannot legally attack");

    let mut paired_flunkies = bench(
        603,
        cards(),
        [Seat::with(&[FLUNKIES_REQ, WHITE_ALLY]), Seat::default()],
    );
    let fl = the(&paired_flunkies, ZoneLocation::Battlefield, FLUNKIES_REQ);
    let wh = the(&paired_flunkies, ZoneLocation::Battlefield, WHITE_ALLY);
    walk_until(&mut paired_flunkies, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    assert!(
        paired_flunkies
            .apply(me(), PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err(),
        "must obey AttacksEachCombat when an untaxed co-attacker exists"
    );
    paired_flunkies
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (fl, Defender::Player(them())),
                    (wh, Defender::Player(them())),
                ],
            },
        )
        .expect("attacking with helper satisfies both restriction and requirement");

    // 3) Co-blocker restriction: blocking alone is pruned/rejected; blocking with a second creature succeeds!
    let mut blk_engine = bench(
        604,
        cards(),
        [
            Seat::with(&[WHITE_ALLY]),
            Seat::with(&[CO_BLOCKER_CREATURE, GREEN_ALLY]),
        ],
    );
    let att = the(&blk_engine, ZoneLocation::Battlefield, WHITE_ALLY);
    let cb = the(&blk_engine, ZoneLocation::Battlefield, CO_BLOCKER_CREATURE);
    let ga = the(&blk_engine, ZoneLocation::Battlefield, GREEN_ALLY);
    walk_until(&mut blk_engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    blk_engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(att, Defender::Player(them()))],
            },
        )
        .unwrap();
    walk_until(&mut blk_engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        blk_engine
            .apply(
                them(),
                PlayerAction::DeclareBlockers {
                    blockers: vec![(cb, att)],
                },
            )
            .is_err()
    );
    blk_engine
        .apply(
            them(),
            PlayerAction::DeclareBlockers {
                blockers: vec![(cb, att), (ga, att)],
            },
        )
        .expect("co-blocker blocks legally alongside another blocker");
}

#[test]
fn greater_power_attacker_and_blocker_restrictions_reject_equal_power_and_allow_strictly_greater() {
    static OKK_RULES: &[AbilityDef] = &[
        static_ability!(Filter::This, Modifier::CantAttackUnlessGreaterPowerAttacks),
        static_ability!(Filter::This, Modifier::CantBlockUnlessGreaterPowerBlocks),
    ];

    let cards = || {
        vec![
            card(
                OKK_CREATURE,
                creature_face("Okk Brute", "{0}", 4, 4),
                KeywordSet::HASTE,
                OKK_RULES,
            ),
            card(
                GIANT_5_5,
                creature_face("Hill Titan", "{0}", 5, 5),
                KeywordSet::HASTE,
                &[],
            ),
        ]
    };

    // Two 4/4 Okks cannot attack together (neither has power > 4); adding a 5/5 allows both!
    let mut engine = bench(
        701,
        cards(),
        [
            Seat::with(&[OKK_CREATURE, OKK_CREATURE, GIANT_5_5]),
            Seat::with(&[OKK_CREATURE, OKK_CREATURE, GIANT_5_5]),
        ],
    );
    let okks = objects(&engine, ZoneLocation::Battlefield, OKK_CREATURE);
    let my_okks: Vec<ObjectId> = okks
        .iter()
        .copied()
        .filter(|&id| engine.state().object(id).unwrap().controller == me())
        .collect();
    let their_okks: Vec<ObjectId> = okks
        .iter()
        .copied()
        .filter(|&id| engine.state().object(id).unwrap().controller == them())
        .collect();
    let giants = objects(&engine, ZoneLocation::Battlefield, GIANT_5_5);
    let my_giant = giants
        .iter()
        .copied()
        .find(|&id| engine.state().object(id).unwrap().controller == me())
        .unwrap();
    let their_giant = giants
        .iter()
        .copied()
        .find(|&id| engine.state().object(id).unwrap().controller == them())
        .unwrap();

    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    assert!(
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: vec![
                        (my_okks[0], Defender::Player(them())),
                        (my_okks[1], Defender::Player(them())),
                    ],
                },
            )
            .is_err(),
        "two 4/4 Okks cannot satisfy strictly greater power"
    );
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (my_okks[0], Defender::Player(them())),
                    (my_giant, Defender::Player(them())),
                ],
            },
        )
        .expect("4/4 Okk attacks legally alongside 5/5 Giant");

    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        engine
            .apply(
                them(),
                PlayerAction::DeclareBlockers {
                    blockers: vec![(their_okks[0], my_giant), (their_okks[1], my_giant)],
                },
            )
            .is_err(),
        "two 4/4 Okks cannot block together without a strictly larger blocker"
    );
    engine
        .apply(
            them(),
            PlayerAction::DeclareBlockers {
                blockers: vec![(their_okks[0], my_okks[0]), (their_giant, my_giant)],
            },
        )
        .expect("4/4 Okk blocks legally when 5/5 Giant also blocks");
}
