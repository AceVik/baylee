//! A number of targets that is itself a count (`TargetReq::counted`, CR
//! 601.2c, 602.2b, 603.3d): read once, when the targets are chosen, and
//! before any cost is paid.

use super::*;
use crate::zone::{Zone, ZoneLocation};
use baylee_cards_dsl::prelude::{loyalty, modal_triggered, mode, spell, triggered};
use baylee_cards_dsl::{
    Amount, Condition, CounterKind, Filter, PlayerRel, StepKind, TargetSpec, Trigger,
};
use baylee_core::ids::Defender;

const SOURCE: u32 = 99_600;
const BODY: u32 = 99_601;

/// What a target question asks: its options, both halves, and its bounds.
#[track_caller]
fn asked(engine: &Bench) -> (usize, usize, u32, u32) {
    let Pending::ChooseTargets {
        options,
        player_options,
        min,
        max,
        ..
    } = engine.pending()
    else {
        panic!("expected a target question, got {:?}", engine.pending())
    };
    (options.len(), player_options.len(), *min, *max)
}

fn choose(engine: &mut Bench, objects: &[ObjectId], players: &[PlayerId]) {
    let Pending::ChooseTargets { player, .. } = engine.pending().clone() else {
        panic!("expected a target question, got {:?}", engine.pending())
    };
    engine
        .apply(
            player,
            PlayerAction::ChooseTargets {
                objects: objects.to_vec(),
                players: players.to_vec(),
            },
        )
        .expect("the answer is within what was asked");
}

fn body() -> &'static CardDef {
    card(
        BODY,
        creature_face("Counted Body", "{1}", 1, 1),
        KeywordSet::EMPTY,
        &[],
    )
}

fn give_counters(engine: &mut Bench, id: ObjectId, n: u16) {
    engine
        .state
        .object_mut(id)
        .expect("the permanent")
        .counters
        .set(CounterKind::Charge, n);
}

/// "Sacrifice this: Return up to X target creatures to their owners' hands,
/// where X is the number of charge counters on this."
///
/// The cost removes the very permanent whose counters are the count. The
/// targets are chosen first (CR 602.2b, 601.2c before 601.2h), so the number
/// is the one it had then, and paying does not take the targets back.
#[test]
fn an_activation_counts_its_source_before_the_cost_removes_it() {
    static BOUNCE: &[Effect] = &[Effect::bounce(TargetSpec::Object(&Filter::CREATURE))];
    static ABILITIES: &[AbilityDef] = &[paid(
        baylee_cards_dsl::cost!(SacrificeSelf),
        BOUNCE,
        Some(TargetReq::up_to_amount(
            TargetSpec::Object(&Filter::CREATURE),
            &Amount::CountersOnSource(CounterKind::Charge),
        )),
    )];
    for (counters, most) in [(0, None), (2, Some(2)), (5, Some(3))] {
        let source = card(
            SOURCE,
            face("Counted Source", "{0}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            ABILITIES,
        );
        let mut engine = bench(
            7101,
            vec![source, body()],
            [Seat::with(&[SOURCE]), Seat::with(&[BODY, BODY, BODY])],
        );
        to_main(&mut engine, me());
        let source = the(&engine, ZoneLocation::Battlefield, SOURCE);
        let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
        give_counters(&mut engine, source, counters);
        activate(&mut engine, me(), source, 0);
        let returned = most.map_or(0, |max| {
            assert_eq!(asked(&engine), (3, 0, 0, max), "{counters} counters");
            choose(&mut engine, &bodies[..max as usize], &[]);
            max as usize
        });
        assert_eq!(
            engine.state().object(source).map(|o| o.zone),
            Some(Zone::Graveyard),
            "{counters} counters: the cost is paid"
        );
        settle(&mut engine, me());
        assert_eq!(
            objects(&engine, ZoneLocation::Hand(them()), BODY).len(),
            returned,
            "{counters} counters"
        );
    }
}

/// An answer past the count is refused, and the refusal changes nothing.
#[test]
fn a_count_is_a_limit_the_answer_has_to_keep() {
    static TAP: &[Effect] = &[Effect::TapTarget];
    static ABILITIES: &[AbilityDef] = &[free(
        TAP,
        Some(TargetReq::up_to_amount(
            TargetSpec::Object(&Filter::CREATURE),
            &Amount::Players(PlayerRel::EachOpponent),
        )),
    )];
    let source = card(
        SOURCE,
        face("Counted Source", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        ABILITIES,
    );
    let mut engine = bench(
        7102,
        vec![source, body()],
        [
            Seat::with(&[SOURCE]),
            Seat::with(&[BODY, BODY, BODY]),
            Seat::with(&[]),
        ],
    );
    to_main(&mut engine, me());
    let source = the(&engine, ZoneLocation::Battlefield, SOURCE);
    let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
    activate(&mut engine, me(), source, 0);
    assert_eq!(asked(&engine), (3, 0, 0, 2), "two opponents, three bodies");
    let before = engine.snapshot_hash();
    assert!(
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: bodies.clone(),
                    players: vec![],
                },
            )
            .is_err()
    );
    assert_eq!(engine.snapshot_hash(), before);
    choose(&mut engine, &bodies[..1], &[]);
    settle(&mut engine, me());
}

