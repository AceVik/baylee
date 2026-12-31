#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_power_setting_ability_can_be_lost_after_it_is_gained() {
    let card = index::MS_MARVEL_KAMALA_KHAN;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::GRIZZLY_BEARS],
            &[],
            &[index::GIANT_GROWTH, forest(), forest()],
            &[index::DRESS_DOWN],
        );
        let hero = lk::obj(&e, P0, card);
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
        lk::cast_at(&mut e, P0, index::GIANT_GROWTH, &[bear], &[]);
        assert_eq!(power_of(&e, hero), Some(3));
        lk::pass_once(&mut e);
        lk::float(&mut e, P1, &[(ManaColor::Blue, 2)]);
        lk::cast_at(&mut e, P1, index::DRESS_DOWN, &[], &[]);
        assert_eq!(power_of(&e, hero), Some(if revision >= 9 { 1 } else { 3 }));
    }
}
