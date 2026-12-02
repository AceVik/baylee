//! `cards/instants/promo_w2b/sudden_death.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn sudden_death() -> CardIndex {
    card_index("a3475ca6-d88e-4855-a554-1338624d1635")
}

#[test]
fn sudden_death_split_second_gives_minus_four_minus_four_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::EXALTED_ANGEL, index::CRAW_WURM],
        &[sudden_death(), sudden_death()],
        &[shock()],
    );
    let angel = lk::obj(&engine, lk::P1, index::EXALTED_ANGEL);
    let wurm = lk::obj(&engine, lk::P1, index::CRAW_WURM);
    let p1_shock = in_hand(&engine, lk::P1, shock()).unwrap();

    // First Sudden Death kills 6/4 Craw Wurm and blocks P1's Shock via Split second.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 6)]);
    cast_with_floating(&mut engine, lk::P0, sudden_death());
    lk::aim(&mut engine, &[wurm], &[]);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1)
    });
    lk::float(&mut engine, lk::P1, &[(ManaColor::Red, 1)]);
    assert!(!lk::castable(&engine, lk::P1, p1_shock));
    lk::settle(&mut engine);
    assert!(in_graveyard(&engine, lk::P1, index::CRAW_WURM).is_some());

    // Second Sudden Death turns 4/5 Exalted Angel into 0/1 until end of turn.
    lk::cast_at(&mut engine, lk::P0, sudden_death(), &[angel], &[]);
    assert_eq!(pt(&engine, angel), (0, 1));

    kit::walk_to_next_own_main(&mut engine, lk::P0);
    assert_eq!(pt(&engine, angel), (4, 5));
}
