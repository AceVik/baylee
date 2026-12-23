//! Planar Void (USG #149), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Whenever another card is put into a graveyard from anywhere, exile that
/// card": the Bolt and the Ogre it kills, whoever owns them.
#[test]
fn planar_void_exiles_what_reaches_a_graveyard() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::PLANAR_VOID],
            &[gray_ogre()],
            &[index::LIGHTNING_BOLT],
            &[],
        );
        let ogre = lk::obj(&e, lk::P1, gray_ogre());
        let bolt = in_hand(&e, lk::P0, index::LIGHTNING_BOLT).unwrap();
        let void = lk::obj(&e, lk::P0, index::PLANAR_VOID);
        lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
        lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[ogre], &[]);
        let home = if revision > 5 {
            Zone::Exile
        } else {
            Zone::Graveyard
        };
        for card in [ogre, bolt] {
            assert_eq!(lk::zone_of(&e, card), home, "revision {revision}");
        }
        kill(&mut e, void);
        assert_eq!(lk::zone_of(&e, void), Zone::Graveyard, "not itself");
    }
}
