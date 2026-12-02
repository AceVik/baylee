//! `dis/cytoplast_manipulator.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn cytoplast_manipulator() -> CardIndex {
    card_index("026ef98e-4f0a-4a6d-b74f-d17ac8b10e37")
}

/// Graft 2 moves a +1/+1 counter onto an opponent's entering creature, `{U}, {T}`
/// gains control of it while Manipulator stays on the battlefield, and removing
/// Manipulator returns control to its owner.
#[test]
fn cytoplast_manipulator_grafts_steals_and_returns_control_on_departure() {
    let mut e = lk::game(
        SEED,
        &[cytoplast_manipulator()],
        &[],
        &[unsummon()],
        &[grizzly_bears()],
    );
    let manip = lk::obj(&e, lk::P0, cytoplast_manipulator());
    assert_eq!(counters_on(&e, manip, CounterKind::P1P1), 2);

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, lk::P1, grizzly_bears());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, manip, CounterKind::P1P1), 1);

    // P1 passes priority to P0; P0 steals the countered Bear.
    e.apply(lk::P1, PlayerAction::PassPriority).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 2)]);
    lk::use_ability(&mut e, lk::P0, cytoplast_manipulator(), 1, &[bear], &[]);
    assert_eq!(e.state().object(bear).unwrap().controller, lk::P0);

    // Bounce Manipulator -> control immediately reverts to P1.
    e.apply(lk::P1, PlayerAction::PassPriority).unwrap();
    lk::cast_at(&mut e, lk::P0, unsummon(), &[manip], &[]);
    assert_eq!(e.state().object(bear).unwrap().controller, lk::P1);
}
