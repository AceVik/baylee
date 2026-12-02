//! `crates/cards/sets/2005/src/rav/guardian_of_vitu_ghazi.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn guardian_of_vitu_ghazi() -> CardIndex {
    card_index("a7d5a9ca-27ec-4843-a9fd-0de0d67def39")
}

/// Guardian of Vitu-Ghazi ({6}{G}{W} 4/7 Elemental):
/// "Convoke. Vigilance."
#[test]
fn guardian_of_vitu_ghazi_convokes_colored_mana_and_attacks_with_vigilance() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[],
        &[guardian_of_vitu_ghazi()],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);

    // Float {6} — convoke Bears ({G}) and Lions ({W}) to pay {6}{G}{W}.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 6)]);
    cast_with_floating(&mut e, lk::P0, guardian_of_vitu_ghazi());
    lk::aim(&mut e, &[bears, lions], &[]);
    lk::settle(&mut e);

    assert!(lk::tapped(&e, bears) && lk::tapped(&e, lions));
    let guardian = lk::obj(&e, lk::P0, guardian_of_vitu_ghazi());
    assert_eq!(pt(&e, guardian), (4, 7));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    lk::attack(&mut e, &[guardian]);
    assert!(
        !lk::tapped(&e, guardian),
        "Vigilance keeps Guardian untapped"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 16);
}
