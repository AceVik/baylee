//! Damage a triggered ability divides (CR 601.2d, by CR 603.3d): among
//! players as well as permanents, and a total that is counted as the targets
//! are chosen.

use super::*;
use crate::choice::{NumberPrompt, TargetRef};
use crate::zone::ZoneLocation;
use baylee_cards_dsl::prelude::{spell, triggered};
use baylee_cards_dsl::{
    Amount, CounterKind, DivisionAmount, Filter, Modifier, TargetSpec, Trigger, ZoneSel,
};

pub(super) const SOURCE: u32 = 99_620;
pub(super) const BODY: u32 = 99_621;
pub(super) const RIG: u32 = 99_622;

pub(super) const fn seat(n: u8) -> PlayerId {
    PlayerId::new(n)
}

const ONE_TO_THREE: Option<TargetReq> = Some(TargetReq {
    min: 1,
    ..TargetReq::up_to(TargetSpec::AnyTarget, 3)
});
const ANY_NUMBER: Option<TargetReq> = Some(TargetReq::up_to(TargetSpec::AnyTarget, 255));
const ANY_CREATURES: Option<TargetReq> =
    Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 255));

/// A 1/9 that can be sacrificed for nothing, or grow by four.
pub(super) fn body() -> &'static CardDef {
    static ABILITIES: &[AbilityDef] = &[
        free(&[Effect::SacrificeSelf], None),
        free(
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(4),
            }],
            None,
        ),
    ];
    card(
        BODY,
        creature_face("Divided Body", "{1}", 1, 9),
        KeywordSet::EMPTY,
        ABILITIES,
    )
}

/// Copies a spell with new targets, is sacrificed, or copies an ability.
pub(super) fn rig() -> &'static CardDef {
    static ABILITIES: &[AbilityDef] = &[
        free(
            &[Effect::CopyTargetSpell { mods: &[] }],
            Some(TargetReq::one(TargetSpec::Spell(&Filter::Any))),
        ),
        free(&[Effect::SacrificeSelf], None),
        free(
            &[Effect::CopyTargetAbility],
            Some(TargetReq::one(TargetSpec::AbilityOnStack(&Filter::Any))),
        ),
    ];
    card(
        RIG,
        face("Divided Rig", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        ABILITIES,
    )
}

/// The card under test: a 2/2 for nothing with these abilities.
pub(super) fn source(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        SOURCE,
        creature_face("Divided Source", "{0}", 2, 2),
        KeywordSet::EMPTY,
        abilities,
    )
}

pub(super) fn board<const N: usize>(
    seed: u64,
    source: &'static CardDef,
    seats: [Seat; N],
) -> Bench {
    let mut engine = bench(seed, vec![source, body(), rig()], seats);
    to_main(&mut engine, me());
    engine
}

pub(super) fn cast(engine: &mut Bench) -> ObjectId {
    let held = the(engine, ZoneLocation::Hand(me()), SOURCE);
    engine
        .apply(me(), PlayerAction::CastSpell { card: held })
        .expect("the spell is offered");
    held
}

/// Walks to the target question and gives its bounds.
#[track_caller]
pub(super) fn bounds(engine: &mut Bench) -> (u32, u32) {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { min, max, .. } = engine.pending() else {
        unreachable!("walked to it")
    };
    (*min, *max)
}

#[track_caller]
pub(super) fn name(engine: &mut Bench, objects: &[ObjectId], players: &[PlayerId]) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: objects.to_vec(),
                players: players.to_vec(),
            },
        )
        .expect("the answer is within what was asked");
}

/// Answers every share question with the next of `shares`, and gives what
/// was asked: who it is for, and the least and the most it may get.
#[track_caller]
pub(super) fn divide(
    engine: &mut Bench,
    shares: &[u32],
) -> Vec<(Result<ObjectId, PlayerId>, u32, u32)> {
    let mut asked = Vec::new();
    for share in shares {
        let Pending::ChooseNumber {
            player,
            min,
            max,
            reason:
                NumberPrompt::DivideDamage { target, .. } | NumberPrompt::DivideCounters { target, .. },
        } = engine.pending().clone()
        else {
            panic!("expected a share question, got {:?}", engine.pending())
        };
        assert_eq!(player, me());
        let target = match target {
            TargetRef::Object(reference) => Ok(reference.object),
            TargetRef::Player(player) => Err(player),
        };
        asked.push((target, min, max));
        engine
            .apply(me(), PlayerAction::ChooseNumber(*share))
            .expect("a share within the question");
    }
    assert!(
        !matches!(engine.pending(), Pending::ChooseNumber { .. }),
        "the last target takes the rest unasked: {:?}",
        engine.pending()
    );
    asked
}

