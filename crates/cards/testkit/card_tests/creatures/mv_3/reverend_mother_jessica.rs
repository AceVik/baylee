#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn lesser_power_excludes_an_equal_creature() {
    let card = card_index("eb947d87-fa06-438c-93d2-7d681468b2f1");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card],
            &[index::GRIZZLY_BEARS, index::MONS_S_GOBLIN_RAIDERS],
            &[],
            &[],
        );
        let attacker = lk::obj(&e, P0, card);
        let equal = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        let smaller = lk::obj(&e, P1, index::MONS_S_GOBLIN_RAIDERS);
        lk::attack_to_target(&mut e, attacker);
        let Pending::ChooseTargets { options, .. } = e.pending() else {
            unreachable!()
        };
        assert_eq!(options.contains(&equal), revision < 9);
        assert!(options.contains(&smaller));
        lk::aim(&mut e, &[smaller], &[]);
        lk::go_on(&mut e);
        assert!(is_tapped(&e, smaller));
    }
}
