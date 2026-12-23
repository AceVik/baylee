//! Counters distributed among permanents nobody targeted, chosen as the
//! effect is applied (`Effect::DistributeCounters`, CR 608.2d).

use super::*;
use crate::choice::NumberPrompt;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::prelude::{spell, triggered};
use baylee_cards_dsl::{
    Amount, CounterKind, EnterModifier, FaceDef, Filter, PlayerRel, Recipients, TargetSpec, Trigger,
};

const SOURCE: u32 = 99_740;
const BODY: u32 = 99_741;
const RIG: u32 = 99_742;

const MINE: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]);

const fn share(among: Recipients, amount: Amount) -> Effect {
    Effect::DistributeCounters {
        among,
        kind: CounterKind::P1P1,
        amount,
    }
}

/// "{0}: Return target permanent to its owner's hand" and "{0}: Destroy
/// target permanent".
fn rig() -> &'static CardDef {
    static ABILITIES: &[AbilityDef] = &[
        free(
            &[Effect::bounce(TargetSpec::Object(&Filter::Any))],
            Some(TargetReq::one(TargetSpec::Object(&Filter::Any))),
        ),
        free(
            &[Effect::Destroy {
                target: TargetSpec::Object(&Filter::Any),
                no_regen: false,
            }],
            Some(TargetReq::one(TargetSpec::Object(&Filter::Any))),
        ),
    ];
    card(
        RIG,
        face("Share Rig", "{0}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        ABILITIES,
    )
}

