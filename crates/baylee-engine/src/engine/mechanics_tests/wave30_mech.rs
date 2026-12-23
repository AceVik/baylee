//! Wave 30 pure-paper engine rule tests:
//! - Murders at Karlov Manor Cases: `Rider::Solved`, `Effect::SolveSource`,
//!   `Condition::IsSolved`, and `Filter::Solved` (`CR 720.1`–`CR 720.3c`,
//!   `CR 400.7`, `CR 707.2`).
//! - Duskmourn Room full-unlock & Eerie (`CR 709.5e`, `CR 709.5i`, `CR 207.2c`).
//! - `Trigger::Surveilled { who, first_this_turn }` (`CR 701.25a–d`).
//! - Battle for Zendikar Ingest (`CR 702.115a–b`).
#![allow(clippy::too_many_lines)]

use super::*;
use crate::choice::{ArrangePrompt, unlock_door};
use crate::object::Rider;
use baylee_cards_dsl::prelude::{activated, cost, static_ability, triggered};
use baylee_cards_dsl::{
    Amount, Condition, CopyCleanup, Filter, Modifier, PlayerRel, StepKind, TargetSpec, Trigger,
    TriggerZone,
};
use baylee_core::generated::subtypes;
use baylee_core::ids::Defender;

const DUMMY_BEAR: u32 = 98_902;
const CASE_PROBE: u32 = 98_904;
const LIFE_PROBE: u32 = 98_905;
const TEST_ROOM: u32 = 98_906;
const EERIE_WATCHER: u32 = 98_907;
const EERIE_GY_CARD: u32 = 98_908;
const SURVEIL_DRIVER: u32 = 98_909;
const SURVEIL_WATCHER_ALL: u32 = 98_910;
const SURVEIL_WATCHER_FIRST: u32 = 98_911;
const INGEST_ATTACKER: u32 = 98_912;
const INGEST_LORD: u32 = 98_913;
const DISCARD_DRIVER: u32 = 98_914;

fn settle_arranging(engine: &mut Bench, seat: PlayerId) {
    for _ in 0..200 {
        if engine.state().zones.stack_is_empty()
            && matches!(engine.pending(), Pending::Priority { player, .. } if *player == seat)
        {
            return;
        }
        match engine.pending().clone() {
            Pending::Arrange {
                player,
                cards,
                prompt: ArrangePrompt::TriggerOrder,
                ..
            } => {
                engine
                    .apply(player, PlayerAction::Arrange { piles: vec![cards] })
                    .expect("order simultaneous triggers");
            }
            Pending::Arrange {
                player,
                cards,
                prompt: ArrangePrompt::Surveil,
                ..
            } => {
                engine
                    .apply(
                        player,
                        PlayerAction::Arrange {
                            piles: vec![cards, vec![]],
                        },
                    )
                    .expect("complete surveil arrangement");
            }
            other => {
                assert!(walk_past(engine, &other), "unexpected pending: {other:?}");
            }
        }
    }
    panic!("failed to settle stack");
}

