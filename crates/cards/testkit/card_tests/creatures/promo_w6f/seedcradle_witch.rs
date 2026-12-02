//! `cards/creatures/promo_w6f/seedcradle_witch.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn seedcradle_witch() -> CardIndex {
    card_index("278ea996-3094-4a76-b6e1-db1d002e5502")
}

/// Seedcradle Witch ({G/W} 1/1 Elf Shaman):
/// "{2}{G}{W}: Target creature gets +3/+3 until end of turn. Untap that creature."
#[test]
fn seedcradle_witch_pumps_target_creature_plus_three_and_untaps_it_until_eot() {
    let mut e = lk::game(SEED, &[seedcradle_witch(), llanowar_elves()], &[], &[], &[]);
    let witch = lk::obj(&e, lk::P0, seedcradle_witch());
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    assert_eq!(pt(&e, witch), (1, 1));

    // Tap Llanowar Elves for {G}, then pay {2}{G}{W} to pump and untap it.
    e.apply(lk::P0, PlayerAction::ActivateManaAbility { source: elf })
        .unwrap();
    assert!(lk::tapped(&e, elf));
    assert_eq!(lk::pool_of(&e, lk::P0, ManaColor::Green), 1);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::White, 1)],
    );
    lk::use_ability(&mut e, lk::P0, seedcradle_witch(), 0, &[elf], &[]);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(!lk::tapped(&e, elf), "untapped by Seedcradle Witch");
    assert_eq!(pt(&e, elf), (4, 4));

    // Pump expires on the next turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, elf), (1, 1));
}
