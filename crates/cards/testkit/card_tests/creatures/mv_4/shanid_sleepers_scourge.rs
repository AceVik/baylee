//! Shanid, Sleepers' Scourge, played: a legend from the hand is a card for a life, land or spell.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("70e03c58-194f-443d-ab64-646dd14d2f53")
}

#[test]
fn legendary_lands_and_spells_draw_and_others_do_not() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[
            index::KARAKAS,
            forest(),
            index::ISAMARU_HOUND_OF_KONDA,
            gray_ogre(),
        ],
        &[],
    );
    play_land(&mut e, P0, index::KARAKAS);
    kit::settle(&mut e);
    assert_eq!(
        (kit::cards_in_hand(&e, P0), kit::life(&e, P0)),
        (4, 19),
        "one played, one drawn"
    );
    kit::float(&mut e, P0, &[(ManaColor::White, 1), (ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, index::ISAMARU_HOUND_OF_KONDA, &[], &[]);
    assert_eq!((kit::cards_in_hand(&e, P0), kit::life(&e, P0)), (4, 18));
    let menace = baylee_cards_dsl::KeywordSet::MENACE;
    assert!(keywords(&e, kit::obj(&e, P0, index::ISAMARU_HOUND_OF_KONDA)).contains(menace));
    kit::cast_at(&mut e, P0, gray_ogre(), &[], &[]);
    assert_eq!(
        (kit::cards_in_hand(&e, P0), kit::life(&e, P0)),
        (3, 18),
        "no legend"
    );
    assert!(!keywords(&e, kit::obj(&e, P0, gray_ogre())).contains(menace));
    kit::next_main(&mut e, P0);
    let before = (kit::cards_in_hand(&e, P0), kit::life(&e, P0));
    play_land(&mut e, P0, forest());
    kit::settle(&mut e);
    assert_eq!(
        (kit::cards_in_hand(&e, P0), kit::life(&e, P0)),
        (before.0 - 1, before.1),
        "a plain land"
    );
}
