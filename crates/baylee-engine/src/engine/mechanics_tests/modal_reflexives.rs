//! "When you do, choose one —" (`Effect::ReflexiveAbility`): the reflexive
//! ability with modes that stands after the one that makes it trigger.

use super::*;
use crate::choice::CastModeKind;
use baylee_cards_dsl::{
    Amount, CounterKind, Filter, PlayerRel, ReflexiveEvent, ReflexiveWhen, SpellMode, TargetSpec,
    ThisWay, Trigger, TriggerModes, TriggerRemember, activated, modal_triggered, triggered,
};

const TOLL: u32 = 99_810;
const RITE: u32 = 99_811;
const TOMB: u32 = 99_812;
const BEAR: u32 = 99_813;
const DEAD: u32 = 99_814;

const TAP: AbilityDef = activated!(baylee_cards_dsl::cost!(TapSelf), &[Effect::gain_life(0)]);
const TAPPED: Trigger = Trigger::BecomesTapped(&Filter::This);
const CREATURE: TargetReq = TargetReq::one(TargetSpec::Object(&Filter::CREATURE));

const fn when(when: ReflexiveWhen) -> Effect {
    Effect::ReflexiveAbility {
        when,
        once: true,
        remember: TriggerRemember::None,
    }
}

const fn at_a_creature(effects: &'static [Effect]) -> SpellMode {
    SpellMode {
        targets: Some(CREATURE),
        ..SpellMode::new(effects)
    }
}

/// "You may pay {G} up to three times. When you do, choose up to that many —
/// gain 1 life; gain 10 life; put a +1/+1 counter on target creature."
static TOLLS: &[AbilityDef] = &[
    TAP,
    triggered!(
        TAPPED,
        &[Effect::PayAnyNumberOfTimes {
            cost: baylee_core::mana!("{G}"),
            most: Some(3),
            then: &[when(ReflexiveWhen::Number(Amount::ResolutionChosenNumber))],
        }]
    ),
    modal_triggered!(
        Trigger::WhenYouDo,
        &[
            SpellMode::new(&[Effect::gain_life(1)]),
            SpellMode::new(&[Effect::gain_life(10)]),
            at_a_creature(&[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1),
            }]),
        ],
        choose = &TriggerModes::up_to(Amount::EventAmount)
    ),
];
/// "Sacrifice this. When you do, choose one — gain 1 life; destroy target
/// creature."
static RITES: &[AbilityDef] = &[
    TAP,
    triggered!(
        TAPPED,
        &[
            Effect::SacrificeSelf,
            when(ReflexiveWhen::Event(ReflexiveEvent::Sacrificed(
                &Filter::Any
            ))),
        ]
    ),
    modal_triggered!(
        Trigger::WhenYouDo,
        &[
            SpellMode::new(&[Effect::gain_life(1)]),
            at_a_creature(&[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))]),
        ]
    ),
];
/// "Exile a card from your graveyard. When you do, choose one — gain life
/// equal to its mana value; this deals that much damage to target creature."
static TOMBS: &[AbilityDef] = &[
    TAP,
    triggered!(
        TAPPED,
        &[
            Effect::MayDo {
                effects: &[Effect::exile(TargetSpec::CardInGraveyard(
                    &Filter::Any,
                    PlayerRel::You
                ))],
            },
            when(ReflexiveWhen::ThisWay(ThisWay::ExiledFromGraveyard(
                &Filter::Any
            ))),
        ],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &Filter::Any,
            PlayerRel::You
        )))
    ),
    modal_triggered!(
        Trigger::WhenYouDo,
        &[
            SpellMode::new(&[Effect::GainLife {
                amount: Amount::EventManaValue,
            }]),
            at_a_creature(&[Effect::DealDamage {
                amount: Amount::EventManaValue,
                target: TargetSpec::Object(&Filter::CREATURE),
            }]),
        ]
    ),
];

