//! Exhaust puts two counters on the creature before earthbending a land.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::RULES_REVISION;

#[test]
fn rebellious_captives_keeps_its_own_counters() {
    let card = card_index("70401db7-edbc-402f-98ef-be74bd316273");
    for (revision, expected) in [(8, [0, 4]), (RULES_REVISION, [2, 2])] {
        let mut e = lk::game_at(revision, SEED, &[card, forest()], &[], &[], &[]);
        let source = lk::obj(&e, lk::P0, card);
        let land = lk::obj(&e, lk::P0, forest());
        lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 12)]);
        lk::use_ability(&mut e, lk::P0, card, 0, &[land], &[]);
        assert_eq!(
            [source, land].map(|id| counters_on(&e, id, CounterKind::P1P1)),
            expected
        );
        assert!(
            e.state()
                .object(land)
                .unwrap()
                .characteristics()
                .types
                .contains(TypeSet::CREATURE)
        );
        assert!(!lk::offered(&e, card, lk::P0, 0));
    }
}
