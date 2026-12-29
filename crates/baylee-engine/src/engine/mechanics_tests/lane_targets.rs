//! What the lane "targets" of December 2026 added beside counted, several and
//! divided targets, which have files of their own.

use super::*;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::prelude::{spell, triggered};
use baylee_cards_dsl::{
    Amount, CounterKind, Filter, Modifier, PlayerRel, TargetSpec, Trigger, static_ability,
};

const SOURCE: u32 = 99_630;
const BODY: u32 = 99_631;
const RIG: u32 = 99_632;
const SPARK: u32 = 99_633;
const FIRM: u32 = 99_634;

const fn seat(n: u8) -> PlayerId {
    PlayerId::new(n)
}

fn body() -> &'static CardDef {
    card(
        BODY,
        creature_face("Lane Body", "{1}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    )
}

fn rig() -> &'static CardDef {
    card(
        RIG,
        face("Lane Rig", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        &[],
    )
}

fn board<const N: usize>(seed: u64, source: &'static CardDef, seats: [Seat; N]) -> Bench {
    let mut engine = bench(seed, vec![source, body(), rig()], seats);
    to_main(&mut engine, me());
    engine
}

fn cast(engine: &mut Bench) {
    let held = the(engine, ZoneLocation::Hand(me()), SOURCE);
    engine
        .apply(me(), PlayerAction::CastSpell { card: held })
        .expect("the spell is offered");
}

/// Walks to the next target question and answers it.
#[track_caller]
fn name(engine: &mut Bench, objects: &[ObjectId], players: &[PlayerId]) {
    walk_until(engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseTargets { .. } | Pending::ChoosePlayer { .. }
        )
    });
    let answer = if let Pending::ChoosePlayer { .. } = engine.pending() {
        PlayerAction::ChoosePlayer(players[0])
    } else {
        PlayerAction::ChooseTargets {
            objects: objects.to_vec(),
            players: players.to_vec(),
        }
    };
    engine
        .apply(me(), answer)
        .expect("the answer is within what was asked");
}

/// The +1/+1 counters on every body `player` controls.
fn grown(engine: &Bench, player: PlayerId) -> Vec<u16> {
    objects(engine, ZoneLocation::Battlefield, BODY)
        .into_iter()
        .filter_map(|id| engine.state().object(id))
        .filter(|o| o.controller == player)
        .map(|o| o.counters.get(CounterKind::P1P1))
        .collect()
}

const THEIR_CREATURES: &Filter =
    &Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::Chosen)]);
const GROW_THEM: Effect = Effect::AddCounterFilter {
    filter: THEIR_CREATURES,
    kind: CounterKind::P1P1,
    amount: Amount::Fixed(1),
};

/// "Put a +1/+1 counter on each creature target player controls": what that
/// player controls and nobody else's, whether the player is the first target
/// or the second one.
#[test]
fn counters_go_on_each_creature_the_targeted_player_controls() {
    static ENTERS: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[GROW_THEM],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    )];
    static AFTER_DESTROY: &[AbilityDef] = &[spell!(
        &[
            Effect::destroy(TargetSpec::Object(&Filter::ARTIFACT)),
            Effect::WithSecondTarget(&[GROW_THEM]),
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT))),
        second_targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    )];
    let seats = || {
        [
            Seat::with(&[BODY]).holding(&[SOURCE]),
            Seat::with(&[BODY, BODY, RIG]),
            Seat::with(&[BODY]),
        ]
    };
    let counters = |engine: &Bench| [0, 1, 2].map(|n| grown(engine, seat(n)));

    let mut engine = board(
        7401,
        card(
            SOURCE,
            face("Lane Relic", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            ENTERS,
        ),
        seats(),
    );
    cast(&mut engine);
    name(&mut engine, &[], &[seat(1)]);
    settle(&mut engine, me());
    assert_eq!(counters(&engine), [vec![0], vec![1, 1], vec![0]]);

    let mut engine = board(
        7402,
        card(
            SOURCE,
            face("Lane Verdict", "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            AFTER_DESTROY,
        ),
        seats(),
    );
    let rig = the(&engine, ZoneLocation::Battlefield, RIG);
    cast(&mut engine);
    name(&mut engine, &[rig], &[]);
    name(&mut engine, &[], &[seat(0)]);
    settle(&mut engine, me());
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, RIG), vec![]);
    assert_eq!(counters(&engine), [vec![1], vec![0, 0], vec![0]]);
}

