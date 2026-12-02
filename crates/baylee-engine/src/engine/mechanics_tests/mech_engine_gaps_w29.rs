//! Wave 29 engine-gap mechanics tests:
//! 1. `TargetReq::times_kicked_plus` spell target scaling & `multikicker_bound` target capping (CR 601.2b–c, CR 702.33d).
//! 2. `TargetReq::up_to_times_kicked` ETB trigger scaling (0 kicks vs N kicks) & `Effect::ExileTargetsWithCounters`.
//! 3. `CostPart::RemoveCounterSelfX` on targeted stack abilities announcing X before targets (CR 601.2b -> CR 601.2c) and preserving `x_value` on `AbilityOnStack`.

#[allow(clippy::wildcard_imports)]
use super::*;
use crate::choice::NumberPrompt;
use baylee_cards_dsl::counters;
use baylee_cards_dsl::prelude::*;

const COMET_SHAPE: u32 = 929_001;
const ZETHI_SHAPE: u32 = 929_002;
const SADIST_SHAPE: u32 = 929_003;
const MANIPULATOR_SHAPE: u32 = 929_004;
const INSTANT_CARD: u32 = 929_005;
const BEAR_2_2: u32 = 929_006;
const HILL_3_3: u32 = 929_007;

const COMET_IDX: CardIndex = CardIndex::new(COMET_SHAPE);
const ZETHI_IDX: CardIndex = CardIndex::new(ZETHI_SHAPE);
const SADIST_IDX: CardIndex = CardIndex::new(SADIST_SHAPE);
const MANIPULATOR_IDX: CardIndex = CardIndex::new(MANIPULATOR_SHAPE);
const INSTANT_IDX: CardIndex = CardIndex::new(INSTANT_CARD);
const BEAR_IDX: CardIndex = CardIndex::new(BEAR_2_2);
const HILL_IDX: CardIndex = CardIndex::new(HILL_3_3);

static INSTANT_FILTER: Filter = Filter::HasType(TypeSet::INSTANT);
static POWER_LE_X: Filter = Filter::And(&[Filter::CREATURE, Filter::PowerAtMostAmount(&Amount::X)]);

mod comet_mod {
    use super::*;
    card!(
        index = COMET_IDX,
        oracle_id = "mech-w29-comet",
        scryfall_id = "mech-w29-comet",
        faces = &[face!(
            name = "Comet Test",
            mana_cost = mana!("{X}{R}{R}"),
            types = TypeSet::INSTANT,
            multikicker = Some(mana!("{1}")),
        )],
        abilities = &[spell!(
            &[Effect::DealDamage {
                amount: Amount::X,
                target: TargetSpec::AnyTarget,
            }],
            targets = Some(TargetReq::times_kicked_plus(TargetSpec::AnyTarget, 1))
        )],
    );
}

mod zethi_mod {
    use super::*;
    card!(
        index = ZETHI_IDX,
        oracle_id = "mech-w29-zethi",
        scryfall_id = "mech-w29-zethi",
        faces = &[face!(
            name = "Zethi Test",
            mana_cost = mana!("{1}{U}"),
            types = TypeSet::CREATURE,
            power = Some(3),
            toughness = Some(3),
            multikicker = Some(mana!("{1}")),
        )],
        abilities = &[triggered!(
            Trigger::ETB,
            &[Effect::ExileTargetsWithCounters {
                target: TargetSpec::CardInGraveyard(&INSTANT_FILTER, PlayerRel::You),
                kind: counters::KICK,
                n: 1,
            }],
            targets = Some(TargetReq::up_to_times_kicked(TargetSpec::CardInGraveyard(
                &INSTANT_FILTER,
                PlayerRel::You
            )))
        )],
    );
}

mod sadist_mod {
    use super::*;
    card!(
        index = SADIST_IDX,
        oracle_id = "mech-w29-sadist",
        scryfall_id = "mech-w29-sadist",
        faces = &[face!(
            name = "Sadist Test",
            mana_cost = mana!("{B}"),
            types = TypeSet::CREATURE,
            power = Some(1),
            toughness = Some(1),
        )],
        abilities = &[activated!(
            cost!(
                "{1}",
                TapSelf,
                RemoveCounterSelfX {
                    kind: CounterKind::P1P1
                }
            ),
            &[Effect::DealDamage {
                amount: Amount::X,
                target: TargetSpec::Object(&Filter::CREATURE),
            }],
            target = Some(TargetSpec::Object(&Filter::CREATURE))
        )],
    );
}

