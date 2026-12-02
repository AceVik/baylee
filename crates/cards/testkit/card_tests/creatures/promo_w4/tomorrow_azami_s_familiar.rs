//! `cards/creatures/promo_w4/tomorrow_azami_s_familiar.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn tomorrow_azami_s_familiar() -> CardIndex {
    card_index("51d517c9-2812-44ce-ab4d-e5422b5ecf6c")
}

/// Tomorrow, Azami's Familiar ({5}{U} 1/5 Legendary Spirit):
/// "If you would draw a card, look at the top three cards of your library
/// instead. Put one of those cards into your hand and the rest on the bottom of
/// your library in any order."
#[test]
fn tomorrow_replaces_draw_with_look_top_three_keep_one_rest_bottom() {
    let mut e = lk::game(SEED, &[tomorrow_azami_s_familiar()], &[], &[], &[]);
    let tomorrow = lk::obj(&e, lk::P0, tomorrow_azami_s_familiar());
    assert_eq!(pt(&e, tomorrow), (1, 5));
    let lib_before = library_size(&e, lk::P0);

    // Advance through P1's turn to P0's Turn 3 draw step, which Tomorrow replaces.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    // Step 1: Pick 1 of the top 3 cards to put into hand.
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, lk::P0);
    assert_eq!(prompt, ChoicePrompt::PutIntoHand);
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 3, "looks at the top three cards of library");
    let kept = options[1];
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![kept],
        },
    )
    .unwrap();

    // Step 2: Order the remaining 2 cards onto the bottom of library.
    let Pending::ChooseCards {
        player,
        options: rest,
        min,
        max,
        prompt,
        ..
    } = e.pending().clone()
    else {
        panic!("expected PutOnBottom prompt, got {:?}", e.pending());
    };
    assert_eq!(prompt, ChoicePrompt::PutOnBottom);
    assert_eq!((min, max), (1, 1));
    assert_eq!(rest.len(), 2);
    let bottom_a = rest[0];
    let bottom_b = rest[1];
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![bottom_a],
        },
    )
    .unwrap();

    reach_main_phase(&mut e, lk::P0);
    assert_eq!(lk::zone_of(&e, kept), Zone::Hand);
    assert_eq!(lk::zone_of(&e, bottom_a), Zone::Library);
    assert_eq!(lk::zone_of(&e, bottom_b), Zone::Library);
    assert_eq!(library_size(&e, lk::P0), lib_before - 1);
    let lib = e.state().zones.list(ZoneLocation::Library(lk::P0));
    assert!(
        lib[..2].contains(&bottom_a) && lib[..2].contains(&bottom_b),
        "remaining two cards went to the bottom of the library"
    );
}
