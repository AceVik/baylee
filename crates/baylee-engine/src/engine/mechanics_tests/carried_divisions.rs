//! Divisions (CR 601.2d) of prevented damage, and divisions that stand behind
//! a kicker or a price: announced with the targets all the same.

use super::divided_triggers::{
    BODY, RIG, SOURCE, body, bounds, cast, divide, lives, marked, name, rig, seat, source,
};
use super::*;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::prelude::{spell, triggered};
use baylee_cards_dsl::{
    Amount, CostPart, CounterKind, DivisionAmount, Filter, TargetSpec, Trigger,
};

const SPARK: u32 = 99_623;

const ANY_NUMBER: Option<TargetReq> = Some(TargetReq::up_to(TargetSpec::AnyTarget, 255));
const PREVENT_FIVE: &[Effect] = &[Effect::PreventDamageDivided {
    amount: DivisionAmount::Fixed(5),
}];

/// "This deals 4 damage to any target."
fn spark() -> &'static CardDef {
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[Effect::DealDamage {
            amount: Amount::Fixed(4),
            target: TargetSpec::AnyTarget,
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyTarget))
    )];
    card(
        SPARK,
        face("Divided Spark", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        ABILITIES,
    )
}

fn board<const N: usize>(seed: u64, source: &'static CardDef, seats: [Seat; N]) -> Bench {
    let mut engine = bench(seed, vec![source, body(), rig(), spark()], seats);
    to_main(&mut engine, me());
    engine
}

fn instant(face: baylee_cards_dsl::FaceDef, abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(SOURCE, face, KeywordSet::EMPTY, abilities)
}

/// Deals 4 damage with one of the sparks in hand.
#[track_caller]
fn strike(engine: &mut Bench, objects_: &[ObjectId], players: &[PlayerId]) {
    let held = objects(engine, ZoneLocation::Hand(me()), SPARK)[0];
    engine
        .apply(me(), PlayerAction::CastSpell { card: held })
        .expect("a spark is offered");
    bounds(engine);
    name(engine, objects_, players);
    settle(engine, me());
}

/// "Prevent the next 5 damage that would be dealt this turn to any number of
/// targets, divided as you choose", as a spell, a trigger and an activated
/// ability: each target is shielded from its share and no more of it (CR
/// 615.7).
#[test]
fn a_prevention_is_divided_wherever_it_is_announced() {
    static SPELL: &[AbilityDef] = &[spell!(PREVENT_FIVE, targets = ANY_NUMBER)];
    static ENTERS: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        PREVENT_FIVE,
        targets = Some(TargetReq::up_to(TargetSpec::AnyTarget, 5))
    )];
    static ACTIVATED: &[AbilityDef] = &[free(PREVENT_FIVE, ANY_NUMBER)];
    let ways: [(&str, &'static CardDef); 3] = [
        (
            "spell",
            instant(face("Divided Ward", "{0}", TypeSet::INSTANT), SPELL),
        ),
        ("trigger", source(ENTERS)),
        ("activation", source(ACTIVATED)),
    ];
    for (n, (way, source)) in ways.into_iter().enumerate() {
        let mut engine = board(
            7501 + n as u64,
            source,
            [
                Seat::with(&[BODY])
                    .holding(&[SOURCE, SPARK, SPARK, SPARK])
                    .at(20),
                Seat::with(&[]).at(20),
            ],
        );
        let creature = the(&engine, ZoneLocation::Battlefield, BODY);
        let held = cast(&mut engine);
        if way == "activation" {
            settle(&mut engine, me());
            activate(&mut engine, me(), held, 0);
        }
        let (min, most) = bounds(&mut engine);
        assert_eq!(min, 0, "{way}: any number");
        assert!(most <= 5, "{way}: each gets at least 1, offered {most}");
        name(&mut engine, &[creature], &[seat(0)]);
        assert_eq!(
            divide(&mut engine, &[2]),
            vec![(Ok(creature), 1, 4)],
            "{way}"
        );
        settle(&mut engine, me());
        strike(&mut engine, &[creature], &[]);
        assert_eq!(marked(&engine, creature), 2, "{way}: 2 of 4 prevented");
        strike(&mut engine, &[], &[seat(0)]);
        assert_eq!(lives(&engine), [19, 20], "{way}: 3 of 4 prevented");
        strike(&mut engine, &[], &[seat(0)]);
        assert_eq!(lives(&engine), [15, 20], "{way}: the shield is used up");
    }
}

