use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn both_zombie_copies_share_one_food() {
    let card = card_index("6fbaac3b-37ec-4815-a4ea-544c547e90b1");
    let creatures = [index::GRIZZLY_BEARS, index::HILL_GIANT];
    for (revision, food) in [(8, 2), (RULES_REVISION, 1)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::PEREGRIN_TOOK],
            &[],
            &[card, creatures[0], creatures[1]],
            &[],
        );
        let targets = creatures.map(|c| lk::into_graveyard(&mut e, P0, c));
        lk::float(&mut e, P0, &[(ManaColor::Blue, 7)]);
        lk::cast_modal(&mut e, P0, card, 0, 2, &targets, &[]);
        assert!(targets.iter().all(|&id| lk::zone_of(&e, id) == Zone::Exile));
        assert_eq!(lk::foods(&e, P0), food);
        assert_eq!(
            tokens_of(&e, P0)
                .into_iter()
                .filter(|&id| pt(&e, id) == (4, 4))
                .count(),
            2
        );
    }
}
