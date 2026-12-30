#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn later_power_changes_do_not_change_the_damage_already_dealt() {
    let card = card_index("c02ed1b7-1f8d-4196-a9b6-65e1b5a763d7");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card],
            &[index::COLOSSAL_DREADMAW],
            &[],
            &[],
        );
        let dragon = lk::obj(&e, P0, card);
        let target = lk::obj(&e, P1, index::COLOSSAL_DREADMAW);
        lk::attack(&mut e, &[dragon]);
        lk::block(&mut e, &[]);
        assert!(pass_until_targets(&mut e, P0).contains(&target));
        lk::aim(&mut e, &[target], &[]);
        assert_eq!(lk::life(&e, P1), 15);
        lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
        activate(&mut e, P0, card, 0);
        lk::go_on(&mut e);
        lk::may(&mut e, P0, true);
        assert_eq!(lk::zone_of(&e, target) == Zone::Battlefield, revision >= 9);
        if revision >= 9 {
            assert_eq!(lk::damage_on(&e, target), 5);
        }
    }
}
