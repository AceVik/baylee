//! `cards/enchantments/mv_4/night_dealings.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Damage to the other player fills it; X counters find mana value X.
#[test]
fn damage_becomes_theft_counters_and_they_buy_a_card_of_that_value() {
    let card = index::NIGHT_DEALINGS;
    let mut e = kit::game_now(
        SEED,
        &[card],
        &[],
        &[
            index::LIGHTNING_BOLT,
            index::HILL_GIANT,
            index::GRIZZLY_BEARS,
        ],
        &[],
    );
    let id = kit::obj(&e, P0, card);
    let bears = kit::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
    let giant = kit::put_on_top(&mut e, P0, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, index::LIGHTNING_BOLT);
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, id, counters::THEFT), 3);
    kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    activate(&mut e, P0, card, 1);
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&bears) && !options.contains(&giant));
    kit::resolve_with(&mut e, &[bears]);
    assert_eq!(kit::zone_of(&e, bears), Zone::Hand);
    assert_eq!(counters_on(&e, id, counters::THEFT), 1);
}
