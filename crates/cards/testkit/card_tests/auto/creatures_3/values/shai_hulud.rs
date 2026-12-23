//! Shai-Hulud (SLD), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "When this creature enters, destroy all artifacts and enchantments. For each
/// player who controlled a permanent destroyed this way, search your library
/// for a basic land card or a Desert card. Put those cards onto the battlefield
/// tapped, then shuffle."
#[test]
fn shai_hulud_finds_a_land_for_each_player_who_lost_something() {
    for (theirs, lands) in [
        (&[index::HOWLING_MINE, index::GLORIOUS_ANTHEM][..], 2),
        (&[], 1),
    ] {
        let mut e = lk::game_now(
            SEED,
            &[index::MOX_PEARL, index::GRIZZLY_BEARS],
            theirs,
            &[index::SHAI_HULUD],
            &[],
        );
        lk::float(&mut e, lk::P0, &[(ManaColor::Green, 9)]);
        cast_with_floating(&mut e, lk::P0, index::SHAI_HULUD);
        let (player, options) = lk::card_choice(&mut e);
        assert_eq!(player, lk::P0);
        assert!(on_battlefield(&e, lk::P0, index::MOX_PEARL).is_none());
        for card in theirs {
            assert!(on_battlefield(&e, lk::P1, *card).is_none());
        }
        assert!(options.len() > lands, "a library of basic lands");
        let Pending::ChooseCards { max, .. } = e.pending().clone() else {
            unreachable!()
        };
        assert_eq!(usize::from(max), lands);
        lk::choose(&mut e, &options[..lands]);
        lk::settle(&mut e);
        for land in &options[..lands] {
            assert_eq!(lk::zone_of(&e, *land), Zone::Battlefield);
            assert!(lk::tapped(&e, *land));
        }
        assert!(on_battlefield(&e, lk::P0, index::GRIZZLY_BEARS).is_some());
        let worm = lk::obj(&e, lk::P0, index::SHAI_HULUD);
        assert!(keywords(&e, worm).contains(KeywordSet::TRAMPLE.union(KeywordSet::INDESTRUCTIBLE)));
    }
}
