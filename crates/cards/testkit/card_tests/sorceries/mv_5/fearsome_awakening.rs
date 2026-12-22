//! `cards/sorceries/mv_5/fearsome_awakening.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn only_a_dragon_returns_with_two_counters() {
    for (creature, counters) in [(index::SHIVAN_DRAGON, 2), (index::GRIZZLY_BEARS, 0)] {
        let spell = index::FEARSOME_AWAKENING;
        let mut e = kit::game_now(SEED, &[], &[], &[spell, creature], &[]);
        let card = in_hand(&e, P0, creature).unwrap();
        e.dev_state_mut(P0)
            .unwrap()
            .move_object(
                card,
                ZoneLocation::Graveyard(P0),
                ZonePosition::Top,
                Cause::Setup,
            )
            .unwrap();
        kit::float(&mut e, P0, &[(ManaColor::Black, 5)]);
        kit::cast_at(&mut e, P0, spell, &[card], &[]);
        assert_eq!(kit::zone_of(&e, card), Zone::Battlefield);
        assert_eq!(counters_on(&e, card, CounterKind::P1P1), counters);
    }
}
