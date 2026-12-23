//! Charmed Griffin (MMQ #7), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Flying. When this creature enters, each other player may put an artifact
/// or enchantment card onto the battlefield from their hand." The opponent is
/// offered the Ring and not the Bears, and may decline; its controller is not
/// asked.
#[test]
fn charmed_griffin_lets_the_other_player_put_an_artifact_in() {
    for accept in [true, false] {
        let mut e = lk::game_now(
            SEED,
            &[],
            &[],
            &[index::CHARMED_GRIFFIN, sol_ring()],
            &[sol_ring(), index::GRIZZLY_BEARS],
        );
        let ring = in_hand(&e, lk::P1, sol_ring()).unwrap();
        lk::float(&mut e, lk::P0, &[(ManaColor::White, 4)]);
        cast_with_floating(&mut e, lk::P0, index::CHARMED_GRIFFIN);
        assert_eq!(lk::card_choice(&mut e), (lk::P1, vec![ring]));
        lk::choose(&mut e, &[ring][..usize::from(accept)]);
        lk::settle(&mut e);
        let home = if accept {
            Zone::Battlefield
        } else {
            Zone::Hand
        };
        assert_eq!(lk::zone_of(&e, ring), home);
        let griffin = lk::obj(&e, lk::P0, index::CHARMED_GRIFFIN);
        assert!(keywords(&e, griffin).contains(KeywordSet::FLYING));
        assert!(in_hand(&e, lk::P0, sol_ring()).is_some());
    }
}
