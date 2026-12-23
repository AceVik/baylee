//! Stalwart Successor, played: the first counters a creature gets in a turn bring one more, creature by creature.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("45392882-e4b9-4c74-a10f-985c2b4e2be9")
}

#[test]
fn each_creature_gets_one_more_the_first_time() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre()],
        &[grizzly_bears()],
        &[
            index::BATTLEGROWTH,
            index::BATTLEGROWTH,
            index::BATTLEGROWTH,
            index::BATTLEGROWTH,
        ],
        &[],
    );
    let successor = kit::obj(&e, P0, card());
    let ogre = kit::obj(&e, P0, gray_ogre());
    let bears = kit::obj(&e, P1, grizzly_bears());
    let p1p1 = baylee_cards_dsl::CounterKind::P1P1;
    kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    kit::cast_at(&mut e, P0, index::BATTLEGROWTH, &[ogre], &[]);
    assert_eq!(
        counters_on(&e, ogre, p1p1),
        2,
        "one more, and that one brings none"
    );
    kit::cast_at(&mut e, P0, index::BATTLEGROWTH, &[ogre], &[]);
    assert_eq!(
        counters_on(&e, ogre, p1p1),
        3,
        "not the first time this turn"
    );
    kit::cast_at(&mut e, P0, index::BATTLEGROWTH, &[successor], &[]);
    assert_eq!(
        counters_on(&e, successor, p1p1),
        2,
        "another creature, its own first time"
    );
    kit::cast_at(&mut e, P0, index::BATTLEGROWTH, &[bears], &[]);
    assert_eq!(
        counters_on(&e, bears, p1p1),
        1,
        "not a creature you control"
    );
}
