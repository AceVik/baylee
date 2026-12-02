//! `crates/cards/sets/2003/src/lgn/keeper_of_the_nine_gales.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn keeper_of_the_nine_gales() -> CardIndex {
    card_index("39c4357b-6093-486b-8131-041a3f89af75")
}

/// Keeper of the Nine Gales ({2}{U} 1/2 Bird Wizard, Flying):
/// "{T}, Tap two untapped Birds you control: Return target permanent to its
/// owner's hand."
#[test]
fn keeper_of_the_nine_gales_requires_two_other_birds_and_bounces_any_permanent() {
    // Only 1 other Bird: cannot tap Keeper itself for both {T} and one of the two Birds.
    let e_short = lk::game(
        SEED,
        &[keeper_of_the_nine_gales(), index::SUNTAIL_HAWK],
        &[island()],
        &[],
        &[],
    );
    assert!(
        !lk::offered(&e_short, keeper_of_the_nine_gales(), lk::P0, 0),
        "Keeper needs two other untapped Birds besides tapping itself"
    );

    // With 2 other Birds: bounces target permanent (even a land) and taps all 3 Birds.
    let mut e = lk::game(
        SEED,
        &[
            keeper_of_the_nine_gales(),
            index::SUNTAIL_HAWK,
            index::STORM_CROW,
        ],
        &[island()],
        &[],
        &[],
    );
    let keeper = lk::obj(&e, lk::P0, keeper_of_the_nine_gales());
    let hawk = lk::obj(&e, lk::P0, index::SUNTAIL_HAWK);
    let crow = lk::obj(&e, lk::P0, index::STORM_CROW);
    let opp_island = lk::obj(&e, lk::P1, island());
    assert!(keywords(&e, keeper).contains(KeywordSet::FLYING));

    activate(&mut e, lk::P0, keeper_of_the_nine_gales(), 0);
    lk::aim(&mut e, &[opp_island], &[]);
    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        panic!("expected two-Bird tap choice, got {:?}", e.pending());
    };
    assert_eq!((min, max), (2, 2));
    assert!(
        !options.contains(&keeper),
        "Keeper cannot pay both {{T}} and TapN"
    );
    assert!(options.contains(&hawk) && options.contains(&crow));

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![hawk, crow],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(lk::tapped(&e, keeper));
    assert!(lk::tapped(&e, hawk));
    assert!(lk::tapped(&e, crow));
    assert!(on_battlefield(&e, lk::P1, island()).is_none());
    assert!(in_hand(&e, lk::P1, island()).is_some());
}
