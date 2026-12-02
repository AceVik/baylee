//! `cards/creatures/promo_w4/primal_forcemage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn primal_forcemage() -> CardIndex {
    card_index("0daed54c-ced9-4910-b62f-693f25190607")
}

/// Primal Forcemage ({2}{G} 2/2 Elf Shaman):
/// "Whenever another creature you control enters, that creature gets +3/+3
/// until end of turn."
#[test]
fn primal_forcemage_pumps_your_entering_creature_until_eot_not_opponents() {
    let mut e = lk::game(
        SEED,
        &[primal_forcemage()],
        &[],
        &[grizzly_bears()],
        &[grizzly_bears()],
    );
    let mage = lk::obj(&e, lk::P0, primal_forcemage());
    assert_eq!(pt(&e, mage), (2, 2));

    // Your Grizzly Bears enters -> gets +3/+3 (5/5) until end of turn.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    lk::settle(&mut e);
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    assert_eq!(pt(&e, my_bear), (5, 5));
    assert_eq!(pt(&e, mage), (2, 2));

    // Wears off on opponent's turn; opponent's creature does not get pumped.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, my_bear), (2, 2));
    lk::float(
        &mut e,
        lk::P1,
        &[(ManaColor::Colorless, 1), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut e, lk::P1, grizzly_bears());
    lk::settle(&mut e);
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, opp_bear), (2, 2));
}
