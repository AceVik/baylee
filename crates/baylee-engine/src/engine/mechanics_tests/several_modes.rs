//! A triggered ability that chooses several of its modes (CR 603.3c, 700.2):
//! which sets are offered, that each mode has its own target, and what is
//! left of the ability when no mode is chosen or one target is gone.

use super::*;
use crate::choice::CastModeKind;
use crate::event::Cause;
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, Condition, CounterKind, Filter, KeywordAction, ModeCount,
    PlayerRel, ReplacementRule, SpellMode, TargetSpec, Trigger, TriggerEventKind, TriggerModes,
    modal_triggered, triggered,
};

const WATCH: u32 = 99_720;
const TWO: u32 = 99_721;
const UP_TO: u32 = 99_722;
const COUNTED: u32 = 99_723;
const APART: u32 = 99_724;
const COPIER: u32 = 99_725;
const BEAR: u32 = 99_726;
const FOUR: u32 = 99_727;
const MAYBE: u32 = 99_728;

const fn targeting(effects: &'static [Effect], targets: TargetReq) -> SpellMode {
    let mut mode = SpellMode::new(effects);
    mode.targets = Some(targets);
    mode
}

/// "One damage to target creature."
const BURN: SpellMode = targeting(
    &[Effect::DealDamage {
        amount: Amount::Fixed(1),
        target: TargetSpec::Object(&Filter::CREATURE),
    }],
    TargetReq::one(TargetSpec::Object(&Filter::CREATURE)),
);
const GAIN_ONE: SpellMode = SpellMode::new(&[Effect::gain_life(1)]);
const GAIN_TEN: SpellMode = SpellMode::new(&[Effect::gain_life(10)]);

/// Damage to target opponent.
const fn strike(effects: &'static [Effect]) -> SpellMode {
    targeting(effects, TargetReq::one(TargetSpec::AnyOpponent))
}
const STRIKE_TWO: SpellMode = strike(&[Effect::DealDamage {
    amount: Amount::Fixed(2),
    target: TargetSpec::AnyOpponent,
}]);
const STRIKE_FIVE: SpellMode = strike(&[Effect::DealDamage {
    amount: Amount::Fixed(5),
    target: TargetSpec::AnyOpponent,
}]);

const TAPPED: Trigger = Trigger::BecomesTapped(&Filter::This);
const TAP: AbilityDef = free(&[Effect::TapSelf], None);
static MODES: &[SpellMode] = &[BURN, GAIN_ONE, STRIKE_TWO, STRIKE_FIVE];

static CHOOSE_TWO: &[AbilityDef] = &[
    TAP,
    modal_triggered!(
        TAPPED,
        MODES,
        choose = &TriggerModes::exactly(Amount::Fixed(2))
    ),
];
static CHOOSE_THREE: &[AbilityDef] = &[
    TAP,
    modal_triggered!(
        TAPPED,
        MODES,
        choose = &TriggerModes::exactly(Amount::Fixed(3))
    ),
];
static CHOOSE_UP_TO_ONE: &[AbilityDef] = &[
    TAP,
    modal_triggered!(
        TAPPED,
        &[GAIN_ONE, GAIN_TEN],
        choose = &TriggerModes::up_to(Amount::Fixed(1))
    ),
];
// "Choose one. If you have no cards in hand, choose one or more instead."
static CHOOSE_COUNTED: &[AbilityDef] = &[
    TAP,
    modal_triggered!(
        TAPPED,
        &[GAIN_ONE, GAIN_TEN],
        choose = &TriggerModes::one_to(Amount::IfCondition {
            condition: &Condition::HandSizeAtMost(0),
            then: &Amount::Fixed(2),
            otherwise: &Amount::Fixed(1),
        })
    ),
];
static CHOOSE_APART: &[AbilityDef] = &[
    TAP,
    modal_triggered!(
        TAPPED,
        &[STRIKE_TWO, STRIKE_FIVE],
        choose = &TriggerModes {
            different_players: true,
            ..TriggerModes::one_to(Amount::Fixed(2))
        }
    ),
];
static MAY_CHOOSE_TWO: &[AbilityDef] = &[
    TAP,
    modal_triggered!(
        TAPPED,
        &[GAIN_ONE, GAIN_TEN],
        choose = &TriggerModes {
            optional: true,
            ..TriggerModes::exactly(Amount::Fixed(2))
        }
    ),
];
static COPIES: &[AbilityDef] = &[free(
    &[Effect::CopyTargetAbility],
    Some(TargetReq::one(TargetSpec::AbilityOnStack(
        &Filter::ControlledByYou,
    ))),
)];
static WHEN_YOU_FACE_A_DILEMMA: &[AbilityDef] = &[triggered!(
    Trigger::Performs {
        action: KeywordAction::FaceDilemma,
        who: PlayerRel::You,
        filter: &Filter::Any,
    },
    &[Effect::gain_life(100)],
)];

