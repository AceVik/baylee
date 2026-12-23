//! Jadelight Spelunker: explores one card after another.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("0a72d6cd-b4a7-4c42-90ba-a14f1733d00e")
}

/// "When this creature enters, it explores X times.", with X = 2: a Bolt that
/// goes to the graveyard, then the Forest beneath it.
#[test]
fn the_second_look_is_at_the_next_card() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[], &[], &[card(), bolt], &[]);
    let scout = in_hand(&e, P0, card()).unwrap();
    let top = kit::put_on_top(&mut e, P0, bolt);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    kit::announce(&mut e, P0, card(), 0, 2, &[], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
    e.apply(P0, look_answer(&[top], &[top])).unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, top), Zone::Graveyard);
    assert_eq!(counters_on(&e, scout, CounterKind::P1P1), 1);
    assert_eq!(kit::cards_in_hand(&e, P0), 1, "the Forest");
}