/// "Destroy target artifact. Distribute three +1/+1 counters among up to
/// four other target creatures. They gain trample until end of turn": the
/// second targets share the counters as the trigger goes on the stack
/// (CR 601.2d, 603.3d), and the first one has no share.
#[test]
fn the_second_targets_of_a_trigger_share_counters() {
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[
            Effect::destroy(TargetSpec::Object(&Filter::ARTIFACT)),
            Effect::WithSecondTarget(&[
                Effect::PutCountersDivided {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(3),
                },
                Effect::PumpTarget {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::TRAMPLE,
                    duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
                },
            ]),
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT))),
        second_targets = Some(TargetReq::up_to(
            TargetSpec::Object(&Filter::And(&[Filter::CREATURE, Filter::Another])),
            4
        ))
    )];
    let trampling = |engine: &Bench| -> Vec<bool> {
        objects(engine, ZoneLocation::Battlefield, BODY)
            .into_iter()
            .map(|id| {
                engine
                    .state()
                    .object(id)
                    .expect("it lives")
                    .characteristics()
                    .keywords
                    .contains(KeywordSet::TRAMPLE)
            })
            .collect()
    };
    let mut engine = board(
        7403,
        card(
            SOURCE,
            creature_face("Lane Trampler", "{0}", 7, 6),
            KeywordSet::EMPTY,
            ABILITIES,
        ),
        [
            Seat::with(&[BODY, BODY, BODY, BODY]).holding(&[SOURCE]),
            Seat::with(&[RIG]),
        ],
    );
    let rig = the(&engine, ZoneLocation::Battlefield, RIG);
    let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
    cast(&mut engine);
    name(&mut engine, &[rig], &[]);
    let Pending::ChooseTargets { min, max, .. } = engine.pending() else {
        panic!(
            "expected the second target question: {:?}",
            engine.pending()
        )
    };
    assert_eq!((*min, *max), (0, 3), "4 creatures, 3 counters");
    name(&mut engine, &bodies[..2], &[]);
    let Pending::ChooseNumber {
        min,
        max,
        reason:
            crate::choice::NumberPrompt::DivideCounters {
                target: crate::choice::TargetRef::Object(first),
                of,
                ..
            },
        ..
    } = engine.pending()
    else {
        panic!("expected a share question: {:?}", engine.pending())
    };
    assert_eq!((first.object, *of, *min, *max), (bodies[0], 2, 1, 2));
    engine
        .apply(me(), PlayerAction::ChooseNumber(2))
        .expect("a share within the question");
    settle(&mut engine, me());
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, RIG), vec![]);
    assert_eq!(grown(&engine, me()), [2, 1, 0, 0]);
    assert_eq!(trampling(&engine), [true, true, false, false]);
}

/// "Destroy target artifact. Distribute a +1/+1 counter for each opponent's
/// artifact among one or more target creatures" with none to distribute: there
/// is no way to choose a creature that would get one, so the trigger is
/// removed (CR 601.2d, 603.3d). Among any number of them it is not, and does
/// the rest of what it says.
#[test]
fn second_targets_that_share_nothing_are_not_asked_for() {
    const SHARED: &[Effect] = &[
        Effect::destroy(TargetSpec::Object(&Filter::ARTIFACT)),
        Effect::WithSecondTarget(&[Effect::PutCountersDivided {
            kind: CounterKind::P1P1,
            amount: Amount::CountOf {
                filter: &Filter::And(&[Filter::ARTIFACT, Filter::ControlledByOpponent]),
                zone: baylee_cards_dsl::ZoneSel::Battlefield,
            },
        }]),
    ];
    #[allow(clippy::unnecessary_wraps)] // the shape of the field it fills
    const fn among(min: u8) -> Option<TargetReq> {
        Some(TargetReq {
            min,
            ..TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 3)
        })
    }
    const ARTIFACT: Option<TargetReq> = Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT)));
    static SOME: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        SHARED,
        targets = ARTIFACT,
        second_targets = among(1)
    )];
    static ANY: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        SHARED,
        targets = ARTIFACT,
        second_targets = among(0)
    )];
    for (abilities, left) in [(SOME, 1), (ANY, 0)] {
        let mut engine = board(
            7414,
            card(
                SOURCE,
                creature_face("Lane Miser", "{0}", 7, 6),
                KeywordSet::EMPTY,
                abilities,
            ),
            [Seat::with(&[BODY, RIG]).holding(&[SOURCE]), Seat::with(&[])],
        );
        let rig = the(&engine, ZoneLocation::Battlefield, RIG);
        cast(&mut engine);
        name(&mut engine, &[rig], &[]);
        assert!(
            !matches!(engine.pending(), Pending::ChooseTargets { .. }),
            "{:?}",
            engine.pending()
        );
        settle(&mut engine, me());
        assert_eq!(objects(&engine, ZoneLocation::Battlefield, RIG).len(), left);
        assert_eq!(grown(&engine, me()), [0]);
    }
}

