//! Triggers about one thing done at once: "whenever you face a dilemma",
//! "whenever a creature you control connives", "whenever you put one or more
//! counters on", and damage that several sources deal, or several players
//! are dealt, at one time.

use super::*;
use crate::choice::CastModeKind;
use crate::object::Status;
use baylee_cards_dsl::{
    ActivationZone, Amount, Condition, Cost, CostPart, CounterKind, DealtTo, Duration,
    EnterModifier, Filter, KeywordAction, ModeCount, Modifier, OncePer, PlayerRel, SpellMode,
    StepKind, TargetSpec, TokenDef, Trigger, ZoneRef, ZoneSel, activated, modal_activated,
    modal_triggered, spell, triggered,
};
use baylee_core::ids::Defender;

const WATCH: u32 = 99_700;
const SPELL: u32 = 99_701;
const DEVICE: u32 = 99_702;
const PROBE: u32 = 99_703;
const PLAIN: u32 = 99_704;
const BEAR: u32 = 99_705;
const OGRE: u32 = 99_706;
const HERO: u32 = 99_707;

const GAIN_ONE: SpellMode = SpellMode::new(&[Effect::gain_life(1)]);
const GAIN_TEN: SpellMode = SpellMode::new(&[Effect::gain_life(10)]);

fn enchantment(index: u32, abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        index,
        face("Watcher", "{2}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn instant(index: u32, abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        index,
        face("Test spell", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn device(index: u32, abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        index,
        face("Test device", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn body(index: u32, power: i16, toughness: i16) -> &'static CardDef {
    card(
        index,
        creature_face("Test body", "{0}", power, toughness),
        KeywordSet::EMPTY,
        &[],
    )
}

fn cast(engine: &mut Bench, seat: PlayerId, index: u32) {
    let spell = objects(engine, ZoneLocation::Hand(seat), index)[0];
    engine
        .apply(seat, PlayerAction::CastSpell { card: spell })
        .expect("the spell can be cast");
}

/// Answers the question for modes with the one of `kind`.
fn choose(engine: &mut Bench, seat: PlayerId, kind: CastModeKind) {
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("expected a choice of modes, got {:?}", engine.pending());
    };
    let index = options
        .iter()
        .position(|option| option.kind == kind)
        .unwrap_or_else(|| panic!("{kind:?} is offered: {options:?}"));
    engine
        .apply(seat, PlayerAction::ChooseMode(index))
        .expect("an offered mode");
}

fn heard(engine: &Bench) -> usize {
    triggered(engine, the(engine, ZoneLocation::Battlefield, WATCH))
}

fn counters(engine: &Bench, id: ObjectId, kind: CounterKind) -> u16 {
    engine.state().object(id).unwrap().counters.get(kind)
}

// --------------------------------------------------------------- dilemmas

static WHEN_YOU_FACE_A_DILEMMA: &[AbilityDef] = &[triggered!(
    Trigger::Performs {
        action: KeywordAction::FaceDilemma,
        who: PlayerRel::You,
        filter: &Filter::Any,
    },
    &[Effect::gain_life(100)],
)];
static CHOOSE_TWO: &[AbilityDef] = &[AbilityDef::Modal {
    modes: &[
        GAIN_ONE,
        GAIN_TEN,
        SpellMode::new(&[Effect::DrawCards {
            amount: Amount::Fixed(1),
        }]),
    ],
    choose: ModeCount::TWO,
    can_repeat_modes: false,
}];
static MODAL_DEVICE: &[AbilityDef] = &[
    modal_activated!(Cost::FREE, &[GAIN_ONE, GAIN_TEN]),
    free(
        &[Effect::CopyTargetSpell { mods: &[] }],
        Some(TargetReq::one(TargetSpec::Spell(&Filter::Any))),
    ),
];
static MODAL_TRIGGER: &[AbilityDef] = &[
    modal_triggered!(Trigger::BecomesTapped(&Filter::This), &[GAIN_ONE, GAIN_TEN]),
    free(&[Effect::TapSelf], None),
];
static AT_RESOLUTION: &[AbilityDef] = &[spell!(&[Effect::ChooseOne {
    choices: &[Effect::gain_life(1), Effect::gain_life(10)],
}])];

fn dilemma_cards() -> Vec<&'static CardDef> {
    vec![
        enchantment(WATCH, WHEN_YOU_FACE_A_DILEMMA),
        instant(SPELL, CHOOSE_TWO),
        device(DEVICE, MODAL_DEVICE),
        device(PROBE, MODAL_TRIGGER),
        instant(PLAIN, AT_RESOLUTION),
    ]
}

#[test]
fn a_spell_with_two_chosen_modes_is_one_dilemma_and_its_copy_none() {
    let mut engine = bench_now(
        99_700,
        dilemma_cards(),
        [
            Seat::with(&[WATCH, DEVICE]).holding(&[SPELL]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    cast(&mut engine, me(), SPELL);
    choose(&mut engine, me(), CastModeKind::Modes(0b11));
    assert_eq!(heard(&engine), 1, "it triggers as the spell is cast");
    let spell = the(&engine, ZoneLocation::Stack, SPELL);
    let device = the(&engine, ZoneLocation::Battlefield, DEVICE);
    activate(&mut engine, me(), device, 1);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![spell],
            },
        )
        .unwrap();
    settle(&mut engine, me());
    assert_eq!(heard(&engine), 1, "a copy has the modes already");
    assert_eq!(life(&engine, me()), 20 + 100 + 2 * 11);
}

#[test]
fn an_activated_and_a_triggered_ability_with_modes_are_dilemmas() {
    let mut engine = bench_now(
        99_701,
        dilemma_cards(),
        [Seat::with(&[WATCH, DEVICE, PROBE]), Seat::default()],
    );
    to_main(&mut engine, me());
    let device = the(&engine, ZoneLocation::Battlefield, DEVICE);
    activate(&mut engine, me(), device, 0);
    choose(&mut engine, me(), CastModeKind::Mode(0));
    settle(&mut engine, me());
    assert_eq!(heard(&engine), 1);
    let probe = the(&engine, ZoneLocation::Battlefield, PROBE);
    activate(&mut engine, me(), probe, 1);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    assert_eq!(heard(&engine), 1, "not before the mode is chosen");
    choose(&mut engine, me(), CastModeKind::Mode(1));
    settle(&mut engine, me());
    assert_eq!(heard(&engine), 2);
    assert_eq!(life(&engine, me()), 20 + 200 + 1 + 10);
}

#[test]
fn an_opponents_modes_and_a_choice_at_resolution_are_no_dilemma_of_mine() {
    let mut engine = bench_now(
        99_702,
        dilemma_cards(),
        [
            Seat::with(&[WATCH]).holding(&[PLAIN]),
            Seat::default().holding(&[SPELL]),
        ],
    );
    to_main(&mut engine, me());
    cast(&mut engine, me(), PLAIN);
    walk_until(&mut engine, |e| {
        !matches!(e.pending(), Pending::Priority { .. })
    });
    engine
        .apply(me(), PlayerAction::ChooseMode(0))
        .unwrap_or_else(|error| panic!("{error:?} for {:?}", engine.pending()));
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == them()),
    );
    cast(&mut engine, them(), SPELL);
    choose(&mut engine, them(), CastModeKind::Modes(0b11));
    settle(&mut engine, me());
    assert_eq!(heard(&engine), 0);
    assert_eq!(life(&engine, them()), 31);
}

static OVERLOAD: &[AbilityDef] = &[AbilityDef::Modal {
    modes: &[
        GAIN_ONE,
        SpellMode {
            cost_override: Some(ManaCost::ZERO),
            ..GAIN_TEN
        },
    ],
    choose: ModeCount::ONE,
    can_repeat_modes: false,
}];

#[test]
fn a_spell_cast_for_its_overload_cost_has_no_modes() {
    let mut engine = bench_now(
        99_703,
        vec![
            enchantment(WATCH, WHEN_YOU_FACE_A_DILEMMA),
            instant(SPELL, OVERLOAD),
        ],
        [Seat::with(&[WATCH]).holding(&[SPELL]), Seat::default()],
    );
    to_main(&mut engine, me());
    cast(&mut engine, me(), SPELL);
    choose(&mut engine, me(), CastModeKind::Mode(1));
    settle(&mut engine, me());
    assert_eq!(heard(&engine), 0);
    assert_eq!(life(&engine, me()), 30);
}

static IF_YOU_FACED_ONE: &[AbilityDef] = &[triggered!(
    Trigger::StepBegin {
        step: StepKind::End,
        whose: PlayerRel::EachPlayer,
    },
    &[Effect::gain_life(100)],
    condition = Some(Condition::FacedDilemmaThisTurn(PlayerRel::You))
)];

#[test]
fn the_end_step_asks_whether_a_dilemma_was_faced_this_turn() {
    let cards = || {
        vec![
            enchantment(WATCH, IF_YOU_FACED_ONE),
            instant(SPELL, CHOOSE_TWO),
        ]
    };
    let seats = || {
        [
            Seat::with(&[WATCH]).holding(&[SPELL]),
            Seat::default().holding(&[SPELL]),
        ]
    };
    let mut engine = bench_now(99_704, cards(), seats());
    to_main(&mut engine, me());
    let before = engine.state().snapshot_hash();
    cast(&mut engine, me(), SPELL);
    choose(&mut engine, me(), CastModeKind::Modes(0b11));
    settle(&mut engine, me());
    assert_ne!(before, engine.state().snapshot_hash());
    assert_eq!(engine.state().per_turn.dilemmas_faced.0.items, [me()]);
    to_main(&mut engine, them());
    assert_eq!(heard(&engine), 1, "my own end step");
    assert_eq!(life(&engine, me()), 20 + 11 + 100);
    cast(&mut engine, them(), SPELL);
    choose(&mut engine, them(), CastModeKind::Modes(0b11));
    to_main(&mut engine, me());
    assert_eq!(heard(&engine), 1, "the dilemma of that turn was theirs");
}

#[test]
fn a_game_nobody_asks_about_dilemmas_keeps_no_count_of_them() {
    let mut engine = bench_now(
        99_705,
        vec![instant(SPELL, CHOOSE_TWO)],
        [Seat::default().holding(&[SPELL]), Seat::default()],
    );
    to_main(&mut engine, me());
    cast(&mut engine, me(), SPELL);
    choose(&mut engine, me(), CastModeKind::Modes(0b11));
    settle(&mut engine, me());
    assert!(engine.state().per_turn.dilemmas_faced.0.items.is_empty());
    assert!(
        !engine
            .journal()
            .entries()
            .iter()
            .any(|entry| matches!(entry.event, crate::event::GameEvent::Performed { .. }))
    );
}

// ---------------------------------------------------------------- connive

static WHEN_YOURS_CONNIVES: &[AbilityDef] = &[triggered!(
    Trigger::Performs {
        action: KeywordAction::Connive,
        who: PlayerRel::EachPlayer,
        // Its counter makes it three, and it has none in a graveyard.
        filter: &Filter::And(&[Filter::YOUR_CREATURE, Filter::PowerAtLeast(3)]),
    },
    &[Effect::gain_life(100)],
)];
static CONNIVER: &[AbilityDef] = &[
    free(
        &[Effect::Connive {
            amount: Amount::Fixed(1),
        }],
        None,
    ),
    paid(
        Cost {
            mana: ManaCost::ZERO,
            parts: &[CostPart::SacrificeSelf],
        },
        &[Effect::gain_life(1)],
        None,
    ),
    free(
        &[Effect::AddCounterSource {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
        None,
    ),
];

fn connive_board(mine: &[u32], theirs: &[u32]) -> Bench {
    let mut engine = bench_now(
        99_710,
        vec![
            enchantment(WATCH, WHEN_YOURS_CONNIVES),
            card(
                BEAR,
                creature_face("Conniver", "{0}", 2, 2),
                KeywordSet::EMPTY,
                CONNIVER,
            ),
        ],
        [Seat::with(mine), Seat::with(theirs)],
    );
    to_main(&mut engine, me());
    engine
}

/// Discards the first card of the hand for a creature that connives.
fn discard(engine: &mut Bench, seat: PlayerId) {
    walk_until(engine, |e| !matches!(e.pending(), Pending::Priority { .. }));
    let card = engine.state().zones.list(ZoneLocation::Hand(seat))[0];
    engine
        .apply(
            seat,
            PlayerAction::ChooseObjects {
                objects: vec![card],
            },
        )
        .unwrap_or_else(|error| panic!("{error:?} for {:?}", engine.pending()));
}

#[test]
fn my_creature_that_connives_triggers_and_so_does_one_that_has_left() {
    let mut engine = connive_board(&[WATCH, BEAR], &[]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    activate(&mut engine, me(), bear, 2);
    settle(&mut engine, me());
    activate(&mut engine, me(), bear, 0);
    discard(&mut engine, me());
    settle(&mut engine, me());
    assert_eq!(heard(&engine), 1);
    activate(&mut engine, me(), bear, 0);
    activate(&mut engine, me(), bear, 1);
    discard(&mut engine, me());
    settle(&mut engine, me());
    assert_eq!(heard(&engine), 2, "as it last was on the battlefield");
}

#[test]
fn an_opponents_creature_that_connives_is_not_heard() {
    let mut engine = connive_board(&[WATCH], &[BEAR]);
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == them()),
    );
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    activate(&mut engine, them(), bear, 2);
    walk_until(&mut engine, |e| {
        e.state().zones.stack_is_empty()
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == them()),
    );
    activate(&mut engine, them(), bear, 0);
    discard(&mut engine, them());
    settle(&mut engine, me());
    assert_eq!(heard(&engine), 0);
}

// --------------------------------------------------------------- counters

static WHEN_YOU_PUT_COUNTERS: &[AbilityDef] = &[triggered!(
    Trigger::CountersPut {
        by: PlayerRel::You,
        filter: &Filter::YOUR_CREATURE,
    },
    &[Effect::GainLife {
        amount: Amount::EventAmount,
    }],
)];
static COUNTER_DEVICE: &[AbilityDef] = &[
    // Two kinds on each of my creatures.
    free(
        &[
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(3),
            },
            Effect::AddCounter {
                kind: CounterKind::Charge,
                amount: Amount::Fixed(2),
            },
        ],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
    free(
        &[Effect::AddCounterFilter {
            filter: &Filter::CREATURE,
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
        None,
    ),
    free(
        &[Effect::RemoveCounters {
            subject: baylee_cards_dsl::RemoveCounterSubject::Targets,
            kind: Some(CounterKind::P1P1),
            count: baylee_cards_dsl::RemoveCounterCount::Exact(Amount::Fixed(1)),
        }],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
];

fn counter_board(theirs: &[u32]) -> Bench {
    let mut engine = bench_now(
        99_720,
        vec![
            enchantment(WATCH, WHEN_YOU_PUT_COUNTERS),
            device(DEVICE, COUNTER_DEVICE),
            body(BEAR, 2, 2),
            body(OGRE, 4, 4),
            card(
                HERO,
                FaceDef {
                    enter_modifiers: &[EnterModifier::WithCounters {
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(2),
                    }],
                    ..creature_face("Test grower", "{0}", 1, 1)
                },
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(&[WATCH, DEVICE, BEAR, OGRE]).holding(&[HERO]),
            Seat::with(theirs),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn aim(engine: &mut Bench, seat: PlayerId, target: ObjectId) {
    engine
        .apply(
            seat,
            PlayerAction::ChooseObjects {
                objects: vec![target],
            },
        )
        .expect("a legal target");
}

#[test]
fn counters_of_two_kinds_on_one_creature_are_put_once() {
    let mut engine = counter_board(&[]);
    let device = the(&engine, ZoneLocation::Battlefield, DEVICE);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    activate(&mut engine, me(), device, 0);
    aim(&mut engine, me(), bear);
    settle(&mut engine, me());
    assert_eq!(heard(&engine), 1);
    assert_eq!(life(&engine, me()), 25, "three and two counters");
    activate(&mut engine, me(), device, 1);
    settle(&mut engine, me());
    assert_eq!(heard(&engine), 3, "once for each of the two creatures");
    assert_eq!(life(&engine, me()), 27);
}

#[test]
fn two_instructions_put_counters_twice() {
    static THEN: &[AbilityDef] = &[free(
        &[
            Effect::AddCounterFilter {
                filter: &Filter::CREATURE,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1),
            },
            Effect::AddCounterFilter {
                filter: &Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]),
                kind: CounterKind::Charge,
                amount: Amount::Fixed(3),
            },
        ],
        None,
    )];
    for (doubled, times) in [(false, 1), (true, 2)] {
        static DOUBLES: &[AbilityDef] = &[AbilityDef::Replacement(
            baylee_cards_dsl::ReplacementRule::TriggerMultiplier {
                source_filter: &Filter::ControlledByYou,
                event: baylee_cards_dsl::TriggerEventKind::Any,
            },
        )];
        let mut engine = bench_now(
            99_721,
            vec![
                enchantment(WATCH, WHEN_YOU_PUT_COUNTERS),
                device(DEVICE, THEN),
                device(PROBE, if doubled { DOUBLES } else { &[] }),
                body(BEAR, 2, 2),
            ],
            [Seat::with(&[WATCH, DEVICE, PROBE, BEAR]), Seat::default()],
        );
        to_main(&mut engine, me());
        let device = the(&engine, ZoneLocation::Battlefield, DEVICE);
        activate(&mut engine, me(), device, 0);
        settle(&mut engine, me());
        assert_eq!(heard(&engine), 2 * times);
        assert_eq!(
            life(&engine, me()),
            20 + (1 + 3) * i32::try_from(times).unwrap()
        );
    }
}

#[test]
fn a_creature_that_enters_with_counters_has_them_put_on_it() {
    let mut engine = counter_board(&[]);
    cast(&mut engine, me(), HERO);
    settle(&mut engine, me());
    assert_eq!(heard(&engine), 1);
    assert_eq!(life(&engine, me()), 22);
}

#[test]
fn counters_an_opponent_puts_or_puts_on_theirs_are_not_heard() {
    let mut engine = counter_board(&[DEVICE, OGRE]);
    let mine = objects(&engine, ZoneLocation::Battlefield, OGRE)
        .into_iter()
        .find(|&id| engine.state().object(id).unwrap().controller == me())
        .unwrap();
    let theirs = |index: u32, engine: &Bench| {
        objects(engine, ZoneLocation::Battlefield, index)
            .into_iter()
            .find(|&id| engine.state().object(id).unwrap().controller == them())
            .unwrap()
    };
    let (their_device, their_ogre) = (theirs(DEVICE, &engine), theirs(OGRE, &engine));
    let my_device = objects(&engine, ZoneLocation::Battlefield, DEVICE)
        .into_iter()
        .find(|&id| id != their_device)
        .unwrap();
    activate(&mut engine, me(), my_device, 0);
    aim(&mut engine, me(), their_ogre);
    settle(&mut engine, me());
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == them()),
    );
    activate(&mut engine, them(), their_device, 0);
    aim(&mut engine, them(), mine);
    settle(&mut engine, me());
    assert_eq!(counters(&engine, mine, CounterKind::P1P1), 3);
    assert_eq!(heard(&engine), 0);
    activate(&mut engine, me(), my_device, 2);
    aim(&mut engine, me(), mine);
    settle(&mut engine, me());
    assert_eq!(counters(&engine, mine, CounterKind::P1P1), 2);
    assert_eq!(heard(&engine), 0, "a counter taken off is not put on");
}

static THE_FIRST_COUNTERS: &[AbilityDef] = &[triggered!(
    Trigger::FirstCountersPut(&Filter::YOUR_CREATURE),
    &[
        Effect::GainLife {
            amount: Amount::EventAmount,
        },
        Effect::AddCounterFilter {
            filter: &Filter::Reference,
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        },
    ],
)];

/// Its own counter is not the first any more, nor is one of another kind;
/// another creature and the next turn have their own first.
#[test]
fn only_the_first_counters_of_a_turn_are_heard_for_each_creature() {
    static ONE_KIND_EACH: &[AbilityDef] = &[
        free(
            &[
                Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(3),
                },
                Effect::AddCounter {
                    kind: CounterKind::Charge,
                    amount: Amount::Fixed(2),
                },
            ],
            Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        ),
        free(
            &[Effect::AddCounter {
                kind: CounterKind::Time,
                amount: Amount::Fixed(1),
            }],
            Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        ),
    ];
    let mut engine = bench_now(
        99_722,
        vec![
            enchantment(WATCH, THE_FIRST_COUNTERS),
            device(DEVICE, ONE_KIND_EACH),
            body(BEAR, 2, 2),
            body(OGRE, 4, 4),
        ],
        [Seat::with(&[WATCH, DEVICE, BEAR, OGRE]), Seat::default()],
    );
    to_main(&mut engine, me());
    let on = |engine: &Bench, index: u32| the(engine, ZoneLocation::Battlefield, index);
    let (device, bear, ogre) = (on(&engine, DEVICE), on(&engine, BEAR), on(&engine, OGRE));
    let mut put = |engine: &mut Bench, index: u32, target: ObjectId| {
        activate(engine, me(), device, index);
        aim(engine, me(), target);
        settle(engine, me());
        (heard(engine), life(engine, me()))
    };
    assert_eq!(put(&mut engine, 0, bear), (1, 25), "two kinds at once");
    assert_eq!(counters(&engine, bear, CounterKind::P1P1), 4);
    assert_eq!(put(&mut engine, 1, bear), (1, 25), "the first of its kind");
    assert_eq!(put(&mut engine, 1, ogre), (2, 26), "another creature");
    to_main(&mut engine, them());
    to_main(&mut engine, me());
    assert_eq!(put(&mut engine, 1, bear), (3, 27), "another turn");
}

// ----------------------------------------------------------------- damage

/// "That much" life for the damage `DamageAtOnce` groups, on three
/// watchers, one for each `OncePer`.
macro_rules! gain_that_much {
    ($to:expr, $combat:expr, $once:expr) => {
        &[triggered!(
            Trigger::DamageAtOnce {
                source: &Filter::Any,
                to: $to,
                combat: $combat,
                once: $once,
            },
            &[Effect::GainLife {
                amount: Amount::EventAmount,
            }],
        )]
    };
}
const OPPONENTS: DealtTo = DealtTo::Player(PlayerRel::EachOpponent);
static ONCE_FOR_ALL: &[AbilityDef] = gain_that_much!(OPPONENTS, Some(false), OncePer::Time);
static ONCE_FOR_EACH_PLAYER: &[AbilityDef] =
    gain_that_much!(OPPONENTS, Some(false), OncePer::Recipient);
static ONCE_FOR_EACH_SOURCE: &[AbilityDef] =
    gain_that_much!(DealtTo::Anything, Some(false), OncePer::Source);
static WHEN_THIS_IS_BURNED: &[AbilityDef] = gain_that_much!(
    DealtTo::Permanent(&Filter::This),
    Some(false),
    OncePer::Recipient
);
static QUAKE: &[AbilityDef] = &[spell!(&[
    Effect::DealDamage {
        amount: Amount::Fixed(2),
        target: TargetSpec::Player(PlayerRel::EachPlayer),
    },
    Effect::damage_each(2, &Filter::CREATURE),
])];
static TWO_BURNS: &[AbilityDef] = &[spell!(&[
    Effect::DealDamage {
        amount: Amount::Fixed(2),
        target: TargetSpec::Player(PlayerRel::EachOpponent),
    },
    Effect::gain_life(1),
    Effect::DealDamage {
        amount: Amount::Fixed(3),
        target: TargetSpec::Player(PlayerRel::EachOpponent),
    },
])];

const ALL: u32 = WATCH;
const EACH_PLAYER: u32 = DEVICE;
const EACH_SOURCE: u32 = PROBE;

fn burn_board<const N: usize>(seats: [Seat; N]) -> Bench {
    let mut engine = bench_now(
        99_730,
        vec![
            enchantment(ALL, ONCE_FOR_ALL),
            enchantment(EACH_PLAYER, ONCE_FOR_EACH_PLAYER),
            enchantment(EACH_SOURCE, ONCE_FOR_EACH_SOURCE),
            card(
                HERO,
                creature_face("Test hide", "{0}", 1, 9),
                KeywordSet::EMPTY,
                WHEN_THIS_IS_BURNED,
            ),
            instant(SPELL, QUAKE),
            instant(PLAIN, TWO_BURNS),
            body(BEAR, 2, 9),
        ],
        seats,
    );
    to_main(&mut engine, me());
    engine
}

fn heard_by<const N: usize>(engine: &Bench, watchers: [u32; N]) -> [usize; N] {
    watchers.map(|index| triggered(engine, the(engine, ZoneLocation::Battlefield, index)))
}

#[test]
fn one_damage_event_is_heard_once_for_each_group() {
    let mut engine = burn_board([
        Seat::with(&[ALL, EACH_PLAYER, EACH_SOURCE, HERO]).holding(&[SPELL]),
        Seat::with(&[BEAR]),
        Seat::default(),
    ]);
    cast(&mut engine, me(), SPELL);
    settle(&mut engine, me());
    assert_eq!(
        heard_by(&engine, [ALL, EACH_PLAYER, EACH_SOURCE, HERO]),
        [1, 2, 1, 1]
    );
    // Two opponents; one of them at a time; three players and two creatures.
    assert_eq!(life(&engine, me()), 20 - 2 + 4 + (2 + 2) + 10 + 2);
}

#[test]
fn damage_dealt_later_in_the_same_resolution_is_another_event() {
    let mut engine = burn_board([
        Seat::with(&[ALL, EACH_PLAYER, EACH_SOURCE]).holding(&[PLAIN]),
        Seat::default(),
    ]);
    cast(&mut engine, me(), PLAIN);
    settle(&mut engine, me());
    assert_eq!(
        heard_by(&engine, [ALL, EACH_PLAYER, EACH_SOURCE]),
        [2, 2, 2]
    );
    assert_eq!(life(&engine, me()), 20 + 1 + 3 * (2 + 3));
}

fn attack(engine: &mut Bench, seat: PlayerId, attacks: &[(ObjectId, PlayerId)]) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == seat),
    );
    engine
        .apply(
            seat,
            PlayerAction::DeclareAttackers {
                attackers: attacks
                    .iter()
                    .map(|&(attacker, player)| (attacker, Defender::Player(player)))
                    .collect(),
            },
        )
        .expect("a legal attack");
}

