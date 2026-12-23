//! Curator of Sun's Creation, played: a discovery is made twice, the first of a turn only.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("0e636c98-67c7-4f02-b909-5d43e276fa41")
}

#[test]
fn the_first_discovery_of_a_turn_is_made_again() {
    let mut e = kit::game_now(
        SEED,
        &[card(), index::PRIMORDIAL_GNAWER, index::PRIMORDIAL_GNAWER],
        &[],
        &[
            lightning_bolt(),
            lightning_bolt(),
            gray_ogre(),
            grizzly_bears(),
            index::CENTAUR_COURSER,
            craw_wurm(),
        ],
        &[],
    );
    // From the top: Bears, a Wurm too dear for three, Ogre, Courser.
    let courser = kit::put_on_top(&mut e, P0, index::CENTAUR_COURSER);
    let ogre = kit::put_on_top(&mut e, P0, gray_ogre());
    let wurm = kit::put_on_top(&mut e, P0, craw_wurm());
    let bears = kit::put_on_top(&mut e, P0, grizzly_bears());
    let first = kit::obj(&e, P0, index::PRIMORDIAL_GNAWER);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    bolt(&mut e, first);
    assert_eq!(
        [bears, ogre].map(|id| kit::zone_of(&e, id)),
        [Zone::Battlefield, Zone::Battlefield],
        "for the same value: the Wurm was passed over"
    );
    assert_eq!(
        [wurm, courser].map(|id| kit::zone_of(&e, id)),
        [Zone::Library, Zone::Library]
    );
    let second = kit::obj(&e, P0, index::PRIMORDIAL_GNAWER);
    bolt(&mut e, second);
    assert_eq!(
        kit::zone_of(&e, courser),
        Zone::Battlefield,
        "discovered once"
    );
    let creatures = e
        .state()
        .objects
        .values()
        .filter(|o| o.zone == Zone::Battlefield && o.controller == P0)
        .count();
    assert_eq!(creatures, 4, "the Curator and three finds");
}

fn bolt(e: &mut Engine<RegistryLookup>, at: ObjectId) {
    cast_with_floating(e, P0, lightning_bolt());
    kit::aim(e, &[at], &[]);
    kit::resolve_with(e, &[]);
}