/// "Discard two cards. When you discard one or more creature cards this way,
/// tap up to that many target creatures": the trigger's bound is what the
/// resolution that made it recorded, not what was asked for (CR 603.12), and
/// discarding none of them makes no trigger.
#[test]
fn a_reflexive_trigger_targets_up_to_what_was_done_this_way() {
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[
            Effect::DiscardForPlayers {
                who: PlayerRel::You,
                count: 2,
            },
            Effect::ReflexiveTrigger {
                when: baylee_cards_dsl::ReflexiveWhen::ThisWay(
                    baylee_cards_dsl::ThisWay::DiscardedMatching(&Filter::CREATURE),
                ),
                once: true,
                condition: None,
                targets: Some(TargetReq::up_to_amount(
                    TargetSpec::Object(&Filter::CREATURE),
                    &Amount::EventAmount,
                )),
                remember: baylee_cards_dsl::TriggerRemember::None,
                effects: &[Effect::TapTarget],
            },
        ]
    )];
    for discarded in 0..=2_usize {
        let hand = [
            vec![SOURCE],
            vec![BODY; discarded],
            vec![RIG; 2 - discarded],
        ]
        .concat();
        let mut engine = board(
            7404 + discarded as u64,
            card(
                SOURCE,
                face("Lane Frost", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                ABILITIES,
            ),
            [
                Seat::with(&[]).holding(&hand),
                Seat::with(&[BODY, BODY, BODY]),
            ],
        );
        cast(&mut engine);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let held: Vec<ObjectId> = [BODY, RIG]
            .into_iter()
            .flat_map(|kind| objects(&engine, ZoneLocation::Hand(me()), kind))
            .collect();
        engine
            .apply(me(), PlayerAction::ChooseObjects { objects: held })
            .expect("both cards of the hand");
        let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
        if discarded > 0 {
            walk_until(&mut engine, |e| {
                matches!(e.pending(), Pending::ChooseTargets { .. })
            });
            let Pending::ChooseTargets { min, max, .. } = engine.pending() else {
                unreachable!("walked to it")
            };
            assert_eq!((*min, *max), (0, discarded as u32));
            name(&mut engine, &bodies[..discarded], &[]);
        }
        settle(&mut engine, me());
        let tapped = bodies
            .iter()
            .filter(|&&id| {
                engine
                    .state()
                    .object(id)
                    .is_some_and(|o| o.status.contains(crate::object::Status::TAPPED))
            })
            .count();
        assert_eq!(tapped, discarded, "{discarded} creature cards discarded");
    }
}