fn table<const N: usize>(seats: [Seat; N]) -> Bench {
    let device = |index, abilities| {
        card(
            index,
            face("Test device", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_now(
        99_810,
        vec![
            device(TOLL, TOLLS),
            device(RITE, RITES),
            device(TOMB, TOMBS),
            card(
                BEAR,
                creature_face("Test body", "{0}", 2, 4),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                DEAD,
                face("Test relic", "{4}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        seats,
    );
    to_main(&mut engine, me());
    engine
}

fn tap(engine: &mut Bench, index: u32) {
    let device = the(engine, ZoneLocation::Battlefield, index);
    activate(engine, me(), device, 0);
}

fn answer(engine: &mut Bench, yes: bool) {
    walk_until(engine, |e| matches!(e.pending(), Pending::YesNo { .. }));
    engine
        .apply(me(), PlayerAction::YesNo(yes))
        .expect("the question is asked");
}

/// Passes until modes are asked for, and says which.
fn offered(engine: &mut Bench) -> Vec<CastModeKind> {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. }) || e.state().zones.stack_is_empty()
    });
    let Pending::ChooseCastMode { options, .. } = engine.pending() else {
        return Vec::new();
    };
    options.iter().map(|option| option.kind).collect()
}

fn choose(engine: &mut Bench, kind: CastModeKind) {
    let at = offered(engine)
        .iter()
        .position(|option| *option == kind)
        .expect("it is offered");
    engine
        .apply(me(), PlayerAction::ChooseMode(at))
        .expect("an offered set");
}

fn at(engine: &mut Bench, target: ObjectId) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .unwrap_or_else(|error| panic!("{error:?} for {:?}", engine.pending()));
}

#[test]
fn as_many_modes_as_it_was_paid_for_may_be_chosen() {
    for (paid, sets) in [(0, 0), (1, 3 + 1), (2, 6 + 1), (3, 7 + 1)] {
        let mut engine = table([Seat::with(&[TOLL, BEAR]), Seat::default()]);
        engine.state.players[usize::from(me().get())]
            .mana_pool
            .add(baylee_core::mana::ManaColor::Green, 3);
        tap(&mut engine, TOLL);
        for _ in 0..paid {
            answer(&mut engine, true);
        }
        if paid < 3 {
            answer(&mut engine, false);
        }
        assert_eq!(offered(&mut engine).len(), sets, "paid {paid} times");
    }
}

#[test]
fn the_modes_chosen_are_carried_out_and_the_card_is_named() {
    let mut engine = table([Seat::with(&[TOLL, BEAR]), Seat::default()]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let toll = the(&engine, ZoneLocation::Battlefield, TOLL);
    engine.state.players[usize::from(me().get())]
        .mana_pool
        .add(baylee_core::mana::ManaColor::Green, 2);
    tap(&mut engine, TOLL);
    for yes in [true, true, false] {
        answer(&mut engine, yes);
    }
    choose(&mut engine, CastModeKind::Modes(0b110));
    at(&mut engine, bear);
    let ability = engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .and_then(|&id| engine.state().object(id))
        .and_then(|object| object.ability)
        .expect("the ability is on the stack");
    assert_eq!((ability.source, ability.index), (toll, 2));
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 30);
    let counters = &engine.state().object(bear).expect("it stays").counters;
    assert_eq!(counters.get(CounterKind::P1P1), 1);
    assert_eq!(life(&engine, them()), 20);
}

#[test]
fn it_outlives_the_permanent_it_is_printed_on() {
    let mut engine = table([Seat::with(&[RITE]), Seat::with(&[BEAR])]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    tap(&mut engine, RITE);
    assert_eq!(
        offered(&mut engine),
        [CastModeKind::Mode(0), CastModeKind::Mode(1)]
    );
    assert!(objects(&engine, ZoneLocation::Battlefield, RITE).is_empty());
    choose(&mut engine, CastModeKind::Mode(1));
    at(&mut engine, bear);
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, BEAR).is_empty());
    assert_eq!(life(&engine, me()), 20);
}

#[test]
fn it_keeps_the_card_that_was_moved_and_needs_one() {
    for exile in [true, false] {
        let mut engine = table([Seat::with(&[TOMB, DEAD]), Seat::with(&[BEAR])]);
        let dead = the(&engine, ZoneLocation::Battlefield, DEAD);
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        engine
            .state
            .move_object(
                dead,
                ZoneLocation::Graveyard(me()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
        tap(&mut engine, TOMB);
        walk_until(&mut engine, |e| {
            matches!(
                e.pending(),
                Pending::ChooseTargets { .. } | Pending::YesNo { .. }
            )
        });
        if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
            at(&mut engine, dead);
        }
        answer(&mut engine, exile);
        if exile {
            choose(&mut engine, CastModeKind::Mode(1));
            at(&mut engine, bear);
        } else {
            assert!(offered(&mut engine).is_empty(), "nothing was exiled");
        }
        settle(&mut engine, me());
        assert_eq!(
            objects(&engine, ZoneLocation::Battlefield, BEAR).len(),
            usize::from(!exile),
            "four damage for a mana value of four"
        );
    }
}

/// An ability with an event of its own after the one that would make it
/// trigger waits for that event.
#[test]
fn an_ability_that_is_no_reflexive_one_does_not_trigger_like_one() {
    static ASTRAY: &[AbilityDef] = &[
        TAP,
        triggered!(
            TAPPED,
            &[
                Effect::SacrificeSelf,
                when(ReflexiveWhen::Event(ReflexiveEvent::Sacrificed(
                    &Filter::Any
                ))),
            ]
        ),
        triggered!(Trigger::Attacks(&Filter::This), &[Effect::gain_life(100)]),
    ];
    let relic = card(
        RITE,
        face("Test device", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        ASTRAY,
    );
    let mut engine = bench_now(99_811, vec![relic], [Seat::with(&[RITE]), Seat::default()]);
    to_main(&mut engine, me());
    tap(&mut engine, RITE);
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, RITE).is_empty());
    assert_eq!(life(&engine, me()), 20);
}
