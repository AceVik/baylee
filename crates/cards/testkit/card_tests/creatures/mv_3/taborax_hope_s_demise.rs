//! `cards/creatures/mv_3/taborax_hope_s_demise.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Every nontoken death is a counter; only a Cleric's is a card for a life.
#[test]
fn a_dead_cleric_also_offers_a_card_for_a_life() {
    for (creature, card) in [(index::SAMITE_HEALER, 1), (index::GRIZZLY_BEARS, 0)] {
        let taborax = index::TABORAX_HOPE_S_DEMISE;
        let mut e = kit::game_now(
            SEED,
            &[taborax, creature],
            &[],
            &[index::LIGHTNING_BOLT],
            &[],
        );
        let source = kit::obj(&e, P0, taborax);
        let victim = kit::obj(&e, P0, creature);
        let life = kit::life(&e, P0);
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[victim], &[]);
        assert_eq!(counters_on(&e, source, CounterKind::P1P1), 1);
        assert_eq!(e.state().zones.list(ZoneLocation::Hand(P0)).len(), card);
        assert_eq!(kit::life(&e, P0), life - i32::try_from(card).unwrap());
        assert!(!keywords(&e, source).contains(KeywordSet::LIFELINK));
        e.dev_state_mut(P0)
            .unwrap()
            .object_mut(source)
            .unwrap()
            .counters
            .set(CounterKind::P1P1, 5);
        e.dev_state_mut(P0).unwrap().refresh_characteristics();
        assert!(keywords(&e, source).contains(KeywordSet::LIFELINK));
    }
}
