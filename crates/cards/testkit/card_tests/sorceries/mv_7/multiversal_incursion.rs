use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn both_nonlegendary_copies_share_one_food() {
    let card = card_index("d3678fce-6897-4f2c-bf50-243facb6581b");
    for (revision, food) in [(8, 2), (RULES_REVISION, 1)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::GRIZZLY_BEARS, index::PEREGRIN_TOOK],
            &[],
            &[card],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::Blue, 7)]);
        lk::cast_at(&mut e, P0, card, &[], &[]);
        assert_eq!(lk::foods(&e, P0), food);
        assert_eq!(tokens_of(&e, P0).len(), 2 + food);
        for id in tokens_of(&e, P0) {
            assert!(
                !e.state()
                    .object(id)
                    .unwrap()
                    .characteristics()
                    .supertypes
                    .contains(SupertypeSet::LEGENDARY)
            );
        }
    }
}
