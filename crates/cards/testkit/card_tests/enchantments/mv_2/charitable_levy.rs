//! `cards/enchantments/mv_2/charitable_levy.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// The third counter trades the Levy for a card and then a tapped Plains.
#[test]
fn the_third_noncreature_spell_trades_the_levy_for_a_card_and_a_plains() {
    let levy = index::CHARITABLE_LEVY;
    let mut e = kit::game_now(
        SEED,
        &[levy],
        &[],
        &[index::LIGHTNING_BOLT, index::PLAINS, index::GRIZZLY_BEARS],
        &[],
    );
    let id = kit::obj(&e, P0, levy);
    let plains = kit::put_on_top(&mut e, P0, index::PLAINS);
    let bears = kit::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
    e.dev_state_mut(P0)
        .unwrap()
        .object_mut(id)
        .unwrap()
        .counters
        .set(baylee_cards_dsl::counters::COLLECTION, 2);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut e, P0, index::LIGHTNING_BOLT);
    kit::aim(&mut e, &[], &[P1]);
    assert_eq!(kit::pool_total(&e, P0), 0, "{{1}} more");
    kit::resolve_with(&mut e, &[plains]);
    assert_eq!(kit::zone_of(&e, id), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, bears), Zone::Hand);
    assert_eq!(kit::zone_of(&e, plains), Zone::Battlefield);
    assert!(is_tapped(&e, plains));
}

/// "If you do, draw a card, then you **may** search": who declines keeps the
/// card drawn, sees nothing of the library and does not shuffle it.
#[test]
fn who_declines_the_levys_search_has_not_searched() {
    let bolts = [index::LIGHTNING_BOLT; 3];
    let mut e = kit::game_now(SEED, &[index::CHARITABLE_LEVY], &[], &bolts, &[]);
    for _ in 0..3 {
        kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
        cast_with_floating(&mut e, P0, index::LIGHTNING_BOLT);
        kit::aim(&mut e, &[], &[P1]);
        pass_until(&mut e, |e| {
            stack_is_empty(e) || matches!(e.pending(), Pending::YesNo { .. })
        });
    }
    let library = e.state().zones.list(ZoneLocation::Library(P0)).clone();
    kit::yes_no(&mut e, false);
    kit::settle(&mut e);
    assert_eq!(*e.state().zones.list(ZoneLocation::Library(P0)), library);
    assert_eq!(kit::cards_in_hand(&e, P0), 1, "the card drawn before");
    assert!(on_battlefield(&e, P0, index::CHARITABLE_LEVY).is_none());
}