/// "Destroy up to one target artifact. Double the number of +1/+1 counters on
/// any number of other target creatures": only the second targets double, and
/// they do so where the first requirement named nothing.
#[test]
fn the_second_targets_of_a_trigger_double_their_counters() {
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[
            Effect::destroy(TargetSpec::Object(&Filter::ARTIFACT)),
            Effect::WithSecondTarget(&[Effect::RememberTargetsThen {
                then: &[Effect::DoubleCountersFilter {
                    filter: &Filter::IsRemembered,
                    kind: CounterKind::P1P1,
                }],
            }]),
        ],
        targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::ARTIFACT), 1)),
        second_targets = Some(TargetReq::up_to(
            TargetSpec::Object(&Filter::And(&[Filter::CREATURE, Filter::Another])),
            255
        ))
    )];
    for destroys in [true, false] {
        let mut engine = board(
            7407 + u64::from(destroys),
            card(
                SOURCE,
                creature_face("Lane Ooze", "{0}", 1, 1),
                KeywordSet::EMPTY,
                ABILITIES,
            ),
            [
                Seat::with(&[BODY, BODY, BODY]).holding(&[SOURCE]),
                Seat::with(&[RIG]),
            ],
        );
        let rig = the(&engine, ZoneLocation::Battlefield, RIG);
        let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
        for (id, counters) in bodies.iter().zip([3, 1, 2]) {
            engine
                .state
                .object_mut(*id)
                .expect("it is there")
                .counters
                .add(CounterKind::P1P1, counters);
        }
        cast(&mut engine);
        name(
            &mut engine,
            if destroys {
                std::slice::from_ref(&rig)
            } else {
                &[]
            },
            &[],
        );
        name(&mut engine, &bodies[..2], &[]);
        settle(&mut engine, me());
        assert_eq!(grown(&engine, me()), [6, 2, 2]);
        assert_eq!(
            objects(&engine, ZoneLocation::Battlefield, RIG).is_empty(),
            destroys
        );
    }
}

fn instant(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        SOURCE,
        face("Lane Spell", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn lives<const N: usize>(engine: &Bench) -> [i32; N] {
    std::array::from_fn(|n| life(engine, seat(n as u8)))
}

/// "Counter up to two target spells": each one named is countered, one that
/// can't be countered resolves without keeping the other (CR 701.6a, 608.2b),
/// and a spell nobody named resolves.
#[test]
fn each_of_several_target_spells_is_countered() {
    static GAIN_ONE: &[AbilityDef] = &[spell!(&[Effect::GainLife {
        amount: Amount::Fixed(1),
    }])];
    static GAIN_TEN: &[AbilityDef] = &[spell!(&[Effect::GainLife {
        amount: Amount::Fixed(10),
    }])];
    static SPELLS: &[AbilityDef] = &[spell!(
        &[Effect::CounterTargetSpell],
        targets = Some(TargetReq::up_to(TargetSpec::Spell(&Filter::Any), 2))
    )];
    static SPELLS_OR_ABILITIES: &[AbilityDef] = &[spell!(
        &[Effect::CounterTargetSpellOrAbility],
        targets = Some(TargetReq::up_to(
            TargetSpec::SpellOrAbility(&Filter::Any),
            2
        ))
    )];
    let spark = |index, name, keywords, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::INSTANT),
            keywords,
            abilities,
        )
    };
    for (abilities, named, gained) in [
        (SPELLS, [0, 1], 10),
        (SPELLS, [0, 2], 11),
        (SPELLS_OR_ABILITIES, [0, 1], 10),
        (SPELLS_OR_ABILITIES, [2, 1], 11),
    ] {
        let mut engine = bench(
            7410,
            vec![
                instant(abilities),
                spark(SPARK, "Lane Spark", KeywordSet::EMPTY, GAIN_ONE),
                spark(FIRM, "Lane Oath", KeywordSet::UNCOUNTERABLE, GAIN_TEN),
            ],
            [
                Seat::with(&[]).holding(&[SPARK, SPARK, FIRM, SOURCE]),
                Seat::with(&[]),
            ],
        );
        to_main(&mut engine, me());
        let before = life(&engine, me());
        let mut spells = objects(&engine, ZoneLocation::Hand(me()), SPARK);
        spells.push(the(&engine, ZoneLocation::Hand(me()), FIRM));
        for &held in &spells {
            engine
                .apply(me(), PlayerAction::CastSpell { card: held })
                .expect("an instant is offered");
        }
        cast(&mut engine);
        name(&mut engine, &named.map(|n: usize| spells[n]), &[]);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()) - before, gained, "{named:?} named");
    }
}

