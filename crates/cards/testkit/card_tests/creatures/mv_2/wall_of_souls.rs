//! Wall of Souls, played.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
#[test]
fn defender_cannot_attack_and_bolt_has_no_invented_noncombat_benefit() {
    let subject = card_index("2c85c9ea-c3fd-4981-a65c-4405bd87764e");
    let mut e = lk::game(SEED, &[subject], &[], &[lightning_bolt()], &[]);
    let wall = lk::obj(&e, lk::P0, subject);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[wall], &[]);
    assert_eq!(lk::life(&e, lk::P0), 20);
    assert_eq!(lk::life(&e, lk::P1), 20);
    assert_eq!(lk::damage_on(&e, wall), 3);
    assert!(!lk::attackers_offered(&mut e).contains(&wall));
}
#[test]
fn wall_blocks_a_three_power_attacker_and_deals_three_damage_to_its_opponent() {
    let subject = card_index("2c85c9ea-c3fd-4981-a65c-4405bd87764e");
    let mut e = lk::game(SEED, &[index::HILL_GIANT], &[subject], &[], &[]);
    let giant = lk::obj(&e, lk::P0, index::HILL_GIANT);
    let wall = lk::obj(&e, lk::P1, subject);
    lk::attackers_offered(&mut e);
    let blockers = lk::declare(&mut e, &[giant]);
    assert!(lk::may_block(&blockers, wall, giant));
    lk::block(&mut e, &[(wall, giant)]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P0]);
    lk::through_combat(&mut e);
    assert_eq!(lk::damage_on(&e, wall), 3);
    assert_eq!(lk::life(&e, lk::P0), 17);
    assert_eq!(lk::life(&e, lk::P1), 20);
}
