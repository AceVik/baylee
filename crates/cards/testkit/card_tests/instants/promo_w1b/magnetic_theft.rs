//! `cards/instants/promo_w1b/magnetic_theft.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn magnetic_theft() -> CardIndex {
    card_index("9b22cc97-003f-4227-acdc-7a0857674b67")
}

#[test]
fn magnetic_theft_moves_equipment_onto_own_or_opponents_creature_without_changing_control() {
    let mut engine = lk::game(
        SEED,
        &[index::BONESPLITTER, sol_ring(), grizzly_bears()],
        &[llanowar_elves()],
        &[magnetic_theft(), magnetic_theft()],
        &[],
    );
    let splitter = lk::obj(&engine, lk::P0, index::BONESPLITTER);
    let ring = lk::obj(&engine, lk::P0, sol_ring());
    let my_bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let their_elves = lk::obj(&engine, lk::P1, llanowar_elves());

    // First cast: attach Bonesplitter to P0's Grizzly Bears.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, lk::P0, magnetic_theft());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected equipment target choice");
    };
    assert!(options.contains(&splitter));
    assert!(!options.contains(&ring), "non-Equipment artifact excluded");
    lk::aim(&mut engine, &[splitter], &[]);

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected creature target choice");
    };
    assert!(options.contains(&my_bears) && options.contains(&their_elves));
    assert!(!options.contains(&ring));
    lk::aim(&mut engine, &[my_bears], &[]);
    lk::settle(&mut engine);
    assert_eq!(pt(&engine, my_bears), (4, 2));

    // Second cast: re-attach P0's Bonesplitter onto P1's Llanowar Elves; P0 still controls it.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, lk::P0, magnetic_theft());
    lk::aim(&mut engine, &[splitter], &[]);
    lk::aim(&mut engine, &[their_elves], &[]);
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, my_bears), (2, 2));
    assert_eq!(pt(&engine, their_elves), (3, 1));
    assert_eq!(kit::controller_of(&engine, splitter), lk::P0);
}
