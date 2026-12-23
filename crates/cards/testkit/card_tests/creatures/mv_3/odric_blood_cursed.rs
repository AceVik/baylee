//! Odric, Blood-Cursed, played: each ability among your creatures counts once, theirs not at all.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("690f79f3-e6a5-4542-8401-61a9bf645d55")
}

#[test]
fn each_ability_among_your_creatures_makes_one_blood() {
    let mut e = kit::game_now(
        SEED,
        &[serra_angel(), ornithopter(), index::RAGING_GOBLIN],
        &[index::TYPHOID_RATS],
        &[card()],
        &[],
    );
    kit::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    assert_eq!(
        tokens_of(&e, P0).len(),
        3,
        "flying (twice, counted once), vigilance and haste; their deathtouch is not yours"
    );
}

#[test]
fn without_any_of_the_abilities_there_is_no_blood() {
    let mut e = kit::game_now(SEED, &[gray_ogre()], &[serra_angel()], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    assert!(on_battlefield(&e, P0, card()).is_some());
    assert!(tokens_of(&e, P0).is_empty());
}