/// "When this enters, tap up to X target creatures, where X is the number of
/// opponents you have": a trigger's count (CR 603.3d), with fewer legal
/// targets than the count and with none at all.
#[test]
fn a_trigger_counts_when_it_is_put_on_the_stack() {
    static TAP: &[Effect] = &[Effect::TapTarget];
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        TAP,
        targets = Some(TargetReq::up_to_amount(
            TargetSpec::Object(&Filter::CREATURE),
            &Amount::Players(PlayerRel::EachOpponent),
        ))
    )];
    for (bodies, question) in [(0, None), (1, Some((1, 0, 0, 1))), (3, Some((3, 0, 0, 2)))] {
        let source = card(
            SOURCE,
            face("Counted Source", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            ABILITIES,
        );
        let mut engine = bench(
            7103,
            vec![source, body()],
            [
                Seat::with(&[]).holding(&[SOURCE]),
                Seat::with(&vec![BODY; bodies]),
                Seat::with(&[]),
            ],
        );
        to_main(&mut engine, me());
        let held = the(&engine, ZoneLocation::Hand(me()), SOURCE);
        engine
            .apply(me(), PlayerAction::CastSpell { card: held })
            .expect("a free artifact is cast");
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
                || (e.state().zones.stack_is_empty()
                    && !objects(e, ZoneLocation::Battlefield, SOURCE).is_empty())
        });
        match question {
            None => assert!(
                !matches!(engine.pending(), Pending::ChooseTargets { .. }),
                "nothing to choose is nothing to ask"
            ),
            Some(expected) => {
                assert_eq!(asked(&engine), expected, "{bodies} bodies");
                choose(&mut engine, &[], &[]);
            }
        }
        settle(&mut engine, me());
    }
}

static BOUNCE_CREATURES: &[Effect] = &[Effect::bounce(TargetSpec::Object(&Filter::CREATURE))];
static TAP_CREATURES: &[Effect] = &[Effect::TapTarget];
const CREATURES: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const OPPONENTS: Amount = Amount::Players(PlayerRel::EachOpponent);
const RIG: u32 = 99_602;

fn board<const N: usize>(seed: u64, source: &'static CardDef, seats: [Seat; N]) -> Bench {
    let mut engine = bench(seed, vec![source, body(), rig()], seats);
    to_main(&mut engine, me());
    engine
}

/// Copies a spell, points it elsewhere, or destroys a creature.
fn rig() -> &'static CardDef {
    static ABILITIES: &[AbilityDef] = &[
        free(
            &[Effect::CopyTargetSpell { mods: &[] }],
            Some(TargetReq::one(TargetSpec::Spell(&Filter::Any))),
        ),
        free(
            &[Effect::destroy(CREATURES)],
            Some(TargetReq::one(CREATURES)),
        ),
    ];
    card(
        RIG,
        face("Counted Rig", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        ABILITIES,
    )
}

fn cast(engine: &mut Bench) -> ObjectId {
    let held = the(engine, ZoneLocation::Hand(me()), SOURCE);
    engine
        .apply(me(), PlayerAction::CastSpell { card: held })
        .expect("the spell is offered");
    held
}

fn bodies_in_hand(engine: &Bench) -> usize {
    objects(engine, ZoneLocation::Hand(them()), BODY).len()
}

