//! `cards/enchantments/mv_2/kickoff_celebrations.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// The ability max speed gives is there at speed four and not before.
#[test]
fn max_speed_unlocks_its_ability() {
    let card = index::KICKOFF_CELEBRATIONS;
    let mut e = kit::game_now(SEED, &[card, index::GRIZZLY_BEARS], &[], &[], &[]);
    let id = kit::obj(&e, P0, card);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let granted = baylee_engine::choice::granted_ability(0);
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    assert!(!kit::offered(&e, card, P0, granted));
    e.dev_state_mut(P0).unwrap().players[0].speed = 4;
    kit::next_main(&mut e, P0);
    let hand = e.state().zones.list(ZoneLocation::Hand(P0)).len();
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: id,
            ability_index: granted,
        },
    )
    .unwrap();
    let last = e.state().zones.list(ZoneLocation::Hand(P0))[0];
    kit::resolve_with(&mut e, &[bears, last]);
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(P0)).len(), hand);
    assert_eq!(
        keywords(&e, bears).contains(KeywordSet::HASTE),
        card == index::KICKOFF_CELEBRATIONS
    );
    assert_eq!(
        kit::zone_of(&e, id) == Zone::Graveyard,
        card != index::GAS_GUZZLER
    );
}
