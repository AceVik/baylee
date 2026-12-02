//! Elder Pine of Jukai — {2}{G} — Creature — Spirit (2/1)
//! "Whenever you cast a Spirit or Arcane spell, reveal the top three cards of your library.
//!  Put all land cards revealed this way into your hand and the rest on the bottom of your
//!  library in any order. Soulshift 2"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn elder_pine_of_jukai() -> CardIndex {
    card_index("1658528b-df40-44fd-b3f6-eb042706c522")
}

fn glitterfang() -> CardIndex {
    card_index("226dca3d-9da3-4c3f-89d0-67264fd19c51")
}

#[test]
fn elder_pine_puts_revealed_lands_in_hand_orders_rest_to_bottom_and_soulshifts() {
    let mut e = lk::game(
        16,
        &[elder_pine_of_jukai()],
        &[],
        &[glitterfang(), plains(), grizzly_bears(), lightning_bolt()],
        &[],
    );
    let bot_bolt = hand_to_library_top(&mut e, lk::P0, lightning_bolt());
    let _pln_top = hand_to_library_top(&mut e, lk::P0, plains());
    let bot_bears = hand_to_library_top(&mut e, lk::P0, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, glitterfang());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
    let Pending::Arrange { player, cards, .. } = e.pending().clone() else {
        panic!("expected bottom arrange choice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert_eq!(cards.len(), 2);
    e.apply(
        lk::P0,
        PlayerAction::Arrange {
            piles: vec![vec![bot_bears, bot_bolt]],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(in_hand(&e, lk::P0, plains()).is_some());
    assert!(in_hand(&e, lk::P0, grizzly_bears()).is_none());
    assert!(in_hand(&e, lk::P0, lightning_bolt()).is_none());
    let lib = e.state().zones.list(ZoneLocation::Library(lk::P0));
    assert!(lib[..2].contains(&bot_bolt) && lib[..2].contains(&bot_bears));

    let mut bolt_e = lk::game(
        17,
        &[elder_pine_of_jukai()],
        &[],
        &[glitterfang(), lightning_bolt()],
        &[],
    );
    let fang2 = hand_to_graveyard(&mut bolt_e, lk::P0, glitterfang());
    let pine2 = lk::obj(&bolt_e, lk::P0, elder_pine_of_jukai());
    lk::float(&mut bolt_e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut bolt_e, lk::P0, lightning_bolt());
    lk::aim(&mut bolt_e, &[pine2], &[]);
    lk::settle(&mut bolt_e);
    let Pending::ChooseTargets { options, .. } = bolt_e.pending().clone() else {
        panic!(
            "expected Soulshift 2 target choice, got {:?}",
            bolt_e.pending()
        );
    };
    assert!(options.contains(&fang2));
    lk::aim(&mut bolt_e, &[fang2], &[]);
    pass_until(&mut bolt_e, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut bolt_e, true);
    lk::settle(&mut bolt_e);
    assert!(in_hand(&bolt_e, lk::P0, glitterfang()).is_some());
}