fn board<const N: usize>(seed: u64, source: &'static CardDef, seats: [Seat; N]) -> Bench {
    let cards = vec![
        source,
        rig(),
        card(
            BODY,
            creature_face("Share Body", "{1}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench(seed, cards, seats);
    to_main(&mut engine, me());
    engine
}

fn instant(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        SOURCE,
        face("Share Spell", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn cast(engine: &mut Bench) {
    let held = the(engine, ZoneLocation::Hand(me()), SOURCE);
    engine
        .apply(me(), PlayerAction::CastSpell { card: held })
        .expect("the spell is offered");
}

/// Goes on to the question who gets some; its options and bounds.
#[track_caller]
fn asked(engine: &mut Bench) -> (Vec<ObjectId>, u8, u8) {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending()
    else {
        unreachable!("walked to it")
    };
    assert_eq!(*player, me());
    (options.clone(), *min, *max)
}

fn choose(engine: &mut Bench, among: &[ObjectId]) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: among.to_vec(),
            },
        )
        .expect("within the question");
}

/// The counters on `id`.
fn grown(engine: &Bench, id: ObjectId) -> u16 {
    engine
        .state()
        .object(id)
        .map_or(0, |object| object.counters.get(CounterKind::P1P1))
}

/// "Distribute five +1/+1 counters among creatures you control": somebody
/// gets them, each chosen one at least one, the last one what is left.
#[test]
fn each_chosen_permanent_gets_its_share() {
    static ABILITIES: &[AbilityDef] = &[spell!(&[share(Recipients::Of(&MINE), Amount::Fixed(5))])];
    let mut engine = board(
        7601,
        instant(ABILITIES),
        [
            Seat::with(&[BODY, BODY, BODY]).holding(&[SOURCE]),
            Seat::with(&[BODY]),
        ],
    );
    let theirs = objects(&engine, ZoneLocation::Battlefield, BODY)
        .into_iter()
        .find(|&id| engine.state().object(id).expect("there").controller == them())
        .expect("one of theirs");
    cast(&mut engine);
    let (options, min, max) = asked(&mut engine);
    assert_eq!((options.len(), min, max), (3, 1, 3));
    assert!(!options.contains(&theirs));
    assert!(
        engine
            .apply(me(), PlayerAction::ChooseObjects { objects: vec![] })
            .is_err()
    );
    let (first, second, third) = (options[0], options[1], options[2]);
    choose(&mut engine, &[third, first]);
    let Pending::ChooseNumber {
        player,
        min,
        max,
        reason,
    } = engine.pending()
    else {
        panic!("a share, not {:?}", engine.pending())
    };
    assert_eq!((*player, *min, *max), (me(), 1, 4));
    assert!(matches!(
        reason,
        NumberPrompt::DivideCounters {
            kind: CounterKind::P1P1,
            index: 0,
            of: 2,
            left: 5,
            ..
        }
    ));
    let NumberPrompt::DivideCounters {
        target: crate::choice::TargetRef::Object(asked_for),
        ..
    } = *reason
    else {
        panic!("a share of a permanent")
    };
    let asked_for = asked_for.object;
    for refused in [0, 5] {
        assert!(
            engine
                .apply(me(), PlayerAction::ChooseNumber(refused))
                .is_err()
        );
    }
    // Nothing is put before every share is known.
    assert_eq!(grown(&engine, asked_for), 0);
    engine
        .apply(me(), PlayerAction::ChooseNumber(4))
        .expect("four and one");
    settle(&mut engine, me());
    let other = if asked_for == first { third } else { first };
    assert_eq!(
        [asked_for, other, second, theirs].map(|id| grown(&engine, id)),
        [4, 1, 0, 0]
    );
}

/// "Among any number of creatures you control" may be none of them (CR
/// 107.1c), though there is one; "among creatures you control" is the only
/// one there is without a question. No counter to distribute asks nothing.
#[test]
fn any_number_of_them_may_be_none() {
    static ANY: &[AbilityDef] = &[spell!(&[
        share(Recipients::AnyNumberOf(&MINE), Amount::Fixed(3)),
        Effect::gain_life(1),
    ])];
    static SOME: &[AbilityDef] = &[spell!(&[
        share(Recipients::Of(&MINE), Amount::Fixed(3)),
        Effect::gain_life(1),
    ])];
    static NOTHING: &[AbilityDef] = &[spell!(&[
        share(Recipients::AnyNumberOf(&MINE), Amount::Fixed(0)),
        Effect::gain_life(1),
    ])];
    let seats = || {
        [
            Seat::with(&[BODY]).holding(&[SOURCE]),
            Seat::with(&[BODY, BODY]),
        ]
    };
    for (taken, counters) in [(false, 0), (true, 3)] {
        let mut engine = board(7602, instant(ANY), seats());
        let before = life(&engine, me());
        cast(&mut engine);
        let (options, min, max) = asked(&mut engine);
        assert_eq!((options.len(), min, max), (1, 0, 1));
        choose(&mut engine, if taken { &options } else { &[] });
        settle(&mut engine, me());
        assert_eq!(grown(&engine, options[0]), counters);
        assert_eq!(life(&engine, me()), before + 1);
    }
    for (abilities, counters) in [(SOME, 3), (NOTHING, 0)] {
        let mut engine = board(7603, instant(abilities), seats());
        let before = life(&engine, me());
        let mine = objects(&engine, ZoneLocation::Battlefield, BODY)
            .into_iter()
            .find(|&id| engine.state().object(id).expect("there").controller == me())
            .expect("one of mine");
        cast(&mut engine);
        walk_until(&mut engine, |e| {
            assert!(!matches!(
                e.pending(),
                Pending::ChooseCards { .. } | Pending::ChooseNumber { .. }
            ));
            life(e, me()) == before + 1
        });
        assert_eq!(grown(&engine, mine), counters);
    }
}

/// "When this enters, distribute three +1/+1 counters among it and any number
/// of creatures an opponent controls": while it is there somebody gets them,
/// it or others; once it is gone, any number of the others may be none.
#[test]
fn the_source_is_one_of_them_while_it_is_there() {
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[share(
            Recipients::ThisAndAnyNumberOf(&Filter::OPPONENT_CREATURE),
            Amount::Fixed(3)
        )]
    )];
    for gone in [false, true] {
        let mut engine = board(
            7604,
            card(
                SOURCE,
                creature_face("Share Source", "{0}", 1, 1),
                KeywordSet::EMPTY,
                ABILITIES,
            ),
            [
                Seat::with(&[RIG, BODY]).holding(&[SOURCE]),
                Seat::with(&[BODY]),
            ],
        );
        cast(&mut engine);
        walk_until(&mut engine, |e| {
            !objects(e, ZoneLocation::Battlefield, SOURCE).is_empty()
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
        });
        let source = the(&engine, ZoneLocation::Battlefield, SOURCE);
        assert_eq!(triggered(&engine, source), 1);
        if gone {
            let rig = the(&engine, ZoneLocation::Battlefield, RIG);
            activate(&mut engine, me(), rig, 0);
            walk_until(&mut engine, |e| {
                matches!(e.pending(), Pending::ChooseTargets { .. })
            });
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseTargets {
                        objects: vec![source],
                        players: vec![],
                    },
                )
                .expect("it is a permanent");
        }
        let (options, min, _) = asked(&mut engine);
        assert_eq!(options.contains(&source), !gone);
        assert_eq!((options.len(), min), if gone { (1, 0) } else { (2, 1) });
        let theirs = *options.iter().find(|&&id| id != source).expect("theirs");
        choose(&mut engine, &[theirs]);
        settle(&mut engine, me());
        assert_eq!(grown(&engine, theirs), 3);
        assert_eq!(grown(&engine, source), 0);
    }
}

