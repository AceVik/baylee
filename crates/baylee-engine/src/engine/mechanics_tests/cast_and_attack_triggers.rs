//! Triggers about a number of attackers, a loyalty ability paid with a number
//! of counters, a spell cast at somebody or something, and a spell or an
//! ability alike; what is done to what set one of them off; and "was dealt
//! noncombat damage last turn".

use super::*;
use baylee_cards_dsl::{
    ActivatedUse, Amount, Condition, CounterKind, Duration, Filter, PlayerRel, StepKind,
    TargetSpec, Trigger, ZoneSel, spell, triggered,
};
use baylee_core::ids::Defender;

const WATCH: u32 = 99_740;
const SPELL: u32 = 99_741;
const OTHER: u32 = 99_742;
const BEAR: u32 = 99_743;
const OGRE: u32 = 99_744;
const WALKER: u32 = 99_745;
const DEVICE: u32 = 99_746;

fn enchantment(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        WATCH,
        face("Watcher", "{2}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn instant(index: u32, name: &'static str, abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        index,
        face(name, "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn body(index: u32) -> &'static CardDef {
    card(
        index,
        creature_face("Test body", "{0}", 2, 4),
        KeywordSet::EMPTY,
        &[],
    )
}

fn cast(engine: &mut Bench, seat: PlayerId, index: u32) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == seat),
    );
    let spell = objects(engine, ZoneLocation::Hand(seat), index)[0];
    engine
        .apply(seat, PlayerAction::CastSpell { card: spell })
        .expect("the spell can be cast");
}

fn aim(engine: &mut Bench, seat: PlayerId, objects: &[ObjectId], players: &[PlayerId]) {
    // A target that can only be one player is asked for as one.
    let action = match (engine.pending(), players) {
        (Pending::ChoosePlayer { .. }, &[player]) => PlayerAction::ChoosePlayer(player),
        _ => PlayerAction::ChooseTargets {
            objects: objects.to_vec(),
            players: players.to_vec(),
        },
    };
    engine
        .apply(seat, action)
        .unwrap_or_else(|error| panic!("{error:?} for {:?}", engine.pending()));
}

fn attack(engine: &mut Bench, seat: PlayerId, attackers: &[ObjectId]) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == seat),
    );
    let other = if seat == me() { them() } else { me() };
    engine
        .apply(
            seat,
            PlayerAction::DeclareAttackers {
                attackers: attackers
                    .iter()
                    .map(|&attacker| (attacker, Defender::Player(other)))
                    .collect(),
            },
        )
        .expect("a legal attack");
}

/// How often any ability of the watcher has triggered.
fn heard(engine: &Bench) -> usize {
    let watch = the(engine, ZoneLocation::Battlefield, WATCH);
    engine
        .journal()
        .entries()
        .iter()
        .filter(|entry| {
            matches!(
                entry.event,
                crate::event::GameEvent::AbilityTriggered { source, .. } if source == watch
            )
        })
        .count()
}

// ------------------------------------------------------------- attackers

static TWO_ATTACK_YOU: &[AbilityDef] = &[
    triggered!(
        Trigger::AttackersNumber {
            attackers: &Filter::And(&[
                Filter::CREATURE,
                Filter::ControlledBy(PlayerRel::EachOpponent),
            ]),
            min: 2,
            max: None,
        },
        &[Effect::GainLife {
            amount: Amount::EventAmount
        }],
    ),
    triggered!(
        Trigger::AttackersNumber {
            attackers: &Filter::CREATURE,
            min: 1,
            max: Some(1),
        },
        &[Effect::LoseLife {
            amount: Amount::Fixed(7),
            target: PlayerRel::EventPlayer,
        }],
    ),
];