fn board<const N: usize>(seats: [Seat; N]) -> Bench {
    let device = |index, abilities| {
        card(
            index,
            face("Test device", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_now(
        99_720,
        vec![
            device(WATCH, WHEN_YOU_FACE_A_DILEMMA),
            device(TWO, CHOOSE_TWO),
            device(FOUR, CHOOSE_THREE),
            device(UP_TO, CHOOSE_UP_TO_ONE),
            device(COUNTED, CHOOSE_COUNTED),
            device(APART, CHOOSE_APART),
            device(MAYBE, MAY_CHOOSE_TWO),
            device(COPIER, COPIES),
            card(
                BEAR,
                creature_face("Test body", "{0}", 1, 1),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        seats,
    );
    to_main(&mut engine, me());
    engine
}

/// Taps `index` and walks until its modes are asked for, or the stack is
/// empty again.
fn tap(engine: &mut Bench, index: u32) {
    let device = the(engine, ZoneLocation::Battlefield, index);
    activate(engine, me(), device, 0);
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
            || (e.state().zones.stack_is_empty() && matches!(e.pending(), Pending::Priority { .. }))
    });
}

/// The sets of modes offered, none where nothing is asked.
fn offered(engine: &Bench) -> Vec<u8> {
    let Pending::ChooseCastMode { options, .. } = engine.pending() else {
        return Vec::new();
    };
    options
        .iter()
        .map(|option| match option.kind {
            CastModeKind::Modes(set) => set,
            other => panic!("a set of modes, not {other:?}"),
        })
        .collect()
}

fn choose(engine: &mut Bench, set: u8) {
    let index = offered(engine)
        .iter()
        .position(|offered| *offered == set)
        .unwrap_or_else(|| panic!("{set:b} is offered: {:?}", engine.pending()));
    engine
        .apply(me(), PlayerAction::ChooseMode(index))
        .expect("an offered set");
}

/// Answers the question for one target, which has to be asked now.
fn target(engine: &mut Bench, objects: &[ObjectId], players: &[PlayerId]) {
    assert!(
        matches!(engine.pending(), Pending::ChooseTargets { min: 1, .. }),
        "a target of the next mode, not {:?}",
        engine.pending()
    );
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

const THIRD: PlayerId = PlayerId::new(2);

#[test]
fn two_modes_are_offered_in_pairs_and_each_has_its_own_target() {
    let mut engine = board([Seat::with(&[TWO, WATCH]), Seat::with(&[BEAR])]);
    tap(&mut engine, TWO);
    assert_eq!(
        offered(&engine),
        [0b0011, 0b0101, 0b0110, 0b1001, 0b1010, 0b1100]
    );
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    choose(&mut engine, 0b0101);
    target(&mut engine, &[bear], &[]);
    target(&mut engine, &[], &[them()]);
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, BEAR).is_empty());
    assert_eq!(life(&engine, them()), 20 - 2);
    assert_eq!(life(&engine, me()), 20 + 100, "one dilemma, two modes");
}

#[test]
fn a_mode_before_the_one_that_targets_is_carried_out_too() {
    let mut engine = board([Seat::with(&[TWO]), Seat::default()]);
    tap(&mut engine, TWO);
    assert_eq!(
        offered(&engine),
        [0b0110, 0b1010, 0b1100],
        "no creature is there to be the target of the first mode"
    );
    choose(&mut engine, 0b1010);
    target(&mut engine, &[], &[them()]);
    settle(&mut engine, me());
    assert_eq!((life(&engine, me()), life(&engine, them())), (21, 15));
}

#[test]
fn three_modes_with_a_target_each_ask_three_times() {
    let mut engine = board([Seat::with(&[FOUR]), Seat::with(&[BEAR]), Seat::default()]);
    tap(&mut engine, FOUR);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    choose(&mut engine, 0b1101);
    target(&mut engine, &[bear], &[]);
    target(&mut engine, &[], &[THIRD]);
    target(&mut engine, &[], &[them()]);
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, BEAR).is_empty());
    assert_eq!((life(&engine, THIRD), life(&engine, them())), (18, 15));
}

