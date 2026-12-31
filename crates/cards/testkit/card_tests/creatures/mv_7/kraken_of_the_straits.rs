#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn power_equal_to_the_number_of_islands_can_block() {
    let card = card_index("c282581f-3d77-47ce-ac92-ed6217754e38");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, island(), island()],
            &[index::GRIZZLY_BEARS, index::MONS_S_GOBLIN_RAIDERS],
            &[],
            &[],
        );
        let kraken = lk::obj(&e, P0, card);
        let equal = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        let smaller = lk::obj(&e, P1, index::MONS_S_GOBLIN_RAIDERS);
        let blocks = lk::attack(&mut e, &[kraken]);
        assert_eq!(lk::may_block(&blocks, equal, kraken), revision >= 9);
        assert!(!lk::may_block(&blocks, smaller, kraken));
    }
}
