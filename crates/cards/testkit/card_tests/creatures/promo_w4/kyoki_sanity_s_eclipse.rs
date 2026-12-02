//! `cards/creatures/promo_w4/kyoki_sanity_s_eclipse.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kyoki_sanity_s_eclipse() -> CardIndex {
    card_index("f5240f9a-597b-43e7-9876-74559df1354e")
}

/// Kyoki, Sanity's Eclipse ({4}{B}{B} 6/4 Legendary Demon Spirit):
/// "Whenever you cast a Spirit or Arcane spell, target opponent exiles a card
/// from their hand."
#[test]
fn kyoki_exiles_card_from_opponents_hand_on_spirit_or_arcane_spell_only() {
    let mut e = lk::game(
        SEED,
        &[kyoki_sanity_s_eclipse()],
        &[],
        &[
            grizzly_bears(),
            index::MURMURING_PHANTASM,
            index::UNCHECKED_GROWTH,
        ],
        &[forest(), swamp()],
    );
    let kyoki = lk::obj(&e, lk::P0, kyoki_sanity_s_eclipse());
    let opp_forest = in_hand(&e, lk::P1, forest()).unwrap();
    let opp_swamp = in_hand(&e, lk::P1, swamp()).unwrap();
    assert_eq!(pt(&e, kyoki), (6, 4));

    // Non-Spirit, non-Arcane spell (Grizzly Bears) does not trigger Kyoki.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    lk::settle(&mut e);
    assert_eq!(hand_size(&e, lk::P1), 2);

    // Spirit spell (Murmuring Phantasm, {1}{U}) triggers Kyoki -> P1 exiles a card from hand.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 1)],
    );
    cast_with_floating(&mut e, lk::P0, index::MURMURING_PHANTASM);
    lk::aim(&mut e, &[], &[lk::P1]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { player, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert_eq!(player, lk::P1);
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![opp_forest],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, opp_forest), Zone::Exile);

    // Arcane spell (Unchecked Growth, {2}{G}) also triggers Kyoki -> P1 exiles second card.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut e, lk::P0, index::UNCHECKED_GROWTH);
    lk::aim(&mut e, &[kyoki], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![opp_swamp],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, opp_swamp), Zone::Exile);
}
