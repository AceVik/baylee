use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_hasty_copies_share_one_food() {
    let card = card_index("3c0fe71c-bee1-41d3-aeb5-1723028eedde");
    for (revision, food) in [(8, 2), (RULES_REVISION, 1)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::PEREGRIN_TOOK],
            &[index::GRIZZLY_BEARS, index::HILL_GIANT],
            &[card],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::Red, 7)]);
        lk::cast_at(&mut e, P0, card, &[], &[P1]);
        assert_eq!(lk::foods(&e, P0), food);
        assert_eq!(lk::attackers_offered(&mut e).len(), 3);
    }
}