/// "Target creature phases out. If this spell was kicked, each creature
/// target player controls phases out instead": the kicked spell asks for a
/// player and no creature (CR 702.33g, 601.2c).
#[test]
fn a_kicked_spell_phases_out_what_the_targeted_player_controls() {
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[Effect::IfKicked {
            then: &[Effect::PhaseOutFilter(THEIR_CREATURES)],
            otherwise: &[Effect::PhaseOut {
                target: Some(TargetSpec::Object(&Filter::CREATURE)),
            }],
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )];
    for kicked in [false, true] {
        let source = card(
            SOURCE,
            baylee_cards_dsl::FaceDef {
                additional_costs: &[baylee_cards_dsl::cost!("{0}")],
                rare: rare(baylee_cards_dsl::FaceRare {
                    kicked_targets: Some(TargetReq::one(TargetSpec::AnyPlayer)),
                    ..baylee_cards_dsl::FaceRare::NONE
                }),
                ..face("Lane Dismissal", "{0}", TypeSet::INSTANT)
            },
            KeywordSet::EMPTY,
            ABILITIES,
        );
        let mut engine = board(
            7411,
            source,
            [
                Seat::with(&[BODY]).holding(&[SOURCE]),
                Seat::with(&[BODY, BODY, RIG]),
                Seat::with(&[BODY]),
            ],
        );
        let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
        cast(&mut engine);
        assert!(matches!(engine.pending(), Pending::ChooseCastMode { .. }));
        engine
            .apply(me(), PlayerAction::ChooseMode(usize::from(kicked)))
            .expect("with the kicker or without it");
        if kicked {
            name(&mut engine, &[], &[seat(1)]);
        } else {
            name(&mut engine, &bodies[1..2], &[]);
        }
        settle(&mut engine, me());
        let gone: Vec<bool> = bodies
            .iter()
            .chain(&objects(&engine, ZoneLocation::Battlefield, RIG))
            .map(|&id| {
                engine
                    .state()
                    .object(id)
                    .expect("phasing moves nothing")
                    .status
                    .contains(crate::object::Status::PHASED_OUT)
            })
            .collect();
        assert_eq!(gone, [false, true, kicked, false, false], "kicked {kicked}");
    }
}

/// "Two target players exchange life totals": both of them, the controller or
/// not, and nothing at all where one of them is no longer there (CR 701.12a,
/// 701.12c).
#[test]
fn two_target_players_exchange_life_totals() {
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[Effect::TargetPlayersExchangeLifeTotals],
        targets = Some(TargetReq::exactly(TargetSpec::AnyPlayer, 2))
    )];
    for (named, leaves, expected) in [
        ([1, 2], None, [30, 7, 12]),
        ([2, 0], None, [7, 12, 30]),
        ([1, 2], Some(2), [30, 12, 7]),
    ] {
        let mut engine = board(
            7412,
            instant(ABILITIES),
            [
                Seat::with(&[]).holding(&[SOURCE]),
                Seat::with(&[]),
                Seat::with(&[]),
            ],
        );
        for (player, life) in engine.state.players.iter_mut().zip([30, 12, 7]) {
            player.life = life;
        }
        cast(&mut engine);
        name(&mut engine, &[], &named.map(seat));
        if let Some(gone) = leaves {
            engine
                .apply(seat(gone), PlayerAction::Concede)
                .expect("a player may concede");
        }
        settle(&mut engine, me());
        assert_eq!(lives::<3>(&engine)[..2], expected[..2], "{named:?}");
        if leaves.is_none() {
            assert_eq!(life(&engine, seat(2)), expected[2], "{named:?}");
        }
    }
}

