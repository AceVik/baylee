//! `cards/creatures/promo_w6f/deep_slumber_titan.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn deep_slumber_titan() -> CardIndex {
    card_index("d8f2c12c-d463-42dc-95f1-2daf68f99873")
}

/// Deep-Slumber Titan ({2}{R}{R} 7/7 Giant Warrior):
/// "This creature enters tapped."
/// "This creature doesn't untap during your untap step."
/// "Whenever this creature is dealt damage, untap it."
#[test]
fn deep_slumber_titan_enters_tapped_skips_untap_and_untaps_when_dealt_damage() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[deep_slumber_titan(), lightning_bolt()],
        &[],
    );

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Red, 2)],
    );
    cast_with_floating(&mut e, lk::P0, deep_slumber_titan());
    lk::settle(&mut e);

    let titan = lk::obj(&e, lk::P0, deep_slumber_titan());
    assert_eq!(pt(&e, titan), (7, 7));
    assert!(lk::tapped(&e, titan), "enters tapped");

    // Passing through the opponent's turn back to P0's main: does not untap.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(walk_to_own_main(&mut e, lk::P0));
    assert!(
        lk::tapped(&e, titan),
        "doesn't untap during its controller's untap step"
    );

    // Dealing damage to it triggers untap.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[titan], &[]);
    assert_eq!(lk::damage_on(&e, titan), 3);
    assert!(!lk::tapped(&e, titan), "dealt damage -> untaps");
}