#[test]
fn case_to_solve_intervening_if_solved_abilities_blink_and_copy_semantics() {
    static SOLVE_COND: Condition = Condition::All(&[
        Condition::Not(&Condition::IsSolved),
        Condition::AmountAtLeast(Amount::LifeTotal(PlayerRel::You), 21),
    ]);
    static SOLVED_TRIGGER_COND: Condition = Condition::TriggerOnly(&Condition::IsSolved);
    static CASE_ABS: &[AbilityDef] = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You,
            },
            &[Effect::SolveSource],
            condition = Some(SOLVE_COND)
        ),
        static_ability!(
            Filter::CREATURE,
            Modifier::ModifyPT(2, 0),
            condition = Some(Condition::IsSolved)
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You,
            },
            &[Effect::gain_life(2)],
            condition = Some(SOLVED_TRIGGER_COND)
        ),
        activated!(
            cost!("{0}"),
            &[Effect::draw(1)],
            condition = Some(Condition::IsSolved)
        ),
        free(
            &[Effect::CreateTokenCopy {
                target: TargetSpec::ThisObject,
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None,
            }],
            None,
        ),
        free(
            &[Effect::Blink {
                target: TargetSpec::ThisObject,
                owner_control: true,
            }],
            None,
        ),
    ];
    static DRIVER_ABS: &[AbilityDef] = &[
        free(&[Effect::gain_life(2)], None),
        free(
            &[Effect::LoseLife {
                amount: Amount::Fixed(3),
                target: PlayerRel::You,
            }],
            None,
        ),
        free(
            &[Effect::Destroy {
                target: TargetSpec::Object(&Filter::Solved),
                no_regen: false,
            }],
            Some(TargetReq::one(TargetSpec::Object(&Filter::Solved))),
        ),
    ];

    let mut case_face = face("Mystery Case", "{0}", TypeSet::ENCHANTMENT);
    case_face.subtypes = &[subtypes::enchantment::CASE];
    let case_def = card(CASE_PROBE, case_face, KeywordSet::EMPTY, CASE_ABS);
    let driver_def = card(
        LIFE_PROBE,
        face("Life Driver", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        DRIVER_ABS,
    );
    let bear_def = card(
        DUMMY_BEAR,
        creature_face("Detective Bear", "{0}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );

    let mut engine = bench(
        19,
        vec![case_def, driver_def, bear_def],
        [
            Seat::with(&[CASE_PROBE, LIFE_PROBE, DUMMY_BEAR]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let case_id = the(&engine, ZoneLocation::Battlefield, CASE_PROBE);
    let driver = the(&engine, ZoneLocation::Battlefield, LIFE_PROBE);
    let bear = the(&engine, ZoneLocation::Battlefield, DUMMY_BEAR);

    assert!(
        !engine
            .state()
            .object(case_id)
            .unwrap()
            .riders
            .contains(&Rider::Solved)
    );
    assert_eq!(
        engine.state().object(bear).unwrap().characteristics().power,
        Some(2)
    );
    assert!(!offer(&engine).1.abilities.contains(&(case_id, 3)));
    assert!(
        !offer(&engine).1.abilities.contains(&(driver, 2)),
        "Filter::Solved has no legal targets while unsolved"
    );

    // 1. Sabotage window (CR 720.3a intervening-if): gain 2 life to 22, walk until end step
    //    puts `To solve` on the stack, then lose 3 life to 19 in response -> stays unsolved!
    activate(&mut engine, me(), driver, 0);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 22);
    walk_until(&mut engine, |e| {
        e.state().turn.step == crate::turn::Step::End && !e.state().zones.stack_is_empty()
    });
    activate(&mut engine, me(), driver, 1);
    settle(&mut engine, me());
    assert!(
        !engine
            .state()
            .object(case_id)
            .unwrap()
            .riders
            .contains(&Rider::Solved),
        "CR 720.3a: sabotaging condition before resolution prevents Case from becoming solved"
    );

    // 2. Next turn: gain 4 life (to 23), let end step resolve -> Case becomes solved!
    to_main(&mut engine, me());
    activate(&mut engine, me(), driver, 0);
    settle(&mut engine, me());
    activate(&mut engine, me(), driver, 0);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 23);
    walk_until(&mut engine, |e| e.state().turn.active == them());
    assert!(
        engine
            .state()
            .object(case_id)
            .unwrap()
            .riders
            .contains(&Rider::Solved),
        "Case solved at end step"
    );
    assert_eq!(
        engine.state().object(bear).unwrap().characteristics().power,
        Some(4),
        "Solved static ability pumps creatures +2/+0"
    );

    // 3. Upkeep trigger (`Solved — At the beginning of your upkeep...`, CR 720.3c / CR 113.7a):
    //    Copy solved Case (verifying CR 720.3b noncopiability), then blink Case in response.
    walk_until(&mut engine, |e| {
        e.state().turn.active == me()
            && e.state().turn.step == crate::turn::Step::Upkeep
            && !e.state().zones.stack_is_empty()
    });
    assert!(
        offer(&engine).1.abilities.contains(&(case_id, 3)),
        "Solved activated ability is offered while Case is solved"
    );
    assert!(
        offer(&engine).1.abilities.contains(&(driver, 2)),
        "Filter::Solved matches the solved Case as a legal target"
    );
    let life_before_upkeep = life(&engine, me());
    activate(&mut engine, me(), case_id, 4);
    engine.apply(me(), PlayerAction::PassPriority).unwrap();
    engine.apply(them(), PlayerAction::PassPriority).unwrap();
    let token_case = engine
        .state()
        .battlefield_view()
        .into_iter()
        .find(|&id| !engine.state().object(id).unwrap().is_card())
        .expect("token copy of Case");
    assert!(
        !engine
            .state()
            .object(token_case)
            .unwrap()
            .riders
            .contains(&Rider::Solved),
        "CR 720.3b / CR 707.2: solved designation is not copiable"
    );

    activate(&mut engine, me(), case_id, 5);
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        life_before_upkeep + 2,
        "CR 720.3c / CR 113.7a: Solved triggered ability resolves even if Case blinked in response"
    );
    assert!(
        !engine
            .state()
            .object(case_id)
            .unwrap()
            .riders
            .contains(&Rider::Solved),
        "CR 400.7: blinked Case returns as a new unsolved permanent"
    );
}

#[test]
fn room_fully_unlocked_triggers_only_when_final_locked_door_is_unlocked() {
    static DISCARD_ABS: &[AbilityDef] = &[free(
        &[Effect::DiscardRandom {
            who: PlayerRel::You,
            count: Amount::Fixed(1),
        }],
        None,
    )];
    static WATCHER_ABS: &[AbilityDef] = &[triggered!(
        Trigger::RoomFullyUnlocked {
            who: PlayerRel::You
        },
        &[Effect::gain_life(3)]
    )];
    static GY_EERIE_ABS: &[AbilityDef] = &[triggered!(
        Trigger::RoomFullyUnlocked {
            who: PlayerRel::You
        },
        &[Effect::bounce(TargetSpec::ThisObject)],
        zone = TriggerZone::Graveyard
    )];

    let mut left = face("Left Parlor", "{0}", TypeSet::ENCHANTMENT);
    left.subtypes = &[subtypes::enchantment::ROOM];
    let mut right = face("Right Library", "{0}", TypeSet::ENCHANTMENT);
    right.subtypes = &[subtypes::enchantment::ROOM];
    let room_def: &'static CardDef = Box::leak(Box::new(CardDef {
        index: CardIndex::new(TEST_ROOM),
        oracle_id: "test-room",
        scryfall_id: "test-room",
        faces: Box::leak(Box::new([left, right])),
        color_identity: baylee_core::color::ColorSet::EMPTY,
        keywords: KeywordSet::EMPTY,
        commander: CommanderRule::NotEligible,
        partner: PartnerKind::None,
        coverage: Coverage::Implemented,
        abilities: &[],
        ..CardDef::DEFAULT
    }));
    let watcher_def = card(
        EERIE_WATCHER,
        creature_face("Eerie Watcher", "{0}", 1, 3),
        KeywordSet::EMPTY,
        WATCHER_ABS,
    );
    let gy_def = card(
        EERIE_GY_CARD,
        creature_face("Cellar Spirit", "{1}{B}", 2, 2),
        KeywordSet::EMPTY,
        GY_EERIE_ABS,
    );
    let discard_driver = card(
        DISCARD_DRIVER,
        face("Discard Helper", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        DISCARD_ABS,
    );

    let mut engine = bench(
        29,
        vec![room_def, watcher_def, gy_def, discard_driver],
        [
            Seat::with(&[TEST_ROOM, EERIE_WATCHER, DISCARD_DRIVER]).holding(&[EERIE_GY_CARD]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let room_id = the(&engine, ZoneLocation::Battlefield, TEST_ROOM);
    let driver = the(&engine, ZoneLocation::Battlefield, DISCARD_DRIVER);

    activate(&mut engine, me(), driver, 0);
    settle(&mut engine, me());
    assert_eq!(
        objects(&engine, ZoneLocation::Graveyard(me()), EERIE_GY_CARD).len(),
        1
    );
    let start_life = life(&engine, me());

    // Unlocking the 1st door (0b00 -> 0b01) does NOT fully unlock the Room (CR 709.5i).
    activate(&mut engine, me(), room_id, unlock_door(0));
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), start_life);
    assert_eq!(
        objects(&engine, ZoneLocation::Graveyard(me()), EERIE_GY_CARD).len(),
        1
    );

    // Unlocking the 2nd door (0b01 -> 0b11) fully unlocks the Room -> fires both triggers!
    activate(&mut engine, me(), room_id, unlock_door(1));
    settle_arranging(&mut engine, me());
    assert_eq!(life(&engine, me()), start_life + 3);
    assert_eq!(
        objects(&engine, ZoneLocation::Hand(me()), EERIE_GY_CARD).len(),
        1,
        "Graveyard Eerie trigger returned Cellar Spirit to hand"
    );
}

#[test]
fn surveil_triggers_respect_zero_empty_library_event_amount_and_first_this_turn() {
    static DRIVER_ABS: &[AbilityDef] = &[
        free(
            &[Effect::Surveil {
                amount: Amount::Fixed(0),
            }],
            None,
        ),
        free(
            &[Effect::Surveil {
                amount: Amount::Fixed(2),
            }],
            None,
        ),
        free(
            &[Effect::Surveil {
                amount: Amount::Fixed(1),
            }],
            None,
        ),
        free(
            &[Effect::Surveil {
                amount: Amount::Fixed(3),
            }],
            None,
        ),
        free(
            &[Effect::Mill {
                target: PlayerRel::You,
                amount: Amount::Fixed(80),
            }],
            None,
        ),
    ];
    static ALL_WATCHER_ABS: &[AbilityDef] = &[triggered!(
        Trigger::Surveilled {
            who: PlayerRel::You,
            first_this_turn: false,
        },
        &[Effect::GainLife {
            amount: Amount::EventAmount,
        }]
    )];
    static FIRST_WATCHER_ABS: &[AbilityDef] = &[triggered!(
        Trigger::Surveilled {
            who: PlayerRel::You,
            first_this_turn: true,
        },
        &[Effect::gain_life(10)]
    )];

    let driver_def = card(
        SURVEIL_DRIVER,
        face("Surveil Lens", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        DRIVER_ABS,
    );
    let all_def = card(
        SURVEIL_WATCHER_ALL,
        face("Surveil Counter", "{0}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        ALL_WATCHER_ABS,
    );
    let first_def = card(
        SURVEIL_WATCHER_FIRST,
        face("First Surveil Sensor", "{0}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        FIRST_WATCHER_ABS,
    );

    let mut engine = bench(
        37,
        vec![driver_def, all_def, first_def],
        [
            Seat::with(&[SURVEIL_DRIVER, SURVEIL_WATCHER_ALL, SURVEIL_WATCHER_FIRST]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let driver = the(&engine, ZoneLocation::Battlefield, SURVEIL_DRIVER);
    let start_life = life(&engine, me());

    // 1. CR 701.25c: Surveil 0 emits no surveil event -> +0 life.
    activate(&mut engine, me(), driver, 0);
    settle_arranging(&mut engine, me());
    assert_eq!(life(&engine, me()), start_life);

    // 2. First real surveil (Surveil 2): EventAmount = 2 (+2) AND first_this_turn = true (+10) -> +12.
    activate(&mut engine, me(), driver, 1);
    settle_arranging(&mut engine, me());
    assert_eq!(life(&engine, me()), start_life + 12);

    // 3. Second surveil this turn (Surveil 1): EventAmount = 1 (+1), first_this_turn does NOT fire.
    activate(&mut engine, me(), driver, 2);
    settle_arranging(&mut engine, me());
    assert_eq!(life(&engine, me()), start_life + 13);

    // 4. CR 701.25d: Empty library + Surveil 3 still completes a surveil event with EventAmount = 3!
    activate(&mut engine, me(), driver, 4);
    settle_arranging(&mut engine, me());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(me()))
            .is_empty(),
        "library emptied"
    );
    activate(&mut engine, me(), driver, 3);
    settle_arranging(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        start_life + 16,
        "CR 701.25d: surveil 3 on empty library still fires Trigger::Surveilled with EventAmount = 3"
    );
}

#[test]
fn ingest_triggers_separately_per_instance_on_combat_damage_only() {
    static INGEST_TRIG: AbilityDef = triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::This),
        &[Effect::ExileTop {
            who: PlayerRel::DamagedPlayer,
            count: Amount::Fixed(1),
        }]
    );
    static ATTACKER_ABS: &[AbilityDef] = &[
        INGEST_TRIG,
        free(
            &[Effect::DealDamage {
                target: TargetSpec::Player(PlayerRel::EachOpponent),
                amount: Amount::Fixed(1),
            }],
            None,
        ),
    ];
    static LORD_ABS: &[AbilityDef] = &[
        static_ability!(Filter::CREATURE, Modifier::AddKeyword(KeywordSet::INGEST)),
        static_ability!(
            Filter::CREATURE,
            Modifier::GrantTriggered {
                trigger: Trigger::DealsCombatDamageToPlayer(&Filter::This),
                effects: &[Effect::ExileTop {
                    who: PlayerRel::DamagedPlayer,
                    count: Amount::Fixed(1),
                }],
                target: None,
            }
        ),
    ];

    let attacker_def = card(
        INGEST_ATTACKER,
        creature_face("Drone Ingestor", "{0}", 2, 2),
        KeywordSet::INGEST.union(KeywordSet::HASTE),
        ATTACKER_ABS,
    );
    let lord_def = card(
        INGEST_LORD,
        face("Ingest Conduit", "{0}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        LORD_ABS,
    );

    let mut engine = bench(
        43,
        vec![attacker_def, lord_def],
        [Seat::with(&[INGEST_ATTACKER, INGEST_LORD]), Seat::default()],
    );
    to_main(&mut engine, me());
    let attacker = the(&engine, ZoneLocation::Battlefield, INGEST_ATTACKER);
    assert!(
        engine
            .state()
            .object(attacker)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::INGEST)
    );

    // Non-combat damage does NOT trigger Ingest (CR 702.115a).
    activate(&mut engine, me(), attacker, 1);
    settle(&mut engine, me());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(them()))
            .is_empty()
    );

    // Attack unblocked with two instances of Ingest (CR 702.115b): exiles 2 cards from opponent library!
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(attacker, Defender::Player(them()))],
            },
        )
        .expect("declare attacker");
    walk_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain
            && e.state().zones.stack_is_empty()
            && matches!(e.pending(), Pending::Priority { .. })
    });
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Exile(them())).len(),
        2,
        "CR 702.115b: two instances of ingest each exile one card from damaged player library"
    );
}