/// The same as an ability of an artifact, "{T}: Two target players exchange
/// life totals", and at the beginning of an upkeep, where its controller may
/// leave it at that: both players are named either way (CR 603.3d, 603.5).
#[test]
fn an_ability_and_a_trigger_exchange_life_totals_too() {
    const TWO: Option<TargetReq> = Some(TargetReq::exactly(TargetSpec::AnyPlayer, 2));
    static ACTIVATED: &[AbilityDef] = &[baylee_cards_dsl::prelude::activated!(
        baylee_cards_dsl::cost!(TapSelf),
        &[Effect::TargetPlayersExchangeLifeTotals],
        targets = TWO
    )];
    static UPKEEP: &[AbilityDef] = &[triggered!(
        Trigger::StepBegin {
            step: baylee_cards_dsl::StepKind::Upkeep,
            whose: PlayerRel::You,
        },
        &[Effect::MayDo {
            effects: &[Effect::TargetPlayersExchangeLifeTotals],
        }],
        targets = TWO
    )];
    let table = |abilities| {
        let source = card(
            SOURCE,
            face("Lane Conduit", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        );
        bench(
            7415,
            vec![source, body(), rig()],
            [
                Seat::with(&[SOURCE]).at(7),
                Seat::with(&[]).at(20),
                Seat::with(&[]).at(31),
            ],
        )
    };
    let mut engine = table(ACTIVATED);
    to_main(&mut engine, me());
    let conduit = the(&engine, ZoneLocation::Battlefield, SOURCE);
    activate(&mut engine, me(), conduit, 0);
    name(&mut engine, &[], &[seat(1), seat(2)]);
    settle(&mut engine, me());
    assert_eq!(lives::<3>(&engine), [7, 31, 20]);

    for (yes, expected) in [(true, [31, 20, 7]), (false, [7, 20, 31])] {
        let mut engine = table(UPKEEP);
        name(&mut engine, &[], &[me(), seat(2)]);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
        });
        engine
            .apply(me(), PlayerAction::YesNo(yes))
            .expect("the controller is asked");
        settle(&mut engine, me());
        assert_eq!(lives::<3>(&engine), expected, "answered {yes}");
    }
}

/// Neither life total changes where one player can't make their half of the
/// exchange (CR 701.12a, 119.7).
#[test]
fn life_totals_are_exchanged_by_both_players_or_not_at_all() {
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[Effect::TargetPlayersExchangeLifeTotals],
        targets = Some(TargetReq::exactly(TargetSpec::AnyPlayer, 2))
    )];
    static NO_GAIN: &[AbilityDef] = &[static_ability!(
        Filter::Any,
        Modifier::PlayersCantGainLife(PlayerRel::EachOpponent)
    )];
    for ([mine, theirs], expected) in [([30, 12], [30, 12]), ([12, 30], [30, 12])] {
        let mut engine = bench(
            7413,
            vec![
                instant(ABILITIES),
                card(
                    FIRM,
                    face("Lane Ban", "{0}", TypeSet::ARTIFACT),
                    KeywordSet::EMPTY,
                    NO_GAIN,
                ),
            ],
            [Seat::with(&[FIRM]).holding(&[SOURCE]), Seat::with(&[])],
        );
        for (player, life) in engine.state.players.iter_mut().zip([mine, theirs]) {
            player.life = life;
        }
        to_main(&mut engine, me());
        cast(&mut engine);
        name(&mut engine, &[], &[me(), them()]);
        settle(&mut engine, me());
        assert_eq!(lives::<2>(&engine), expected, "from {mine} and {theirs}");
    }
}

/// "2 damage divided as you choose among X target creatures": no X is offered
/// that would leave a target without damage (CR 601.2d), however much mana
/// there is for it.
#[test]
fn x_targets_are_no_more_than_the_damage_they_share() {
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[Effect::DealDamageDivided {
            amount: baylee_cards_dsl::DivisionAmount::Fixed(2),
        }],
        targets = Some(TargetReq::x_targets(TargetSpec::Object(&Filter::CREATURE)))
    )];
    let mut engine = board(
        7413,
        card(
            SOURCE,
            face("Lane Swarm", "{X}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            ABILITIES,
        ),
        [
            Seat::with(&[]).holding(&[SOURCE]),
            Seat::with(&[BODY, BODY, BODY]),
        ],
    );
    engine.state.players[0]
        .mana_pool
        .add(baylee_core::mana::ManaColor::Red, 5);
    engine.refresh_offer();
    let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
    cast(&mut engine);
    let Pending::ChooseNumber {
        min, max, reason, ..
    } = engine.pending()
    else {
        panic!("X is asked, not {:?}", engine.pending())
    };
    assert_eq!(
        (*min, *max, *reason),
        (0, 2, crate::choice::NumberPrompt::X)
    );
    engine
        .apply(me(), PlayerAction::ChooseNumber(2))
        .expect("an X within the question");
    name(&mut engine, &bodies[..2], &[]);
    while let Pending::ChooseNumber { min, max, .. } = *engine.pending() {
        assert_eq!((min, max), (1, 1), "each of two shares two damage");
        engine
            .apply(me(), PlayerAction::ChooseNumber(1))
            .expect("the only share there is");
    }
    settle(&mut engine, me());
    let damage: Vec<u32> = bodies
        .iter()
        .map(|&id| engine.state().object(id).map_or(2, |o| u32::from(o.damage)))
        .collect();
    assert_eq!(damage, [1, 1, 0]);
}

