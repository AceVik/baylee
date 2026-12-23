//! Mob Mentality, played: only when no creature but a Wall stays home.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("90e8fb2c-6473-42c3-92f4-f46a744920fa")
}

#[test]
fn everybody_but_the_wall_attacks() {
    let mut e = kit::game_now(
        SEED,
        &[gray_ogre(), grizzly_bears(), index::WALL_OF_WOOD],
        &[],
        &[card()],
        &[],
    );
    let ogre = kit::obj(&e, P0, gray_ogre());
    let bears = kit::obj(&e, P0, grizzly_bears());
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, card(), &[ogre], &[]);
    assert!(keywords(&e, ogre).contains(baylee_cards_dsl::KeywordSet::TRAMPLE));
    assert!(!keywords(&e, bears).contains(baylee_cards_dsl::KeywordSet::TRAMPLE));
    kit::attack(&mut e, &[ogre, bears]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, ogre), (4, 2), "two attackers");
    kit::next_main(&mut e, P0);
    kit::attack(&mut e, &[ogre]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, ogre), (2, 2), "the Bears stayed home");
}

#[test]
fn below_revision_six_it_only_tramples() {
    let mut e = kit::game_at(5, SEED, &[gray_ogre()], &[], &[card()], &[]);
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, card(), &[ogre], &[]);
    kit::attack(&mut e, &[ogre]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, ogre), (2, 2), "the trigger was not written yet");
    assert!(keywords(&e, ogre).contains(baylee_cards_dsl::KeywordSet::TRAMPLE));
}
