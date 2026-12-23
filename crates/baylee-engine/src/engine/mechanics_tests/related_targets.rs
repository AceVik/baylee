//! One group of targets that stand in a relation to one another
//! (`TargetConstraint::Related`): asked for one at a time, each step offering
//! what leaves a way to the whole group (CR 601.2c, 602.2b, 603.3d), held to
//! the relation as it resolves (CR 608.2b) and when targets change (CR 115.7).

use super::*;
use crate::zone::{Zone, ZoneLocation};
use baylee_cards_dsl::prelude::{loyalty, mode, spell, static_ability, triggered};
use baylee_cards_dsl::{
    Amount, Duration, Filter, Modifier, PlayerRel, TargetConstraint, TargetRelation, TargetSpec,
    Trigger,
};
use baylee_core::generated::subtypes::creature::{BEAR, ELF, WOLF};

const SOURCE: u32 = 99_700;
const RIG: u32 = 99_701;
/// Creatures: a Bear 2/2, another Bear 1/3, a Wolf 2/2, an Elf Bear 1/3.
const BEARS: u32 = 99_710;
const CUB: u32 = 99_711;
const HOUND: u32 = 99_712;
const DRUID: u32 = 99_713;

const CREATURES: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
static BOUNCE: &[Effect] = &[Effect::bounce(CREATURES)];
static EXCHANGE: &[Effect] = &[Effect::ExchangeControl];

#[allow(clippy::unnecessary_wraps)] // the shape of the field it fills
const fn two(relation: TargetRelation) -> Option<TargetReq> {
    Some(TargetReq::exactly(CREATURES, 2).with_constraint(TargetConstraint::Related(relation)))
}

#[allow(clippy::unnecessary_wraps)]
const fn any_number(relation: TargetRelation) -> Option<TargetReq> {
    Some(TargetReq::up_to(CREATURES, u8::MAX).with_constraint(TargetConstraint::Related(relation)))
}

const APART: Option<TargetReq> = two(TargetRelation::DifferentControllers);

fn creatures() -> Vec<&'static CardDef> {
    [
        (BEARS, "Related Bears", 2, 2, &[BEAR][..]),
        (CUB, "Related Cub", 1, 3, &[BEAR]),
        (HOUND, "Related Hound", 2, 2, &[WOLF]),
        (DRUID, "Related Druid", 1, 3, &[ELF, BEAR]),
    ]
    .into_iter()
    .map(|(index, name, power, toughness, kinds)| {
        let mut face = creature_face(name, "{1}", power, toughness);
        face.subtypes = kinds;
        card(index, face, KeywordSet::EMPTY, &[])
    })
    .collect()
}

/// Points a spell elsewhere, takes control of a creature, or destroys one.
fn rig() -> &'static CardDef {
    static ABILITIES: &[AbilityDef] = &[
        free(
            &[Effect::ChooseNewTargets],
            Some(TargetReq::one(TargetSpec::Spell(&Filter::Any))),
        ),
        free(
            &[Effect::GainControlEx {
                target: CREATURES,
                to: PlayerRel::You,
                duration: Duration::Permanent,
                untap: false,
                haste_until_eot: false,
            }],
            Some(TargetReq::one(CREATURES)),
        ),
        free(
            &[Effect::destroy(CREATURES)],
            Some(TargetReq::one(CREATURES)),
        ),
    ];
    card(
        RIG,
        face("Related Rig", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        ABILITIES,
    )
}

fn board<const N: usize>(seed: u64, source: &'static CardDef, seats: [Seat; N]) -> Bench {
    let mut cards = creatures();
    cards.extend([source, rig()]);
    let mut engine = bench(seed, cards, seats);
    to_main(&mut engine, me());
    engine
}

