use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn both_opposing_creatures_are_copied_together() {
    let card = card_index("690bd111-5b32-4156-b650-9afad3d6ef3d");
    for (revision, food) in [(8, 2), (RULES_REVISION, 1)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::PEREGRIN_TOOK],
            &[index::GRIZZLY_BEARS, index::GRAY_OGRE],
            &[card],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::Blue, 9)]);
        lk::cast_at(&mut e, P0, card, &[], &[P1]);
        assert_eq!(lk::foods(&e, P0), food);
        let names = lk::token_names(&e, P0);
        assert!(names.iter().any(|s| s == "Grizzly Bears"));
        assert!(names.iter().any(|s| s == "Gray Ogre"));
        assert_eq!(names.len(), 2 + food);
    }
}
