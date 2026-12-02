//! `crates/cards/sets/2000/src/inv/metathran_aerostat.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn metathran_aerostat() -> CardIndex {
    card_index("093daf01-d83b-4d49-a6b3-ec9a799b9582")
}

/// Metathran Aerostat ({2}{U}{U} 2/2 Flying):
/// "{X}{U}: You may put a creature card with mana value X from your hand onto
/// the battlefield. If you do, return this creature to its owner's hand."
#[test]
fn metathran_aerostat_puts_mv_x_creature_and_bounces_itself_only_if_chosen() {
    // Accepting: puts MV-2 Grizzly Bears onto battlefield (ignoring MV-4 Hill Giant)
    // and returns Metathran Aerostat to hand.
    let mut e = lk::game(
        SEED,
        &[metathran_aerostat()],
        &[],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[],
    );
    let aerostat = lk::obj(&e, lk::P0, metathran_aerostat());
    assert!(keywords(&e, aerostat).contains(KeywordSet::FLYING));
    let bears = in_hand(&e, lk::P0, index::GRIZZLY_BEARS).expect("Grizzly Bears in hand");
    let giant = in_hand(&e, lk::P0, index::HILL_GIANT).expect("Hill Giant in hand");

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e, lk::P0, metathran_aerostat(), 0);
    assert!(
        matches!(e.pending(), Pending::ChooseNumber { player, .. } if *player == lk::P0),
        "expected X choice, got {:?}",
        e.pending()
    );
    e.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (0, 1));
    assert!(options.contains(&bears), "MV 2 creature is eligible");
    assert!(
        !options.contains(&giant),
        "MV 4 creature is excluded for X = 2"
    );

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![bears],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(on_battlefield(&e, lk::P0, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&e, lk::P0, metathran_aerostat()).is_none());
    assert!(in_hand(&e, lk::P0, metathran_aerostat()).is_some());
    assert!(in_hand(&e, lk::P0, index::HILL_GIANT).is_some());

    // Declining: leaves Grizzly Bears in hand and keeps Metathran Aerostat on the battlefield.
    let mut e_decline = lk::game(
        SEED,
        &[metathran_aerostat()],
        &[],
        &[index::GRIZZLY_BEARS],
        &[],
    );
    lk::float(
        &mut e_decline,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e_decline, lk::P0, metathran_aerostat(), 0);
    e_decline
        .apply(lk::P0, PlayerAction::ChooseNumber(2))
        .unwrap();
    pass_until(&mut e_decline, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e_decline
        .apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e_decline);

    assert!(on_battlefield(&e_decline, lk::P0, metathran_aerostat()).is_some());
    assert!(in_hand(&e_decline, lk::P0, index::GRIZZLY_BEARS).is_some());
}
