//! The first mode deals two damage to battles as well as creatures.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{battle_damage_kit as battle, legends_kit as lk};
use baylee_core::preset::RULES_REVISION;

#[test]
fn into_the_fire_hits_battles() {
    let fire = card_index("e7f735ce-e53b-40c0-b449-1f28fdfb2484");
    for (revision, remaining) in [(8, 5), (RULES_REVISION, 3)] {
        let mut e = lk::game_at(revision, SEED, &[], &[], &[fire, battle::belenon()], &[]);
        lk::float(&mut e, lk::P0, &[(ManaColor::White, 3)]);
        lk::cast_until_asked(&mut e, lk::P0, battle::belenon());
        let siege = lk::obj(&e, lk::P0, battle::belenon());
        assert_eq!(battle::defense(&e, siege), 5);
        assert!(battle::knight(&e).is_some());
        lk::float(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
        lk::cast_modal(&mut e, lk::P0, fire, 0, 0, &[], &[]);
        assert!(battle::knight(&e).is_none());
        assert_eq!(battle::defense(&e, siege), remaining);
    }
}
