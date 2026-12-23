//! Blow Your House Down, played: three stay out of the way, and the Wall falls.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a44e8d98-3bc8-42ce-b09f-a3b947d9ce53")
}

#[test]
fn the_wall_falls_and_the_others_only_step_aside() {
    let mut e = kit::game_now(
        SEED,
        &[ornithopter()],
        &[
            gray_ogre(),
            serra_angel(),
            index::WALL_OF_STONE,
            index::HILL_GIANT,
        ],
        &[card()],
        &[],
    );
    let thopter = kit::obj(&e, P0, ornithopter());
    let ogre = kit::obj(&e, P1, gray_ogre());
    let angel = kit::obj(&e, P1, serra_angel());
    let wall = kit::obj(&e, P1, index::WALL_OF_STONE);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, card(), &[ogre, angel, wall], &[]);
    assert_eq!(kit::zone_of(&e, wall), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Battlefield);
    let blocks = kit::attack(&mut e, &[thopter]);
    assert!(
        !blocks.iter().any(|b| b.blocker == angel),
        "the only flyer may not block"
    );
}