pub(super) fn lives<const N: usize>(engine: &Bench) -> [i32; N] {
    std::array::from_fn(|n| life(engine, seat(n as u8)))
}

pub(super) fn marked(engine: &Bench, id: ObjectId) -> u32 {
    u32::from(engine.state().object(id).expect("it lives").damage)
}

/// "When this enters, it deals 3 damage divided as you choose among one, two,
/// or three targets."
const THREE: &[AbilityDef] = &[triggered!(
    Trigger::ETB,
    &[Effect::DealDamageDivided {
        amount: DivisionAmount::Fixed(3),
    }],
    targets = ONE_TO_THREE
)];

fn three_on_the_table(seed: u64) -> (Bench, ObjectId) {
    let mut engine = board(
        seed,
        source(THREE),
        [
            Seat::with(&[BODY]).holding(&[SOURCE]).at(20),
            Seat::with(&[]).at(20),
            Seat::with(&[]).at(20),
        ],
    );
    let creature = the(&engine, ZoneLocation::Battlefield, BODY);
    cast(&mut engine);
    assert_eq!(bounds(&mut engine), (1, 3));
    (engine, creature)
}

/// A creature and two players: each is asked about in turn, permanents
/// first, and gets at least 1. One player alone takes all of it.
#[test]
fn a_trigger_divides_among_permanents_and_players() {
    let (mut engine, creature) = three_on_the_table(7301);
    name(&mut engine, &[creature], &[seat(1), seat(2)]);
    assert_eq!(
        divide(&mut engine, &[1, 1]),
        vec![(Ok(creature), 1, 1), (Err(seat(1)), 1, 1)]
    );
    settle(&mut engine, me());
    assert_eq!(marked(&engine, creature), 1);
    assert_eq!(lives(&engine), [20, 19, 19]);

    let (mut engine, creature) = three_on_the_table(7302);
    name(&mut engine, &[], &[seat(1), seat(2)]);
    assert_eq!(divide(&mut engine, &[2]), vec![(Err(seat(1)), 1, 2)]);
    settle(&mut engine, me());
    assert_eq!(marked(&engine, creature), 0);
    assert_eq!(lives(&engine), [20, 18, 19]);

    let (mut engine, _) = three_on_the_table(7303);
    name(&mut engine, &[], &[seat(2)]);
    assert_eq!(divide(&mut engine, &[]), vec![]);
    settle(&mut engine, me());
    assert_eq!(lives(&engine), [20, 20, 17]);
}

/// A target that is gone takes its share with it: the others get what was
/// announced for them and no more (CR 608.2b).
#[test]
fn the_share_of_a_lost_target_is_not_dealt() {
    let (mut engine, creature) = three_on_the_table(7304);
    name(&mut engine, &[creature], &[seat(1)]);
    divide(&mut engine, &[2]);
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    activate(&mut engine, me(), creature, 0);
    settle(&mut engine, me());
    assert_eq!(
        objects(&engine, ZoneLocation::Battlefield, BODY),
        vec![],
        "sacrificed over the trigger"
    );
    assert_eq!(lives(&engine), [20, 19, 20]);
}