/// "Return up to twice X target creatures …": X is announced first (CR
/// 601.2b), so it is a number when the targets are chosen, and X = 0 asks
/// for none.
#[test]
fn a_spell_counts_with_the_x_it_announced() {
    static ABILITIES: &[AbilityDef] = &[spell!(
        BOUNCE_CREATURES,
        targets = Some(TargetReq::up_to_amount(CREATURES, &Amount::DoubleX))
    )];
    let forest = forest();
    for (x, most) in [(0, None), (1, Some(2)), (2, Some(3))] {
        let source = card(
            SOURCE,
            face("Counted Spell", "{X}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            ABILITIES,
        );
        let mut engine = board(
            7104,
            source,
            [
                Seat::with(&[forest, forest]).holding(&[SOURCE]),
                Seat::with(&[BODY, BODY, BODY]),
            ],
        );
        float_all(&mut engine, me());
        cast(&mut engine);
        assert!(matches!(engine.pending(), Pending::ChooseNumber { .. }));
        assert_eq!(
            engine.decision_context().x_targets,
            Some(2),
            "twice 2 reaches all three, and a seat is told so"
        );
        engine
            .apply(me(), PlayerAction::ChooseNumber(x))
            .expect("X is affordable");
        if let Some(max) = most {
            assert_eq!(asked(&engine), (3, 0, 0, max), "X = {x}");
            let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
            choose(&mut engine, &bodies[..max as usize], &[]);
        }
        settle(&mut engine, me());
        assert_eq!(bodies_in_hand(&engine), most.unwrap_or(0) as usize);
    }
}

/// The number is read once. What was counted is gone when the ability
/// resolves, and so is one of its targets: the rest are still targets and
/// are acted on (CR 608.2b).
#[test]
fn a_later_change_takes_no_target_back() {
    static ABILITIES: &[AbilityDef] = &[free(
        BOUNCE_CREATURES,
        Some(TargetReq::up_to_amount(
            CREATURES,
            &Amount::CountersOnSource(CounterKind::Charge),
        )),
    )];
    let source = card(
        SOURCE,
        face("Counted Source", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        ABILITIES,
    );
    let mut engine = board(
        7105,
        source,
        [Seat::with(&[SOURCE, RIG]), Seat::with(&[BODY, BODY, BODY])],
    );
    let source = the(&engine, ZoneLocation::Battlefield, SOURCE);
    let rig = the(&engine, ZoneLocation::Battlefield, RIG);
    let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
    give_counters(&mut engine, source, 2);
    activate(&mut engine, me(), source, 0);
    assert_eq!(asked(&engine), (3, 0, 0, 2));
    choose(&mut engine, &bodies[..2], &[]);
    give_counters(&mut engine, source, 0);
    activate(&mut engine, me(), rig, 1);
    choose(&mut engine, &bodies[..1], &[]);
    settle(&mut engine, me());
    assert_eq!(
        objects(&engine, ZoneLocation::Graveyard(them()), BODY).len(),
        1
    );
    assert_eq!(bodies_in_hand(&engine), 1, "the surviving target only");
}

/// A copy has as many targets as the spell it copies, whatever the count
/// reads by then (CR 707.10), and each may be changed for one other (CR
/// 707.10c): the number never is.
#[test]
fn a_copy_keeps_the_number_of_targets() {
    static ABILITIES: &[AbilityDef] = &[spell!(
        BOUNCE_CREATURES,
        targets = Some(TargetReq::up_to_amount(CREATURES, &OPPONENTS))
    )];
    let source = card(
        SOURCE,
        face("Counted Spell", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        ABILITIES,
    );
    let mut engine = board(
        7106,
        source,
        [
            Seat::with(&[RIG]).holding(&[SOURCE]),
            Seat::with(&[BODY, BODY, BODY]),
            Seat::with(&[]),
        ],
    );
    let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
    let rig = the(&engine, ZoneLocation::Battlefield, RIG);
    let spell = cast(&mut engine);
    assert_eq!(asked(&engine), (3, 0, 0, 2));
    choose(&mut engine, &bodies[..2], &[]);
    // One opponent is left, so the count would now read one.
    engine
        .apply(PlayerId::new(2), PlayerAction::Concede)
        .expect("a player may concede");
    activate(&mut engine, me(), rig, 0);
    choose(&mut engine, &[spell], &[]);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    for (slot, new) in [Some(bodies[2]), None].into_iter().enumerate() {
        let Pending::ChooseTargets {
            reason: crate::choice::TargetPrompt::Retarget { .. },
            ..
        } = engine.pending()
        else {
            panic!("expected slot {slot}, got {:?}", engine.pending())
        };
        choose(&mut engine, new.as_slice(), &[]);
    }
    settle(&mut engine, me());
    assert_eq!(
        bodies_in_hand(&engine),
        3,
        "the copy returned the third and the second, the spell the first"
    );
}

/// "Whenever this deals combat damage to a player, return up to that many
/// target creatures …": the number is the damage of that event.
#[test]
fn a_damage_trigger_counts_the_damage() {
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::This),
        BOUNCE_CREATURES,
        targets = Some(TargetReq::up_to_amount(CREATURES, &Amount::EventAmount))
    )];
    let source = card(
        SOURCE,
        creature_face("Counted Attacker", "{0}", 2, 2),
        KeywordSet::EMPTY,
        ABILITIES,
    );
    let mut engine = board(
        7107,
        source,
        [Seat::with(&[SOURCE]), Seat::with(&[BODY, BODY, BODY])],
    );
    let attacker = the(&engine, ZoneLocation::Battlefield, SOURCE);
    let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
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
        .expect("the attack is legal");
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    assert_eq!(asked(&engine), (4, 0, 0, 2), "2 damage, four creatures");
    choose(&mut engine, &bodies[..2], &[]);
    settle(&mut engine, me());
    assert_eq!(bodies_in_hand(&engine), 2);
}

