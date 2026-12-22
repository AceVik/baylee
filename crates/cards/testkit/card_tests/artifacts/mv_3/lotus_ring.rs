//! `cards/artifacts/mv_3/lotus_ring.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn the_wearer_is_worth_three_mana_of_one_color() {
    let card = index::LOTUS_RING;
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card, bears], &[], &[], &[]);
    let wearer = kit::obj(&e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::use_ability(&mut e, P0, card, 0, &[wearer], &[]);
    assert_eq!(pt(&e, wearer), (5, 5));
    assert!(keywords(&e, wearer).contains(KeywordSet::VIGILANCE));
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: wearer,
            ability_index: baylee_engine::choice::granted_ability(0),
        },
    )
    .unwrap();
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Blue), 3);
    assert_eq!(kit::zone_of(&e, wearer), Zone::Graveyard);
}
