//! Akim, the Soaring Wind, played: the first tokens of a turn bring a Bird, and the Bird brings none.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("2a20530b-d1d6-4dac-8d08-f583bea55e6e")
}

#[test]
fn the_first_tokens_of_a_turn_bring_one_bird() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre()],
        &[],
        &[index::DRAGON_FODDER, index::STRIKE_IT_RICH],
        &[],
    );
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, index::DRAGON_FODDER, &[], &[]);
    assert_eq!(
        tokens_of(&e, P0).len(),
        3,
        "two Goblins and one Bird, which is a second creation"
    );
    kit::cast_at(&mut e, P0, index::STRIKE_IT_RICH, &[], &[]);
    assert_eq!(
        tokens_of(&e, P0).len(),
        4,
        "a Treasure and nothing more this turn"
    );
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Red, 4),
            (ManaColor::White, 1),
        ],
    );
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    let double = baylee_cards_dsl::KeywordSet::DOUBLE_STRIKE;
    let bird = tokens_of(&e, P0)
        .into_iter()
        .find(|t| pt_or_none(&e, *t) == Some((1, 1)))
        .unwrap();
    assert!(keywords(&e, bird).contains(double));
    assert!(
        !keywords(&e, kit::obj(&e, P0, gray_ogre())).contains(double),
        "tokens only"
    );
}

fn pt_or_none(e: &Engine<RegistryLookup>, id: ObjectId) -> Option<(i16, i16)> {
    let chars = e.state().object(id)?.characteristics();
    Some((chars.power?, chars.toughness?))
}