/// A loyalty cost moves the counters the ability counts, after the targets
/// are chosen (CR 606.4, 601.2h). The second instance of "target" is asked
/// before the cost as well.
#[test]
fn a_loyalty_ability_counts_before_its_cost() {
    static ABILITIES: &[AbilityDef] = &[loyalty!(
        -2,
        TAP_CREATURES,
        targets = Some(TargetReq::up_to_amount(
            CREATURES,
            &Amount::CountersOnSource(CounterKind::Loyalty)
        )),
        second_targets = Some(TargetReq::up_to_amount(
            CREATURES,
            &Amount::CountersOnSource(CounterKind::Loyalty)
        ))
    )];
    let mut walker = face("Counted Walker", "{0}", TypeSet::PLANESWALKER);
    walker.loyalty = Some(3);
    let source = card(SOURCE, walker, KeywordSet::EMPTY, ABILITIES);
    let mut engine = board(
        7108,
        source,
        [Seat::with(&[SOURCE]), Seat::with(&[BODY, BODY, BODY, BODY])],
    );
    let walker = the(&engine, ZoneLocation::Battlefield, SOURCE);
    activate(&mut engine, me(), walker, 0);
    assert_eq!(asked(&engine), (4, 0, 0, 3));
    choose(&mut engine, &[], &[]);
    assert_eq!(asked(&engine), (4, 0, 0, 3), "the second instance");
    choose(&mut engine, &[], &[]);
    settle(&mut engine, me());
    assert_eq!(
        engine
            .state()
            .object(walker)
            .map(|o| o.counters.get(CounterKind::Loyalty)),
        Some(1)
    );
}

/// Every instance of "target" counts for itself, wherever it is asked: the
/// second of a spell, of an activated ability and of a trigger, and the one
/// of a trigger's chosen mode.
#[test]
fn a_later_instance_of_target_counts_too() {
    const SECOND: Option<TargetReq> = Some(TargetReq::up_to_amount(CREATURES, &OPPONENTS));
    static SPELL: &[AbilityDef] = &[spell!(
        TAP_CREATURES,
        targets = Some(TargetReq::one(CREATURES)),
        second_targets = SECOND
    )];
    static ENTERS: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        TAP_CREATURES,
        targets = Some(TargetReq::one(CREATURES)),
        second_targets = SECOND
    )];
    static ENTERS_WITH_MODES: &[AbilityDef] = &[modal_triggered!(
        Trigger::ETB,
        &[
            mode!(&[Effect::GainLife {
                amount: Amount::Fixed(1)
            }]),
            mode!(TAP_CREATURES, targets = SECOND),
        ]
    )];
    for (types, abilities, modal) in [
        (TypeSet::SORCERY, SPELL, false),
        (TypeSet::ARTIFACT, ENTERS, false),
        (TypeSet::ARTIFACT, ENTERS_WITH_MODES, true),
    ] {
        let source = card(
            SOURCE,
            face("Counted Twice", "{0}", types),
            KeywordSet::EMPTY,
            abilities,
        );
        let mut engine = board(
            7109,
            source,
            [
                Seat::with(&[]).holding(&[SOURCE]),
                Seat::with(&[BODY, BODY, BODY]),
                Seat::with(&[]),
            ],
        );
        let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
        cast(&mut engine);
        walk_until(&mut engine, |e| {
            matches!(
                e.pending(),
                Pending::ChooseTargets { .. } | Pending::ChooseCastMode { .. }
            )
        });
        if modal {
            engine
                .apply(me(), PlayerAction::ChooseMode(1))
                .expect("the counted mode");
        } else {
            assert_eq!(asked(&engine), (3, 0, 1, 1), "the first is one target");
            choose(&mut engine, &bodies[..1], &[]);
        }
        assert_eq!(asked(&engine), (3, 0, 0, 2), "two opponents");
        choose(&mut engine, &bodies[..2], &[]);
        settle(&mut engine, me());
    }
}

/// A count that is a minimum as well has to be met: a spell and an ability
/// that cannot are not offered (CR 601.2c, 602.2b), and a trigger that
/// cannot is removed (CR 603.3d).
#[test]
fn an_exact_count_that_cannot_be_met_is_not_announced() {
    const EACH: Option<TargetReq> = Some(TargetReq::exactly_amount(CREATURES, &OPPONENTS));
    static SPELL: &[AbilityDef] = &[spell!(TAP_CREATURES, targets = EACH)];
    static PERMANENT: &[AbilityDef] = &[
        free(TAP_CREATURES, EACH),
        triggered!(Trigger::ETB, TAP_CREATURES, targets = EACH),
    ];
    for bodies in [1, 2] {
        let seats = |mine: Seat| [mine, Seat::with(&vec![BODY; bodies]), Seat::with(&[])];
        let source = card(
            SOURCE,
            face("Counted Spell", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            SPELL,
        );
        let engine = board(7110, source, seats(Seat::with(&[]).holding(&[SOURCE])));
        let held = the(&engine, ZoneLocation::Hand(me()), SOURCE);
        assert_eq!(offer(&engine).1.castable.contains(&held), bodies == 2);

        let source = card(
            SOURCE,
            face("Counted Source", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            PERMANENT,
        );
        let mut engine = board(7111, source, seats(Seat::with(&[]).holding(&[SOURCE])));
        cast(&mut engine);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
                || (e.state().zones.stack_is_empty()
                    && !objects(e, ZoneLocation::Battlefield, SOURCE).is_empty())
        });
        if bodies == 2 {
            assert_eq!(asked(&engine), (2, 0, 2, 2));
            let all = objects(&engine, ZoneLocation::Battlefield, BODY);
            choose(&mut engine, &all, &[]);
            settle(&mut engine, me());
        }
        let source = the(&engine, ZoneLocation::Battlefield, SOURCE);
        assert_eq!(
            offer(&engine).1.abilities.contains(&(source, 0)),
            bodies == 2
        );
    }
}

