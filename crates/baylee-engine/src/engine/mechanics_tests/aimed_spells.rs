//! What a spell on the stack targets, asked of the spell: "target spell that
//! targets you", "that targets a creature", "that targets only this", and a
//! target changed to a player. With them, what an exchange of control and an
//! amount of energy are followed by.

use super::*;
use crate::choice::YesNoPrompt;
use crate::zone::{Zone, ZoneLocation};
use baylee_cards_dsl::prelude::spell;
use baylee_cards_dsl::{
    Amount, AmountCmp, Condition, Filter, PlayerRel, TargetConstraint, TargetRelation, TargetSpec,
    ThisWay, ZoneSel,
};

const SPELL: u32 = 99_770;
const READER: u32 = 99_771;
const BODY: u32 = 99_772;
const LAPSE: u32 = 99_773;
const TRADER: u32 = 99_774;
const DEAR: u32 = 99_775;

/// The four questions, in the order of the reader's first four abilities.
const ASKED: [TargetSpec; 4] = [
    TargetSpec::Spell(&Filter::TargetsPlayer(PlayerRel::You)),
    TargetSpec::Spell(&Filter::TargetsPlayer(PlayerRel::EachPlayer)),
    TargetSpec::Spell(&Filter::TargetsPermanent(&Filter::CREATURE)),
    TargetSpec::Spell(&Filter::And(&[
        Filter::WithSingleTarget,
        Filter::TargetsPermanent(&Filter::This),
    ])),
];

const fn counter(what: TargetSpec) -> AbilityDef {
    free(&[Effect::CounterTargetSpell], Some(TargetReq::one(what)))
}

/// A creature that asks the four questions, changes the target of a spell
/// that targets only a player to a player, and destroys a creature.
fn reader() -> &'static CardDef {
    static ABILITIES: &[AbilityDef] = &[
        counter(ASKED[0]),
        counter(ASKED[1]),
        counter(ASKED[2]),
        counter(ASKED[3]),
        free(
            &[Effect::ChangeTargetToPlayer],
            Some(TargetReq::one(TargetSpec::Spell(&Filter::And(&[
                Filter::WithSingleTarget,
                Filter::TargetsPlayer(PlayerRel::EachPlayer),
            ])))),
        ),
        free(
            &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
            Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        ),
    ];
    card(
        READER,
        creature_face("Aimed Reader", "{0}", 2, 2),
        KeywordSet::EMPTY,
        ABILITIES,
    )
}

fn board<const N: usize>(seed: u64, seats: [Seat; N]) -> Bench {
    static ZAP: &[AbilityDef] = &[spell!(
        &[Effect::DealDamage {
            amount: Amount::Fixed(1),
            target: TargetSpec::AnyTarget,
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyTarget))
    )];
    static SWAP: &[AbilityDef] = &[spell!(
        &[Effect::RememberTargetsThen {
            then: &[
                Effect::ExchangeControl,
                Effect::IfCondition {
                    condition: Condition::AmountCompare {
                        left: &Amount::CountOf {
                            filter: &Filter::And(&[Filter::IsRemembered, Filter::ControlledByYou]),
                            zone: ZoneSel::Battlefield,
                        },
                        op: AmountCmp::Equal,
                        right: &Amount::Fixed(0),
                    },
                    then: &[Effect::draw(3)],
                    otherwise: &[],
                },
            ],
        }],
        targets = Some(
            TargetReq::exactly(TargetSpec::Object(&Filter::CREATURE), 2).with_constraint(
                TargetConstraint::Related(TargetRelation::DifferentControllers)
            )
        )
    )];
    static TRADE: &[AbilityDef] = &[free(
        &[
            Effect::ExchangeControlOfSourceAndTarget,
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(Amount::ThisWay(ThisWay::ControlChanged), 2),
                then: &[
                    Effect::Energy {
                        who: PlayerRel::You,
                        amount: Amount::Fixed(2),
                    },
                    Effect::MayPayEnergyAmountOr {
                        amount: Amount::TargetCmc,
                        effect: &Effect::RememberTargetsThen {
                            then: &[Effect::SacrificeAll {
                                filter: &Filter::IsRemembered,
                            }],
                        },
                    },
                ],
                otherwise: &[],
            },
        ],
        Some(TargetReq::one(TargetSpec::Object(
            &Filter::OPPONENT_CREATURE,
        ))),
    )];
    let instant = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let cards = vec![
        instant(SPELL, "Aimed Zap", ZAP),
        instant(LAPSE, "Aimed Lapse", SWAP),
        reader(),
        card(
            BODY,
            creature_face("Aimed Body", "{1}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            DEAR,
            creature_face("Aimed Dear", "{3}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            TRADER,
            creature_face("Aimed Trader", "{1}", 2, 2),
            KeywordSet::EMPTY,
            TRADE,
        ),
    ];
    let mut engine = bench(seed, cards, seats);
    to_main(&mut engine, me());
    engine
}

fn aim(engine: &mut Bench, objects: &[ObjectId], players: &[PlayerId]) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: objects.to_vec(),
                players: players.to_vec(),
            },
        )
        .expect("a legal target");
}

fn cast(engine: &mut Bench, index: u32) {
    let held = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card: held })
        .expect("the spell is offered");
}

/// Which of the reader's questions the spell on the stack answers with yes.
fn answered(engine: &Bench) -> Vec<u32> {
    let source = the(engine, ZoneLocation::Battlefield, READER);
    let (_, legal) = offer(engine);
    (0..4)
        .filter(|&index| legal.abilities.contains(&(source, index)))
        .collect()
}