#[test]
fn an_ability_that_cannot_choose_enough_modes_is_removed() {
    // Without an opponent's creature "choose three" still has three modes;
    // the pairs of `CHOOSE_TWO` show the fourth is missing.
    let mut engine = board([Seat::with(&[FOUR]), Seat::default()]);
    tap(&mut engine, FOUR);
    assert_eq!(offered(&engine), [0b1110]);
    choose(&mut engine, 0b1110);
    target(&mut engine, &[], &[them()]);
    target(&mut engine, &[], &[them()]);
    settle(&mut engine, me());
    assert_eq!((life(&engine, me()), life(&engine, them())), (21, 13));
}

#[test]
fn up_to_one_mode_may_be_none() {
    let mut engine = board([Seat::with(&[UP_TO, WATCH]), Seat::default()]);
    tap(&mut engine, UP_TO);
    assert_eq!(offered(&engine), [0b01, 0b10, 0b00], "none stands last");
    choose(&mut engine, 0);
    assert!(engine.state().zones.stack_is_empty(), "removed from it");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 20, "and no dilemma was faced");

    let mut engine = board([Seat::with(&[UP_TO, WATCH]), Seat::default()]);
    tap(&mut engine, UP_TO);
    choose(&mut engine, 0b10);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 20 + 10 + 100);
}

#[test]
fn you_may_choose_two_is_both_or_none() {
    let mut engine = board([Seat::with(&[MAYBE]), Seat::default()]);
    tap(&mut engine, MAYBE);
    assert_eq!(offered(&engine), [0b11, 0b00]);
    choose(&mut engine, 0b11);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 20 + 11);
}

#[test]
fn the_number_of_modes_is_counted_as_they_are_chosen() {
    let mut engine = board([Seat::with(&[COUNTED]).holding(&[BEAR]), Seat::default()]);
    tap(&mut engine, COUNTED);
    assert_eq!(offered(&engine), [0b01, 0b10]);
    let mut engine = board([Seat::with(&[COUNTED]), Seat::default()]);
    tap(&mut engine, COUNTED);
    assert_eq!(offered(&engine), [0b01, 0b10, 0b11]);
}

#[test]
fn each_mode_targets_a_different_player() {
    let mut engine = board([Seat::with(&[APART]), Seat::default()]);
    tap(&mut engine, APART);
    assert_eq!(offered(&engine), [0b01, 0b10], "one opponent, one mode");

    let mut engine = board([Seat::with(&[APART]), Seat::default(), Seat::default()]);
    tap(&mut engine, APART);
    choose(&mut engine, 0b11);
    target(&mut engine, &[], &[THIRD]);
    let Pending::ChooseTargets { player_options, .. } = engine.pending() else {
        panic!("the second mode's target, not {:?}", engine.pending());
    };
    assert_eq!(*player_options, [them()]);
    target(&mut engine, &[], &[them()]);
    settle(&mut engine, me());
    assert_eq!((life(&engine, THIRD), life(&engine, them())), (18, 15));
}