#[test]
fn a_number_of_attackers_triggers_once_for_the_declaration() {
    for (attackers, mine, theirs) in [
        (1, 20 - 2, 20 - 7),
        (2, 20 - 4 + 2, 20),
        (3, 20 - 6 + 3, 20),
    ] {
        let mut engine = bench_now(
            99_740,
            vec![enchantment(TWO_ATTACK_YOU), body(BEAR)],
            [Seat::with(&[WATCH]), Seat::with(&[BEAR, BEAR, BEAR])],
        );
        to_main(&mut engine, them());
        let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
        attack(&mut engine, them(), &bears[..attackers]);
        to_main(&mut engine, me());
        assert_eq!(heard(&engine), 1, "{attackers} attackers");
        assert_eq!((life(&engine, me()), life(&engine, them())), (mine, theirs));
    }
}

// --------------------------------------------------------------- loyalty

static PAID_TWO: &[AbilityDef] = &[triggered!(
    Trigger::LoyaltyAbilityActivatedFor {
        filter: &Filter::Any,
        who: PlayerRel::You,
        removed: 2,
    },
    &[Effect::gain_life(100)],
)];

static GAIN_ONE: &[Effect] = &[Effect::gain_life(1)];
const fn loyalty(cost: i8) -> AbilityDef {
    AbilityDef::Loyalty {
        cost,
        effects: GAIN_ONE,
        targets: None,
        second_targets: None,
        third_targets: None,
    }
}
static LOYAL: &[AbilityDef] = &[loyalty(2), loyalty(-1), loyalty(-2), loyalty(-3)];

#[test]
fn only_removed_loyalty_counters_count_and_only_from_two() {
    for (ability, paid) in [(0, false), (1, false), (2, true), (3, true)] {
        let walker = card(
            WALKER,
            FaceDef {
                loyalty: Some(4),
                ..face("Test walker", "{0}", TypeSet::PLANESWALKER)
            },
            KeywordSet::EMPTY,
            LOYAL,
        );
        let mut engine = bench_now(
            99_741,
            vec![enchantment(PAID_TWO), walker],
            [Seat::with(&[WATCH, WALKER]), Seat::with(&[WALKER])],
        );
        for turn in [me(), them()] {
            to_main(&mut engine, turn);
            let walker = *objects(&engine, ZoneLocation::Battlefield, WALKER)
                .iter()
                .find(|id| engine.state().object(**id).unwrap().controller == turn)
                .unwrap();
            engine
                .state
                .object_mut(walker)
                .unwrap()
                .counters
                .set(CounterKind::Loyalty, 4);
            engine
                .apply(
                    turn,
                    PlayerAction::ActivateAbility {
                        source: walker,
                        ability_index: ability,
                    },
                )
                .unwrap();
            settle(&mut engine, turn);
            assert_eq!(heard(&engine), usize::from(paid), "ability {ability}");
        }
    }
}

// ---------------------------------------------------------- a spell cast at

const THEIR_CREATURE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledBy(PlayerRel::EachOpponent),
]);
static AT_THEM: &[AbilityDef] = &[triggered!(
    Trigger::SpellCastAt {
        who: PlayerRel::You,
        spell: &Filter::Any,
        player: Some(PlayerRel::EachOpponent),
        permanent: Some(&THEIR_CREATURE),
        only: false,
    },
    &[Effect::gain_life(100)],
)];
static BOLT: &[AbilityDef] = &[spell!(
    &[Effect::DealDamage {
        amount: Amount::Fixed(1),
        target: TargetSpec::AnyTarget,
    }],
    targets = Some(TargetReq::up_to(TargetSpec::AnyTarget, 3))
)];

#[test]
fn a_spell_at_an_opponent_or_at_their_creature_triggers_once() {
    let mut engine = bench_now(
        99_742,
        vec![
            enchantment(AT_THEM),
            instant(SPELL, "Test bolt", BOLT),
            body(BEAR),
            body(OGRE),
        ],
        [
            Seat::with(&[WATCH, OGRE]).holding(&[SPELL, SPELL, SPELL, SPELL]),
            Seat::with(&[BEAR]).holding(&[SPELL]),
        ],
    );
    to_main(&mut engine, me());
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let ogre = the(&engine, ZoneLocation::Battlefield, OGRE);
    let mut expected = 0;
    for (objects, players, counts) in [
        (vec![], vec![them()], true),
        (vec![ogre], vec![me()], false),
        (vec![bear, ogre], vec![], true),
        (vec![], vec![], false),
    ] {
        cast(&mut engine, me(), SPELL);
        aim(&mut engine, me(), &objects, &players);
        expected += usize::from(counts);
        assert_eq!(heard(&engine), expected, "{objects:?} {players:?}");
        settle(&mut engine, me());
    }
    cast(&mut engine, them(), SPELL);
    aim(&mut engine, them(), &[], &[them()]);
    assert_eq!(heard(&engine), expected, "it is not my spell");
}

