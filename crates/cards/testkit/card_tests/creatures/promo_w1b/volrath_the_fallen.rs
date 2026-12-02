//! `crates/cards/sets/2000/src/nem/volrath_the_fallen.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn volrath_the_fallen() -> CardIndex {
    card_index("4e11c838-68a7-4c97-b064-a46833cf1d2f")
}

/// Volrath the Fallen ({3}{B}{B}{B} 6/4 Legendary Phyrexian Shapeshifter):
/// "{1}{B}, Discard a creature card: Volrath gets +X/+X until end of turn,
/// where X is the discarded card's mana value."
#[test]
fn volrath_the_fallen_pumps_by_discarded_creature_mana_value_until_eot() {
    // Holding only a noncreature card cannot pay "Discard a creature card".
    let mut e_land = lk::game(SEED, &[volrath_the_fallen()], &[], &[forest()], &[]);
    lk::float(
        &mut e_land,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 1)],
    );
    assert!(
        !lk::offered(&e_land, volrath_the_fallen(), lk::P0, 0),
        "noncreature cards cannot pay Volrath's discard cost"
    );

    // Discarding Hill Giant (MV 4) pumps Volrath from 6/4 to 10/8 until end of turn.
    let mut e = lk::game(
        SEED,
        &[volrath_the_fallen()],
        &[],
        &[index::HILL_GIANT, forest()],
        &[],
    );
    let volrath = lk::obj(&e, lk::P0, volrath_the_fallen());
    let giant = in_hand(&e, lk::P0, index::HILL_GIANT).expect("Hill Giant in hand");
    let land = in_hand(&e, lk::P0, forest()).expect("Forest in hand");
    assert_eq!(pt(&e, volrath), (6, 4));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, volrath_the_fallen(), 0);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("expected discard cost choice, got {:?}", e.pending());
    };
    assert!(options.contains(&giant), "creature card is offered");
    assert!(!options.contains(&land), "noncreature card is excluded");

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![giant],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(pt(&e, volrath), (10, 8), "+4/+4 from Hill Giant's MV 4");
    assert!(in_graveyard(&e, lk::P0, index::HILL_GIANT).is_some());
    assert!(in_hand(&e, lk::P0, forest()).is_some());

    // Pump expires at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, volrath), (6, 4));
}