fn instant(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        SOURCE,
        face("Related Spell", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn permanent(types: TypeSet, abilities: &'static [AbilityDef]) -> &'static CardDef {
    let mut face = face("Related Source", "{0}", types);
    if types.contains(TypeSet::PLANESWALKER) {
        face.loyalty = Some(3);
    }
    card(SOURCE, face, KeywordSet::EMPTY, abilities)
}

fn castable(engine: &Bench) -> bool {
    let held = the(engine, ZoneLocation::Hand(me()), SOURCE);
    offer(engine).1.castable.contains(&held)
}

fn cast(engine: &mut Bench) -> ObjectId {
    let held = the(engine, ZoneLocation::Hand(me()), SOURCE);
    engine
        .apply(me(), PlayerAction::CastSpell { card: held })
        .expect("the spell is offered");
    held
}

/// The options of the step that stands, and whether it has to be answered
/// with one of them. A step names one target at most.
#[track_caller]
fn step(engine: &Bench) -> (Vec<ObjectId>, bool) {
    let Pending::ChooseTargets {
        options,
        player_options,
        min,
        max: 1,
        ..
    } = engine.pending()
    else {
        panic!("expected one step, got {:?}", engine.pending())
    };
    assert!(player_options.is_empty());
    let mut options = options.clone();
    options.sort_unstable();
    (options, *min == 1)
}

fn name(engine: &mut Bench, objects: &[ObjectId]) -> Result<(), EngineError> {
    let player = engine.pending().asked().expect("somebody is asked");
    engine.apply(
        player,
        PlayerAction::ChooseTargets {
            objects: objects.to_vec(),
            players: vec![],
        },
    )
}

fn on_table(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn in_hands(engine: &Bench) -> usize {
    [me(), them(), PlayerId::new(2)]
        .iter()
        .filter(|seat| usize::from(seat.get()) < engine.state().players.len())
        .map(|seat| {
            [BEARS, CUB, HOUND, DRUID]
                .iter()
                .map(|index| objects(engine, ZoneLocation::Hand(*seat), *index).len())
                .sum::<usize>()
        })
        .sum()
}

fn sorted<const N: usize>(mut ids: [ObjectId; N]) -> Vec<ObjectId> {
    ids.sort_unstable();
    ids.to_vec()
}

/// "Return two target creatures controlled by different players", in every
/// place a requirement is announced. The first step offers what has a
/// partner, the second its partners; where nobody has one, the spell or
/// ability is not offered (CR 601.2c, 602.2b) and a trigger is removed
/// (CR 603.3d).
#[test]
#[allow(clippy::too_many_lines)] // one group, in every place it is asked for
fn two_targets_are_named_one_after_the_other_wherever_they_are_asked() {
    static SPELL: &[AbilityDef] = &[spell!(BOUNCE, targets = APART)];
    static MODES: &[AbilityDef] = &[AbilityDef::ModalSpell {
        choose: baylee_cards_dsl::ModeCount::ONE,
        modes: &[
            mode!(&[Effect::DrawCards {
                amount: Amount::Fixed(1)
            }]),
            mode!(BOUNCE, targets = APART),
        ],
    }];
    static ACTIVATED: &[AbilityDef] = &[free(BOUNCE, APART)];
    static ENTERS: &[AbilityDef] = &[triggered!(Trigger::ETB, BOUNCE, targets = APART)];
    static LOYALTY: &[AbilityDef] = &[loyalty!(1, BOUNCE, targets = APART)];
    static GRANTED: AbilityDef = triggered!(Trigger::ETB, BOUNCE, targets = APART);
    static GRANTS: &[AbilityDef] = &[static_ability!(
        Filter::This,
        Modifier::GrantTriggeredDefinition(&GRANTED)
    )];
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Way {
        Cast,
        Mode,
        Activate,
        Enters,
    }
    for (way, types, abilities) in [
        (Way::Cast, TypeSet::SORCERY, SPELL),
        (Way::Mode, TypeSet::SORCERY, MODES),
        (Way::Activate, TypeSet::ARTIFACT, ACTIVATED),
        (Way::Activate, TypeSet::PLANESWALKER, LOYALTY),
        (Way::Enters, TypeSet::ARTIFACT, ENTERS),
        (Way::Enters, TypeSet::ARTIFACT, GRANTS),
    ] {
        for partner in [false, true] {
            let said = format!("{way:?} {types:?}, a creature of mine: {partner}");
            let mut mine = Seat::with(if partner { &[BEARS] } else { &[] });
            if way == Way::Activate {
                mine.battlefield.push(SOURCE);
            } else {
                mine = mine.holding(&[SOURCE]);
            }
            let source = permanent(types, abilities);
            let mut engine = board(7201, source, [mine, Seat::with(&[CUB, HOUND])]);
            let source = (way == Way::Activate).then(|| on_table(&engine, SOURCE));
            match (way, source) {
                (Way::Activate, Some(source)) => {
                    assert_eq!(
                        offer(&engine).1.abilities.contains(&(source, 0)),
                        partner,
                        "{said}"
                    );
                    if partner {
                        activate(&mut engine, me(), source, 0);
                    }
                }
                (Way::Cast, _) => {
                    assert_eq!(castable(&engine), partner, "{said}");
                    if partner {
                        cast(&mut engine);
                    }
                }
                (Way::Mode, _) => {
                    cast(&mut engine);
                    if let Pending::ChooseCastMode { options, .. } = engine.pending() {
                        assert_eq!(options.len(), 1 + usize::from(partner), "{said}");
                        let last = options.len() - 1;
                        engine
                            .apply(me(), PlayerAction::ChooseMode(last))
                            .expect("the mode is offered");
                    }
                }
                _ => {
                    cast(&mut engine);
                    walk_until(&mut engine, |e| {
                        matches!(e.pending(), Pending::ChooseTargets { .. })
                            || (e.state().zones.stack_is_empty()
                                && !objects(e, ZoneLocation::Battlefield, SOURCE).is_empty())
                    });
                }
            }
            if !partner {
                assert!(
                    !matches!(engine.pending(), Pending::ChooseTargets { .. }),
                    "{said}: nothing with a partner is nothing to ask"
                );
                continue;
            }
            let (bears, cub, hound) = (
                on_table(&engine, BEARS),
                on_table(&engine, CUB),
                on_table(&engine, HOUND),
            );
            assert_eq!(step(&engine), (sorted([bears, cub, hound]), true), "{said}");
            name(&mut engine, &[cub]).expect("a first target");
            assert_eq!(step(&engine), (vec![bears], true), "{said}");
            assert_eq!(engine.decision_context().first_targets, [cub], "{said}");
            name(&mut engine, &[bears]).expect("its partner");
            settle(&mut engine, me());
            assert_eq!(in_hands(&engine), 2, "{said}");
            assert_eq!(on_table(&engine, HOUND), hound, "{said}");
        }
    }
}

/// What each relation offers after a first target, and what has no partner
/// and is not offered at all.
#[test]
fn a_step_offers_what_the_relation_leaves() {
    static SHARED: &[AbilityDef] = &[spell!(
        BOUNCE,
        targets = two(TargetRelation::SharesCreatureType)
    )];
    static AS_TOUGH: &[AbilityDef] =
        &[spell!(BOUNCE, targets = two(TargetRelation::SameToughness))];
    static NAMED: &[AbilityDef] = &[spell!(
        BOUNCE,
        targets = two(TargetRelation::DifferentNames)
    )];
    static TYPED: &[AbilityDef] = &[spell!(
        BOUNCE,
        targets = two(TargetRelation::SharesCardType)
    )];
    for (abilities, first, then) in [
        // The hound shares no type with the others.
        (SHARED, &[BEARS, CUB, DRUID][..], &[CUB, DRUID][..]),
        (AS_TOUGH, &[BEARS, CUB, HOUND, DRUID], &[HOUND]),
        (NAMED, &[BEARS, CUB, HOUND, DRUID], &[CUB, HOUND, DRUID]),
        (TYPED, &[BEARS, CUB, HOUND, DRUID], &[CUB, HOUND, DRUID]),
    ] {
        let mut engine = board(
            7202,
            instant(abilities),
            [
                Seat::with(&[BEARS, CUB, HOUND, DRUID]).holding(&[SOURCE]),
                Seat::with(&[]),
            ],
        );
        cast(&mut engine);
        let ids = |engine: &Bench, kinds: &[u32]| {
            let mut ids: Vec<_> = kinds.iter().map(|index| on_table(engine, *index)).collect();
            ids.sort_unstable();
            ids
        };
        assert_eq!(step(&engine), (ids(&engine, first), true));
        let bears = on_table(&engine, BEARS);
        name(&mut engine, &[bears]).expect("a first target");
        assert_eq!(step(&engine), (ids(&engine, then), true));
    }
}

/// "Any number of target creatures controlled by different players": each step
/// may be the last, and the group is full once every player has a target.
#[test]
fn an_open_number_ends_at_any_step() {
    static SPELL: &[AbilityDef] = &[spell!(
        BOUNCE,
        targets = any_number(TargetRelation::DifferentControllers)
    )];
    for named in 0..=3_usize {
        let mut engine = board(
            7203,
            instant(SPELL),
            [
                Seat::with(&[BEARS, DRUID]).holding(&[SOURCE]),
                Seat::with(&[CUB]),
                Seat::with(&[HOUND]),
            ],
        );
        cast(&mut engine);
        for (at, index) in [BEARS, CUB, HOUND].into_iter().enumerate() {
            let (options, required) = step(&engine);
            assert!(!required, "an open number asks for none");
            assert_eq!(options.len(), [4, 2, 1][at]);
            if at == named {
                name(&mut engine, &[]).expect("that is all of them");
                break;
            }
            let target = on_table(&engine, index);
            name(&mut engine, &[target]).expect("the step is answered");
        }
        assert!(
            !matches!(engine.pending(), Pending::ChooseTargets { .. }),
            "nobody is asked a fourth time"
        );
        settle(&mut engine, me());
        assert_eq!(in_hands(&engine), named);
    }
}

/// A refused answer leaves the step as it stood. A cast can be taken back in
/// the middle of it, and nothing of it is left: the game is the one it is
/// when the cast is taken back before a target was named.
#[test]
fn a_step_refuses_what_it_does_not_offer_and_the_cast_can_be_taken_back() {
    static SPELL: &[AbilityDef] = &[spell!(BOUNCE, targets = APART)];
    let taken_back = |named: bool| {
        let mut engine = board(
            7204,
            instant(SPELL),
            [
                Seat::with(&[BEARS]).holding(&[SOURCE]),
                Seat::with(&[CUB, HOUND]),
            ],
        );
        let (bears, cub, hound) = (
            on_table(&engine, BEARS),
            on_table(&engine, CUB),
            on_table(&engine, HOUND),
        );
        let held = cast(&mut engine);
        if named {
            name(&mut engine, &[cub]).expect("a first target");
            let before = engine.snapshot_hash();
            for wrong in [&[hound][..], &[cub], &[bears, hound], &[]] {
                assert!(name(&mut engine, wrong).is_err(), "{wrong:?}");
                assert_eq!(engine.snapshot_hash(), before, "{wrong:?}");
                assert_eq!(step(&engine), (vec![bears], true), "{wrong:?}");
            }
        }
        engine
            .apply(me(), PlayerAction::CancelCast)
            .expect("a cast is taken back");
        assert!(engine.related_chosen().is_none());
        assert_eq!(the(&engine, ZoneLocation::Hand(me()), SOURCE), held);
        let hash = engine.snapshot_hash();
        // And again from the start.
        cast(&mut engine);
        assert_eq!(step(&engine).0.len(), 3);
        hash
    };
    assert_eq!(taken_back(true), taken_back(false));
}

/// What was named so far decides the next step, so it is part of the game's
/// identity while the question stands.
#[test]
fn a_named_target_is_part_of_the_position() {
    static SPELL: &[AbilityDef] = &[spell!(
        BOUNCE,
        targets = any_number(TargetRelation::DifferentControllers)
    )];
    let hash = |first: u32| {
        let mut engine = board(
            7205,
            instant(SPELL),
            [
                Seat::with(&[BEARS]).holding(&[SOURCE]),
                Seat::with(&[CUB, HOUND]),
            ],
        );
        cast(&mut engine);
        let target = on_table(&engine, first);
        name(&mut engine, &[target]).expect("a first target");
        assert_eq!(step(&engine), (vec![on_table(&engine, BEARS)], false));
        engine.snapshot_hash()
    };
    assert_ne!(hash(CUB), hash(HOUND));
}

/// A player who leaves in the middle takes their creatures along. The group
/// is asked for again from what is left (CR 800.4a), and where that holds no
/// group the cast is reversed (CR 601.2).
#[test]
fn a_departure_starts_the_group_again() {
    static SPELL: &[AbilityDef] = &[spell!(BOUNCE, targets = APART)];
    for left in [true, false] {
        let mut engine = board(
            7206,
            instant(SPELL),
            [
                Seat::with(if left { &[BEARS] } else { &[] }).holding(&[SOURCE]),
                Seat::with(&[CUB]),
                Seat::with(&[HOUND]),
            ],
        );
        let hound = on_table(&engine, HOUND);
        cast(&mut engine);
        let cub = on_table(&engine, CUB);
        name(&mut engine, &[cub]).expect("a first target");
        engine
            .apply(them(), PlayerAction::Concede)
            .expect("a player may concede");
        if left {
            let bears = on_table(&engine, BEARS);
            assert_eq!(step(&engine), (sorted([bears, hound]), true));
            name(&mut engine, &[hound]).expect("a first target");
            name(&mut engine, &[bears]).expect("its partner");
            settle(&mut engine, me());
            assert_eq!(in_hands(&engine), 2);
        } else {
            assert!(
                matches!(engine.pending(), Pending::Priority { player, .. } if *player == me()),
                "{:?}",
                engine.pending()
            );
            assert!(!castable(&engine));
        }
    }
}

/// CR 608.2b as the rulings on these cards read it: two that share a
/// controller by now are both illegal; a third one with its own is not. One
/// that left is judged by what it last was, and the other is still acted on
/// where the relation held then.
#[test]
fn the_relation_is_held_to_again_on_resolution() {
    static SPELL: &[AbilityDef] = &[spell!(
        BOUNCE,
        targets = any_number(TargetRelation::DifferentControllers)
    )];
    const TAKE: u32 = 1;
    const DESTROY: u32 = 2;
    for (named, respond, taken, returned) in [
        (&[BEARS, CUB][..], TAKE, CUB, 0),
        (&[BEARS, CUB, HOUND], TAKE, CUB, 1),
        (&[BEARS, CUB], DESTROY, CUB, 1),
        (&[BEARS, CUB], TAKE, DRUID, 2),
    ] {
        let mut engine = board(
            7207,
            instant(SPELL),
            [
                Seat::with(&[BEARS, RIG]).holding(&[SOURCE]),
                Seat::with(&[CUB, DRUID]),
                Seat::with(&[HOUND]),
            ],
        );
        cast(&mut engine);
        for index in named {
            let target = on_table(&engine, *index);
            name(&mut engine, &[target]).expect("a target");
        }
        if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
            name(&mut engine, &[]).expect("that is all of them");
        }
        let rig = on_table(&engine, RIG);
        activate(&mut engine, me(), rig, respond);
        let target = on_table(&engine, taken);
        name(&mut engine, &[target]).expect("the answer's target");
        settle(&mut engine, me());
        assert_eq!(
            in_hands(&engine),
            returned,
            "{named:?}, answer {respond} at {taken}"
        );
    }
}

/// New targets are judged as the group they make, never against one that is
/// being replaced; keeping both is always allowed (CR 115.7d).
#[test]
fn new_targets_keep_the_relation() {
    static SPELL: &[AbilityDef] = &[spell!(BOUNCE, targets = APART)];
    // Mine and theirs, for theirs and mine: neither new target fits beside the
    // other old one. A second choice of my own is not offered then.
    let mut engine = board(
        7208,
        instant(SPELL),
        [
            Seat::with(&[BEARS, DRUID, RIG]).holding(&[SOURCE]),
            Seat::with(&[CUB, HOUND]),
        ],
    );
    let [bears, druid, cub, hound] =
        [BEARS, DRUID, CUB, HOUND].map(|index| on_table(&engine, index));
    let spell = cast(&mut engine);
    name(&mut engine, &[bears]).expect("a first target");
    name(&mut engine, &[cub]).expect("its partner");
    let rig = on_table(&engine, RIG);
    activate(&mut engine, me(), rig, 0);
    name(&mut engine, &[spell]).expect("the spell");
    walk_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseTargets {
                reason: crate::choice::TargetPrompt::Retarget { .. },
                ..
            }
        )
    });
    assert_eq!(step(&engine), (sorted([druid, cub, hound]), false));
    name(&mut engine, &[hound]).expect("theirs in place of mine");
    assert_eq!(
        step(&engine),
        (sorted([bears, druid]), true),
        "the second has to leave their side, and may not stay"
    );
    name(&mut engine, &[druid]).expect("mine in place of theirs");
    settle(&mut engine, me());
    for (index, zone) in [
        (HOUND, Zone::Hand),
        (DRUID, Zone::Hand),
        (BEARS, Zone::Battlefield),
        (CUB, Zone::Battlefield),
    ] {
        let id = [bears, druid, cub, hound][[BEARS, DRUID, CUB, HOUND]
            .iter()
            .position(|i| *i == index)
            .unwrap()];
        assert_eq!(engine.state().object(id).map(|o| o.zone), Some(zone));
    }
}

