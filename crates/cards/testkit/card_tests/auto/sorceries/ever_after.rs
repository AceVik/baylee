//! Ever After (C20 #133), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::Color;
use baylee_core::generated::{index, subtypes::creature::ZOMBIE};

/// Both creatures return as one event, in whichever order they are named: the
/// Warden sees the Ogre enter (CR 603.6a), each is a black Zombie, and the
/// spell goes to the bottom of the library. No answer differs between the
/// rules revisions.
#[test]
fn ever_after_returns_two_creatures_that_see_each_other() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        for warden_first in [true, false] {
            let mut e = lk::game_at(
                revision,
                SEED,
                &[],
                &[],
                &[index::EVER_AFTER, index::SOUL_WARDEN, gray_ogre()],
                &[],
            );
            let spell = in_hand(&e, lk::P0, index::EVER_AFTER).unwrap();
            let warden = lk::into_graveyard(&mut e, lk::P0, index::SOUL_WARDEN);
            let ogre = lk::into_graveyard(&mut e, lk::P0, gray_ogre());
            let before = lk::life(&e, lk::P0);
            let targets = if warden_first {
                [warden, ogre]
            } else {
                [ogre, warden]
            };
            lk::float(&mut e, lk::P0, &[(ManaColor::Black, 6)]);
            lk::cast_at(&mut e, lk::P0, index::EVER_AFTER, &targets, &[]);
            assert_eq!(
                lk::life(&e, lk::P0) - before,
                1,
                "revision {revision}: the Warden sees the Ogre, not itself"
            );
            for id in [warden, ogre] {
                let creature = e.state().object(id).unwrap();
                assert_eq!(creature.zone, Zone::Battlefield);
                let now = creature.characteristics();
                assert!(now.subtypes.contains(ZOMBIE), "revision {revision}");
                assert!(now.colors.contains(Color::Black), "revision {revision}");
            }
            assert_eq!(lk::zone_of(&e, spell), Zone::Library);
        }
    }
}