fn past_combat(engine: &mut Bench) {
    walk_until(engine, |e| {
        e.state().turn.phase == Phase::SecondMain && e.state().zones.stack_is_empty()
    });
}

#[test]
fn a_permanent_gone_in_the_same_resolution_was_dealt_the_damage() {
    const FIELD: u32 = HERO;
    static CREATURES_BURN: &[AbilityDef] = gain_that_much!(
        DealtTo::Permanent(&Filter::And(&[
            Filter::CREATURE,
            Filter::Not(&Filter::PowerAtLeast(2))
        ])),
        Some(false),
        OncePer::Time
    );
    static ANIMATES: &[AbilityDef] = &[
        free(
            &[
                Effect::continuous(
                    &Filter::HasType(TypeSet::LAND),
                    Modifier::AddType(TypeSet::CREATURE),
                    Duration::UntilEndOfTurn,
                ),
                Effect::continuous(
                    &Filter::HasType(TypeSet::LAND),
                    Modifier::SetPT(1, 1),
                    Duration::UntilEndOfTurn,
                ),
            ],
            None,
        ),
        // Triggers are heard before the state-based actions, so what dies of
        // the damage is still there. What the next instruction destroys is
        // not.
        free(
            &[
                Effect::damage_each(2, &Filter::CREATURE),
                Effect::DestroyAll {
                    filter: &Filter::CREATURE,
                    no_regen: false,
                },
            ],
            None,
        ),
        free(&[Effect::CreateToken { token: &SPARK }], None),
    ];
    static SPARK: TokenDef = TokenDef {
        name: "Test spark",
        types: TypeSet::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..TokenDef::DEFAULT
    };
    let mut engine = bench_now(
        99_735,
        vec![
            enchantment(WATCH, CREATURES_BURN),
            device(DEVICE, ANIMATES),
            card(
                FIELD,
                face("Test field", "", TypeSet::LAND),
                KeywordSet::EMPTY,
                &[],
            ),
            body(BEAR, 2, 2),
        ],
        [
            Seat::with(&[WATCH, DEVICE, BEAR]),
            Seat::with(&[FIELD, FIELD]),
        ],
    );
    to_main(&mut engine, me());
    let device = the(&engine, ZoneLocation::Battlefield, DEVICE);
    for ability in [0, 2, 1] {
        activate(&mut engine, me(), device, ability);
        settle(&mut engine, me());
    }
    assert!(objects(&engine, ZoneLocation::Battlefield, FIELD).is_empty());
    assert_eq!(heard(&engine), 1, "they were creatures when it was dealt");
    assert_eq!(
        life(&engine, me()),
        20 + 3 * 2,
        "two lands and a token, and the bear is too strong"
    );
}

