//! `gwen_stacy.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// Gwen's exiled card is playable while she is there. As Ghost-Spider she
/// grows by a land or a spell played from exile and not by one from the hand.
#[test]
fn ghost_spider_grows_by_what_is_played_from_exile() {
    let gwen = card_index("5f143d87-35fb-40e3-94ae-f85cfff9adb5");
    let (bolt, forest) = (index::LIGHTNING_BOLT, basic_forest());
    let mut e = lk::game_now(SEED, &[], &[], &[gwen, bolt, bolt, forest], &[]);
    let exiled = lk::put_on_top(&mut e, P0, bolt);
    lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    let card = in_hand(&e, P0, gwen).unwrap();
    lk::cast_card(&mut e, P0, card, &[], &[], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, exiled), Zone::Exile);
    let hero = lk::obj(&e, P0, gwen);
    lk::float(
        &mut e,
        P0,
        &[
            (ManaColor::Red, 5),
            (ManaColor::Blue, 1),
            (ManaColor::White, 1),
        ],
    );
    lk::use_ability(&mut e, P0, gwen, 1, &[], &[]);
    assert_eq!(pt(&e, hero), (4, 4));
    lk::cast_at(&mut e, P0, bolt, &[], &[P1]);
    assert_eq!(counters_on(&e, hero, CounterKind::P1P1), 0, "from the hand");
    lk::cast_card(&mut e, P0, exiled, &[], &[], &[P1]);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, hero, CounterKind::P1P1), 1);
    // Two counters of any kind pay for another card, here a land.
    lk::set_counters(&mut e, hero, CounterKind::P1P1, 2);
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("priority expected");
    };
    let &(source, ability_index) = legal
        .abilities
        .iter()
        .find(|(source, _)| *source == hero)
        .expect("the counters pay for it");
    let land = lk::top_of(&e, P0, 1)[0];
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        },
    )
    .unwrap();
    for _ in 0..2 {
        if let Pending::ChooseNumber { player, max, .. } = e.pending().clone() {
            e.apply(player, PlayerAction::ChooseNumber(max)).unwrap();
        }
    }
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, hero, CounterKind::P1P1), 0);
    e.apply(P0, PlayerAction::PlayLand { card: land }).unwrap();
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, hero, CounterKind::P1P1), 1);
}