/// How a spell was cast, as the number of its targets.
const fn told(
    condition: &'static Condition,
    then: &'static Amount,
    otherwise: &'static Amount,
) -> Amount {
    Amount::IfCondition {
        condition,
        then,
        otherwise,
    }
}
const NONE: &Amount = &Amount::Fixed(0);
const ONE: &Amount = &Amount::Fixed(1);
const TWO: &Amount = &Amount::Fixed(2);
const RELICS: TargetSpec = TargetSpec::Object(&Filter::ARTIFACT);

/// "Tap target creature. If the gift was promised, instead tap target
/// artifact": one instance of "target" or the other, never neither.
///
/// The promise comes before the targets (CR 601.2b, 601.2c), so it is only
/// asked where both answers lead to a cast: with nothing for the plain
/// spell to point at, the recipient is asked for straight away, and with
/// nothing for the promised one the gift is not offered at all.
#[test]
fn a_gift_says_which_target_is_chosen() {
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[
            Effect::bounce(CREATURES),
            Effect::WithSecondTarget(&[Effect::bounce(RELICS)]),
        ],
        targets = Some(TargetReq::exactly_amount(
            CREATURES,
            &told(&Condition::GiftWasPromised, NONE, ONE)
        )),
        second_targets = Some(TargetReq::exactly_amount(
            RELICS,
            &told(&Condition::GiftWasPromised, ONE, NONE)
        ))
    )];
    #[derive(Debug, PartialEq)]
    enum First {
        NotOffered,
        YesOrNo,
        Recipient,
        Target,
    }
    for (theirs, promise, first) in [
        (&[][..], false, First::NotOffered),
        (&[BODY], false, First::Target),
        (&[RIG], true, First::Recipient),
        (&[BODY, RIG], false, First::YesOrNo),
        (&[BODY, RIG], true, First::YesOrNo),
    ] {
        let mut gift = face("Counted Gift", "{0}", TypeSet::SORCERY);
        gift.gift = Some(baylee_cards_dsl::GiftKind::Card);
        let source = card(SOURCE, gift, KeywordSet::EMPTY, ABILITIES);
        let mut engine = board(
            7112,
            source,
            [Seat::with(&[]).holding(&[SOURCE]), Seat::with(theirs)],
        );
        let held = the(&engine, ZoneLocation::Hand(me()), SOURCE);
        let seen = if offer(&engine).1.castable.contains(&held) {
            cast(&mut engine);
            match engine.pending() {
                Pending::YesNo { .. } => First::YesOrNo,
                Pending::ChoosePlayer { .. } => First::Recipient,
                Pending::ChooseTargets { .. } => First::Target,
                other => panic!("{theirs:?}: {other:?}"),
            }
        } else {
            First::NotOffered
        };
        assert_eq!(seen, first, "{theirs:?}");
        if seen == First::NotOffered {
            continue;
        }
        if seen == First::YesOrNo {
            engine
                .apply(me(), PlayerAction::YesNo(promise))
                .expect("the gift is answered");
        }
        if matches!(engine.pending(), Pending::ChoosePlayer { .. }) {
            engine
                .apply(me(), PlayerAction::ChoosePlayer(them()))
                .expect("the recipient");
        }
        assert_eq!(asked(&engine), (1, 0, 1, 1), "{theirs:?} {promise}");
        let index = if promise { RIG } else { BODY };
        let target = the(&engine, ZoneLocation::Battlefield, index);
        choose(&mut engine, &[target], &[]);
        settle(&mut engine, me());
        assert_eq!(
            objects(&engine, ZoneLocation::Hand(them()), index).len(),
            1,
            "{theirs:?} {promise}: the one target is acted on"
        );
    }
}