/// "Tap up to two target creatures. Up to two target players each draw a
/// card": the second requirement's players each do it, and its number is its
/// own (CR 115.3).
#[test]
fn a_second_group_of_players_each_draws() {
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[
            Effect::TapTarget,
            Effect::WithSecondTarget(&[Effect::DrawCardsFor {
                amount: Amount::Fixed(1),
                who: PlayerRel::Chosen,
            }]),
        ],
        targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 2)),
        second_targets = Some(TargetReq::up_to(TargetSpec::AnyPlayer, 2))
    )];
    let drawn = |engine: &Bench| {
        [0, 1, 2].map(|n| engine.state().zones.list(ZoneLocation::Hand(seat(n))).len())
    };
    for tapped in [0, 2_usize] {
        let mut engine = board(
            7414,
            instant(ABILITIES),
            [
                Seat::with(&[]).holding(&[SOURCE]),
                Seat::with(&[BODY, BODY]),
                Seat::with(&[]),
            ],
        );
        let before = drawn(&engine);
        let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
        cast(&mut engine);
        name(&mut engine, &bodies[..tapped], &[]);
        name(&mut engine, &[], &[seat(0), seat(2)]);
        settle(&mut engine, me());
        assert_eq!(
            drawn(&engine),
            [before[0], before[1], before[2] + 1],
            "one spell cast, one card drawn, beside {tapped} tapped"
        );
        let turned = bodies
            .iter()
            .filter(|&&id| {
                engine
                    .state()
                    .object(id)
                    .is_some_and(|o| o.status.contains(crate::object::Status::TAPPED))
            })
            .count();
        assert_eq!(turned, tapped);
    }
}

/// "Return any number of target creatures to their owners' hands. At the
/// beginning of the next upkeep, you gain 1 life for each creature returned
/// this way": the trigger brings the number with it, counted as it is made
/// (CR 603.7), and does its work once.
#[test]
fn a_delayed_trigger_brings_a_number_with_it() {
    use baylee_cards_dsl::{DelayedStep, DelayedTriggerWhen, ThisWay, TriggerRemember};
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[
            Effect::bounce(TargetSpec::Object(&Filter::CREATURE)),
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::Upkeep,
                    whose: None,
                    this_turn_only: false,
                    recurring: false,
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::Counting(&Amount::ThisWay(ThisWay::ReturnedToHand(
                    &Filter::Any,
                ))),
                effects: &[Effect::GainLife {
                    amount: Amount::EventAmount,
                }],
            },
        ],
        targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 3))
    )];
    for returned in [0_usize, 2, 3] {
        let mut engine = board(
            7416,
            instant(ABILITIES),
            [
                Seat::with(&[BODY, BODY]).holding(&[SOURCE]),
                Seat::with(&[BODY]),
            ],
        );
        let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
        let before = life(&engine, me());
        cast(&mut engine);
        name(&mut engine, &bodies[..returned], &[]);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), before, "not in this turn");
        assert_eq!(engine.state().delayed.len(), 1);
        to_main(&mut engine, them());
        assert_eq!(life(&engine, me()) - before, returned as i32);
        to_main(&mut engine, me());
        assert_eq!(life(&engine, me()) - before, returned as i32, "once");
    }
}