/// "When this dies, it deals damage equal to its power divided as you choose
/// among any number of targets": the power it last had (CR 603.10a), with its
/// counters. A power of 0 has no damage to give, so it has no targets.
#[test]
fn a_dead_source_divides_its_last_power() {
    static ABILITIES: &[AbilityDef] = &[
        triggered!(
            Trigger::Dies(&Filter::This),
            &[Effect::DealDamageDivided {
                amount: DivisionAmount::Counted(&Amount::SourcePower),
            }],
            targets = ANY_NUMBER
        ),
        free(&[Effect::SacrificeSelf], None),
        free(
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(3),
            }],
            None,
        ),
        free(
            &[Effect::continuous(
                &Filter::This,
                Modifier::ModifyPT(-2, 0),
                baylee_cards_dsl::Duration::UntilEndOfTurn,
            )],
            None,
        ),
    ];
    let seats = || {
        [
            Seat::with(&[SOURCE]).at(20),
            Seat::with(&[]).at(20),
            Seat::with(&[]).at(20),
        ]
    };
    let mut engine = board(7305, source(ABILITIES), seats());
    let dying = the(&engine, ZoneLocation::Battlefield, SOURCE);
    activate(&mut engine, me(), dying, 2);
    settle(&mut engine, me());
    activate(&mut engine, me(), dying, 1);
    assert_eq!(bounds(&mut engine), (0, 3), "three players for 5 damage");
    name(&mut engine, &[], &[seat(1), seat(2)]);
    assert_eq!(divide(&mut engine, &[1]), vec![(Err(seat(1)), 1, 4)]);
    settle(&mut engine, me());
    assert_eq!(lives(&engine), [20, 19, 16], "5 in all, as it had 5 power");

    let mut engine = board(7306, source(ABILITIES), seats());
    let dying = the(&engine, ZoneLocation::Battlefield, SOURCE);
    activate(&mut engine, me(), dying, 3);
    settle(&mut engine, me());
    activate(&mut engine, me(), dying, 1);
    settle(&mut engine, me());
    assert_eq!(lives(&engine), [20, 20, 20], "no damage, and no question");
}

/// "X damage divided as you choose among any number of target creatures,
/// where X is the number of artifacts you control": never more targets than
/// damage, and the total is the one it was announced with.
#[test]
fn a_counted_total_caps_the_targets_and_stays() {
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[Effect::DealDamageDivided {
            amount: DivisionAmount::Counted(&Amount::CountOf {
                filter: &Filter::And(&[Filter::ARTIFACT, Filter::ControlledByYou]),
                zone: ZoneSel::Battlefield,
            }),
        }],
        targets = ANY_CREATURES
    )];
    for (artifacts, most) in [(0, None), (2, Some(2)), (3, Some(3))] {
        let mut engine = board(
            7307 + artifacts as u64,
            source(ABILITIES),
            [
                Seat::with(&vec![RIG; artifacts]).holding(&[SOURCE]),
                Seat::with(&[BODY, BODY, BODY, BODY]),
            ],
        );
        cast(&mut engine);
        let theirs = objects(&engine, ZoneLocation::Battlefield, BODY);
        let Some(most) = most else {
            settle(&mut engine, me());
            assert!(theirs.iter().all(|id| marked(&engine, *id) == 0));
            continue;
        };
        assert_eq!(bounds(&mut engine), (0, most), "{artifacts} artifacts");
        name(&mut engine, &theirs[..2], &[]);
        divide(&mut engine, &[1]);
        // One artifact fewer changes nothing any more.
        walk_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
        );
        let rig = objects(&engine, ZoneLocation::Battlefield, RIG)[0];
        activate(&mut engine, me(), rig, 1);
        settle(&mut engine, me());
        assert_eq!(
            theirs
                .iter()
                .map(|id| marked(&engine, *id))
                .collect::<Vec<_>>(),
            [1, artifacts as u32 - 1, 0, 0],
            "{artifacts} artifacts"
        );
    }
}

/// "Deals X damage divided as you choose …, where X is the greatest power
/// among creatures you control as you cast this spell": the creature may be
/// gone when it resolves, and a copy has the same division (CR 707.10).
#[test]
fn a_spell_and_its_copy_keep_the_division_they_were_cast_with() {
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[Effect::DealDamageDivided {
            amount: DivisionAmount::Counted(&Amount::GreatestPowerAmong(&Filter::YOUR_CREATURE)),
        }],
        targets = ANY_CREATURES
    )];
    let mut engine = board(
        7311,
        card(
            SOURCE,
            face("Divided Spell", "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            ABILITIES,
        ),
        [
            Seat::with(&[RIG, BODY]).holding(&[SOURCE]),
            Seat::with(&[BODY, BODY]),
        ],
    );
    let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
    let (mine, theirs): (Vec<_>, Vec<_>) = bodies.into_iter().partition(|id| {
        engine
            .state()
            .object(*id)
            .is_some_and(|o| o.controller == me())
    });
    activate(&mut engine, me(), mine[0], 1);
    settle(&mut engine, me());
    let rig = the(&engine, ZoneLocation::Battlefield, RIG);
    let spell = cast(&mut engine);
    assert_eq!(bounds(&mut engine), (0, 3), "three creatures, 5 damage");
    name(&mut engine, &theirs, &[]);
    assert_eq!(divide(&mut engine, &[3]), vec![(Ok(theirs[0]), 1, 4)]);
    activate(&mut engine, me(), rig, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![spell],
                players: vec![],
            },
        )
        .expect("the spell is a target");
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    activate(&mut engine, me(), mine[0], 0);
    // The copy keeps its targets.
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    while matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        name(&mut engine, &[], &[]);
    }
    settle(&mut engine, me());
    assert!(
        engine
            .state()
            .object(mine[0])
            .is_none_or(|o| o.zone != crate::zone::Zone::Battlefield)
    );
    assert_eq!(
        [marked(&engine, theirs[0]), marked(&engine, theirs[1])],
        [6, 4],
        "3 and 2, twice"
    );
}

