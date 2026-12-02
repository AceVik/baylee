//! `crates/cards/sets/2004/src/chk/kashi_tribe_warriors.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kashi_tribe_warriors() -> CardIndex {
    card_index("4920492e-c210-4d99-ace9-184d65e697f5")
}

/// Kashi-Tribe Warriors ({3}{G}{G} 2/4 Snake Warrior):
/// "Whenever this creature deals combat damage to a creature, tap that
/// creature and it doesn't untap during its controller's next untap step."
#[test]
fn kashi_tribe_warriors_taps_and_freezes_damaged_creature_for_one_untap() {
    let mut e = lk::game(
        SEED,
        &[kashi_tribe_warriors()],
        &[index::HILL_GIANT],
        &[],
        &[],
    );
    let warriors = lk::obj(&e, lk::P0, kashi_tribe_warriors());
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    let offer = lk::attack(&mut e, &[warriors]);
    assert!(lk::may_block(&offer, giant, warriors));
    lk::block(&mut e, &[(giant, warriors)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, warriors), Zone::Battlefield);
    assert_eq!(lk::zone_of(&e, giant), Zone::Battlefield);
    assert!(
        lk::tapped(&e, giant),
        "combat damage trigger taps Hill Giant"
    );

    // Stays tapped across P1's next untap step.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(
        lk::tapped(&e, giant),
        "Hill Giant does not untap during its controller's next untap step"
    );

    // Untaps on P1's following untap step.
    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    assert!(!lk::tapped(&e, giant), "Hill Giant untaps the turn after");
}
