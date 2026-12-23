//! Font of Agonies, played: life paid is blood, life lost to a bolt is not.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ab44c6fe-6a66-42f0-9e75-8b25641e1f13")
}

#[test]
fn only_paid_life_fills_the_font() {
    let mut e = kit::game_now(
        SEED,
        &[card(), greed()],
        &[gray_ogre()],
        &[lightning_bolt()],
        &[],
    );
    let font = kit::obj(&e, P0, card());
    let ogre = kit::obj(&e, P1, gray_ogre());
    let blood = baylee_cards_dsl::counters::BLOOD;
    kit::float(&mut e, P0, &[(ManaColor::Black, 5), (ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, lightning_bolt(), &[], &[P0]);
    assert_eq!(counters_on(&e, font, blood), 0);
    kit::use_ability(&mut e, P0, greed(), 0, &[], &[]);
    assert_eq!(kit::life(&e, P0), 15);
    assert_eq!(
        counters_on(&e, font, blood),
        2,
        "one trigger, that many counters"
    );
    kit::use_ability(&mut e, P0, greed(), 0, &[], &[]);
    assert_eq!(counters_on(&e, font, blood), 4);
    kit::use_ability(&mut e, P0, card(), 1, &[ogre], &[]);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(counters_on(&e, font, blood), 0);
}