/// "It deals 1 damage to target creature. Distribute three +1/+1 counters
/// among up to three target creatures": a copy that takes another creature for
/// one of the second targets gives it that one's share (CR 707.10c), and the
/// first target has none to give.
#[test]
fn a_copy_gives_its_new_second_target_the_share_of_the_old_one() {
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[
            Effect::DealDamage {
                amount: Amount::Fixed(1),
                target: TargetSpec::Object(&Filter::CREATURE),
            },
            Effect::WithSecondTarget(&[Effect::PutCountersDivided {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(3),
            }]),
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 3))
    )];
    let mut engine = board(
        7313,
        source(ABILITIES),
        [
            Seat::with(&[RIG, BODY, BODY, BODY, BODY]).holding(&[SOURCE]),
            Seat::with(&[]),
        ],
    );
    let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
    cast(&mut engine);
    bounds(&mut engine);
    name(&mut engine, &bodies[..1], &[]);
    assert_eq!(bounds(&mut engine), (0, 3));
    name(&mut engine, &bodies[1..3], &[]);
    assert_eq!(divide(&mut engine, &[2]), vec![(Ok(bodies[1]), 1, 2)]);
    copy_the_ability(&mut engine);
    for new in [&[][..], &bodies[3..], &[]] {
        bounds(&mut engine);
        name(&mut engine, new, &[]);
    }
    settle(&mut engine, me());
    let grown = |id: ObjectId| {
        engine
            .state()
            .object(id)
            .expect("it lives")
            .counters
            .get(CounterKind::P1P1)
    };
    assert_eq!(
        bodies.iter().map(|&id| grown(id)).collect::<Vec<_>>(),
        [0, 2, 2, 2]
    );
    assert_eq!(
        marked(&engine, bodies[0]),
        2,
        "1 of the ability, 1 of its copy"
    );
}

/// "It deals 4 damage divided as you choose among up to one target creature.
/// Tap up to two other target creatures": the first target has the shares,
/// however many second ones there may be, and a copy's new first target gets
/// the share of the old one.
#[test]
fn a_copy_moves_the_share_of_whoever_has_it() {
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[
            Effect::DealDamageDivided {
                amount: DivisionAmount::Fixed(4),
            },
            Effect::WithSecondTarget(&[Effect::TapTarget]),
        ],
        targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 1)),
        second_targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 2))
    )];
    let mut engine = board(
        7314,
        source(ABILITIES),
        [
            Seat::with(&[RIG, BODY, BODY, BODY]).holding(&[SOURCE]),
            Seat::with(&[]),
        ],
    );
    let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
    cast(&mut engine);
    bounds(&mut engine);
    name(&mut engine, &bodies[..1], &[]);
    bounds(&mut engine);
    name(&mut engine, &bodies[1..2], &[]);
    assert_eq!(divide(&mut engine, &[]), vec![]);
    copy_the_ability(&mut engine);
    for new in [&bodies[2..3], &[]] {
        bounds(&mut engine);
        name(&mut engine, new, &[]);
    }
    settle(&mut engine, me());
    assert_eq!(
        bodies
            .iter()
            .map(|id| marked(&engine, *id))
            .collect::<Vec<_>>(),
        [4, 0, 4]
    );
}

/// Copies the ability on top of the stack with the rig.
#[track_caller]
fn copy_the_ability(engine: &mut Bench) {
    let rig = the(engine, ZoneLocation::Battlefield, RIG);
    let ability = *engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .expect("the ability is on the stack");
    activate(engine, me(), rig, 2);
    name(engine, &[ability], &[]);
}

