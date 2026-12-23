//! "Deals 5 or more damage" and "for each card less than two a player draws
//! this way".

use super::*;
use baylee_cards_dsl::{
    Amount, Condition, CounterKind, Filter, NumberChoiceKind, PlayerRel, ReplacementRule,
    TargetSpec, ThisWay, Trigger, activated, triggered,
};

const TALLY: u32 = 99_860;
const PACT: u32 = 99_861;
const DREDGER: u32 = 99_862;

const EVERYONE_DRAWS: Effect = Effect::ForEachPlayer {
    players: PlayerRel::EachPlayer,
    effects: &[Effect::ChooseNumberEx {
        chooser: PlayerRel::EventPlayer,
        min: Amount::Fixed(0),
        max: Amount::Fixed(2),
        prompt: NumberChoiceKind::Choice,
        pay_cost: None,
        then: &[Effect::DrawCardsFor {
            amount: Amount::ResolutionChosenNumber,
            who: PlayerRel::EventPlayer,
        }],
    }],
};

const LIFE_FOR_THE_REST: Effect = Effect::ForEachPlayer {
    players: PlayerRel::EachPlayer,
    effects: &[Effect::GainLifeFor {
        amount: Amount::Times {
            base: &Amount::ConstantMinus {
                constant: 2,
                subtract: &Amount::ThisWayBy {
                    what: ThisWay::Drawn,
                    who: PlayerRel::EventPlayer,
                },
            },
            factor: 2,
        },
        who: PlayerRel::EventPlayer,
    }],
};

const fn sting(amount: u32) -> Effect {
    Effect::DealDamage {
        amount: Amount::Fixed(amount),
        target: TargetSpec::Player(PlayerRel::EachOpponent),
    }
}

/// "Whenever a source you control deals 5 or more damage to a player, put a
/// charge counter on this."
static TALLIES: &[AbilityDef] = &[
    triggered!(
        Trigger::DealsDamageToPlayer {
            source: &Filter::ControlledByYou,
            player: PlayerRel::EachPlayer,
        },
        &[Effect::AddCounterSource {
            kind: CounterKind::Charge,
            amount: Amount::Fixed(1),
        }],
        condition = Some(Condition::TriggerOnly(&Condition::AmountAtLeast(
            Amount::EventAmount,
            5
        )))
    ),
    activated!(Cost::FREE, &[sting(4)]),
    activated!(Cost::FREE, &[sting(5)]),
];
static PACTS: &[AbilityDef] = &[activated!(Cost::FREE, &[EVERYONE_DRAWS, LIFE_FOR_THE_REST])];
static DREDGERS: &[AbilityDef] = &[
    AbilityDef::Replacement(ReplacementRule::Dredge(2)),
    activated!(Cost::FREE, &[Effect::SacrificeSelf]),
];

fn board(seed: u64, mine: &[u32]) -> Bench {
    let none = KeywordSet::EMPTY;
    let cards = vec![
        card(
            TALLY,
            face("Tally", "{0}", TypeSet::ARTIFACT),
            none,
            TALLIES,
        ),
        card(PACT, face("Pact", "{0}", TypeSet::ARTIFACT), none, PACTS),
        card(
            DREDGER,
            creature_face("Dredger", "{0}", 1, 1),
            none,
            DREDGERS,
        ),
    ];
    let mut engine = bench(seed, cards, [Seat::with(mine), Seat::with(&[])]);
    to_main(&mut engine, me());
    engine
}

fn use_ability(engine: &mut Bench, index: u32, ability: u32) {
    let source = the(engine, ZoneLocation::Battlefield, index);
    activate(engine, me(), source, ability);
}

#[test]
fn only_five_or_more_damage_is_counted() {
    let mut engine = board(820, &[TALLY]);
    let tally = the(&engine, ZoneLocation::Battlefield, TALLY);
    let marks = |engine: &Bench| {
        let object = engine.state().object(tally).expect("still there");
        object.counters.get(CounterKind::Charge)
    };
    use_ability(&mut engine, TALLY, 1);
    settle(&mut engine, me());
    assert_eq!(marks(&engine), 0, "four is less");
    use_ability(&mut engine, TALLY, 2);
    settle(&mut engine, me());
    assert_eq!(marks(&engine), 1);
    assert_eq!(life(&engine, them()), 11);
}

/// Each player in turn order; what a player chose to draw but did not draw
/// counts as not drawn.
#[test]
fn life_for_each_card_not_drawn() {
    let answer = |engine: &mut Bench, who, number| {
        walk_until(
            engine,
            |e| matches!(e.pending(), Pending::ChooseNumber { player, .. } if *player == who),
        );
        engine
            .apply(who, PlayerAction::ChooseNumber(number))
            .expect("up to two");
    };
    let mut engine = board(821, &[PACT]);
    use_ability(&mut engine, PACT, 0);
    answer(&mut engine, me(), 2);
    answer(&mut engine, them(), 1);
    settle(&mut engine, me());
    assert_eq!((life(&engine, me()), life(&engine, them())), (20, 22));

    let mut engine = board(822, &[PACT, DREDGER]);
    let dredger = the(&engine, ZoneLocation::Battlefield, DREDGER);
    activate(&mut engine, me(), dredger, 1);
    settle(&mut engine, me());
    use_ability(&mut engine, PACT, 0);
    answer(&mut engine, me(), 2);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![dredger],
            },
        )
        .expect("dredge");
    answer(&mut engine, them(), 0);
    settle(&mut engine, me());
    assert_eq!((life(&engine, me()), life(&engine, them())), (22, 24));
}
