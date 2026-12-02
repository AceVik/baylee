//! `cards/instants/promo_w2b/heal_the_scars.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn heal_the_scars() -> CardIndex {
    card_index("cc65a99f-ac7f-4ded-bb00-a5daf51e4bcd")
}

#[test]
fn heal_the_scars_regenerates_target_and_gains_life_equal_to_toughness() {
    let mut engine = lk::game(
        SEED,
        &[index::HORNED_TURTLE],
        &[],
        &[heal_the_scars(), lightning_bolt(), shock()],
        &[],
    );
    let turtle = lk::obj(&engine, lk::P0, index::HORNED_TURTLE);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 4)]);
    lk::cast_at(&mut engine, lk::P0, heal_the_scars(), &[turtle], &[]);
    assert_eq!(lk::life(&engine, lk::P0), 24);

    // Lethal 5 damage destroys Horned Turtle -> regeneration shield saves it, taps it, clears damage.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut engine, lk::P0, lightning_bolt(), &[turtle], &[]);
    lk::cast_at(&mut engine, lk::P0, shock(), &[turtle], &[]);

    assert_eq!(
        on_battlefield(&engine, lk::P0, index::HORNED_TURTLE),
        Some(turtle)
    );
    assert!(lk::tapped(&engine, turtle));
    assert_eq!(lk::damage_on(&engine, turtle), 0);
}