mod manipulator_mod {
    use super::*;
    card!(
        index = MANIPULATOR_IDX,
        oracle_id = "mech-w29-manipulator",
        scryfall_id = "mech-w29-manipulator",
        faces = &[face!(
            name = "Manipulator Test",
            mana_cost = mana!("{1}{U}"),
            types = TypeSet::CREATURE,
            power = Some(0),
            toughness = Some(1),
        )],
        abilities = &[activated!(
            cost!(
                TapSelf,
                RemoveCounterSelfX {
                    kind: CounterKind::P1P1
                }
            ),
            &[Effect::continuous(
                &Filter::This,
                Modifier::GainControl,
                Duration::Indefinitely
            )],
            target = Some(TargetSpec::Object(&POWER_LE_X)),
            x_value = ActivationX::AtLeast(1)
        )],
    );
}

mod instant_mod {
    use super::*;
    card!(
        index = INSTANT_IDX,
        oracle_id = "mech-w29-instant",
        scryfall_id = "mech-w29-instant",
        faces = &[face!(
            name = "Instant Test",
            mana_cost = mana!("{R}"),
            types = TypeSet::INSTANT,
        )],
    );
}

mod bear_mod {
    use super::*;
    card!(
        index = BEAR_IDX,
        oracle_id = "mech-w29-bear",
        scryfall_id = "mech-w29-bear",
        faces = &[face!(
            name = "Bear Test",
            mana_cost = mana!("{1}{G}"),
            types = TypeSet::CREATURE,
            power = Some(2),
            toughness = Some(2),
        )],
    );
}

mod hill_mod {
    use super::*;
    card!(
        index = HILL_IDX,
        oracle_id = "mech-w29-hill",
        scryfall_id = "mech-w29-hill",
        faces = &[face!(
            name = "Hill Test",
            mana_cost = mana!("{3}{R}"),
            types = TypeSet::CREATURE,
            power = Some(3),
            toughness = Some(3),
        )],
    );
}

fn w29_cards() -> Vec<&'static CardDef> {
    vec![
        &comet_mod::CARD,
        &zethi_mod::CARD,
        &sadist_mod::CARD,
        &manipulator_mod::CARD,
        &instant_mod::CARD,
        &bear_mod::CARD,
        &hill_mod::CARD,
    ]
}

