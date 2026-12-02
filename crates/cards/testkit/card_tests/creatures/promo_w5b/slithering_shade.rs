//! `crates/cards/sets/2006/src/dis/slithering_shade.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn slithering_shade() -> CardIndex {
    card_index("bd50ba7a-e360-4074-99dc-e3d4c6824d77")
}

/// Slithering Shade ({B} 0/1 Shade):
/// "Defender."
/// "{B}: This creature gets +1/+1 until end of turn."
/// "Hellbent — This creature can attack as though it didn't have defender as
/// long as you have no cards in hand."
#[test]
fn slithering_shade_attacks_when_hellbent_and_pumps_for_black() {
    // Nonempty hand: Defender blocks attacking.
    let mut e_hand = lk::game(SEED, &[slithering_shade()], &[], &[swamp()], &[]);
    let blocked_shade = lk::obj(&e_hand, lk::P0, slithering_shade());
    assert!(!lk::attackers_offered(&mut e_hand).contains(&blocked_shade));

    // Empty hand (Hellbent): can attack despite Defender and pumps +1/+1 per {B}.
    let mut e = lk::game(SEED + 1, &[slithering_shade()], &[], &[], &[]);
    let shade = lk::obj(&e, lk::P0, slithering_shade());
    assert_eq!(pt(&e, shade), (0, 1));

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
    lk::use_ability(&mut e, lk::P0, slithering_shade(), 0, &[], &[]);
    lk::use_ability(&mut e, lk::P0, slithering_shade(), 0, &[], &[]);
    assert_eq!(pt(&e, shade), (2, 3));

    lk::attack(&mut e, &[shade]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, shade), (0, 1), "pump expires at end of turn");
}
