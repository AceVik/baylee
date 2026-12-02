//! `cards/creatures/promo_w4/helldozer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn helldozer() -> CardIndex {
    card_index("d0b17b41-bf8e-4ffd-9301-8db745b01112")
}

/// Helldozer ({3}{B}{B}{B} 6/5 Zombie Giant):
/// "{B}{B}{B}, {T}: Destroy target land. If that land was nonbasic, untap this
/// creature."
#[test]
fn helldozer_untaps_when_destroying_nonbasic_land_and_stays_tapped_for_basic() {
    let mut e = lk::game(SEED, &[helldozer()], &[badlands(), forest()], &[], &[]);
    let dozer = lk::obj(&e, lk::P0, helldozer());
    let opp_dual = lk::obj(&e, lk::P1, badlands());
    let opp_basic = lk::obj(&e, lk::P1, forest());
    assert_eq!(pt(&e, dozer), (6, 5));

    // Destroy nonbasic Badlands -> Helldozer untaps immediately.
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    lk::use_ability(&mut e, lk::P0, helldozer(), 0, &[opp_dual], &[]);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(lk::zone_of(&e, opp_dual), Zone::Graveyard);
    assert!(
        !lk::tapped(&e, dozer),
        "destroying a nonbasic land untaps Helldozer"
    );

    // Destroy basic Forest -> Helldozer stays tapped.
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    lk::use_ability(&mut e, lk::P0, helldozer(), 0, &[opp_basic], &[]);
    assert_eq!(lk::zone_of(&e, opp_basic), Zone::Graveyard);
    assert!(
        lk::tapped(&e, dozer),
        "destroying a basic land does not untap Helldozer"
    );
}
