#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn torbran_increases_the_attacking_soldiers_damage() {
    let card = index::COMMANDER_MUSTARD;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::TORBRAN_THANE_OF_RED_FELL],
            &[index::GRIZZLY_BEARS],
            &[],
            &[],
        );
        let commander = lk::obj(&e, P0, card);
        lk::float(&mut e, P0, &[(ManaColor::Red, 3), (ManaColor::White, 1)]);
        lk::use_ability(&mut e, P0, card, 1, &[], &[]);
        lk::attack(&mut e, &[commander]);
        assert_eq!(lk::life(&e, P1), if revision >= 9 { 17 } else { 19 });
    }
}