#[test]
fn a_mode_whose_target_is_gone_leaves_the_other_one() {
    let mut engine = board([Seat::with(&[TWO]), Seat::with(&[BEAR])]);
    tap(&mut engine, TWO);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    choose(&mut engine, 0b0101);
    target(&mut engine, &[bear], &[]);
    target(&mut engine, &[], &[them()]);
    engine
        .state
        .move_object(
            bear,
            ZoneLocation::Exile(them()),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    settle(&mut engine, me());
    assert_eq!(life(&engine, them()), 20 - 2, "CR 608.2b");
}

#[test]
fn a_copy_has_the_same_modes() {
    let mut engine = board([Seat::with(&[UP_TO, MAYBE, COPIER, WATCH]), Seat::default()]);
    tap(&mut engine, MAYBE);
    choose(&mut engine, 0b11);
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    let ability = engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .iter()
        .copied()
        .find(|id| engine.state().object(*id).unwrap().modes == 0b11)
        .expect("the ability with its two modes");
    let copier = the(&engine, ZoneLocation::Battlefield, COPIER);
    activate(&mut engine, me(), copier, 0);
    target(&mut engine, &[ability], &[]);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 20 + 2 * 11 + 100, "CR 707.10");
}

// ------------------------------------------------- each mode by itself

const GROWER: u32 = 99_729;
const MIXED: u32 = 99_730;
const DOUBLER: u32 = 99_731;
const ENTERS: u32 = 99_732;

const ONE_CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const fn counters_on_this(kind: CounterKind, amount: u32) -> Effect {
    Effect::AddCounter {
        kind,
        amount: match amount {
            1 => Amount::Fixed(1),
            _ => Amount::Fixed(3),
        },
    }
}
/// "Put three +1/+1 counters on this", "put a charge counter on target
/// creature", "put a shield counter on a creature you control", and
/// "destroy target creature", which these cannot be.
static APART_MODES: &[SpellMode] = &[
    SpellMode::new(&[counters_on_this(CounterKind::P1P1, 3)]),
    targeting(
        &[counters_on_this(CounterKind::Charge, 1)],
        TargetReq::one(ONE_CREATURE),
    ),
    SpellMode::new(&[Effect::ChooseCard {
        chooser: PlayerRel::You,
        zone: ChooseZone::Battlefield,
        filter: &Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]),
        min: 1,
        max: Amount::Fixed(1),
        movement: ChooseMove::None,
        then: &[Effect::AddCounterFilter {
            filter: &Filter::Reference,
            kind: CounterKind::Shield,
            amount: Amount::Fixed(1),
        }],
    }]),
];
static GROWS: &[AbilityDef] = &[
    TAP,
    modal_triggered!(
        TAPPED,
        APART_MODES,
        choose = &TriggerModes::one_to(Amount::Fixed(3))
    ),
];
/// The branch has as many instructions as the mode after it.
static BRANCHED: &[AbilityDef] = &[
    TAP,
    modal_triggered!(
        TAPPED,
        &[
            targeting(
                &[Effect::IfCondition {
                    condition: Condition::YourTurn,
                    then: &[Effect::DealDamage {
                        amount: Amount::Fixed(2),
                        target: TargetSpec::Player(PlayerRel::Chosen),
                    }],
                    otherwise: &[],
                }],
                TargetReq::one(TargetSpec::AnyOpponent),
            ),
            strike(&[Effect::DealDamage {
                amount: Amount::Fixed(5),
                target: TargetSpec::Player(PlayerRel::Chosen),
            }]),
        ],
        choose = &TriggerModes::exactly(Amount::Fixed(2))
    ),
];

