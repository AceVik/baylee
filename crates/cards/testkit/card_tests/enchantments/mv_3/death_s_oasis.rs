//! Death's Oasis, played: a death feeds the graveyard and gives a smaller creature back.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("b10f6915-96b6-4e87-8171-4d3e96bfd48c")
}

#[test]
fn a_dead_ogre_gives_back_something_smaller() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre()],
        &[],
        &[ornithopter(), index::HILL_GIANT, index::LIGHTNING_BOLT],
        &[],
    );
    let ogre = kit::obj(&e, P0, gray_ogre());
    let thopter = kit::into_graveyard(&mut e, P0, ornithopter());
    let giant = kit::into_graveyard(&mut e, P0, index::HILL_GIANT);
    let library = e.state().zones.list(ZoneLocation::Library(P0)).len();
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, index::LIGHTNING_BOLT);
    kit::aim(&mut e, &[ogre], &[]);
    let (chooser, offer) = kit::card_choice(&mut e);
    assert_eq!(chooser, P0);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(P0)).len(),
        library - 2,
        "milled first"
    );
    assert!(
        offer.contains(&thopter) && !offer.contains(&giant) && !offer.contains(&ogre),
        "less than three"
    );
    kit::choose(&mut e, &[thopter]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, thopter), Zone::Hand);
}

#[test]
fn the_oasis_itself_pays_out_the_greatest_value() {
    let mut e = kit::game_now(SEED, &[card(), gray_ogre(), serra_angel()], &[], &[], &[]);
    let oasis = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert_eq!(kit::life(&e, P0), 25);
    assert_eq!(kit::zone_of(&e, oasis), Zone::Graveyard);
}
