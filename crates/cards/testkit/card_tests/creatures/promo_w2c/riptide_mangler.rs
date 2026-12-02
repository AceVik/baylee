//! `cards/creatures/lgn/riptide_mangler.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn riptide_mangler() -> CardIndex {
    card_index("d5a4edda-fb04-43fa-8e0e-cc9f19b0776b")
}

/// Riptide Mangler ({1}{U} 0/3 Beast):
/// "{1}{U}: This creature's base power becomes equal to target creature's
/// power. (This effect lasts indefinitely.)"
#[test]
fn riptide_mangler_copies_target_power_indefinitely() {
    let mut e = lk::game(
        SEED,
        &[riptide_mangler()],
        &[shivan_dragon()],
        &[swords_to_plowshares()],
        &[],
    );
    let mangler = lk::obj(&e, lk::P0, riptide_mangler());
    let dragon = lk::obj(&e, lk::P1, shivan_dragon());
    assert_eq!(pt(&e, mangler), (0, 3));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, riptide_mangler(), 0);
    lk::aim(&mut e, &[dragon], &[]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, mangler), (5, 3));

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, lk::P0, swords_to_plowshares(), &[dragon], &[]);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(
        pt(&e, mangler),
        (5, 3),
        "base power change persists indefinitely across turns and source departure"
    );
}