/// "Return target creature. If the gift was promised, instead return two":
/// with a single creature the promise has no legal cast and is not offered.
#[test]
fn a_gift_that_needs_a_second_target_is_offered_with_one() {
    static ABILITIES: &[AbilityDef] = &[spell!(
        BOUNCE_CREATURES,
        targets = Some(TargetReq::exactly_amount(
            CREATURES,
            &told(&Condition::GiftWasPromised, TWO, ONE)
        ))
    )];
    for (bodies, promise) in [(1, false), (2, false), (2, true)] {
        let mut gift = face("Counted Gift", "{0}", TypeSet::SORCERY);
        gift.gift = Some(baylee_cards_dsl::GiftKind::Card);
        let source = card(SOURCE, gift, KeywordSet::EMPTY, ABILITIES);
        let mut engine = board(
            7113,
            source,
            [
                Seat::with(&[]).holding(&[SOURCE]),
                Seat::with(&vec![BODY; bodies]),
            ],
        );
        cast(&mut engine);
        assert_eq!(
            matches!(engine.pending(), Pending::YesNo { .. }),
            bodies == 2,
            "{:?}",
            engine.pending()
        );
        if bodies == 2 {
            engine
                .apply(me(), PlayerAction::YesNo(promise))
                .expect("the gift is answered");
        }
        let n = 1 + u32::from(promise);
        assert_eq!(asked(&engine), (bodies, 0, n, n));
        let all = objects(&engine, ZoneLocation::Battlefield, BODY);
        choose(&mut engine, &all[..n as usize], &[]);
        settle(&mut engine, me());
        assert_eq!(bodies_in_hand(&engine), n as usize);
    }
}

/// "Counter target creature spell. If the gift was promised, instead counter
/// target spell" as one mode of a spell: one of the two is always chosen, so
/// with no spell on the stack the mode is not offered (CR 601.2c, 700.2a).
#[test]
fn a_mode_that_wants_one_target_or_the_other_needs_one() {
    const A_SPELL: TargetSpec = TargetSpec::Spell(&Filter::Any);
    static MODES: &[baylee_cards_dsl::SpellMode] = &[
        mode!(
            &[Effect::TapTarget],
            targets = Some(TargetReq::exactly_amount(
                TargetSpec::Object(&Filter::LAND),
                &told(&Condition::GiftWasPromised, NONE, ONE)
            )),
            second_targets = Some(TargetReq::exactly_amount(
                A_SPELL,
                &told(&Condition::GiftWasPromised, ONE, NONE)
            ))
        ),
        mode!(
            &[Effect::TapTarget],
            targets = Some(TargetReq::exactly_amount(
                CREATURES,
                &told(&Condition::GiftWasPromised, NONE, ONE)
            )),
            second_targets = Some(TargetReq::exactly_amount(
                A_SPELL,
                &told(&Condition::GiftWasPromised, ONE, NONE)
            ))
        ),
    ];
    static ABILITIES: &[AbilityDef] = &[AbilityDef::ModalSpell {
        choose: baylee_cards_dsl::ModeCount::ONE,
        modes: MODES,
    }];
    for bodies in [0, 1] {
        let mut gift = face("Counted Gift", "{0}", TypeSet::INSTANT);
        gift.gift = Some(baylee_cards_dsl::GiftKind::Card);
        let source = card(SOURCE, gift, KeywordSet::EMPTY, ABILITIES);
        let mut engine = board(
            7122,
            source,
            [
                Seat::with(&[]).holding(&[SOURCE]),
                Seat::with(&vec![BODY; bodies]),
            ],
        );
        let source = the(&engine, ZoneLocation::Hand(me()), SOURCE);
        assert_eq!(
            engine
                .apply(me(), PlayerAction::CastSpell { card: source })
                .is_ok(),
            bodies == 1,
            "{bodies} creatures"
        );
    }
}

/// "If this spell was bargained, target creature …": unbargained it has no
/// target and asks for none, and it cannot be bargained with nothing to
/// point at.
#[test]
fn a_bargain_adds_the_target_it_pays_for() {
    static ABILITIES: &[AbilityDef] = &[spell!(
        BOUNCE_CREATURES,
        targets = Some(TargetReq::exactly_amount(
            CREATURES,
            &told(&Condition::Bargained, ONE, NONE)
        ))
    )];
    for (bodies, bargain) in [(0, None), (1, Some(false)), (1, Some(true))] {
        let mut face = face("Counted Bargain", "{0}", TypeSet::SORCERY);
        face.bargain = true;
        let source = card(SOURCE, face, KeywordSet::EMPTY, ABILITIES);
        let mut engine = board(
            7114,
            source,
            [
                Seat::with(&[RIG]).holding(&[SOURCE]),
                Seat::with(&vec![BODY; bodies]),
            ],
        );
        cast(&mut engine);
        assert_eq!(
            matches!(engine.pending(), Pending::YesNo { .. }),
            bargain.is_some(),
            "{:?}",
            engine.pending()
        );
        if let Some(yes) = bargain {
            engine
                .apply(me(), PlayerAction::YesNo(yes))
                .expect("the bargain is answered");
        }
        if bargain == Some(true) {
            assert_eq!(asked(&engine), (1, 0, 1, 1));
            let target = the(&engine, ZoneLocation::Battlefield, BODY);
            choose(&mut engine, &[target], &[]);
            let rig = the(&engine, ZoneLocation::Battlefield, RIG);
            engine
                .apply(me(), PlayerAction::ChooseObjects { objects: vec![rig] })
                .expect("the artifact is the bargain");
        }
        settle(&mut engine, me());
        assert_eq!(bodies_in_hand(&engine), usize::from(bargain == Some(true)));
    }
}

