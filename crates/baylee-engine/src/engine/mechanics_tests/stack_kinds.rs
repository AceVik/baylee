//! A target on the stack that is an ability or some kind of spell
//! (`Filter::AbilityFrom`), and a reflexive trigger's target the player of the
//! event controls.

use super::*;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::prelude::{activated, spell, triggered};
use baylee_cards_dsl::{
    Amount, Filter, PlayerRel, ReflexiveWhen, TargetSpec, Trigger, TriggerRemember, ZoneSel,
};

const DENIER: u32 = 99_780;
const TELLER: u32 = 99_781;
const SPELL: u32 = 99_782;
const BEAST: u32 = 99_783;
const STRIKER: u32 = 99_784;
const BODY: u32 = 99_785;

const ACTIVATED: Filter = Filter::ActivatedAbilityFrom(&Filter::Any);
/// "Target activated ability, triggered ability, or creature spell".
const ANY_KIND: TargetSpec = TargetSpec::SpellOrAbility(&Filter::Or(&[
    Filter::AbilityFrom(&Filter::Any),
    Filter::And(&[
        Filter::Not(&Filter::AbilityFrom(&Filter::Any)),
        Filter::CREATURE,
    ]),
]));
/// "Target triggered ability or noncreature spell".
const TRIGGERED: TargetSpec = TargetSpec::SpellOrAbility(&Filter::Or(&[
    Filter::And(&[Filter::AbilityFrom(&Filter::Any), Filter::Not(&ACTIVATED)]),
    Filter::And(&[
        Filter::Not(&Filter::AbilityFrom(&Filter::Any)),
        Filter::Not(&Filter::CREATURE),
    ]),
]));

const GAIN: &[Effect] = &[Effect::gain_life(1)];

fn body() -> &'static CardDef {
    card(
        BODY,
        creature_face("Kinds Body", "{0}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    )
}

fn board<const N: usize>(seed: u64, seats: [Seat; N]) -> Bench {
    static DENY: &[AbilityDef] = &[
        free(
            &[Effect::CounterTargetSpellOrAbility],
            Some(TargetReq::one(ANY_KIND)),
        ),
        free(
            &[Effect::CounterTargetSpellOrAbility],
            Some(TargetReq::one(TRIGGERED)),
        ),
    ];
    static TELL: &[AbilityDef] = &[free(GAIN, None), triggered!(Trigger::ETB, GAIN)];
    static ZAP: &[AbilityDef] = &[spell!(GAIN)];
    static STRIKE: &[AbilityDef] = &[triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::This),
        &[Effect::ReflexiveTrigger {
            when: ReflexiveWhen::Always,
            once: true,
            condition: None,
            targets: Some(TargetReq::one(TargetSpec::ObjectOfEventPlayer(
                &Filter::CREATURE
            ))),
            remember: TriggerRemember::EventObject,
            effects: &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
        }]
    )];
    let creature = |index, name, abilities| {
        card(
            index,
            creature_face(name, "{0}", 2, 2),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let cards = vec![
        creature(DENIER, "Kinds Denier", DENY),
        creature(TELLER, "Kinds Teller", TELL),
        creature(BEAST, "Kinds Beast", &[]),
        creature(STRIKER, "Kinds Striker", STRIKE),
        body(),
        card(
            SPELL,
            face("Kinds Zap", "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            ZAP,
        ),
    ];
    let mut engine = bench(seed, cards, seats);
    to_main(&mut engine, me());
    engine
}

/// What each of the denier's two abilities may be aimed at now.
fn offered(engine: &Bench) -> [bool; 2] {
    let source = the(engine, ZoneLocation::Battlefield, DENIER);
    let (_, legal) = offer(engine);
    [0, 1].map(|index| legal.abilities.contains(&(source, index)))
}

fn cast(engine: &mut Bench, index: u32) {
    let held = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card: held })
        .expect("the spell is offered");
}