/// "When this dies, distribute that many +1/+1 counters among any number of
/// creatures target player controls": the counters it last had, among what
/// the targeted player controls as the ability resolves.
#[test]
fn a_dead_permanents_counters_go_to_the_targeted_players_creatures() {
    static THEIRS: Filter =
        Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::Chosen)]);
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::Dies(&Filter::This),
        &[share(
            Recipients::AnyNumberOf(&THEIRS),
            Amount::CountersOnSource(CounterKind::P1P1)
        )],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    )];
    let source = card(
        SOURCE,
        FaceDef {
            enter_modifiers: &[EnterModifier::WithCounters {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(2),
            }],
            ..creature_face("Share Hydra", "{0}", 1, 1)
        },
        KeywordSet::EMPTY,
        ABILITIES,
    );
    let mut engine = board(
        7605,
        source,
        [
            Seat::with(&[RIG, BODY]).holding(&[SOURCE]),
            Seat::with(&[BODY, BODY]),
        ],
    );
    cast(&mut engine);
    settle(&mut engine, me());
    let source = the(&engine, ZoneLocation::Battlefield, SOURCE);
    assert_eq!(grown(&engine, source), 2);
    let rig = the(&engine, ZoneLocation::Battlefield, RIG);
    activate(&mut engine, me(), rig, 1);
    for (objects, players) in [(vec![source], vec![]), (vec![], vec![them()])] {
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        engine
            .apply(me(), PlayerAction::ChooseTargets { objects, players })
            .expect("a legal target");
    }
    let (options, min, max) = asked(&mut engine);
    assert_eq!((options.len(), min, max), (2, 0, 2));
    assert!(
        options
            .iter()
            .all(|&id| { engine.state().object(id).expect("there").controller == them() })
    );
    // Two counters for two of them: nothing is left to choose.
    choose(&mut engine, &options);
    settle(&mut engine, me());
    assert!(options.iter().all(|&id| grown(&engine, id) == 1));
}

/// "Return target permanent …, then distribute four +1/+1 counters among any
/// number of creatures target player controls": the player is the second
/// target, and none of the first one's.
#[test]
fn the_creatures_of_a_second_target_share_too() {
    static THEIRS: Filter =
        Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::Chosen)]);
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[
            Effect::bounce(TargetSpec::Object(&Filter::CREATURE)),
            Effect::WithSecondTarget(&[share(Recipients::AnyNumberOf(&THEIRS), Amount::Fixed(2))]),
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    )];
    let mut engine = board(
        7606,
        instant(ABILITIES),
        [
            Seat::with(&[BODY, BODY]).holding(&[SOURCE]),
            Seat::with(&[BODY, BODY]),
        ],
    );
    let mine = objects(&engine, ZoneLocation::Battlefield, BODY)
        .into_iter()
        .find(|&id| engine.state().object(id).expect("there").controller == me())
        .expect("one of mine");
    cast(&mut engine);
    for (objects, players) in [(vec![mine], vec![]), (vec![], vec![them()])] {
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        engine
            .apply(me(), PlayerAction::ChooseTargets { objects, players })
            .expect("a legal target");
    }
    let (options, min, max) = asked(&mut engine);
    assert_eq!((options.len(), min, max), (2, 0, 2));
    choose(&mut engine, &options);
    settle(&mut engine, me());
    for &id in &options {
        assert_eq!(engine.state().object(id).expect("there").controller, them());
        assert_eq!(grown(&engine, id), 1);
    }
}
