//! Both entries gain life. Only the second can put a counter on the Spider.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::{generated::index, preset::RULES_REVISION};

#[test]
fn each_entry_gains_life_but_only_the_same_spider_gets_a_counter() {
    let may = card_index("bdb769b5-c861-4ec1-ad6b-e2a56ca05fd1");
    for (revision, card, expected) in [
        (RULES_REVISION, index::GIANT_SPIDER, 1),
        (RULES_REVISION, index::GRIZZLY_BEARS, 0),
        (8, index::GIANT_SPIDER, 2),
    ] {
        let mut e = lk::game_at(revision, SEED, &[may], &[], &[card, index::CLOUDSHIFT], &[]);
        let source = lk::obj(&e, P0, may);
        let creature = in_hand(&e, P0, card).unwrap();
        let before = lk::life(&e, P0);
        lk::float(&mut e, P0, &[(ManaColor::Green, 4)]);
        counter_trigger::enter(&mut e, creature);
        let trigger = counter_trigger::blink(&mut e, source, creature);
        counter_trigger::resolve(&mut e, trigger);
        assert_eq!(lk::life(&e, P0), before + 2);
        assert_eq!(counters_on(&e, creature, CounterKind::P1P1), expected);
    }
}
