//! `cards/artifacts/mv_3/diviner_s_wand.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// A Wizard picks it up as it enters, and each card its controller draws
/// grows it.
#[test]
fn a_wizard_takes_it_and_every_draw_is_a_pump() {
    let card = index::DIVINER_S_WAND;
    let wizard = index::FUGITIVE_WIZARD;
    let mut e = kit::game_now(SEED, &[card], &[], &[wizard], &[]);
    let id = in_hand(&e, P0, wizard).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, wizard);
    kit::resolve_with(&mut e, &[]);
    assert_eq!(
        e.state()
            .object(kit::obj(&e, P0, card))
            .unwrap()
            .attached_to,
        Some(id)
    );
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: id,
            ability_index: baylee_engine::choice::granted_ability(0),
        },
    )
    .unwrap();
    kit::settle(&mut e);
    assert_eq!(pt(&e, id), (2, 2));
    assert!(keywords(&e, id).contains(KeywordSet::FLYING));
}
