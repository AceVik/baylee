//! A spell with several modes follows each of them on its own (CR 700.2c,
//! 608.2c): a mode sees its own targets and what it did itself, never those
//! of the mode before or after it, whether it targets or not.

#[allow(clippy::wildcard_imports)]
use super::*;
use crate::choice::CastModeKind;
use baylee_cards_dsl::{
    Amount, AmountCmp, Condition, CounterKind, Filter, ModeCount, MoveCounterCount,
    MoveCounterDest, MoveCounterSource, PlayerRel, RemoveCounterCount, RemoveCounterSubject,
    SpellMode, TargetSpec, ThisWay,
};

const BEAR: u32 = 7627;
const SHIFT: u32 = 7628;
const TURN: u32 = 7629;
const AGAIN: u32 = 7653;

/// "Move all counters from target permanent onto another target permanent"
/// and "remove all counters from target permanent. Gain that much life."
static SHIFT_ABILITIES: &[AbilityDef] = &[AbilityDef::ModalSpell {
    modes: &[
        SpellMode {
            targets: Some(TargetReq::exactly(TargetSpec::Object(&Filter::CREATURE), 2)),
            ..SpellMode::new(&[Effect::MoveCounters {
                from: MoveCounterSource::FirstTarget,
                to: MoveCounterDest::SecondTarget,
                kind: None,
                count: MoveCounterCount::All,
            }])
        },
        SpellMode {
            targets: Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
            ..SpellMode::new(&[
                Effect::RemoveCounters {
                    subject: RemoveCounterSubject::Targets,
                    kind: None,
                    count: RemoveCounterCount::All,
                },
                Effect::GainLife {
                    amount: Amount::ThisWay(ThisWay::CountersRemovedFromTargets),
                },
            ])
        },
    ],
    choose: ModeCount::ONE_OR_MORE,
}];
static ALWAYS: Condition = Condition::AmountCompare {
    left: &Amount::Fixed(1),
    op: AmountCmp::AtLeast,
    right: &Amount::Fixed(1),
};
/// A mode without a target on either side of one that has one; what the
/// first says of a target is said of nothing. The second has one instruction
/// inside another, and the third is as long as what is inside.
static TURN_ABILITIES: &[AbilityDef] = &[AbilityDef::ModalSpell {
    modes: &[
        SpellMode::new(&[Effect::TapTarget]),
        SpellMode {
            targets: Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
            ..SpellMode::new(&[Effect::IfCondition {
                condition: ALWAYS,
                then: &[Effect::PumpTarget {
                    power: Amount::Fixed(5),
                    toughness: Amount::Fixed(5),
                    keywords: KeywordSet::EMPTY,
                    duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
                }],
                otherwise: &[],
            }])
        },
        SpellMode {
            targets: Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
            ..SpellMode::new(&[Effect::TapTarget])
        },
        SpellMode::new(&[Effect::UntapTarget]),
    ],
    choose: ModeCount::ONE_OR_MORE,
}];

/// "Mill a card" and "gain 1 life. If a card was milled this way, repeat this
/// process": one pass, whatever the mode before it milled.
static AGAIN_ABILITIES: &[AbilityDef] = &[AbilityDef::ModalSpell {
    modes: &[
        SpellMode::new(&[Effect::Mill {
            amount: Amount::Fixed(1),
            target: PlayerRel::You,
        }]),
        SpellMode::new(&[Effect::RepeatWhile {
            effects: &[Effect::gain_life(1)],
            condition: Condition::AmountAtLeast(Amount::ThisWay(ThisWay::Milled(&Filter::Any)), 1),
        }]),
    ],
    choose: ModeCount::ONE_OR_MORE,
}];

