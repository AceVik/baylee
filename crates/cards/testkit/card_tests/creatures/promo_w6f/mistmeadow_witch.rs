//! `cards/creatures/promo_w6f/mistmeadow_witch.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn mistmeadow_witch() -> CardIndex {
    card_index("38e274e2-bd04-48de-a1df-44f0ee987ba8")
}

/// Mistmeadow Witch ({1}{W/U} 1/1 Kithkin Wizard):
/// "{2}{W}{U}: Exile target creature. Return that card to the battlefield under
/// its owner's control at the beginning of the next end step."
#[test]
fn mistmeadow_witch_exiles_creature_and_returns_it_under_owners_control_at_end_step() {
    let mut e = lk::game(SEED, &[mistmeadow_witch()], &[grizzly_bears()], &[], &[]);
    let witch = lk::obj(&e, lk::P0, mistmeadow_witch());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    let before = identity(&e, opp_bear);
    assert_eq!(pt(&e, witch), (1, 1));

    // Exile opponent's Grizzly Bears with {2}{W}{U}.
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 2),
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
        ],
    );
    lk::use_ability(&mut e, lk::P0, mistmeadow_witch(), 0, &[opp_bear], &[]);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Exile);

    // Passing through the end step into P1's main returns it under its owner's control.
    reach_their_main_phase(&mut e, lk::P1);
    let returned = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(lk::zone_of(&e, returned), Zone::Battlefield);
    assert_eq!(e.state().object(returned).unwrap().controller, lk::P1);
    assert_ne!(
        identity(&e, returned),
        before,
        "returning from exile creates a new object (CR 400.7)"
    );
}
