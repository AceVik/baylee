use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn two_copies_of_each_of_two_targets_share_one_food() {
    let card = card_index("d04c6375-25dd-4882-b8b3-a3b0d3081f32");
    for (revision, food) in [(8, 2), (RULES_REVISION, 1)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::PEREGRIN_TOOK],
            &[index::GRIZZLY_BEARS, index::GRAY_OGRE],
            &[card],
            &[],
        );
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        let ogre = lk::obj(&e, P1, index::GRAY_OGRE);
        lk::float(&mut e, P0, &[(ManaColor::Green, 4), (ManaColor::Blue, 4)]);
        lk::cast_modal(&mut e, P0, card, 0, 2, &[bear, ogre], &[]);
        assert_eq!(lk::foods(&e, P0), food);
        let names = lk::token_names(&e, P0);
        for name in ["Grizzly Bears", "Gray Ogre"] {
            assert_eq!(names.iter().filter(|s| *s == name).count(), 2);
        }
    }
}
