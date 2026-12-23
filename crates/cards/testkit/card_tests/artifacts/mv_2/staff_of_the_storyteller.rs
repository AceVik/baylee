//! Staff of the Storyteller, played: each creation of creature tokens is one story, however many there are.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("0c4e2c90-c17b-42cc-b4d7-cf75970fbe90")
}

#[test]
fn two_tokens_at_once_are_one_story_and_a_treasure_is_none() {
    let story = baylee_cards_dsl::counters::STORY;
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), index::DRAGON_FODDER, index::STRIKE_IT_RICH],
        &[],
    );
    kit::float(&mut e, P0, &[(ManaColor::White, 4), (ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let staff = kit::obj(&e, P0, card());
    assert_eq!(tokens_of(&e, P0).len(), 1);
    assert_eq!(
        counters_on(&e, staff, story),
        1,
        "its own Spirit is a creature token"
    );
    kit::cast_at(&mut e, P0, index::DRAGON_FODDER, &[], &[]);
    assert_eq!(tokens_of(&e, P0).len(), 3);
    assert_eq!(
        counters_on(&e, staff, story),
        2,
        "two Goblins, one creation"
    );
    kit::cast_at(&mut e, P0, index::STRIKE_IT_RICH, &[], &[]);
    assert_eq!(
        counters_on(&e, staff, story),
        2,
        "a Treasure is no creature"
    );
    let hand = kit::cards_in_hand(&e, P0);
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::use_ability(&mut e, P0, card(), 2, &[], &[]);
    assert_eq!(counters_on(&e, staff, story), 1);
    assert_eq!(kit::cards_in_hand(&e, P0), hand + 1);
}
