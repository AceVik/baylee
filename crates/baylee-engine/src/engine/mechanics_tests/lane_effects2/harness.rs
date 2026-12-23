//! Harness (CR 701.64) and the ability a harnessed permanent has (CR
//! 702.186b).

use super::*;
use crate::object::Rider;
use baylee_cards_dsl::{Condition, StepKind};

/// Harness, blink, copy; and 1 life at the beginning of its controller's end
/// step once it is harnessed.
static STONE: &[AbilityDef] = &[
    free(&[Effect::HarnessSource], None),
    free(
        &[Effect::Blink {
            target: TargetSpec::ThisObject,
            owner_control: true,
        }],
        None,
    ),
    free(
        &[Effect::CreateTokenCopy {
            target: TargetSpec::ThisObject,
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[],
            tapped: false,
            attacking: false,
            haste_until_eot: false,
            cleanup: baylee_cards_dsl::CopyCleanup::None,
        }],
        None,
    ),
    triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::You,
        },
        &[Effect::gain_life(1)],
        condition = Some(Condition::TriggerOnly(&Condition::IsHarnessed))
    ),
];

fn table() -> (Bench, ObjectId) {
    let mut engine = bench(
        7600,
        vec![permanent("{0}", STONE)],
        [Seat::with(&[SPELL]), Seat::default()],
    );
    to_main(&mut engine, me());
    let source = the(&engine, ZoneLocation::Battlefield, SPELL);
    (engine, source)
}

fn harnessed(engine: &Bench, id: ObjectId) -> usize {
    let object = engine.state().object(id).expect("it is there");
    object
        .riders
        .iter()
        .filter(|rider| **rider == Rider::Harnessed)
        .count()
}

fn end_step_with_the_ability_on_the_stack(engine: &mut Bench) {
    walk_until(engine, |e| {
        e.state().turn.step == crate::turn::Step::End && !e.state().zones.stack_is_empty()
    });
}

/// It has the ability only once it is harnessed, a second time changes
/// nothing, and a copy of it is not harnessed (CR 701.64b).
#[test]
fn a_permanent_is_harnessed_once_and_its_copy_is_not() {
    let (mut engine, stone) = table();
    walk_until(&mut engine, |e| e.state().turn.active == them());
    assert_eq!(life(&engine, me()), 20, "not harnessed: no ability");
    to_main(&mut engine, me());
    for _ in 0..2 {
        activate(&mut engine, me(), stone, 0);
        settle(&mut engine, me());
        assert_eq!(harnessed(&engine, stone), 1);
    }
    activate(&mut engine, me(), stone, 2);
    settle(&mut engine, me());
    let copy = engine
        .state()
        .battlefield_view()
        .into_iter()
        .find(|&id| id != stone && !engine.state().object(id).unwrap().is_card())
        .expect("the copy");
    assert_eq!(harnessed(&engine, copy), 0);
    walk_until(&mut engine, |e| e.state().turn.active == them());
    assert_eq!(life(&engine, me()), 21, "one ability of the two permanents");
}

/// The ability on the stack does not ask again whether its source is
/// harnessed; a permanent that left and came back is a new one (CR 400.7).
#[test]
fn a_harnessed_permanent_that_leaves_is_forgotten_and_its_ability_is_not() {
    let (mut engine, stone) = table();
    activate(&mut engine, me(), stone, 0);
    settle(&mut engine, me());
    end_step_with_the_ability_on_the_stack(&mut engine);
    activate(&mut engine, me(), stone, 1);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 21);
    let back = the(&engine, ZoneLocation::Battlefield, SPELL);
    assert_eq!(harnessed(&engine, back), 0);
}

/// "Harness this" from a permanent that has left and come back in response
/// harnesses nothing: the new object is not the ability's source.
#[test]
fn the_object_that_came_back_is_not_harnessed_by_the_old_ability() {
    let (mut engine, stone) = table();
    activate(&mut engine, me(), stone, 0);
    activate(&mut engine, me(), stone, 1);
    settle(&mut engine, me());
    let back = the(&engine, ZoneLocation::Battlefield, SPELL);
    assert_eq!(harnessed(&engine, back), 0);
}