fn apart_board<const N: usize>(seats: [Seat; N]) -> Bench {
    let mut engine = bench_now(
        99_729,
        vec![
            card(
                GROWER,
                creature_face("Test grower", "{0}", 1, 1),
                KeywordSet::EMPTY,
                GROWS,
            ),
            card(
                MIXED,
                face("Test device", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                BRANCHED,
            ),
            card(
                BEAR,
                creature_face("Test body", "{0}", 1, 1),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        seats,
    );
    to_main(&mut engine, me());
    engine
}

fn counters(engine: &Bench, id: ObjectId) -> [u16; 3] {
    let counters = &engine.state().object(id).expect("it stays").counters;
    [CounterKind::P1P1, CounterKind::Charge, CounterKind::Shield].map(|kind| counters.get(kind))
}

/// Picks `id` where a creature is chosen as the ability resolves.
fn pick(engine: &mut Bench, id: ObjectId) {
    walk_until(engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards { .. } | Pending::ChooseTargets { .. }
        ) || e.state().zones.stack_is_empty()
    });
    engine
        .apply(me(), PlayerAction::ChooseObjects { objects: vec![id] })
        .unwrap_or_else(|error| panic!("{error:?} for {:?}", engine.pending()));
}

#[test]
fn a_mode_without_a_target_does_not_see_another_modes_target() {
    // Which modes, and the counters on the source and on the target.
    for (set, source, other) in [
        (0b011, [3, 0, 0], [0, 1, 0]),
        (0b110, [0, 0, 1], [0, 1, 0]),
        (0b101, [3, 0, 1], [0, 0, 0]),
        (0b111, [3, 0, 1], [0, 1, 0]),
    ] {
        let mut engine = apart_board([Seat::with(&[GROWER]), Seat::with(&[BEAR])]);
        let grower = the(&engine, ZoneLocation::Battlefield, GROWER);
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        tap(&mut engine, GROWER);
        choose(&mut engine, set);
        if set & 0b010 != 0 {
            target(&mut engine, &[bear], &[]);
        }
        if set & 0b100 != 0 {
            walk_until(&mut engine, |e| e.resolution.is_some());
            let context = engine.decision_context();
            assert_eq!(context.mode, Some(2), "the third mode asks");
            assert!(!context.effects.is_empty(), "with what it does");
            let note = engine.decision_note_for(me()).expect("it asks me");
            assert_eq!((note.mode, note.done), (Some(2), Some(0)));
            pick(&mut engine, grower);
        }
        settle(&mut engine, me());
        assert_eq!(
            (counters(&engine, grower), counters(&engine, bear)),
            (source, other),
            "{set:b}"
        );
    }
}

#[test]
fn a_target_that_is_gone_is_not_replaced_by_the_source() {
    let mut engine = apart_board([Seat::with(&[GROWER]), Seat::with(&[BEAR])]);
    let grower = the(&engine, ZoneLocation::Battlefield, GROWER);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    tap(&mut engine, GROWER);
    choose(&mut engine, 0b011);
    target(&mut engine, &[bear], &[]);
    engine
        .state
        .move_object(
            bear,
            ZoneLocation::Exile(them()),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    settle(&mut engine, me());
    assert_eq!(
        counters(&engine, grower)[1],
        0,
        "the second mode does nothing (CR 608.2b)"
    );
}

#[test]
fn a_branch_inside_a_mode_keeps_that_modes_target() {
    let mut engine = apart_board([Seat::with(&[MIXED]), Seat::default(), Seat::default()]);
    tap(&mut engine, MIXED);
    assert_eq!(engine.decision_context().ability_index, Some(1));
    choose(&mut engine, 0b11);
    target(&mut engine, &[], &[THIRD]);
    target(&mut engine, &[], &[them()]);
    settle(&mut engine, me());
    assert_eq!((life(&engine, THIRD), life(&engine, them())), (18, 15));
}

static SPELL_MODES: &[AbilityDef] = &[AbilityDef::ModalSpell {
    modes: &[
        APART_MODES[1],
        SpellMode::new(&[Effect::ChooseCard {
            chooser: PlayerRel::You,
            zone: ChooseZone::Battlefield,
            filter: &Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]),
            min: 1,
            max: Amount::Fixed(1),
            movement: ChooseMove::None,
            then: &[Effect::AddCounterFilter {
                filter: &Filter::Reference,
                kind: CounterKind::Shield,
                amount: Amount::Fixed(1),
            }],
        }]),
    ],
    choose: ModeCount::TWO,
}];