static TAKE_IT: &[AbilityDef] = &[triggered!(
    Trigger::SpellCastAt {
        who: PlayerRel::You,
        spell: &Filter::Any,
        player: None,
        permanent: Some(&Filter::CREATURE),
        only: true,
    },
    &[Effect::RepeatEachObject {
        zone: ZoneSel::Battlefield,
        filter: &Filter::Any,
        only_found: true,
        then: &[
            Effect::GainControlEx {
                target: TargetSpec::EventObject,
                to: PlayerRel::You,
                duration: Duration::UntilEndOfTurn,
                untap: false,
                haste_until_eot: false,
            },
            Effect::WithEventObject(&[Effect::UntapTarget]),
        ],
    }],
)];

#[test]
fn what_the_spell_was_cast_at_is_taken_and_untapped() {
    let cards = || {
        vec![
            enchantment(TAKE_IT),
            instant(SPELL, "Test bolt", BOLT),
            body(BEAR),
            body(OGRE),
        ]
    };
    let seats = || {
        [
            Seat::with(&[WATCH]).holding(&[SPELL, SPELL]),
            Seat::with(&[BEAR, OGRE]),
        ]
    };
    let mut engine = bench_now(99_743, cards(), seats());
    to_main(&mut engine, me());
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let ogre = the(&engine, ZoneLocation::Battlefield, OGRE);
    for id in [bear, ogre] {
        let object = engine.state.object_mut(id).unwrap();
        object.status.insert(crate::object::Status::TAPPED);
    }
    cast(&mut engine, me(), SPELL);
    aim(&mut engine, me(), &[bear, ogre], &[]);
    settle(&mut engine, me());
    assert_eq!(heard(&engine), 0, "two targets are not only a single one");
    cast(&mut engine, me(), SPELL);
    aim(&mut engine, me(), &[bear], &[]);
    settle(&mut engine, me());
    let tapped = |engine: &Bench, id| {
        let object = engine.state().object(id).unwrap();
        object.status.contains(crate::object::Status::TAPPED)
    };
    let of = |engine: &Bench, id| engine.state().object(id).unwrap().controller;
    assert_eq!((of(&engine, bear), of(&engine, ogre)), (me(), them()));
    assert!(!tapped(&engine, bear) && tapped(&engine, ogre));
    to_main(&mut engine, them());
    assert_eq!(of(&engine, bear), them(), "until end of turn");
}

fn has(engine: &Bench, id: ObjectId, keyword: KeywordSet) -> bool {
    let object = engine.state().object(id).expect("the creature");
    object.characteristics().keywords.contains(keyword)
}

/// "Gain control of that creature until end of turn. If it's your turn, untap
/// that creature and it gains haste until end of turn", as it is read.
static TAKE_AND_HURRY: &[AbilityDef] = &[triggered!(
    Trigger::SpellCastAt {
        who: PlayerRel::You,
        spell: &Filter::Any,
        player: None,
        permanent: Some(&Filter::CREATURE),
        only: true,
    },
    &[
        Effect::RepeatEachObject {
            zone: ZoneSel::Battlefield,
            filter: &Filter::Any,
            only_found: true,
            then: &[Effect::GainControlEx {
                target: TargetSpec::EventObject,
                to: PlayerRel::You,
                duration: Duration::UntilEndOfTurn,
                untap: false,
                haste_until_eot: false,
            }],
        },
        Effect::RepeatEachObject {
            zone: ZoneSel::Battlefield,
            filter: &Filter::Any,
            only_found: true,
            then: &[Effect::IfCondition {
                condition: Condition::YourTurn,
                then: &[Effect::WithEventObject(&[Effect::UntapTarget])],
                otherwise: &[],
            }],
        },
        Effect::RepeatEachObject {
            zone: ZoneSel::Battlefield,
            filter: &Filter::Any,
            only_found: true,
            then: &[Effect::IfCondition {
                condition: Condition::YourTurn,
                then: &[Effect::PumpEventObject {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::HASTE,
                    duration: Duration::UntilEndOfTurn,
                }],
                otherwise: &[],
            }],
        },
    ],
)];