/// "Exchange control of two target creatures controlled by different
/// players": one group of two is both sides of the exchange (CR 701.12b), and
/// nothing happens where one of them is gone (CR 701.12a).
#[test]
fn an_exchange_takes_both_of_one_group() {
    static SPELL: &[AbilityDef] = &[spell!(EXCHANGE, targets = APART)];
    for gone in [false, true] {
        let mut engine = board(
            7209,
            instant(SPELL),
            [
                Seat::with(&[BEARS, RIG]).holding(&[SOURCE]),
                Seat::with(&[CUB]),
            ],
        );
        let (bears, cub) = (on_table(&engine, BEARS), on_table(&engine, CUB));
        cast(&mut engine);
        name(&mut engine, &[bears]).expect("a first target");
        name(&mut engine, &[cub]).expect("its partner");
        if gone {
            let rig = on_table(&engine, RIG);
            activate(&mut engine, me(), rig, 2);
            name(&mut engine, &[cub]).expect("the answer's target");
        }
        settle(&mut engine, me());
        let controller = |id| engine.state().object(id).map(|o| o.controller);
        assert_eq!(controller(bears), Some(if gone { me() } else { them() }));
        if !gone {
            assert_eq!(controller(cub), Some(me()));
        }
    }
}

/// A second target that is measured against the first: the same controller
/// and another creature, a power and a mana value no greater. The first
/// question leaves out what has no such partner, so that no answer to it is a
/// dead end (CR 601.2c); a game of an earlier revision keeps its question.
#[test]
#[allow(clippy::too_many_lines)] // a table of measures, played through
fn a_second_target_measured_by_the_first() {
    static FIGHT: &[Effect] = &[Effect::Fight {
        fighter: baylee_cards_dsl::TargetSlot::First,
        foe: baylee_cards_dsl::TargetSlot::Second,
    }];
    static BESIDE: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::Not(&Filter::NotControlledByReferenceController),
        Filter::Not(&Filter::Reference),
    ]);
    static WEAKER: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::PowerAtMostReference,
        Filter::Not(&Filter::Reference),
    ]);
    static CHEAPER: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::CmcAtMostAmount(&Amount::GreatestManaValueAmong(&Filter::Reference)),
        Filter::Not(&Filter::Reference),
    ]);
    const fn pair(second: &'static Filter) -> [AbilityDef; 1] {
        [spell!(
            FIGHT,
            targets = Some(TargetReq::one(CREATURES)),
            second_targets = Some(TargetReq::one(TargetSpec::Object(second)))
        )]
    }
    static BESIDE_SPELL: &[AbilityDef] = &pair(&BESIDE);
    static WEAKER_SPELL: &[AbilityDef] = &pair(&WEAKER);
    static CHEAPER_SPELL: &[AbilityDef] = &pair(&CHEAPER);
    const LOW: u32 = 99_720;
    const LOWEST: u32 = 99_721;
    const NIL: u32 = 99_722;
    let extra = || {
        [
            (LOW, "Related Low", "{3}", -1),
            (LOWEST, "Related Lowest", "{2}", -2),
            (NIL, "Related Nil", "{1}", 0),
        ]
        .map(|(index, name, cost, power)| {
            card(
                index,
                creature_face(name, cost, power, 5),
                KeywordSet::EMPTY,
                &[],
            )
        })
    };
    for (abilities, revision, seats, first, named, then) in [
        // Mine has nobody beside it.
        (
            BESIDE_SPELL,
            6,
            [&[LOW][..], &[LOWEST, NIL]],
            &[LOWEST, NIL][..],
            LOWEST,
            &[NIL][..],
        ),
        (
            BESIDE_SPELL,
            5,
            [&[LOW], &[LOWEST, NIL]],
            &[LOW, LOWEST, NIL],
            LOWEST,
            &[NIL],
        ),
        // -2 is less than -1, and 0 is not.
        (
            WEAKER_SPELL,
            6,
            [&[LOW], &[LOWEST, NIL]],
            &[LOW, NIL],
            LOW,
            &[LOWEST],
        ),
        (
            CHEAPER_SPELL,
            6,
            [&[LOWEST], &[LOW, NIL]],
            &[LOW, LOWEST],
            LOWEST,
            &[NIL],
        ),
    ] {
        let mut cards = creatures();
        cards.push(instant(abilities));
        cards.extend(extra());
        let [mine, theirs] = seats;
        let mut engine = bench_at(
            revision,
            7210,
            cards,
            [Seat::with(mine).holding(&[SOURCE]), Seat::with(theirs)],
        );
        to_main(&mut engine, me());
        let ids = |engine: &Bench, kinds: &[u32]| {
            let mut ids: Vec<_> = kinds.iter().map(|index| on_table(engine, *index)).collect();
            ids.sort_unstable();
            ids
        };
        cast(&mut engine);
        assert_eq!(step(&engine), (ids(&engine, first), true));
        if revision < 6 {
            // Nobody is beside this one: the cast is taken back (CR 734.1).
            let alone = on_table(&engine, LOW);
            name(&mut engine, &[alone]).expect("an answer that was offered");
            assert!(
                matches!(engine.pending(), Pending::Priority { player, .. } if *player == me()),
                "{:?}",
                engine.pending()
            );
            cast(&mut engine);
        }
        let target = on_table(&engine, named);
        name(&mut engine, &[target]).expect("a first target");
        assert_eq!(step(&engine), (ids(&engine, then), true));
        let partner = on_table(&engine, then[0]);
        name(&mut engine, &[partner]).expect("its partner");
        settle(&mut engine, me());
    }
}
