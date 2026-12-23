//! Rumor Gatherer, played: a scry, a card, a scry — also when it dies in between.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3ceca713-38de-4428-a4f1-2146f6e98393")
}

/// How the trigger of the creature just cast resolves: whether it scried, and
/// how many cards it drew.
fn arrives(e: &mut Engine<RegistryLookup>) -> (bool, usize) {
    let mut scried = false;
    let hand = kit::cards_in_hand(e, P0);
    for _ in 0..30 {
        match e.pending().clone() {
            Pending::Priority { .. } if stack_is_empty(e) => break,
            Pending::Priority { .. } => kit::pass_once(e),
            Pending::Arrange { .. } => {
                scried = true;
                let top = kit::top_of(e, P0, 1);
                assert_eq!(kit::arrange(e, &top), P0);
            }
            other => {
                scried = true;
                panic!("a scry asks for an order, this is {other:?}");
            }
        }
    }
    (scried, kit::cards_in_hand(e, P0) - hand)
}

fn bear(e: &mut Engine<RegistryLookup>) -> (bool, usize) {
    kit::float(e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(e, P0, index::GRIZZLY_BEARS);
    arrives(e)
}

#[test]
fn the_second_arrival_draws_instead() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[index::GRIZZLY_BEARS; 3], &[]);
    assert_eq!(bear(&mut e), (true, 0));
    assert_eq!(bear(&mut e), (false, 1), "no scry the second time");
    assert_eq!(bear(&mut e), (true, 0));
}

/// Two creatures arrive together and the first resolution is followed by the Gatherer's
/// death: the second ability is still the second of that Gatherer.
#[test]
fn it_counts_on_after_it_died() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[index::RAISE_THE_ALARM, index::LIGHTNING_BOLT],
        &[],
    );
    let gatherer = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::White, 2), (ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, index::RAISE_THE_ALARM);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
    let top = kit::top_of(&e, P0, 1);
    kit::arrange(&mut e, &top);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    assert!(!stack_is_empty(&e), "the other trigger waits");
    cast_with_floating(&mut e, P0, index::LIGHTNING_BOLT);
    kit::aim(&mut e, &[gatherer], &[]);
    let hand = kit::cards_in_hand(&e, P0);
    pass_until(&mut e, |e| {
        assert!(
            !matches!(e.pending(), Pending::Arrange { .. }),
            "the second time draws"
        );
        stack_is_empty(e)
    });
    assert_eq!(kit::zone_of(&e, gatherer), Zone::Graveyard);
    assert_eq!(kit::cards_in_hand(&e, P0), hand + 1);
    assert_eq!(kit::life(&e, P1), 20);
}
