//! `crates/cards/sets/2006/src/dis/verdant_eidolon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn verdant_eidolon() -> CardIndex {
    card_index("a3acc388-4015-42e4-88ff-b35a91134d12")
}

/// Verdant Eidolon ({3}{G} 2/2 Spirit):
/// "{G}, Sacrifice this creature: Add three mana of any one color."
/// "Whenever you cast a multicolored spell, you may return this card from your
/// graveyard to your hand."
#[test]
fn verdant_eidolon_adds_three_mana_and_recurs_on_multicolored_spell() {
    let mut e = lk::game(
        SEED,
        &[verdant_eidolon()],
        &[],
        &[index::REACH_THROUGH_MISTS, index::LIGHTNING_HELIX],
        &[],
    );
    let eidolon = lk::obj(&e, lk::P0, verdant_eidolon());

    // Ability 0 (mana ability): {G}, Sacrifice -> choose White -> adds {W}{W}{W} without stack.
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    activate(&mut e, lk::P0, verdant_eidolon(), 0);
    let Pending::ChooseColor { options, .. } = e.pending().clone() else {
        panic!("expected ChooseColor, got {:?}", e.pending());
    };
    assert_eq!(options.len(), 5);
    e.apply(lk::P0, PlayerAction::ChooseColor(ManaColor::White))
        .unwrap();

    assert!(stack_is_empty(&e), "mana ability skips the stack");
    assert_eq!(lk::zone_of(&e, eidolon), Zone::Graveyard);
    assert_eq!(lk::pool_of(&e, lk::P0, ManaColor::White), 3);

    // Monocolored spell does NOT recur Verdant Eidolon.
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1), (ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::REACH_THROUGH_MISTS, &[], &[]);
    assert_eq!(lk::zone_of(&e, eidolon), Zone::Graveyard);

    // Multicolored Lightning Helix ({R}{W}) triggers graveyard MayDo -> returns to hand.
    lk::announce(&mut e, lk::P0, index::LIGHTNING_HELIX, 0, 0, &[], &[lk::P1]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, eidolon), Zone::Hand);
}