/// The creature whose end step it is.
fn seer() -> &'static CardDef {
    use baylee_cards_dsl::{ReflexiveWhen, StepKind, TriggerRemember};
    static EXILES: &[Effect] = &[Effect::CaptureAffected {
        first: &[Effect::ExileTop {
            who: PlayerRel::Chosen,
            count: Amount::Fixed(1),
        }],
        then: &[Effect::ForEachRemembered {
            filter: &Filter::NONLAND,
            effects: &[
                Effect::LoseLife {
                    amount: Amount::EventManaValue,
                    target: PlayerRel::EventPlayer,
                },
                Effect::Plot {
                    target: TargetSpec::EventObject,
                },
            ],
        }],
    }];
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::You,
        },
        &[Effect::PlayerMayPayThen {
            player: PlayerRel::You,
            mana: Amount::Fixed(2),
            effects: &[Effect::ReflexiveTrigger {
                when: ReflexiveWhen::Always,
                once: true,
                condition: None,
                targets: Some(TargetReq::exactly(TargetSpec::AnyPlayer, 2)),
                remember: TriggerRemember::None,
                effects: EXILES,
            }],
        }]
    )];
    card(
        SOURCE,
        creature_face("Lane Seer", "{1}{U}{B}", 1, 3),
        KeywordSet::EMPTY,
        ABILITIES,
    )
}

/// "At the beginning of your end step, you may pay {2}. When you do, exile the
/// top card of two target players' libraries. For each nonland card exiled
/// this way, its owner loses life equal to its mana value and it becomes
/// plotted": a land does neither, whoever chose the players, and the owner of
/// the plotted card may cast it for nothing on a later turn of theirs
/// (CR 702.170d).
#[test]
fn the_tops_of_two_libraries_are_exiled_and_the_nonland_ones_plotted() {
    use crate::object::{Rider, Status};
    const COSTLY: u32 = 99_719;
    static GAIN: &[AbilityDef] = &[spell!(&[Effect::GainLife {
        amount: Amount::Fixed(1)
    }])];
    let costly = card(
        COSTLY,
        face("Lane Costly", "{2}{B}{B}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        GAIN,
    );
    let mut engine = bench_now(
        7417,
        vec![seer(), costly],
        [
            Seat::with(&[SOURCE, forest(), forest()]),
            Seat::with(&[]).holding(&[COSTLY]),
        ],
    );
    to_main(&mut engine, me());
    let theirs = the(&engine, ZoneLocation::Hand(them()), COSTLY);
    engine
        .state
        .move_object(
            theirs,
            ZoneLocation::Library(them()),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("onto the library");
    let mine = *engine
        .state()
        .zones
        .list(ZoneLocation::Library(me()))
        .last()
        .expect("a library");
    let before = [me(), them()].map(|player| life(&engine, player));
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine
        .apply(me(), PlayerAction::YesNo(true))
        .expect("it may be paid");
    // Mana is made once the price is agreed to (CR 605.3a).
    for source in objects(&engine, ZoneLocation::Battlefield, forest()) {
        engine
            .apply(me(), PlayerAction::ActivateManaAbility { source })
            .expect("a land taps for its own mana");
    }
    name(&mut engine, &[], &[me(), them()]);
    settle(&mut engine, me());
    let plotted = |engine: &Bench, id: ObjectId| {
        let object = engine.state().object(id).expect("it is a card");
        assert_eq!(object.zone, crate::zone::Zone::Exile);
        object.riders.contains(&Rider::Plotted)
    };
    let tapped = |engine: &Bench| {
        let lands = objects(engine, ZoneLocation::Battlefield, forest());
        lands
            .into_iter()
            .filter_map(|id| engine.state().object(id))
            .filter(|land| land.status.contains(Status::TAPPED))
            .count()
    };
    assert_eq!(tapped(&engine), 2, "it was paid for");
    assert!(plotted(&engine, theirs));
    assert!(!plotted(&engine, mine));
    assert_eq!(
        [me(), them()].map(|player| life(&engine, player)),
        [before[0], before[1] - 4]
    );
    let may_cast = |engine: &Bench| {
        let (_, legal) = offer(engine);
        legal.castable.contains(&theirs)
    };
    assert!(!may_cast(&engine), "it is its owner's");
    to_main(&mut engine, them());
    assert!(may_cast(&engine));
}
