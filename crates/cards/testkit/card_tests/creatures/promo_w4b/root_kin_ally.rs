//! `crates/cards/sets/2005/src/rav/root_kin_ally.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn root_kin_ally() -> CardIndex {
    card_index("99d0876f-174b-4cfe-aa52-f3d5434f6cba")
}

/// Root-Kin Ally ({4}{G}{G} 3/3 Elemental Warrior):
/// "Convoke."
/// "Tap two untapped creatures you control: This creature gets +2/+2 until
/// end of turn."
#[test]
fn root_kin_ally_convokes_onto_battlefield() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::GRIZZLY_BEARS],
        &[],
        &[root_kin_ally()],
        &[],
    );
    let bears = all_on_battlefield(&e, lk::P0, index::GRIZZLY_BEARS);

    // Float {4} — convoke two green Grizzly Bears to pay {G}{G}.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 4)]);
    cast_with_floating(&mut e, lk::P0, root_kin_ally());
    lk::aim(&mut e, &[bears[0], bears[1]], &[]);
    lk::settle(&mut e);

    assert!(lk::tapped(&e, bears[0]) && lk::tapped(&e, bears[1]));
    let ally = lk::obj(&e, lk::P0, root_kin_ally());
    assert_eq!(pt(&e, ally), (3, 3));
}

#[test]
fn root_kin_ally_taps_two_untapped_your_creatures_to_pump_until_eot() {
    let mut e = lk::game(
        SEED,
        &[root_kin_ally(), index::GRIZZLY_BEARS, index::LANTERN_KAMI],
        &[index::SCATHE_ZOMBIES],
        &[],
        &[],
    );
    let ally = lk::obj(&e, lk::P0, root_kin_ally());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let kami = lk::obj(&e, lk::P0, index::LANTERN_KAMI);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);

    activate(&mut e, lk::P0, root_kin_ally(), 0);
    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (2, 2));
    assert!(options.contains(&ally) && options.contains(&bears) && options.contains(&kami));
    assert!(
        !options.contains(&zombies),
        "opponent's creature cannot be tapped for cost"
    );
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![bears, kami],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(lk::tapped(&e, bears) && lk::tapped(&e, kami));
    assert_eq!(pt(&e, ally), (5, 5));
    // Only 1 untapped creature remains (Ally itself) -> ability can't be activated again.
    assert!(!lk::offered(&e, root_kin_ally(), lk::P0, 0));

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, ally), (3, 3), "pump expires at end of turn");
}