#[test]
fn times_kicked_plus_spell_scales_targets_and_caps_multikicker_bound() {
    // Only 1 creature + 2 players = 3 distinct legal targets -> multikicker
    // max must be capped at 3 - 1 = 2 even with 10 floating mana (CR 601.2c).
    let mut engine = bench(
        92_901,
        w29_cards(),
        [
            Seat::default().holding(&[COMET_SHAPE]),
            Seat::with(&[BEAR_2_2]),
        ],
    );
    to_main(&mut engine, me());
    let spell_id = the(&engine, ZoneLocation::Hand(me()), COMET_SHAPE);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR_2_2);
    engine.state.players[0].mana_pool.add(ManaColor::Red, 2);
    engine.state.players[0]
        .mana_pool
        .add(ManaColor::Colorless, 8);
    engine.refresh_offer();

    engine
        .apply(me(), PlayerAction::CastSpell { card: spell_id })
        .unwrap();
    assert!(matches!(
        engine.pending(),
        Pending::ChooseNumber {
            reason: NumberPrompt::X,
            ..
        }
    ));
    engine.apply(me(), PlayerAction::ChooseNumber(2)).unwrap();
    let Pending::ChooseNumber {
        min,
        max,
        reason: NumberPrompt::Multikicker { .. },
        ..
    } = engine.pending()
    else {
        panic!("expected Multikicker prompt, got {:?}", engine.pending());
    };
    assert_eq!(*min, 0);
    assert_eq!(*max, 2, "multikicker must cap at distinct targets - 1");
    engine.apply(me(), PlayerAction::ChooseNumber(2)).unwrap();

    let Pending::ChooseTargets { min, max, .. } = engine.pending() else {
        panic!("expected ChooseTargets prompt, got {:?}", engine.pending());
    };
    assert_eq!(*min, 3);
    assert_eq!(*max, 3);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![me(), them()],
            },
        )
        .unwrap();
    settle(&mut engine, me());

    assert_eq!(engine.state.players[0].life, 18);
    assert_eq!(engine.state.players[1].life, 18);
    assert_eq!(
        engine.state.object(bear).unwrap().zone,
        crate::zone::Zone::Graveyard,
        "2 damage must destroy the 2/2 bear"
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn up_to_times_kicked_etb_trigger_and_exile_targets_with_counters() {
    let mut engine = bench(
        92_902,
        w29_cards(),
        [
            Seat::default().holding(&[ZETHI_SHAPE, INSTANT_CARD, INSTANT_CARD, INSTANT_CARD]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let zethi = the(&engine, ZoneLocation::Hand(me()), ZETHI_SHAPE);
    let hand_instants: Vec<ObjectId> = engine
        .state
        .zones
        .list(ZoneLocation::Hand(me()))
        .iter()
        .copied()
        .filter(|&id| id != zethi)
        .collect();
    for &id in &hand_instants {
        engine
            .state
            .move_object(
                id,
                ZoneLocation::Graveyard(me()),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
    }
    let gy_instants: Vec<ObjectId> = engine
        .state
        .zones
        .list(ZoneLocation::Graveyard(me()))
        .clone();
    assert_eq!(gy_instants.len(), 3);
    engine.state.players[0].mana_pool.add(ManaColor::Blue, 1);
    engine.state.players[0]
        .mana_pool
        .add(ManaColor::Colorless, 3);
    engine.refresh_offer();

    engine
        .apply(me(), PlayerAction::CastSpell { card: zethi })
        .unwrap();
    assert!(matches!(
        engine.pending(),
        Pending::ChooseNumber {
            reason: NumberPrompt::Multikicker { .. },
            ..
        }
    ));
    engine.apply(me(), PlayerAction::ChooseNumber(2)).unwrap();
    engine.apply(me(), PlayerAction::PassPriority).unwrap();
    engine.apply(them(), PlayerAction::PassPriority).unwrap();
    let Pending::ChooseTargets {
        min, max, options, ..
    } = engine.pending()
    else {
        panic!("expected ETB ChooseTargets, got {:?}", engine.pending());
    };
    assert_eq!(*min, 0);
    assert_eq!(*max, 2);
    assert_eq!(options.len(), 3);
    let picked = vec![gy_instants[0], gy_instants[1]];
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: picked.clone(),
                players: vec![],
            },
        )
        .unwrap();
    settle(&mut engine, me());

    for &id in &picked {
        let obj = engine.state.object(id).unwrap();
        assert_eq!(obj.zone, crate::zone::Zone::Exile);
        assert_eq!(obj.counters.get(counters::KICK), 1);
    }
    assert_eq!(
        engine.state.object(gy_instants[2]).unwrap().zone,
        crate::zone::Zone::Graveyard
    );

    let mut engine0 = bench(
        92_903,
        w29_cards(),
        [
            Seat::default().holding(&[ZETHI_SHAPE, INSTANT_CARD]),
            Seat::default(),
        ],
    );
    to_main(&mut engine0, me());
    let zethi0 = the(&engine0, ZoneLocation::Hand(me()), ZETHI_SHAPE);
    let inst0 = the(&engine0, ZoneLocation::Hand(me()), INSTANT_CARD);
    engine0
        .state
        .move_object(
            inst0,
            ZoneLocation::Graveyard(me()),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    engine0.state.players[0].mana_pool.add(ManaColor::Blue, 1);
    engine0.state.players[0]
        .mana_pool
        .add(ManaColor::Colorless, 1);
    engine0.refresh_offer();
    engine0
        .apply(me(), PlayerAction::CastSpell { card: zethi0 })
        .unwrap();
    settle(&mut engine0, me());
    assert_eq!(
        engine0
            .state
            .zones
            .list(ZoneLocation::Graveyard(me()))
            .len(),
        1,
        "unkicked ETB exiles nothing"
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn remove_counter_self_x_on_targeted_ability_announces_x_before_targets() {
    let mut engine = bench(
        92_904,
        w29_cards(),
        [Seat::with(&[SADIST_SHAPE]), Seat::with(&[HILL_3_3])],
    );
    to_main(&mut engine, me());
    let sadist = the(&engine, ZoneLocation::Battlefield, SADIST_SHAPE);
    let hill = the(&engine, ZoneLocation::Battlefield, HILL_3_3);
    engine
        .state
        .object_mut(sadist)
        .unwrap()
        .counters
        .set(CounterKind::P1P1, 3);
    engine.state.refresh_characteristics();
    engine.state.players[0]
        .mana_pool
        .add(ManaColor::Colorless, 1);
    engine.refresh_offer();

    engine
        .apply(
            me(),
            PlayerAction::ActivateAbility {
                source: sadist,
                ability_index: 0,
            },
        )
        .unwrap();
    let Pending::ChooseNumber {
        min,
        max,
        reason: NumberPrompt::X,
        ..
    } = engine.pending()
    else {
        panic!(
            "expected ChooseNumber(X) before targets, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(*min, 0);
    assert_eq!(*max, 3);
    engine.apply(me(), PlayerAction::ChooseNumber(3)).unwrap();
    assert!(matches!(engine.pending(), Pending::ChooseTargets { .. }));
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![hill],
                players: vec![],
            },
        )
        .unwrap();
    assert_eq!(
        engine
            .state
            .object(sadist)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        0
    );
    let top_stack = *engine.state.zones.list(ZoneLocation::Stack).last().unwrap();
    assert_eq!(engine.state.object(top_stack).unwrap().x_value, 3);
    settle(&mut engine, me());
    assert_eq!(
        engine.state.object(hill).unwrap().zone,
        crate::zone::Zone::Graveyard,
        "3 damage must destroy the 3/3 creature"
    );

    let mut engine_m = bench(
        92_905,
        w29_cards(),
        [
            Seat::with(&[MANIPULATOR_SHAPE]),
            Seat::with(&[BEAR_2_2, HILL_3_3]),
        ],
    );
    to_main(&mut engine_m, me());
    let manip = the(&engine_m, ZoneLocation::Battlefield, MANIPULATOR_SHAPE);
    let bear = the(&engine_m, ZoneLocation::Battlefield, BEAR_2_2);
    let hill2 = the(&engine_m, ZoneLocation::Battlefield, HILL_3_3);
    if let Pending::Priority { legal, .. } = engine_m.pending() {
        assert!(!legal.abilities.contains(&(manip, 0)));
    }
    engine_m
        .state
        .object_mut(manip)
        .unwrap()
        .counters
        .set(CounterKind::P1P1, 2);
    engine_m.state.refresh_characteristics();
    engine_m.refresh_offer();
    engine_m
        .apply(
            me(),
            PlayerAction::ActivateAbility {
                source: manip,
                ability_index: 0,
            },
        )
        .unwrap();
    let Pending::ChooseNumber {
        min,
        max,
        reason: NumberPrompt::X,
        ..
    } = engine_m.pending()
    else {
        panic!("expected ChooseNumber(X), got {:?}", engine_m.pending());
    };
    assert_eq!(*min, 1);
    assert_eq!(*max, 2);
    engine_m.apply(me(), PlayerAction::ChooseNumber(2)).unwrap();
    let Pending::ChooseTargets { options, .. } = engine_m.pending() else {
        panic!("expected ChooseTargets, got {:?}", engine_m.pending());
    };
    assert!(options.contains(&bear), "2/2 bear must be legal for X=2");
    assert!(
        !options.contains(&hill2),
        "3/3 hill must not be legal for X=2"
    );
    engine_m
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .unwrap();
    settle(&mut engine_m, me());
    assert_eq!(engine_m.state.object(bear).unwrap().controller, me());
}
