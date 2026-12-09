//! `sets/2013/src/dgm/warped_physique.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn warped_physique() -> CardIndex {
    card_index("f45fdef0-15b1-472b-9485-465c49a48a85")
}

/// Warped Physique (`f45fdef0-15b1-472b-9485-465c49a48a85`) — {U}{B} Instant:
/// "Target creature gets +X/-X until end of turn, where X is the number of cards in your hand."
#[test]
fn warped_physique_modifies_pt_by_current_hand_size() {
    let mut e = lk::game(
        SEED,
        &[index::HILL_GIANT],
        &[index::GRIZZLY_BEARS],
        &[warped_physique(), warped_physique(), island(), swamp()],
        &[],
    );
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);

    // Casting the first copy leaves 3 cards in hand (+3/-3 kills 2/2 Bears).
    lk::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 1)]);
    lk::cast_at(&mut e, P0, warped_physique(), &[bears], &[]);
    assert_eq!(
        lk::zone_of(&e, bears),
        Zone::Graveyard,
        "+3/-3 kills 2/2 Bears"
    );

    // Casting the second copy leaves 2 cards in hand (+2/-2 turns 3/3 Hill Giant into 5/1).
    lk::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 1)]);
    lk::cast_at(&mut e, P0, warped_physique(), &[giant], &[]);
    let c = e.state().object(giant).unwrap().characteristics();
    assert_eq!((c.power, c.toughness), (Some(5), Some(1)));

    reach_their_main_phase(&mut e, P1);
    let c = e.state().object(giant).unwrap().characteristics();
    assert_eq!(
        (c.power, c.toughness),
        (Some(3), Some(3)),
        "reverts at cleanup"
    );
}
