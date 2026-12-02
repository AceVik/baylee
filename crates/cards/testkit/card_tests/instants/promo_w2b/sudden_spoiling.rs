//! `cards/instants/promo_w2b/sudden_spoiling.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn sudden_spoiling() -> CardIndex {
    card_index("dce202c7-fe8e-462a-858e-7a5a69bd5b6b")
}

#[test]
fn sudden_spoiling_split_second_strips_abilities_sets_zero_two_for_target_player() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[index::EXALTED_ANGEL],
        &[sudden_spoiling()],
        &[shock(), llanowar_elves()],
    );
    let bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let angel = lk::obj(&engine, lk::P1, index::EXALTED_ANGEL);
    let p1_shock = in_hand(&engine, lk::P1, shock()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut engine, lk::P0, sudden_spoiling());
    lk::aim(&mut engine, &[], &[lk::P1]);

    // Split second blocks responses while on stack.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1)
    });
    lk::float(&mut engine, lk::P1, &[(ManaColor::Red, 1)]);
    assert!(!lk::castable(&engine, lk::P1, p1_shock));
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, angel), (0, 2));
    assert!(!keywords(&engine, angel).contains(KeywordSet::FLYING));
    assert_eq!(pt(&engine, bears), (2, 2), "caster's creature untouched");

    // Angel wears off at cleanup.
    kit::walk_to_next_own_main(&mut engine, lk::P0);
    assert_eq!(pt(&engine, angel), (4, 5));
    assert!(keywords(&engine, angel).contains(KeywordSet::FLYING));
}
