//! `cards/instants/promo_w1b/accelerated_mutation.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn accelerated_mutation() -> CardIndex {
    card_index("f8a9c279-0f11-4a22-8651-f9caf013ca3c")
}

#[test]
fn accelerated_mutation_uses_greatest_mana_value_you_control_only_and_expires() {
    let mut engine = lk::game(
        SEED,
        &[forest(), sol_ring(), grizzly_bears()],
        &[index::CRAW_WURM],
        &[accelerated_mutation()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P0, grizzly_bears());

    // Opponent's Craw Wurm (MV 6) is ignored; P0's greatest MV is Grizzly Bears (MV 2).
    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 5)]);
    lk::cast_at(&mut engine, lk::P0, accelerated_mutation(), &[bears], &[]);
    assert_eq!(pt(&engine, bears), (4, 4));

    kit::walk_to_next_own_main(&mut engine, lk::P0);
    assert_eq!(pt(&engine, bears), (2, 2));
}

#[test]
fn accelerated_mutation_counts_noncreature_permanent_and_handles_zero_mv_board() {
    // Noncreature Equipment (Lightning Greaves, MV 2) > Llanowar Elves (MV 1) -> +2/+2.
    let mut engine = lk::game(
        SEED,
        &[forest(), lightning_greaves(), llanowar_elves()],
        &[],
        &[accelerated_mutation()],
        &[],
    );
    let elves = lk::obj(&engine, lk::P0, llanowar_elves());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 5)]);
    lk::cast_at(&mut engine, lk::P0, accelerated_mutation(), &[elves], &[]);
    assert_eq!(pt(&engine, elves), (3, 3));

    // Only MV 0 permanents (Forest + face-down Whipcorder) -> +0/+0.
    let mut zero = lk::game(
        SEED,
        &[forest()],
        &[],
        &[index::WHIPCORDER, accelerated_mutation()],
        &[],
    );
    lk::float(&mut zero, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut zero, lk::P0, index::WHIPCORDER);
    lk::settle(&mut zero);
    let morph = lk::obj(&zero, lk::P0, index::WHIPCORDER);
    assert!(
        zero.state()
            .object(morph)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );

    lk::float(&mut zero, lk::P0, &[(ManaColor::Green, 5)]);
    lk::cast_at(&mut zero, lk::P0, accelerated_mutation(), &[morph], &[]);
    assert_eq!(pt(&zero, morph), (2, 2));
}