/// "If you cast this spell during your main phase, up to one other target":
/// read off the turn while the spell is announced (CR 601.2c).
#[test]
fn a_main_phase_adds_a_target_only_while_it_is_yours() {
    static MINE: &[Condition] = &[
        Condition::YourTurn,
        Condition::Any(&[
            Condition::DuringStep(StepKind::FirstMain),
            Condition::DuringStep(StepKind::PostcombatMain),
        ]),
    ];
    static ABILITIES: &[AbilityDef] = &[spell!(
        BOUNCE_CREATURES,
        targets = Some(TargetReq::counted(
            CREATURES,
            ONE,
            &told(&Condition::All(MINE), TWO, ONE)
        ))
    )];
    for (seat, step, max) in [
        (me(), crate::turn::Step::Upkeep, 1),
        (me(), crate::turn::Step::Main, 2),
        (them(), crate::turn::Step::Main, 1),
    ] {
        let source = card(
            SOURCE,
            face("Counted Instant", "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            ABILITIES,
        );
        let mut engine = bench(
            7115,
            vec![source, body()],
            [
                Seat::with(&[]).holding(&[SOURCE]),
                Seat::with(&[BODY, BODY, BODY]),
            ],
        );
        walk_until(&mut engine, |e| {
            e.state().turn.active == seat
                && e.state().turn.step == step
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
        });
        cast(&mut engine);
        assert_eq!(asked(&engine), (3, 0, 1, max), "{seat:?} {step:?}");
    }
}

/// "Up to X target creatures, where X is the number of opponents you attacked
/// this turn", on a table where nothing else asks: the engine records such a
/// fact only for a card that reads it.
#[test]
fn a_fact_of_the_turn_that_only_a_target_count_reads_is_recorded() {
    static ABILITIES: &[AbilityDef] = &[free(
        &[Effect::TapTarget],
        Some(TargetReq::up_to_amount(
            TargetSpec::Object(&Filter::CREATURE),
            &Amount::OpponentsAttackedThisTurn,
        )),
    )];
    let source = card(
        SOURCE,
        face("Counted Source", "{0}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        ABILITIES,
    );
    let seat = |n: u8| PlayerId::new(n);
    let mut engine = bench(
        7121,
        vec![source, body()],
        [
            Seat::with(&[SOURCE, BODY, BODY, BODY]).at(20),
            Seat::with(&[]).at(20),
            Seat::with(&[]).at(20),
        ],
    );
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (bodies[0], Defender::Player(seat(1))),
                    (bodies[1], Defender::Player(seat(2))),
                    (bodies[2], Defender::Player(seat(2))),
                ],
            },
        )
        .expect("attacks two of them");
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    let source = the(&engine, ZoneLocation::Battlefield, SOURCE);
    activate(&mut engine, me(), source, 0);
    assert_eq!(asked(&engine), (3, 0, 0, 2));
}

/// "Whenever this creature attacks, goad up to X target creatures" and
/// "whenever you attack, put a +1/+1 counter on each of up to X target
/// creatures you control", X being the number of opponents you attacked this
/// turn: with nothing else at the table that reads it, the attack that
/// triggers the ability counts, and each opponent once.
#[test]
fn an_attack_trigger_targets_as_many_as_opponents_were_attacked() {
    const ATTACKED: &Amount = &Amount::OpponentsAttackedThisTurn;
    static GOADS: &[AbilityDef] = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::Goad {
            target: TargetSpec::Object(&Filter::CREATURE)
        }],
        targets = Some(TargetReq::up_to_amount(
            TargetSpec::Object(&Filter::CREATURE),
            ATTACKED
        ))
    )];
    static GROWS: &[AbilityDef] = &[triggered!(
        Trigger::OneOrMoreAttack(&Filter::YOUR_CREATURE),
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1)
        }],
        targets = Some(TargetReq::up_to_amount(
            TargetSpec::Object(&Filter::YOUR_CREATURE),
            ATTACKED
        ))
    )];
    let seat = |n: u8| PlayerId::new(n);
    // Whom the source and the two bodies attack, and how many that makes.
    for (abilities, grows) in [(GOADS, false), (GROWS, true)] {
        for (attacked, expected) in [(vec![1], 1), (vec![1, 1], 1), (vec![1, 2, 2], 2)] {
            let source = card(
                SOURCE,
                creature_face("Counted Captain", "{0}", 2, 2),
                KeywordSet::EMPTY,
                abilities,
            );
            let mut engine = bench_now(
                7446,
                vec![source, body()],
                [
                    Seat::with(&[SOURCE, BODY, BODY]).at(20),
                    Seat::with(&[BODY]).at(20),
                    Seat::with(&[BODY]).at(20),
                ],
            );
            walk_until(
                &mut engine,
                |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
            );
            let mine: Vec<ObjectId> = [SOURCE, BODY]
                .iter()
                .flat_map(|&index| objects(&engine, ZoneLocation::Battlefield, index))
                .filter(|&id| {
                    engine
                        .state()
                        .object(id)
                        .is_some_and(|o| o.controller == me())
                })
                .collect();
            let attackers = mine
                .iter()
                .zip(&attacked)
                .map(|(&creature, &who)| (creature, Defender::Player(seat(who))))
                .collect();
            engine
                .apply(me(), PlayerAction::DeclareAttackers { attackers })
                .expect("each may be attacked");
            let options = if grows { 3 } else { 5 };
            assert_eq!(asked(&engine), (options, 0, 0, expected), "{attacked:?}");
            let named = &mine[..expected as usize];
            choose(&mut engine, named, &[]);
            walk_until(&mut engine, |e| e.state().zones.stack_is_empty());
            for &id in &mine {
                let object = engine.state().object(id).expect("it attacks");
                assert_eq!(
                    if grows {
                        object.counters.get(CounterKind::P1P1) == 1
                    } else {
                        crate::combat::goad::is_goaded(engine.state(), object)
                    },
                    named.contains(&id)
                );
            }
        }
    }
}

