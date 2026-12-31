#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn a_teammates_attacking_creature_untaps_too() {
    let card = index::DESERT_WERE_WORM;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::team_game_at(
            revision,
            SEED,
            &[card, index::KOZILEK_THE_GREAT_DISTORTION],
            &[index::GRIZZLY_BEARS],
        );
        let giant = lk::obj(&e, P0, index::KOZILEK_THE_GREAT_DISTORTION);
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        lk::team_attack(&mut e, &[giant, bear]);
        lk::go_on(&mut e);
        assert!(!lk::tapped(&e, giant));
        assert_eq!(lk::tapped(&e, bear), revision < 9);
    }
}