/// A target that is gone takes its share of the prevention with it (CR
/// 608.2b).
#[test]
fn the_shield_of_a_lost_target_goes_to_nobody() {
    static SPELL: &[AbilityDef] = &[spell!(PREVENT_FIVE, targets = ANY_NUMBER)];
    let mut engine = board(
        7511,
        instant(face("Divided Ward", "{0}", TypeSet::INSTANT), SPELL),
        [
            Seat::with(&[BODY]).holding(&[SOURCE, SPARK]).at(20),
            Seat::with(&[]).at(20),
        ],
    );
    let creature = the(&engine, ZoneLocation::Battlefield, BODY);
    cast(&mut engine);
    bounds(&mut engine);
    name(&mut engine, &[creature], &[seat(0)]);
    divide(&mut engine, &[4]);
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    activate(&mut engine, me(), creature, 0);
    settle(&mut engine, me());
    strike(&mut engine, &[], &[seat(0)]);
    assert_eq!(lives(&engine), [17, 20], "its own share of 1, no more");
}

/// So does a target that is still there and is no legal one any more: its
/// share protects neither it nor anybody else (CR 608.2b).
#[test]
fn the_shield_of_an_illegal_target_does_not_protect_it() {
    static SPELL: &[AbilityDef] = &[spell!(
        PREVENT_FIVE,
        targets = Some(TargetReq::up_to(
            TargetSpec::PlayerOrObject(&Filter::And(&[Filter::CREATURE, Filter::PowerAtMost(3),])),
            255
        ))
    )];
    let mut engine = board(
        7512,
        instant(face("Divided Ward", "{0}", TypeSet::INSTANT), SPELL),
        [
            Seat::with(&[BODY]).holding(&[SOURCE, SPARK, SPARK]).at(20),
            Seat::with(&[]).at(20),
        ],
    );
    let creature = the(&engine, ZoneLocation::Battlefield, BODY);
    cast(&mut engine);
    bounds(&mut engine);
    name(&mut engine, &[creature], &[seat(0)]);
    divide(&mut engine, &[4]);
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    // Four +1/+1 counters: it stays, and is too strong to be a target.
    activate(&mut engine, me(), creature, 1);
    settle(&mut engine, me());
    strike(&mut engine, &[creature], &[]);
    assert_eq!(marked(&engine, creature), 4, "none of the 4 prevented");
    strike(&mut engine, &[], &[seat(0)]);
    assert_eq!(lives(&engine), [17, 20], "its own share of 1, no more");
}

/// "Prevent the next 3 damage … divided as you choose. If this spell was
/// kicked, prevent the next 6 damage this way instead": the kicker is
/// announced before the targets and their shares (CR 601.2b–d).
#[test]
fn a_kicker_changes_what_is_divided() {
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[Effect::IfKicked {
            then: &[Effect::PreventDamageDivided {
                amount: DivisionAmount::Fixed(6),
            }],
            otherwise: &[Effect::PreventDamageDivided {
                amount: DivisionAmount::Fixed(3),
            }],
        }],
        targets = ANY_NUMBER
    )];
    for (kicked, total) in [(false, 3), (true, 6)] {
        let mut engine = board(
            7521,
            instant(
                baylee_cards_dsl::FaceDef {
                    additional_costs: &[baylee_cards_dsl::cost!("", Sacrifice(&Filter::ARTIFACT))],
                    ..face("Divided Remedy", "{0}", TypeSet::INSTANT)
                },
                ABILITIES,
            ),
            [
                Seat::with(&[BODY, RIG]).holding(&[SOURCE]).at(20),
                Seat::with(&[]).at(20),
            ],
        );
        let creature = the(&engine, ZoneLocation::Battlefield, BODY);
        cast(&mut engine);
        walk_until(&mut engine, |e| {
            matches!(
                e.pending(),
                Pending::YesNo { .. } | Pending::ChooseCastMode { .. }
            )
        });
        let answer = if matches!(engine.pending(), Pending::YesNo { .. }) {
            PlayerAction::YesNo(kicked)
        } else {
            PlayerAction::ChooseMode(usize::from(kicked))
        };
        engine.apply(me(), answer).expect("the kicker, or not");
        bounds(&mut engine);
        name(&mut engine, &[creature], &[seat(0), seat(1)]);
        assert_eq!(
            divide(&mut engine, &[1, 1]),
            vec![(Ok(creature), 1, total - 2), (Err(seat(0)), 1, total - 2)],
            "kicked {kicked}"
        );
    }
}

