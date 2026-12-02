//! `cards/instants/promo_w1b/oblation.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

fn oblation() -> CardIndex {
    card_index("860e744d-899c-43c7-84bb-d52c69d2f45a")
}

#[test]
fn oblation_shuffles_opponents_nonland_into_library_and_draws_two() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[grizzly_bears(), forest()],
        &[oblation()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());
    let p1_forest = lk::obj(&engine, lk::P1, forest());
    let p1_lib_before = kit::library_of(&engine, lk::P1).len();
    let p1_hand_before = engine.state().zones.list(ZoneLocation::Hand(lk::P1)).len();

    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut engine, lk::P0, oblation());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected nonland permanent target choice");
    };
    assert!(options.contains(&bears));
    assert!(!options.contains(&p1_forest), "lands excluded");
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert!(on_battlefield(&engine, lk::P1, grizzly_bears()).is_none());
    // 1 card shuffled in and 2 drawn => net -1 library (or stays if bears was drawn).
    assert_eq!(kit::library_of(&engine, lk::P1).len(), p1_lib_before - 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(lk::P1)).len(),
        p1_hand_before + 2
    );
}

#[test]
fn oblation_targets_own_nonland_permanent_and_draws_caster_two() {
    let mut engine = lk::game(SEED, &[sol_ring()], &[], &[oblation()], &[]);
    let ring = lk::obj(&engine, lk::P0, sol_ring());
    let p0_lib_before = kit::library_of(&engine, lk::P0).len();
    let p0_hand_before = engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len();

    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 3)]);
    lk::cast_at(&mut engine, lk::P0, oblation(), &[ring], &[]);

    assert!(on_battlefield(&engine, lk::P0, sol_ring()).is_none());
    assert_eq!(kit::library_of(&engine, lk::P0).len(), p0_lib_before - 1);
    // Cast Oblation (-1 card) then draw 2 => net +1 card in hand.
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
        p0_hand_before + 1
    );
}
