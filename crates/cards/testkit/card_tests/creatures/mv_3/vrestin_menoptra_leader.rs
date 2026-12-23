//! Vrestin, Menoptra Leader, played: X counters, X Insects, and every attack makes the swarm bigger.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("1db6a042-303e-4b76-bb6c-63df846fd6c9")
}

#[test]
fn the_attacking_insects_grow_and_the_ones_at_home_do_not() {
    let mut e = kit::game_now(SEED, &[gray_ogre()], &[], &[card()], &[]);
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Green, 4), (ManaColor::White, 1)]);
    kit::announce(&mut e, P0, card(), 0, 2, &[], &[]);
    kit::settle(&mut e);
    let vrestin = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, vrestin), (2, 2));
    let insects = tokens_of(&e, P0);
    assert_eq!(insects.len(), 2);
    assert!(insects.iter().all(|id| pt(&e, *id) == (1, 1)));
    kit::next_main(&mut e, P0);
    kit::attack(&mut e, &[vrestin, insects[0], ogre]);
    kit::settle(&mut e);
    let p1p1 = baylee_cards_dsl::CounterKind::P1P1;
    assert_eq!(
        [vrestin, insects[0], insects[1], ogre].map(|id| counters_on(&e, id, p1p1)),
        [3, 1, 0, 0]
    );
}