const fn when_you_do(targets: Option<TargetReq>, effects: &'static [Effect]) -> [Effect; 1] {
    [Effect::ReflexiveTrigger {
        when: baylee_cards_dsl::ReflexiveWhen::Always,
        once: true,
        condition: None,
        targets,
        remember: baylee_cards_dsl::TriggerRemember::None,
        effects,
    }]
}

static SEVEN: &[AbilityDef] = &[triggered!(
    Trigger::ETB,
    &when_you_do(
        Some(TargetReq {
            min: 1,
            ..TargetReq::up_to(TargetSpec::AnyTarget, 2)
        }),
        &[Effect::DealDamageDivided {
            amount: DivisionAmount::Fixed(7),
        }],
    )
)];

/// What a reflexive trigger divided stays divided: the share of a target that
/// is gone is dealt to nobody (CR 608.2b), and a copy of the trigger has the
/// same shares for the targets it takes instead (CR 707.10c).
#[test]
fn a_reflexive_division_outlives_its_targets_and_is_copied() {
    let on_the_stack = |seed| {
        let mut engine = board(
            seed,
            source(SEVEN),
            [
                Seat::with(&[RIG, BODY, BODY]).holding(&[SOURCE]).at(20),
                Seat::with(&[]).at(20),
            ],
        );
        let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
        cast(&mut engine);
        bounds(&mut engine);
        name(&mut engine, &bodies[..1], &[seat(1)]);
        assert_eq!(divide(&mut engine, &[3]), vec![(Ok(bodies[0]), 1, 6)]);
        (engine, bodies)
    };
    let (mut engine, bodies) = on_the_stack(7315);
    activate(&mut engine, me(), bodies[0], 0);
    settle(&mut engine, me());
    assert_eq!(lives(&engine), [20, 16]);
    assert_eq!(marked(&engine, bodies[1]), 0);

    let (mut engine, bodies) = on_the_stack(7316);
    copy_the_ability(&mut engine);
    bounds(&mut engine);
    name(&mut engine, &bodies[1..], &[]);
    bounds(&mut engine);
    name(&mut engine, &[], &[]);
    settle(&mut engine, me());
    assert_eq!(
        [marked(&engine, bodies[0]), marked(&engine, bodies[1])],
        [3, 3]
    );
    assert_eq!(lives(&engine), [20, 12], "4, twice");
}

/// "When you do, it deals 7 damage divided as you choose among one or two
/// targets": a reflexive trigger is asked as it goes on the stack
/// (CR 603.12, 603.3d), and its counted total caps its targets too.
#[test]
fn a_reflexive_trigger_divides_as_it_goes_on_the_stack() {
    static PER_ARTIFACT: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &when_you_do(
            Some(TargetReq::up_to(TargetSpec::AnyTarget, 2)),
            &[Effect::DealDamageDivided {
                amount: DivisionAmount::Counted(&Amount::CountOf {
                    filter: &Filter::And(&[Filter::ARTIFACT, Filter::ControlledByYou]),
                    zone: ZoneSel::Battlefield,
                }),
            }],
        )
    )];
    let seats = |artifacts: usize| {
        [
            Seat::with(&vec![RIG; artifacts]).holding(&[SOURCE]).at(20),
            Seat::with(&[BODY]).at(20),
        ]
    };
    let mut engine = board(7312, source(SEVEN), seats(0));
    let creature = the(&engine, ZoneLocation::Battlefield, BODY);
    cast(&mut engine);
    assert_eq!(bounds(&mut engine), (1, 2));
    name(&mut engine, &[creature], &[seat(1)]);
    assert_eq!(divide(&mut engine, &[3]), vec![(Ok(creature), 1, 6)]);
    settle(&mut engine, me());
    assert_eq!(marked(&engine, creature), 3);
    assert_eq!(lives(&engine), [20, 16]);

    for artifacts in [0_usize, 1] {
        let mut engine = board(
            7313 + artifacts as u64,
            source(PER_ARTIFACT),
            seats(artifacts),
        );
        cast(&mut engine);
        if artifacts == 1 {
            assert_eq!(bounds(&mut engine), (0, 1), "1 damage has one target");
            name(&mut engine, &[], &[seat(1)]);
            assert_eq!(divide(&mut engine, &[]), vec![]);
        }
        settle(&mut engine, me());
        assert_eq!(lives(&engine), [20, 20 - artifacts as i32]);
    }
}