#[test]
fn it_is_untapped_and_hurries_on_your_own_turn_only() {
    for mine in [true, false] {
        let mut engine = bench_now(
            99_750,
            vec![
                enchantment(TAKE_AND_HURRY),
                instant(SPELL, "Test bolt", BOLT),
                body(BEAR),
            ],
            [Seat::with(&[WATCH]).holding(&[SPELL]), Seat::with(&[BEAR])],
        );
        to_main(&mut engine, if mine { me() } else { them() });
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        let object = engine.state.object_mut(bear).unwrap();
        object.status.insert(crate::object::Status::TAPPED);
        cast(&mut engine, me(), SPELL);
        aim(&mut engine, me(), &[bear], &[]);
        settle(&mut engine, me());
        let object = engine.state().object(bear).unwrap();
        assert_eq!(object.controller, me());
        assert_eq!(object.status.contains(crate::object::Status::TAPPED), !mine);
        assert_eq!(has(&engine, bear, KeywordSet::HASTE), mine);
    }
}

/// "Whenever you cast a spell that targets one or more creatures, those
/// creatures gain flying until end of turn."
static LIFT_THEM: &[AbilityDef] = &[triggered!(
    Trigger::SpellCastAt {
        who: PlayerRel::You,
        spell: &Filter::Any,
        player: None,
        permanent: Some(&Filter::CREATURE),
        only: false,
    },
    &[Effect::RepeatEachObject {
        zone: ZoneSel::Battlefield,
        filter: &Filter::Any,
        only_found: true,
        then: &[Effect::PumpEventObject {
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::FLYING,
            duration: Duration::UntilEndOfTurn,
        }],
    }],
)];

#[test]
fn every_creature_the_spell_was_cast_at_flies() {
    const THIRD: u32 = 99_747;
    let mut engine = bench_now(
        99_751,
        vec![
            enchantment(LIFT_THEM),
            instant(SPELL, "Test bolt", BOLT),
            body(BEAR),
            body(OGRE),
            body(THIRD),
        ],
        [
            Seat::with(&[WATCH, OGRE, THIRD]).holding(&[SPELL]),
            Seat::with(&[BEAR]),
        ],
    );
    to_main(&mut engine, me());
    let of = |engine: &Bench, index| the(engine, ZoneLocation::Battlefield, index);
    let (bear, ogre, third) = (of(&engine, BEAR), of(&engine, OGRE), of(&engine, THIRD));
    cast(&mut engine, me(), SPELL);
    aim(&mut engine, me(), &[bear, ogre], &[them()]);
    settle(&mut engine, me());
    let fly = |engine: &Bench| [bear, ogre, third].map(|id| has(engine, id, KeywordSet::FLYING));
    assert_eq!(fly(&engine), [true, true, false]);
    to_main(&mut engine, them());
    assert_eq!(fly(&engine), [false; 3]);
}

static AIM_ELSEWHERE: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::ControlledBy(PlayerRel::EachOpponent)),
    &[Effect::WithEventObject(&[Effect::ChooseNewTargets])],
)];
static STRIKE: &[AbilityDef] = &[spell!(
    &[Effect::DealDamage {
        amount: Amount::Fixed(3),
        target: TargetSpec::AnyPlayer,
    }],
    targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
)];