/// "This deals 5 damage to target creature. If this spell was kicked, it deals
/// 10 damage divided as you choose among any number of targets instead": the
/// kicked spell has other targets, and only it divides.
#[test]
fn a_kicked_spell_divides_and_another_does_not() {
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[Effect::IfKicked {
            then: &[Effect::DealDamageDivided {
                amount: DivisionAmount::Fixed(10),
            }],
            otherwise: &[Effect::DealDamage {
                amount: Amount::Fixed(5),
                target: TargetSpec::Object(&Filter::CREATURE),
            }],
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )];
    for kicked in [false, true] {
        let mut engine = board(
            7531,
            instant(
                baylee_cards_dsl::FaceDef {
                    additional_costs: &[baylee_cards_dsl::cost!("{0}")],
                    rare: rare(baylee_cards_dsl::FaceRare {
                        kicked_targets: Some(TargetReq::up_to(TargetSpec::AnyTarget, 10)),
                        ..baylee_cards_dsl::FaceRare::NONE
                    }),
                    ..face("Divided Blaze", "{0}", TypeSet::SORCERY)
                },
                ABILITIES,
            ),
            [
                Seat::with(&[BODY]).holding(&[SOURCE]).at(20),
                Seat::with(&[]).at(20),
            ],
        );
        let creature = the(&engine, ZoneLocation::Battlefield, BODY);
        cast(&mut engine);
        engine
            .apply(me(), PlayerAction::ChooseMode(usize::from(kicked)))
            .expect("with the kicker or without it");
        bounds(&mut engine);
        if kicked {
            name(&mut engine, &[creature], &[seat(1)]);
            assert_eq!(divide(&mut engine, &[3]), vec![(Ok(creature), 1, 9)]);
        } else {
            name(&mut engine, &[creature], &[]);
            assert_eq!(divide(&mut engine, &[]), vec![]);
        }
        settle(&mut engine, me());
        assert_eq!(
            (marked(&engine, creature), lives(&engine)),
            if kicked { (3, [20, 13]) } else { (5, [20, 20]) },
            "kicked {kicked}"
        );
    }
}

/// "When this enters, you may sacrifice an artifact. If you do, it deals 4
/// damage divided as you choose among any number of targets": the targets and
/// their shares are announced as the trigger goes on the stack (CR 603.3d),
/// the price is paid or not as it resolves.
#[test]
fn a_division_behind_a_price_is_announced_first() {
    static ENTERS: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[Effect::PlayerMayPayCostThen {
            player: baylee_cards_dsl::PlayerRel::You,
            cost: &CostPart::Sacrifice(&Filter::ARTIFACT),
            effect: &Effect::DealDamageDivided {
                amount: DivisionAmount::Fixed(4),
            },
        }],
        targets = Some(TargetReq::up_to(TargetSpec::AnyTarget, 4))
    )];
    for pays in [true, false] {
        let mut engine = board(
            7541,
            source(ENTERS),
            [
                Seat::with(&[BODY, RIG]).holding(&[SOURCE]).at(20),
                Seat::with(&[]).at(20),
            ],
        );
        let creature = the(&engine, ZoneLocation::Battlefield, BODY);
        let artifact = the(&engine, ZoneLocation::Battlefield, RIG);
        cast(&mut engine);
        assert_eq!(bounds(&mut engine).0, 0);
        name(&mut engine, &[creature], &[seat(1)]);
        assert_eq!(divide(&mut engine, &[1]), vec![(Ok(creature), 1, 3)]);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let objects = if pays { vec![artifact] } else { vec![] };
        engine
            .apply(me(), PlayerAction::ChooseObjects { objects })
            .expect("the price, or nothing");
        settle(&mut engine, me());
        assert_eq!(
            (marked(&engine, creature), lives(&engine)),
            if pays { (1, [20, 17]) } else { (0, [20, 20]) },
            "pays {pays}"
        );
    }
}

/// The counters of a division behind a "you may".
#[test]
fn counters_behind_a_choice_are_divided_first() {
    static ENTERS: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[Effect::MayDo {
            effects: &[Effect::PutCountersDivided {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(3),
            }],
        }],
        targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 3))
    )];
    let mut engine = board(
        7551,
        source(ENTERS),
        [
            Seat::with(&[BODY]).holding(&[SOURCE]).at(20),
            Seat::with(&[]).at(20),
        ],
    );
    let creature = the(&engine, ZoneLocation::Battlefield, BODY);
    let entered = cast(&mut engine);
    assert_eq!(bounds(&mut engine), (0, 2));
    name(&mut engine, &[creature, entered], &[]);
    let Pending::ChooseNumber { min, max, .. } = engine.pending().clone() else {
        panic!("expected a share question, got {:?}", engine.pending())
    };
    assert_eq!((min, max), (1, 2));
    engine
        .apply(me(), PlayerAction::ChooseNumber(2))
        .expect("a share within the question");
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine
        .apply(me(), PlayerAction::YesNo(true))
        .expect("it is done");
    settle(&mut engine, me());
    let counters = [creature, entered].map(|id| {
        let object = engine.state().object(id).expect("it lives");
        object.counters.get(CounterKind::P1P1)
    });
    assert_eq!(counters, [2, 1]);
}
