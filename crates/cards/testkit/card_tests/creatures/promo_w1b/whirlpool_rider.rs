//! `crates/cards/sets/2001/src/apc/whirlpool_rider.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn whirlpool_rider() -> CardIndex {
    card_index("13a3f2c1-0454-4661-a462-542254f8360d")
}

fn hand_to_library_moves(e: &Engine<RegistryLookup>, owner: PlayerId) -> usize {
    e.state()
        .journal
        .entries()
        .iter()
        .filter(|entry| {
            matches!(
                entry.event,
                GameEvent::ZoneChanged {
                    object,
                    from: Zone::Hand,
                    to: Zone::Library,
                    ..
                } if e.state().object(object).is_some_and(|o| o.owner == owner)
            )
        })
        .count()
}

/// Whirlpool Rider ({1}{U} 1/1 Merfolk):
/// "When this creature enters, shuffle the cards from your hand into your
/// library, then draw that many cards."
#[test]
fn whirlpool_rider_shuffles_your_hand_and_draws_that_many_cards() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[whirlpool_rider(), swamp(), mountain()],
        &[plains(), plains()],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, whirlpool_rider());
    lk::settle(&mut e);

    assert!(on_battlefield(&e, lk::P0, whirlpool_rider()).is_some());
    assert_eq!(hand_to_library_moves(&e, lk::P0), 2);
    assert_eq!(hand_size(&e, lk::P0), 2);
    assert_eq!(library_size(&e, lk::P0), 60);
    assert_eq!(
        hand_to_library_moves(&e, lk::P1),
        0,
        "opponent's hand untouched"
    );
    assert_eq!(hand_size(&e, lk::P1), 2);

    // Empty remaining hand: shuffles 0 cards and draws 0 cards.
    let mut e_empty = lk::game(SEED, &[], &[], &[whirlpool_rider()], &[]);
    lk::float(
        &mut e_empty,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e_empty, lk::P0, whirlpool_rider());
    lk::settle(&mut e_empty);

    assert_eq!(hand_to_library_moves(&e_empty, lk::P0), 0);
    assert_eq!(hand_size(&e_empty, lk::P0), 0);
    assert_eq!(library_size(&e_empty, lk::P0), 60);
}