#[test]
fn a_spell_is_known_by_what_it_targets() {
    let seats = || [Seat::with(&[READER]).holding(&[SPELL]), Seat::with(&[BODY])];
    for (seed, wanted) in [
        (0_u64, vec![0, 1]),
        (1, vec![1]),
        (2, vec![2]),
        (3, vec![2, 3]),
    ] {
        let mut engine = board(7700, seats());
        let source = the(&engine, ZoneLocation::Battlefield, READER);
        let body = the(&engine, ZoneLocation::Battlefield, BODY);
        cast(&mut engine, SPELL);
        match seed {
            0 => aim(&mut engine, &[], &[me()]),
            1 => aim(&mut engine, &[], &[them()]),
            2 => aim(&mut engine, &[body], &[]),
            _ => aim(&mut engine, &[source], &[]),
        }
        assert_eq!(answered(&engine), wanted, "aimed as {seed}");
    }
}

/// A creature that has died is no creature the spell targets any more, and
/// neither is a card of its name.
#[test]
fn a_target_that_has_left_is_no_permanent() {
    let mut engine = board(
        7701,
        [Seat::with(&[READER]).holding(&[SPELL]), Seat::with(&[BODY])],
    );
    let source = the(&engine, ZoneLocation::Battlefield, READER);
    let body = the(&engine, ZoneLocation::Battlefield, BODY);
    cast(&mut engine, SPELL);
    aim(&mut engine, &[body], &[]);
    activate(&mut engine, me(), source, 5);
    aim(&mut engine, &[body], &[]);
    walk_until(&mut engine, |e| {
        e.state()
            .object(body)
            .is_none_or(|o| o.zone == Zone::Graveyard)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    assert!(
        !engine.state().zones.stack_is_empty(),
        "the spell is still there"
    );
    assert_eq!(answered(&engine), Vec::<u32>::new());
}

/// The new target is a player, and another one (CR 115.7a).
#[test]
fn a_target_is_changed_to_another_player_alone() {
    let mut engine = board(
        7702,
        [
            Seat::with(&[READER]).holding(&[SPELL]),
            Seat::with(&[BODY]),
            Seat::with(&[]),
        ],
    );
    let source = the(&engine, ZoneLocation::Battlefield, READER);
    let third = PlayerId::new(2);
    cast(&mut engine, SPELL);
    aim(&mut engine, &[], &[them()]);
    let bolt = *engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .unwrap();
    activate(&mut engine, me(), source, 4);
    aim(&mut engine, &[bolt], &[]);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = engine.pending().clone()
    else {
        unreachable!("walked to it")
    };
    assert_eq!((options, player_options), (vec![], vec![me(), third]));
    let before = life(&engine, third);
    aim(&mut engine, &[], &[third]);
    settle(&mut engine, me());
    assert_eq!(life(&engine, third), before - 1);
}

/// "If you control neither creature": asked of the two after the exchange,
/// so a pair of two other players draws and one's own does not.
#[test]
fn whoever_controls_neither_of_the_pair_draws() {
    for own in [false, true] {
        let mut engine = board(
            7703,
            [
                Seat::with(&[BODY]).holding(&[LAPSE]),
                Seat::with(&[DEAR]),
                Seat::with(&[TRADER]),
            ],
        );
        let at = |index| the(&engine, ZoneLocation::Battlefield, index);
        let (mine, second, third) = (at(BODY), at(DEAR), at(TRADER));
        let first = if own { mine } else { third };
        cast(&mut engine, LAPSE);
        for target in [first, second] {
            aim(&mut engine, &[target], &[]);
        }
        let held = engine.state().zones.list(ZoneLocation::Hand(me())).len();
        settle(&mut engine, me());
        let controller = |id| engine.state().object(id).unwrap().controller;
        assert_eq!(controller(first), them(), "exchanged");
        assert_eq!(
            engine.state().zones.list(ZoneLocation::Hand(me())).len(),
            held + if own { 0 } else { 3 }
        );
    }
}

/// The energy comes first, so it can pay; the price is what the creature
/// costs, and a price beyond what is held is not asked for.
#[test]
fn an_exchanged_creature_is_kept_for_its_mana_value_in_energy() {
    for (target, answer) in [(BODY, Some(true)), (BODY, Some(false)), (DEAR, None)] {
        let mut engine = board(7704, [Seat::with(&[TRADER]), Seat::with(&[target])]);
        let trader = the(&engine, ZoneLocation::Battlefield, TRADER);
        let theirs = the(&engine, ZoneLocation::Battlefield, target);
        activate(&mut engine, me(), trader, 0);
        aim(&mut engine, &[theirs], &[]);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
                || e.state().zones.stack_is_empty()
                    && e.state().object(trader).unwrap().controller == them()
        });
        if let Some(answer) = answer {
            let Pending::YesNo { player, prompt, .. } = engine.pending().clone() else {
                panic!("the price is asked, not {:?}", engine.pending())
            };
            assert_eq!(player, me());
            assert_eq!(prompt, YesNoPrompt::PayEnergy { amount: 1 });
            engine.apply(me(), PlayerAction::YesNo(answer)).unwrap();
        }
        settle(&mut engine, me());
        let paid = answer == Some(true);
        let kept = engine
            .state()
            .object(theirs)
            .is_some_and(|o| o.zone == Zone::Battlefield && o.controller == me());
        assert_eq!(kept, paid);
        assert_eq!(engine.state().players[0].energy, if paid { 1 } else { 2 });
    }
}
