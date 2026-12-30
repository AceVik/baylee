#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_lone_attacker_gets_the_bonus_even_with_a_target() {
    let card = card_index("b8d019fa-3893-453e-a46d-aa53fc3f2f0e");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::GRIZZLY_BEARS],
            &[index::HILL_GIANT],
            &[],
            &[],
        );
        let attacker = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let defender = lk::obj(&e, P1, index::HILL_GIANT);
        lk::attack_to_target(&mut e, attacker);
        lk::aim(&mut e, &[defender], &[]);
        lk::go_on(&mut e);
        assert!(is_tapped(&e, defender));
        assert_eq!(
            power_of(&e, attacker),
            Some(if revision >= 9 { 3 } else { 2 })
        );
        assert_eq!(
            power_of(&e, defender),
            Some(if revision >= 9 { 3 } else { 4 })
        );
    }
}
