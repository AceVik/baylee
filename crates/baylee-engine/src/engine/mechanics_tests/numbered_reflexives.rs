//! Reflexive triggers that keep a number (`ReflexiveWhen::Number`): a price
//! paid any number of times (`Effect::PayAnyNumberOfTimes`), a die roll,
//! excess damage; and cards that must all have been milled.

use super::*;
use baylee_cards_dsl::{
    Amount, Condition, Filter, PlayerRel, ReflexiveWhen, TargetSpec, ThisWay, TriggerRemember,
};

const DEVICE: u32 = 99_790;
const BEAR: u32 = 99_791;

const THAT_MANY: &[Effect] = &[Effect::GainLife {
    amount: Amount::EventAmount,
}];

const fn when(number: Amount) -> Effect {
    Effect::ReflexiveTrigger {
        when: ReflexiveWhen::Number(number),
        once: true,
        condition: None,
        targets: None,
        remember: TriggerRemember::None,
        effects: THAT_MANY,
    }
}

static DEVICES: &[AbilityDef] = &[
    free(
        &[Effect::PayAnyNumberOfTimes {
            cost: baylee_core::mana!("{1}{G}"),
            most: None,
            then: &[when(Amount::ResolutionChosenNumber)],
        }],
        None,
    ),
    free(
        &[Effect::PayAnyNumberOfTimes {
            cost: baylee_core::mana!("{G}"),
            most: Some(3),
            then: &[when(Amount::ResolutionChosenNumber)],
        }],
        None,
    ),
    free(
        &[
            Effect::RollDice {
                count: Amount::Fixed(1),
                sides: 20,
                modifier: 0,
            },
            when(Amount::LastDieRoll),
        ],
        None,
    ),
    free(
        &[
            Effect::DealDamage {
                amount: Amount::Fixed(7),
                target: TargetSpec::Object(&Filter::CREATURE),
            },
            when(Amount::ThisWay(ThisWay::ExcessDamage)),
        ],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
    free(
        &[
            Effect::Mill {
                amount: Amount::Fixed(4),
                target: PlayerRel::You,
            },
            when(Amount::IfCondition {
                condition: &Condition::AmountAtLeast(
                    Amount::ThisWay(ThisWay::Milled(&Filter::Any)),
                    4,
                ),
                then: &Amount::Fixed(4),
                otherwise: &Amount::Fixed(0),
            }),
        ],
        None,
    ),
];

fn table(seed: u64, size: i16) -> (Bench, ObjectId) {
    let mut engine = bench_now(
        seed,
        vec![
            card(
                DEVICE,
                face("Test device", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                DEVICES,
            ),
            card(
                BEAR,
                creature_face("Test body", "{0}", size, size),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [Seat::with(&[DEVICE, BEAR]), Seat::default()],
    );
    to_main(&mut engine, me());
    let device = the(&engine, ZoneLocation::Battlefield, DEVICE);
    (engine, device)
}

fn float(engine: &mut Bench, green: u32) {
    engine.state.players[usize::from(me().get())]
        .mana_pool
        .add(baylee_core::mana::ManaColor::Green, green);
}

/// Answers the offered price with `answers` one after another, and gives the
/// hash of the state at each question.
fn pay(engine: &mut Bench, answers: &[bool]) -> Vec<u64> {
    let mut asked = Vec::new();
    for &answer in answers {
        walk_until(engine, |e| matches!(e.pending(), Pending::YesNo { .. }));
        asked.push(engine.snapshot_hash());
        engine
            .apply(me(), PlayerAction::YesNo(answer))
            .unwrap_or_else(|error| panic!("{error:?} for {:?}", engine.pending()));
    }
    settle(engine, me());
    asked
}

#[test]
fn a_price_paid_any_number_of_times_counts_the_payments() {
    for (answers, paid) in [
        (&[false][..], 0),
        (&[true, false], 1),
        (&[true, true, true, false], 3),
    ] {
        let (mut engine, device) = table(99_790, 2);
        float(&mut engine, 6);
        activate(&mut engine, me(), device, 0);
        let asked = pay(&mut engine, answers);
        assert_eq!(life(&engine, me()), 20 + paid, "{answers:?}");
        let mut different = asked.clone();
        different.sort_unstable();
        different.dedup();
        assert_eq!(
            different.len(),
            asked.len(),
            "each question is another state"
        );
        let left = engine.state().players[0]
            .mana_pool
            .get(baylee_core::mana::ManaColor::Green);
        assert_eq!(i32::try_from(left).expect("little mana"), 6 - 2 * paid);
    }
}

#[test]
fn up_to_three_times_is_not_offered_a_fourth_time() {
    let (mut engine, device) = table(99_791, 2);
    float(&mut engine, 6);
    activate(&mut engine, me(), device, 1);
    pay(&mut engine, &[true, true, true]);
    assert!(matches!(engine.pending(), Pending::Priority { .. }));
    assert_eq!(life(&engine, me()), 23);
}

#[test]
fn the_result_of_a_roll_goes_with_the_trigger() {
    let (mut engine, device) = table(99_792, 2);
    activate(&mut engine, me(), device, 2);
    settle(&mut engine, me());
    let rolled = engine
        .journal()
        .entries()
        .iter()
        .find_map(|entry| match entry.event {
            crate::event::GameEvent::DiceRolled { result, .. } => Some(result),
            _ => None,
        })
        .expect("a die was rolled");
    assert_eq!(
        life(&engine, me()),
        20 + i32::try_from(rolled).expect("a d20")
    );
}

#[test]
fn excess_damage_sets_it_off_and_exact_damage_does_not() {
    for (size, excess) in [(2, 5), (7, 0), (9, 0)] {
        let (mut engine, device) = table(99_793, size);
        let body = the(&engine, ZoneLocation::Battlefield, BEAR);
        activate(&mut engine, me(), device, 3);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![body],
                    players: vec![],
                },
            )
            .expect("a legal target");
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 20 + excess, "a body of {size}");
    }
}

#[test]
fn milling_fewer_than_all_four_is_not_milling_four() {
    let (mut engine, device) = table(99_794, 2);
    activate(&mut engine, me(), device, 4);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 24);
    let library: Vec<_> = engine
        .state()
        .zones
        .list(ZoneLocation::Library(me()))
        .to_vec();
    for &card in &library[3..] {
        engine
            .state
            .move_object(
                card,
                ZoneLocation::Exile(me()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("a card can be exiled");
    }
    activate(&mut engine, me(), device, 4);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 24, "three were left");
}
