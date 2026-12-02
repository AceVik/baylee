//! Shambling Shell — {1}{B}{G} — Creature — Plant Zombie (3/1)
//! "Sacrifice this creature: Put a +1/+1 counter on target creature.
//!  Dredge 3"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn shambling_shell() -> CardIndex {
    card_index("9c50f6b1-8850-4b08-a994-3ccc17f25b83")
}

#[test]
fn shambling_shell_sacrifices_for_counter_and_dredges_3_on_next_draw() {
    let mut e = lk::game(
        38,
        &[shambling_shell(), grizzly_bears()],
        &[],
        &[],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, grizzly_bears());
    lk::use_ability(&mut e, lk::P0, shambling_shell(), 1, &[bears], &[]);
    let shell_gy = in_graveyard(&e, lk::P0, shambling_shell()).expect("Shell in GY");
    assert_eq!(counters_on(&e, bears, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, bears), (3, 3));

    let lib_before = e.state().zones.list(ZoneLocation::Library(lk::P0)).len();
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected Dredge choice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert!(options.contains(&shell_gy));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![shell_gy],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0 && matches!(e.state().turn.phase, Phase::FirstMain)
    });

    assert!(in_hand(&e, lk::P0, shambling_shell()).is_some());
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(), 1);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(lk::P0)).len(),
        lib_before - 3
    );
    assert_eq!(e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(), 3);
}