#[test]
fn the_triggering_spell_gets_a_new_target() {
    let mut engine = bench_now(
        99_744,
        vec![
            enchantment(AIM_ELSEWHERE),
            instant(SPELL, "Test strike", STRIKE),
        ],
        [Seat::with(&[WATCH]), Seat::default().holding(&[SPELL])],
    );
    to_main(&mut engine, them());
    cast(&mut engine, them(), SPELL);
    aim(&mut engine, them(), &[], &[me()]);
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == me()),
    );
    aim(&mut engine, me(), &[], &[them()]);
    settle(&mut engine, them());
    assert_eq!((life(&engine, me()), life(&engine, them())), (20, 17));
}

#[test]
fn a_triggering_spell_that_has_left_the_stack_asks_nothing() {
    let mut engine = bench_now(
        99_745,
        vec![
            enchantment(AIM_ELSEWHERE),
            instant(SPELL, "Test strike", STRIKE),
        ],
        [Seat::with(&[WATCH]), Seat::default().holding(&[SPELL])],
    );
    to_main(&mut engine, them());
    cast(&mut engine, them(), SPELL);
    aim(&mut engine, them(), &[], &[me()]);
    let spell = the(&engine, ZoneLocation::Stack, SPELL);
    engine
        .state
        .move_object(
            spell,
            ZoneLocation::Graveyard(them()),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .unwrap();
    walk_until(&mut engine, |e| {
        !matches!(e.pending(), Pending::Priority { .. }) || e.state().zones.stack_is_empty()
    });
    assert!(matches!(engine.pending(), Pending::Priority { .. }));
    assert_eq!(life(&engine, me()), 20);
}

// ----------------------------------------------------- a spell or an ability

static NAMED: Filter = Filter::Named("Chosen");
static EITHER: &[AbilityDef] = &[triggered!(
    Trigger::SpellOrAbility {
        who: PlayerRel::EachOpponent,
        spell: Some(&NAMED),
        ability: Some(ActivatedUse {
            source: &NAMED,
            loyalty: None,
            mana: None,
            with_x: false,
            kind: None,
        }),
    },
    &[Effect::LoseLife {
        amount: Amount::Fixed(3),
        target: PlayerRel::EventPlayer,
    }],
)];
static NOTHING: &[AbilityDef] = &[spell!(&[Effect::gain_life(0)])];
static DEVICE_ABILITIES: &[AbilityDef] = &[
    free(&[Effect::gain_life(0)], None),
    paid(
        Cost {
            mana: ManaCost::parse("{X}"),
            parts: &[],
        },
        &[Effect::gain_life(0)],
        None,
    ),
];

fn device(index: u32, name: &'static str) -> &'static CardDef {
    card(
        index,
        face(name, "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        DEVICE_ABILITIES,
    )
}

#[test]
fn a_spell_and_an_ability_of_the_named_card_trigger_alike() {
    let mut engine = bench_now(
        99_746,
        vec![
            enchantment(EITHER),
            instant(SPELL, "Chosen", NOTHING),
            instant(OTHER, "Another", NOTHING),
            device(DEVICE, "Chosen"),
            device(WALKER, "Another"),
        ],
        [
            Seat::with(&[WATCH, DEVICE]).holding(&[SPELL]),
            Seat::with(&[DEVICE, WALKER]).holding(&[SPELL, OTHER]),
        ],
    );
    to_main(&mut engine, me());
    cast(&mut engine, me(), SPELL);
    let mine = |engine: &Bench, seat, index| {
        *objects(engine, ZoneLocation::Battlefield, index)
            .iter()
            .find(|id| engine.state().object(**id).unwrap().controller == seat)
            .unwrap()
    };
    let own = mine(&engine, me(), DEVICE);
    activate(&mut engine, me(), own, 0);
    assert_eq!(heard(&engine), 0, "I am no opponent of mine");
    settle(&mut engine, me());
    to_main(&mut engine, them());
    cast(&mut engine, them(), OTHER);
    let another = mine(&engine, them(), WALKER);
    activate(&mut engine, them(), another, 0);
    assert_eq!(heard(&engine), 0, "another name");
    cast(&mut engine, them(), SPELL);
    assert_eq!(heard(&engine), 1);
    let named = mine(&engine, them(), DEVICE);
    activate(&mut engine, them(), named, 0);
    assert_eq!(heard(&engine), 2);
    settle(&mut engine, them());
    assert_eq!((life(&engine, me()), life(&engine, them())), (20, 20 - 6));
}

static WITH_X: &[AbilityDef] = &[triggered!(
    Trigger::SpellOrAbility {
        who: PlayerRel::You,
        spell: None,
        ability: Some(ActivatedUse {
            source: &Filter::Any,
            loyalty: Some(false),
            mana: Some(false),
            with_x: true,
            kind: None,
        }),
    },
    &[Effect::gain_life(100)],
)];

#[test]
fn only_an_ability_with_x_in_its_cost_counts_where_it_has_to() {
    let mut engine = bench_now(
        99_747,
        vec![
            enchantment(WITH_X),
            instant(SPELL, "Test spell", NOTHING),
            device(DEVICE, "Test device"),
        ],
        [
            Seat::with(&[WATCH, DEVICE]).holding(&[SPELL]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    cast(&mut engine, me(), SPELL);
    let device = the(&engine, ZoneLocation::Battlefield, DEVICE);
    activate(&mut engine, me(), device, 0);
    settle(&mut engine, me());
    assert_eq!(heard(&engine), 0);
    activate(&mut engine, me(), device, 1);
    engine
        .apply(me(), PlayerAction::ChooseNumber(0))
        .unwrap_or_else(|error| panic!("{error:?} for {:?}", engine.pending()));
    settle(&mut engine, me());
    assert_eq!(heard(&engine), 1, "an X of nought is an {{X}} all the same");
}

// ------------------------------------------- noncombat damage of last turn

static IF_THEY_WERE_BURNT: &[AbilityDef] = &[triggered!(
    Trigger::StepBegin {
        step: StepKind::Upkeep,
        whose: PlayerRel::EachPlayer,
    },
    &[Effect::gain_life(100)],
    condition = Some(Condition::NoncombatDamageLastTurn(PlayerRel::EachOpponent))
)];

#[test]
fn noncombat_damage_is_asked_about_on_the_turn_after_it() {
    let mut engine = bench_now(
        99_748,
        vec![
            enchantment(IF_THEY_WERE_BURNT),
            instant(SPELL, "Test strike", STRIKE),
            body(BEAR),
        ],
        [
            Seat::with(&[WATCH, BEAR]).holding(&[SPELL, SPELL]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    attack(&mut engine, me(), &[bear]);
    to_main(&mut engine, them());
    assert_eq!(life(&engine, them()), 18);
    assert_eq!(heard(&engine), 0, "combat damage is another kind");
    let before = engine.state().snapshot_hash();
    cast(&mut engine, me(), SPELL);
    aim(&mut engine, me(), &[], &[them()]);
    settle(&mut engine, them());
    assert_ne!(before, engine.state().snapshot_hash());
    assert_eq!(heard(&engine), 0);
    to_main(&mut engine, me());
    assert_eq!(heard(&engine), 1);
    cast(&mut engine, me(), SPELL);
    aim(&mut engine, me(), &[], &[me()]);
    to_main(&mut engine, them());
    assert_eq!(heard(&engine), 1, "and that was no opponent");
}

#[test]
fn a_game_nobody_asks_in_keeps_no_noncombat_damage_of_last_turn() {
    let mut engine = bench_now(
        99_749,
        vec![instant(SPELL, "Test strike", STRIKE)],
        [Seat::default().holding(&[SPELL]), Seat::default()],
    );
    to_main(&mut engine, me());
    cast(&mut engine, me(), SPELL);
    aim(&mut engine, me(), &[], &[them()]);
    to_main(&mut engine, them());
    let kept = &engine.state().per_turn.noncombat_damage_last_turn.0;
    assert!(!kept.tracked && kept.items.is_empty());
}
