//! `cards/creatures/promo_w4/mannichi_the_fevered_dream.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn mannichi_the_fevered_dream() -> CardIndex {
    card_index("3aafbf63-35c0-4f62-9281-a4d460e8d6f3")
}

/// Mannichi, the Fevered Dream ({2}{R} 1/2 Legendary Spirit):
/// "{1}{R}: Switch each creature's power and toughness until end of turn."
#[test]
fn mannichi_switches_each_creatures_power_and_toughness_until_eot() {
    let mut e = lk::game(
        SEED,
        &[mannichi_the_fevered_dream()],
        &[craw_wurm(), ornithopter()],
        &[],
        &[],
    );
    let mannichi = lk::obj(&e, lk::P0, mannichi_the_fevered_dream());
    let opp_wurm = lk::obj(&e, lk::P1, craw_wurm());
    let opp_thopter = lk::obj(&e, lk::P1, ornithopter());
    assert_eq!(pt(&e, mannichi), (1, 2));
    assert_eq!(pt(&e, opp_wurm), (6, 4));
    assert_eq!(pt(&e, opp_thopter), (0, 2));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Red, 1)],
    );
    lk::use_ability(&mut e, lk::P0, mannichi_the_fevered_dream(), 0, &[], &[]);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    assert_eq!(pt(&e, mannichi), (2, 1));
    assert_eq!(pt(&e, opp_wurm), (4, 6));
    assert_eq!(
        lk::zone_of(&e, opp_thopter),
        Zone::Graveyard,
        "0/2 switched to 2/0 dies to state-based actions"
    );

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, mannichi), (1, 2));
    assert_eq!(pt(&e, opp_wurm), (6, 4));
}