/// Wherever a counted requirement or a counted division can stand, the scans
/// for what a card reads find its amount.
#[test]
fn the_scans_for_what_a_card_reads_see_every_counted_requirement() {
    use crate::state::reads::{
        card_reads_cast_origin_zone, card_reads_opponents_attacked, card_reads_zone_changes,
    };
    use baylee_cards_dsl::{DivisionAmount, ReflexiveWhen, TriggerRemember, ZoneRef, ZoneSel};
    const ATTACKED: TargetReq = TargetReq::up_to_amount(
        TargetSpec::Object(&Filter::CREATURE),
        &Amount::OpponentsAttackedThisTurn,
    );
    const ONE: TargetReq = TargetReq::one(TargetSpec::Object(&Filter::CREATURE));
    static FROM_EXILE: Filter = Filter::CastFromZone(ZoneRef::Exile);
    static FRESH: Filter = Filter::EnteredCurrentZoneThisTurn(Some(ZoneRef::Battlefield));
    static CARDS: &[&[AbilityDef]] = &[
        &[free(&[Effect::TapTarget], Some(ATTACKED))],
        &[spell!(
            &[Effect::TapTarget],
            targets = Some(ONE),
            second_targets = Some(ATTACKED)
        )],
        &[triggered!(
            Trigger::ETB,
            &[Effect::TapTarget],
            targets = Some(ATTACKED)
        )],
        &[loyalty!(1, &[Effect::TapTarget], targets = Some(ATTACKED))],
        &[modal_triggered!(
            Trigger::ETB,
            &[
                mode!(&[Effect::TapTarget], targets = Some(ONE)),
                mode!(&[Effect::TapTarget], targets = Some(ATTACKED)),
            ]
        )],
        &[triggered!(
            Trigger::ETB,
            &[Effect::ReflexiveTrigger {
                when: ReflexiveWhen::Always,
                once: true,
                condition: None,
                targets: Some(ATTACKED),
                remember: TriggerRemember::None,
                effects: &[Effect::TapTarget],
            }]
        )],
    ];
    static PLAIN: &[AbilityDef] = &[free(&[Effect::TapTarget], Some(ONE))];
    static ORIGIN: &[AbilityDef] = &[free(
        &[Effect::TapTarget],
        Some(TargetReq::up_to_amount(
            TargetSpec::Object(&Filter::CREATURE),
            &Amount::CountOf {
                filter: &FROM_EXILE,
                zone: ZoneSel::Battlefield,
            },
        )),
    )];
    static DIVIDED: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[Effect::DealDamageDivided {
            amount: DivisionAmount::Counted(&Amount::CountOf {
                filter: &FRESH,
                zone: ZoneSel::Battlefield,
            }),
        }],
        targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 255))
    )];
    let of = |abilities| {
        card(
            SOURCE,
            face("Counted Source", "{0}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    for (n, abilities) in CARDS.iter().enumerate() {
        assert!(card_reads_opponents_attacked(of(abilities)), "card {n}");
    }
    assert!(!card_reads_opponents_attacked(of(PLAIN)));
    assert!(card_reads_cast_origin_zone(of(ORIGIN)));
    assert!(!card_reads_cast_origin_zone(of(PLAIN)));
    assert!(card_reads_zone_changes(
        of(DIVIDED),
        baylee_core::preset::RULES_REVISION
    ));
    assert!(!card_reads_zone_changes(
        of(PLAIN),
        baylee_core::preset::RULES_REVISION
    ));
    let kicked = card(
        SOURCE,
        baylee_cards_dsl::FaceDef {
            rare: rare(baylee_cards_dsl::FaceRare {
                kicked_targets: Some(ATTACKED),
                ..baylee_cards_dsl::FaceRare::NONE
            }),
            ..face("Counted Source", "{0}", TypeSet::SORCERY)
        },
        KeywordSet::EMPTY,
        PLAIN,
    );
    assert!(card_reads_opponents_attacked(kicked));
}