/// An ability has no type of a spell to be known by: a noncreature spell is
/// a spell, and an ability of a creature is no creature spell.
#[test]
fn an_ability_is_told_from_a_spell() {
    let seats = || {
        [
            Seat::with(&[DENIER, TELLER]).holding(&[SPELL, BEAST, TELLER]),
            Seat::with(&[]),
        ]
    };
    let mut engine = board(7800, seats());
    let teller = the(&engine, ZoneLocation::Battlefield, TELLER);
    assert_eq!(offered(&engine), [false, false], "nothing on the stack");
    activate(&mut engine, me(), teller, 0);
    assert_eq!(offered(&engine), [true, false], "an activated ability");

    let mut engine = board(7800, seats());
    cast(&mut engine, SPELL);
    assert_eq!(offered(&engine), [false, true], "a noncreature spell");

    let mut engine = board(7800, seats());
    cast(&mut engine, BEAST);
    assert_eq!(offered(&engine), [true, false], "a creature spell");

    let mut engine = board(7800, seats());
    cast(&mut engine, TELLER);
    walk_until(&mut engine, |e| {
        objects(e, ZoneLocation::Battlefield, TELLER).len() == 2
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    assert_eq!(offered(&engine), [true, true], "a triggered ability");
    let ability = engine.state().zones.list(ZoneLocation::Stack)[0];
    let source = the(&engine, ZoneLocation::Battlefield, DENIER);
    let before = life(&engine, me());
    activate(&mut engine, me(), source, 1);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![ability],
                players: vec![],
            },
        )
        .expect("a legal target");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before, "the ability is countered");
}

/// "When you do, destroy target creature that player controls": the damaged
/// player's creatures alone, although nothing is left of the event but whom
/// it was about.
#[test]
fn a_reflexive_trigger_knows_the_damaged_player() {
    let third = PlayerId::new(2);
    for damaged in [them(), third] {
        let mut engine = board(
            7801,
            [
                Seat::with(&[STRIKER, BODY]),
                Seat::with(&[BODY]),
                Seat::with(&[BODY]),
            ],
        );
        let attacker = the(&engine, ZoneLocation::Battlefield, STRIKER);
        let theirs = *objects(&engine, ZoneLocation::Battlefield, BODY)
            .iter()
            .find(|id| engine.state().object(**id).unwrap().controller == damaged)
            .unwrap();
        walk_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
        );
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: vec![(attacker, baylee_core::ids::Defender::Player(damaged))],
                },
            )
            .expect("the attack is legal");
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
            unreachable!("walked to it")
        };
        assert_eq!(options, vec![theirs]);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![theirs],
                    players: vec![],
                },
            )
            .expect("a legal target");
        settle(&mut engine, me());
        assert_eq!(objects(&engine, ZoneLocation::Battlefield, BODY).len(), 2);
    }
}

/// "Any number of target opponents. … where X is the number of creatures
/// those opponents control": one number for all of them.
#[test]
fn a_count_adds_up_the_creatures_of_all_named_players() {
    static CALL: &[AbilityDef] = &[free(
        &[Effect::GainLife {
            amount: Amount::CountOf {
                filter: &Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::Chosen)]),
                zone: ZoneSel::Battlefield,
            },
        }],
        Some(TargetReq::up_to(TargetSpec::AnyOpponent, 255)),
    )];
    let third = PlayerId::new(2);
    for (named, gained) in [(vec![them(), third], 3), (vec![third], 2), (vec![], 0)] {
        let caller = card(
            BEAST,
            creature_face("Kinds Caller", "{0}", 2, 2),
            KeywordSet::EMPTY,
            CALL,
        );
        let mut engine = bench(
            7802,
            vec![caller, body()],
            [
                Seat::with(&[BEAST, BODY]),
                Seat::with(&[BODY]),
                Seat::with(&[BODY, BODY]),
            ],
        );
        to_main(&mut engine, me());
        let source = the(&engine, ZoneLocation::Battlefield, BEAST);
        let before = life(&engine, me());
        activate(&mut engine, me(), source, 0);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: named.clone(),
                },
            )
            .expect("any number of opponents");
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()) - before, gained, "{named:?}");
    }
}