fn board(revision: u16) -> Bench {
    let mut engine = bench_at(
        revision,
        7_627,
        vec![
            card(
                BEAR,
                creature_face("Bear", "{0}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                SHIFT,
                face("Shift", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                SHIFT_ABILITIES,
            ),
            card(
                TURN,
                face("Turn", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                TURN_ABILITIES,
            ),
            card(
                AGAIN,
                face("Again", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                AGAIN_ABILITIES,
            ),
        ],
        [
            Seat::with(&[BEAR, BEAR, BEAR])
                .holding(&[SHIFT, TURN, AGAIN])
                .at(20),
            Seat::with(&[]).at(20),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// Three creatures, the first with three counters and the last with two.
fn marked(revision: u16) -> (Bench, [ObjectId; 3]) {
    let mut engine = board(revision);
    let bears: [ObjectId; 3] = objects(&engine, ZoneLocation::Battlefield, BEAR)
        .try_into()
        .expect("three");
    for (at, n) in [(0, 3), (2, 2)] {
        engine
            .state
            .object_mut(bears[at])
            .expect("there")
            .counters
            .add(CounterKind::P1P1, n);
    }
    engine.state.board_state_changed();
    (engine, bears)
}

fn counters(engine: &Bench, bears: [ObjectId; 3]) -> [u16; 3] {
    bears.map(|bear| {
        engine
            .state()
            .object(bear)
            .expect("there")
            .counters
            .get(CounterKind::P1P1)
    })
}

fn cast(engine: &mut Bench, spell: u32, modes: u8, targets: &[&[ObjectId]]) {
    let card = the(engine, ZoneLocation::Hand(me()), spell);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("castable");
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("which modes: {:?}", engine.pending());
    };
    let at = options
        .iter()
        .position(|option| option.kind == CastModeKind::Modes(modes))
        .expect("offered");
    engine
        .apply(me(), PlayerAction::ChooseMode(at))
        .expect("an offered set");
    for objects in targets {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: objects.to_vec(),
                    players: vec![],
                },
            )
            .expect("legal targets");
    }
    settle(engine, me());
}

#[test]
fn counters_go_to_the_second_target_of_the_same_mode() {
    let now = baylee_core::preset::RULES_REVISION;
    let (mut engine, [a, b, c]) = marked(now);
    cast(&mut engine, SHIFT, 0b11, &[&[a, b], &[c]]);
    assert_eq!(counters(&engine, [a, b, c]), [0, 3, 0]);
    assert_eq!(life(&engine, me()), 22, "the two taken from the third");
}

#[test]
fn what_the_mode_before_took_away_was_not_removed_this_way() {
    let now = baylee_core::preset::RULES_REVISION;
    let (mut engine, [a, b, c]) = marked(now);
    cast(&mut engine, SHIFT, 0b11, &[&[a, b], &[a]]);
    assert_eq!(counters(&engine, [a, b, c]), [0, 3, 2]);
    assert_eq!(life(&engine, me()), 20, "there was nothing left on it");
}

fn tapped(engine: &Bench, bears: [ObjectId; 3]) -> [bool; 3] {
    bears.map(|bear| {
        engine
            .state()
            .object(bear)
            .expect("there")
            .status
            .contains(crate::object::Status::TAPPED)
    })
}

#[test]
fn a_mode_without_a_target_finds_none_of_the_others() {
    let now = baylee_core::preset::RULES_REVISION;
    let (mut engine, [a, b, c]) = marked(now);
    // The third taps `b`; the first and the last are about nothing.
    cast(&mut engine, TURN, 0b1111, &[&[a], &[b]]);
    assert_eq!(tapped(&engine, [a, b, c]), [false, true, false]);
    let power = |id| {
        engine
            .state()
            .object(id)
            .and_then(|o| o.characteristics().power)
    };
    assert_eq!((power(a), power(b)), (Some(10), Some(2)));
}

#[test]
fn a_repeated_mode_begins_once_and_ends_by_what_it_did_itself() {
    let mut engine = board(baylee_core::preset::RULES_REVISION);
    cast(&mut engine, AGAIN, 0b11, &[]);
    assert_eq!(life(&engine, me()), 21);
}

#[test]
fn an_older_game_plays_as_it_did() {
    let (mut engine, [a, b, c]) = marked(5);
    cast(&mut engine, SHIFT, 0b11, &[&[a, b], &[c]]);
    assert_eq!(
        counters(&engine, [a, b, c]),
        [0, 0, 0],
        "all of them were put on the target of the mode after it"
    );
}
