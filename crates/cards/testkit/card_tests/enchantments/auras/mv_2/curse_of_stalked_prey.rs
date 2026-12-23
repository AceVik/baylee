//! Curse of Stalked Prey, played: whoever's creature bites the enchanted player grows.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7971a2a6-f89f-46a5-9008-96cfa49de41a")
}

#[test]
fn each_creature_that_bites_the_cursed_player_grows() {
    let mut e = kit::game_now(
        SEED,
        &[gray_ogre(), grizzly_bears(), index::CENTAUR_COURSER],
        &[index::AEGIS_TURTLE, index::PRODIGAL_PYROMANCER],
        &[card()],
        &[],
    );
    let [ogre, bears, courser] =
        [gray_ogre(), grizzly_bears(), index::CENTAUR_COURSER].map(|c| kit::obj(&e, P0, c));
    let turtle = kit::obj(&e, P1, index::AEGIS_TURTLE);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    kit::attack(&mut e, &[ogre, bears, courser]);
    kit::block(&mut e, &[(turtle, courser)]);
    kit::through_combat(&mut e);
    let p1p1 = baylee_cards_dsl::CounterKind::P1P1;
    assert_eq!(
        (counters_on(&e, ogre, p1p1), counters_on(&e, bears, p1p1)),
        (1, 1)
    );
    assert_eq!(counters_on(&e, courser, p1p1), 0, "it was blocked");
}