#[test]
fn a_spell_s_modes_are_apart_from_rules_revision_6() {
    const SPELL: u32 = GROWER;
    for (revision, mine, theirs) in [(5, [0, 0, 0], [0, 1, 1]), (6, [0, 0, 1], [0, 1, 0])] {
        let mut engine = bench_at(
            revision,
            99_733,
            vec![
                card(
                    SPELL,
                    face("Test rite", "{0}", TypeSet::SORCERY),
                    KeywordSet::EMPTY,
                    SPELL_MODES,
                ),
                card(
                    BEAR,
                    creature_face("Test body", "{0}", 1, 1),
                    KeywordSet::EMPTY,
                    &[],
                ),
                card(
                    MIXED,
                    creature_face("Test other", "{0}", 1, 1),
                    KeywordSet::EMPTY,
                    &[],
                ),
            ],
            [Seat::with(&[BEAR]).holding(&[SPELL]), Seat::with(&[MIXED])],
        );
        to_main(&mut engine, me());
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        let other = the(&engine, ZoneLocation::Battlefield, MIXED);
        let spell = objects(&engine, ZoneLocation::Hand(me()), SPELL)[0];
        engine
            .apply(me(), PlayerAction::CastSpell { card: spell })
            .expect("it costs nothing");
        if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
            choose(&mut engine, 0b11);
        }
        target(&mut engine, &[other], &[]);
        pick(&mut engine, bear);
        settle(&mut engine, me());
        assert_eq!(
            (counters(&engine, bear), counters(&engine, other)),
            (mine, theirs),
            "revision {revision}"
        );
    }
}

#[test]
fn a_doubled_trigger_chooses_its_modes_twice() {
    static ENTERS_CHOOSES: &[AbilityDef] = &[modal_triggered!(
        Trigger::ETB,
        &[GAIN_ONE, GAIN_TEN],
        choose = &TriggerModes::one_to(Amount::Fixed(2))
    )];
    static DOUBLES: &[AbilityDef] = &[AbilityDef::Replacement(
        ReplacementRule::TriggerMultiplier {
            source_filter: &Filter::ControlledByYou,
            event: TriggerEventKind::EntersBattlefield,
        },
    )];
    let device = |index, abilities| {
        card(
            index,
            face("Test device", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_now(
        99_734,
        vec![
            device(DOUBLER, DOUBLES),
            device(ENTERS, ENTERS_CHOOSES),
            device(WATCH, WHEN_YOU_FACE_A_DILEMMA),
        ],
        [
            Seat::with(&[DOUBLER, WATCH]).holding(&[ENTERS]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let spell = objects(&engine, ZoneLocation::Hand(me()), ENTERS)[0];
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("it costs nothing");
    for set in [0b01, 0b11] {
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCastMode { .. })
        });
        choose(&mut engine, set);
    }
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 20 + 1 + 11 + 2 * 100);
}

#[test]
fn a_copy_s_new_targets_are_different_players_too() {
    let mut engine = board([
        Seat::with(&[APART, COPIER]),
        Seat::default(),
        Seat::default(),
    ]);
    tap(&mut engine, APART);
    choose(&mut engine, 0b11);
    target(&mut engine, &[], &[THIRD]);
    target(&mut engine, &[], &[them()]);
    let ability = engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .copied()
        .expect("the ability is on the stack");
    let copier = the(&engine, ZoneLocation::Battlefield, COPIER);
    activate(&mut engine, me(), copier, 0);
    target(&mut engine, &[ability], &[]);
    // The copy swaps its two players: after the first new target the second
    // has to be the other one.
    for new in [them(), THIRD] {
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. }) || e.state().zones.stack_is_empty()
        });
        let Pending::ChooseTargets { player_options, .. } = engine.pending() else {
            panic!("a new target for the copy, not {:?}", engine.pending());
        };
        assert!(player_options.contains(&new), "{player_options:?}");
        if new == THIRD {
            assert!(!player_options.contains(&them()), "already the first's");
        }
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![new],
                },
            )
            .expect("a legal new target");
    }
    settle(&mut engine, me());
    assert_eq!(
        (life(&engine, THIRD), life(&engine, them())),
        (20 - 2 - 5, 20 - 2 - 5)
    );
}