/// "And 1 damage to up to one target creature that player or that
/// planeswalker's controller controls": what the second target may be is
/// decided by the first.
#[test]
fn an_activated_abilitys_second_target_belongs_to_the_firsts_player() {
    const HIT: Effect = Effect::DealDamage {
        amount: Amount::Fixed(1),
        target: TargetSpec::AnyTarget,
    };
    static SOUL: &[AbilityDef] = &[activated!(
        Cost::FREE,
        &[HIT, Effect::WithSecondTarget(&[HIT])],
        targets = Some(TargetReq::one(TargetSpec::PlayerOrObject(
            &Filter::PLANESWALKER
        ))),
        second_targets = Some(TargetReq::up_to(
            TargetSpec::ObjectOfFirstTargetsPlayer(&Filter::CREATURE),
            1
        ))
    )];
    let third = PlayerId::new(2);
    let cards = || {
        let mut walker = face("Kinds Walker", "{0}", TypeSet::PLANESWALKER);
        walker.loyalty = Some(3);
        vec![
            card(
                BEAST,
                creature_face("Kinds Soul", "{0}", 2, 2),
                KeywordSet::EMPTY,
                SOUL,
            ),
            card(TELLER, walker, KeywordSet::EMPTY, &[]),
            body(),
        ]
    };
    for at_walker in [false, true] {
        let mut engine = bench(
            7803,
            cards(),
            [
                Seat::with(&[BEAST]),
                Seat::with(&[BODY]),
                Seat::with(&[BODY, TELLER]),
            ],
        );
        to_main(&mut engine, me());
        let source = the(&engine, ZoneLocation::Battlefield, BEAST);
        let target = the(&engine, ZoneLocation::Battlefield, TELLER);
        let theirs = *objects(&engine, ZoneLocation::Battlefield, BODY)
            .iter()
            .find(|id| engine.state().object(**id).unwrap().controller == third)
            .unwrap();
        activate(&mut engine, me(), source, 0);
        let (at_objects, at_players) = if at_walker {
            (vec![target], vec![])
        } else {
            (vec![], vec![third])
        };
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: at_objects,
                    players: at_players,
                },
            )
            .expect("a legal first target");
        let Pending::ChooseTargets { options, min, .. } = engine.pending().clone() else {
            panic!("the second target is asked, not {:?}", engine.pending())
        };
        assert_eq!((options, min), (vec![theirs], 0), "walker: {at_walker}");
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![theirs],
                    players: vec![],
                },
            )
            .expect("a legal second target");
        settle(&mut engine, me());
        assert_eq!(engine.state().object(theirs).unwrap().damage, 1);
    }
}

/// "Copy target triggered ability you control", "copy target activated or
/// triggered ability from an artifact source": what kind it is, and what its
/// source is or was as it left (CR 113.7a).
#[test]
fn an_ability_is_aimed_at_by_its_kind_and_its_source() {
    const RELIC: u32 = 99_786;
    static COPY: &[AbilityDef] = &[
        free(
            &[Effect::CopyTargetAbility],
            Some(TargetReq::one(TargetSpec::AbilityOnStack(&Filter::And(&[
                Filter::ControlledByYou,
                Filter::Not(&ACTIVATED),
            ])))),
        ),
        free(
            &[Effect::CopyTargetAbility],
            Some(TargetReq::one(TargetSpec::AbilityOnStack(
                &Filter::AbilityFrom(&Filter::ARTIFACT),
            ))),
        ),
    ];
    static TELL: &[AbilityDef] = &[free(GAIN, None), triggered!(Trigger::ETB, GAIN)];
    static SPEND: &[AbilityDef] = &[super::paid(
        baylee_cards_dsl::cost!(SacrificeSelf),
        GAIN,
        None,
    )];
    let start = || {
        let creature = |index, name, abilities| {
            card(
                index,
                creature_face(name, "{0}", 2, 2),
                KeywordSet::EMPTY,
                abilities,
            )
        };
        let cards = vec![
            creature(DENIER, "Kinds Copier", COPY),
            creature(TELLER, "Kinds Teller", TELL),
            card(
                RELIC,
                face("Kinds Relic", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                SPEND,
            ),
        ];
        let seats = [
            Seat::with(&[DENIER, TELLER, RELIC]).holding(&[TELLER]),
            Seat::with(&[]),
        ];
        let mut engine = bench(7804, cards, seats);
        to_main(&mut engine, me());
        engine
    };
    let copied = |engine: &mut Bench, index: u32| {
        let ability = engine.state().zones.list(ZoneLocation::Stack)[0];
        let source = the(engine, ZoneLocation::Battlefield, DENIER);
        let before = life(engine, me());
        activate(engine, me(), source, index);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![ability],
                    players: vec![],
                },
            )
            .expect("a legal target");
        settle(engine, me());
        life(engine, me()) - before
    };

    let mut engine = start();
    let teller = the(&engine, ZoneLocation::Battlefield, TELLER);
    activate(&mut engine, me(), teller, 0);
    assert_eq!(
        offered(&engine),
        [false, false],
        "a creature's activated one"
    );

    let mut engine = start();
    cast(&mut engine, TELLER);
    walk_until(&mut engine, |e| {
        objects(e, ZoneLocation::Battlefield, TELLER).len() == 2
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    assert_eq!(
        offered(&engine),
        [true, false],
        "a creature's triggered one"
    );
    assert_eq!(copied(&mut engine, 0), 2);

    let mut engine = start();
    let relic = the(&engine, ZoneLocation::Battlefield, RELIC);
    activate(&mut engine, me(), relic, 0);
    assert_eq!(offered(&engine), [false, true], "the artifact it was");
    assert_eq!(copied(&mut engine, 1), 2);
}
