//! `cards/creatures/promo_w2a/cephalid_sage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn cephalid_sage() -> CardIndex {
    card_index("29182a24-3bdb-4fd0-8a1d-a196340c0858")
}

/// Cephalid Sage ({3}{U} 2/3 Octopus):
/// "Threshold — As long as there are seven or more cards in your graveyard, this
/// creature has 'When this creature enters, draw three cards, then discard two
/// cards.'"
#[test]
fn cephalid_sage_below_threshold_does_not_draw_or_discard() {
    let mut e = lk::game(SEED, &[], &[], &[cephalid_sage()], &[]);
    seed_graveyard(&mut e, lk::P0, 6);
    let lib_before = library_size(&e, lk::P0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, lk::P0, cephalid_sage());
    lk::settle(&mut e);

    assert_eq!(library_size(&e, lk::P0), lib_before);
    assert_eq!(hand_size(&e, lk::P0), 0);
}

#[test]
fn cephalid_sage_at_threshold_draws_three_then_discards_two() {
    let mut e = lk::game(SEED, &[], &[], &[cephalid_sage()], &[]);
    seed_graveyard(&mut e, lk::P0, 7);
    let lib_before = library_size(&e, lk::P0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, lk::P0, cephalid_sage());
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
    assert_eq!((player, min, max), (lk::P0, 2, 2));
    assert_eq!(options.len(), 3, "drew three before discarding two");
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: options[..2].to_vec(),
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(library_size(&e, lk::P0), lib_before - 3);
    assert_eq!(hand_size(&e, lk::P0), 1);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        9
    );
}