#[test]
fn an_instants_ability_is_no_instant_spell() {
    static SPELLS_BURN: &[AbilityDef] = &[triggered!(
        Trigger::DamageAtOnce {
            source: &Filter::And(&[
                Filter::InZone(ZoneRef::Stack),
                Filter::HasType(TypeSet::INSTANT)
            ]),
            to: DealtTo::Anything,
            combat: None,
            once: OncePer::Source,
        },
        &[Effect::gain_life(10)],
    )];
    const BURN: Effect = Effect::DealDamage {
        amount: Amount::Fixed(1),
        target: TargetSpec::Player(PlayerRel::EachOpponent),
    };
    static CYCLES: &[AbilityDef] = &[
        activated!(
            Cost {
                parts: &[CostPart::DiscardSelf],
                ..Cost::FREE
            },
            &[Effect::draw(1)],
            zone = ActivationZone::Hand
        ),
        spell!(&[BURN]),
        triggered!(Trigger::CycledThis, &[BURN]),
    ];
    let mut engine = bench_now(
        99_736,
        vec![enchantment(WATCH, SPELLS_BURN), instant(SPELL, CYCLES)],
        [
            Seat::with(&[WATCH]).holding(&[SPELL, SPELL]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let card = objects(&engine, ZoneLocation::Hand(me()), SPELL)[0];
    activate(&mut engine, me(), card, 0);
    settle(&mut engine, me());
    assert_eq!((life(&engine, me()), life(&engine, them())), (20, 19));
    cast(&mut engine, me(), SPELL);
    settle(&mut engine, me());
    assert_eq!((life(&engine, me()), life(&engine, them())), (30, 18));
}

#[test]
fn combat_damage_is_no_noncombat_damage() {
    let mut engine = burn_board([
        Seat::with(&[ALL, EACH_PLAYER, EACH_SOURCE, BEAR]),
        Seat::default(),
    ]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    attack(&mut engine, me(), &[(bear, them())]);
    past_combat(&mut engine);
    assert_eq!(life(&engine, them()), 18);
    assert_eq!(
        heard_by(&engine, [ALL, EACH_PLAYER, EACH_SOURCE]),
        [0, 0, 0]
    );
}

static MY_OGRES_CONNECT: &[AbilityDef] = &[triggered!(
    Trigger::DamageAtOnce {
        source: &Filter::And(&[Filter::CREATURE, Filter::PowerAtLeast(4)]),
        to: OPPONENTS,
        combat: Some(true),
        once: OncePer::Recipient,
    },
    &[Effect::GainLife {
        amount: Amount::EventAmount,
    }],
)];
static THOSE_CREATURES_FREEZE: &[AbilityDef] = &[triggered!(
    Trigger::DamageAtOnce {
        source: &Filter::CREATURE,
        to: DealtTo::Player(PlayerRel::You),
        combat: Some(true),
        once: OncePer::Recipient,
    },
    &[
        Effect::RepeatEachObject {
            zone: ZoneSel::Battlefield,
            filter: &Filter::Any,
            only_found: true,
            then: &[Effect::TapEventObject],
        },
        Effect::RepeatEachObject {
            zone: ZoneSel::Battlefield,
            filter: &Filter::Any,
            only_found: true,
            then: &[Effect::AddCounterFilter {
                filter: &Filter::Reference,
                kind: CounterKind::Stun,
                amount: Amount::Fixed(1),
            }],
        },
    ],
)];

#[test]
fn matching_attackers_trigger_once_for_each_player_they_hit() {
    let third = PlayerId::new(2);
    let mut engine = bench_now(
        99_731,
        vec![
            enchantment(WATCH, MY_OGRES_CONNECT),
            body(BEAR, 2, 2),
            body(OGRE, 4, 4),
            body(HERO, 5, 5),
        ],
        [
            Seat::with(&[WATCH, BEAR, OGRE, HERO]),
            Seat::default(),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let [bear, ogre, hero] =
        [BEAR, OGRE, HERO].map(|index| the(&engine, ZoneLocation::Battlefield, index));
    attack(
        &mut engine,
        me(),
        &[(bear, them()), (ogre, them()), (hero, them())],
    );
    past_combat(&mut engine);
    assert_eq!(heard(&engine), 1, "one player was hit");
    assert_eq!(life(&engine, me()), 29, "by the two that match");
    walk_until(&mut engine, |e| e.state().turn.active == them());
    attack(
        &mut engine,
        me(),
        &[(bear, third), (ogre, them()), (hero, third)],
    );
    past_combat(&mut engine);
    assert_eq!(heard(&engine), 3, "and now two");
    assert_eq!(life(&engine, me()), 38);
}

#[test]
fn those_creatures_are_the_ones_that_dealt_the_damage() {
    let mut engine = bench_now(
        99_732,
        vec![
            enchantment(WATCH, THOSE_CREATURES_FREEZE),
            card(
                BEAR,
                creature_face("Watchful body", "{0}", 2, 2),
                KeywordSet::VIGILANCE,
                &[],
            ),
            body(OGRE, 4, 4),
            body(HERO, 1, 1),
        ],
        [Seat::with(&[WATCH]), Seat::with(&[BEAR, OGRE, HERO])],
    );
    let [bear, ogre, hero] =
        [BEAR, OGRE, HERO].map(|index| the(&engine, ZoneLocation::Battlefield, index));
    attack(&mut engine, them(), &[(bear, me()), (ogre, me())]);
    past_combat(&mut engine);
    assert_eq!(heard(&engine), 1);
    for (id, stunned) in [(bear, 1), (ogre, 1), (hero, 0)] {
        assert_eq!(counters(&engine, id, CounterKind::Stun), stunned);
        assert_eq!(
            engine
                .state()
                .object(id)
                .unwrap()
                .status
                .contains(Status::TAPPED),
            stunned == 1
        );
    }
}
