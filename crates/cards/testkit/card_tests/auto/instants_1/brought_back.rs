//! Brought Back (M20 #9), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// A creature and the Aura on it died this turn and return tapped as one
/// event: the Aura goes onto the Ogre that was there all along (CR 303.4f).
/// `COMPAT(rules_revision 6)`: below it the Bears, named first, were there
/// already and could be enchanted again.
#[test]
fn brought_back_returns_a_creature_and_its_aura_together() {
    for (revision, reaches) in [(5, true), (baylee_core::preset::RULES_REVISION, false)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::GRIZZLY_BEARS, gray_ogre()],
            &[],
            &[
                index::BROUGHT_BACK,
                index::UNHOLY_STRENGTH,
                index::LIGHTNING_BOLT,
            ],
            &[],
        );
        let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
        let ogre = lk::obj(&e, lk::P0, gray_ogre());
        let aura = in_hand(&e, lk::P0, index::UNHOLY_STRENGTH).unwrap();
        lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
        lk::cast_at(&mut e, lk::P0, index::UNHOLY_STRENGTH, &[bears], &[]);
        assert_eq!(pt(&e, bears), (4, 3));
        lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
        lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[bears], &[]);
        for card in [bears, aura] {
            assert_eq!(lk::zone_of(&e, card), Zone::Graveyard);
        }
        lk::float(&mut e, lk::P0, &[(ManaColor::White, 2)]);
        lk::announce(
            &mut e,
            lk::P0,
            index::BROUGHT_BACK,
            0,
            0,
            &[bears, aura],
            &[],
        );
        let (player, options) = lk::card_choice(&mut e);
        assert_eq!(player, lk::P0);
        assert!(options.contains(&ogre));
        assert_eq!(options.contains(&bears), reaches, "revision {revision}");
        lk::choose(&mut e, &[ogre]);
        lk::settle(&mut e);
        for card in [bears, aura] {
            assert_eq!(lk::zone_of(&e, card), Zone::Battlefield);
            assert!(lk::tapped(&e, card));
        }
        assert_eq!(pt(&e, ogre), (4, 3));
    }
}
