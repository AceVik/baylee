//! `crates/cards/sets/2004/src/chk/kashi_tribe_reaver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kashi_tribe_reaver() -> CardIndex {
    card_index("e602f06e-64ff-4d1b-813c-6612ee514ea6")
}

/// Kashi-Tribe Reaver ({3}{G} 3/2 Snake Warrior):
/// "Whenever this creature deals combat damage to a creature, tap that
/// creature and it doesn't untap during its controller's next untap step."
/// "{1}{G}: Regenerate this creature."
#[test]
fn kashi_tribe_reaver_regenerates_and_freezes_damaged_blocker_for_one_untap() {
    let mut e = lk::game(
        SEED,
        &[kashi_tribe_reaver()],
        &[index::LEATHERBACK_BALOTH],
        &[],
        &[],
    );
    let reaver = lk::obj(&e, lk::P0, kashi_tribe_reaver());
    let baloth = lk::obj(&e, lk::P1, index::LEATHERBACK_BALOTH);

    // Put a regeneration shield on Kashi-Tribe Reaver before combat.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    lk::use_ability(&mut e, lk::P0, kashi_tribe_reaver(), 1, &[], &[]);

    let offer = lk::attack(&mut e, &[reaver]);
    assert!(lk::may_block(&offer, baloth, reaver));
    lk::block(&mut e, &[(baloth, reaver)]);
    lk::through_combat(&mut e);

    // Reaver survived 4 lethal damage via regeneration; Baloth took 3 and is tapped.
    assert_eq!(lk::zone_of(&e, reaver), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, reaver), 0);
    assert_eq!(lk::zone_of(&e, baloth), Zone::Battlefield);
    assert!(lk::tapped(&e, baloth), "combat damage trigger taps Baloth");

    // Through P1's next untap step, Baloth remains tapped.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(
        lk::tapped(&e, baloth),
        "Baloth does not untap during its controller's next untap step"
    );

    // On P1's following untap step, Baloth untaps normally.
    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    assert!(!lk::tapped(&e, baloth), "Baloth untaps the turn after");
}
