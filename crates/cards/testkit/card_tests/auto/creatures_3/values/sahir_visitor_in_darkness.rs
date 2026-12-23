//! Sahir, Visitor in Darkness (MBC), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Eminence — At the beginning of your upkeep, Sahir deals 1 damage to you.
/// Whenever a source you control deals exactly 1 damage to you and whenever a
/// spell or ability you control causes you to lose exactly 1 life, put a +1/+1
/// counter on Sahir. If this is the second time this ability has resolved this
/// turn, draw a card."
#[test]
fn sahir_counts_single_points_and_draws_for_the_second() {
    let mut e = lk::game_now(
        SEED,
        &[index::SAHIR_VISITOR_IN_DARKNESS, index::ADARKAR_WASTES],
        &[],
        &[index::PHYREXIAN_RAGER, index::SHOCK],
        &[],
    );
    let sahir = lk::obj(&e, lk::P0, index::SAHIR_VISITOR_IN_DARKNESS);
    let counters = |e: &Engine<RegistryLookup>| counters_on(e, sahir, CounterKind::P1P1);
    assert_eq!((lk::life(&e, lk::P0), counters(&e)), (19, 1), "the upkeep");
    let held = lk::cards_in_hand(&e, lk::P0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::SHOCK, &[], &[lk::P0]);
    assert_eq!(
        (lk::life(&e, lk::P0), counters(&e)),
        (17, 1),
        "two is not one"
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    lk::cast_at(&mut e, lk::P0, index::PHYREXIAN_RAGER, &[], &[]);
    assert_eq!(
        (lk::life(&e, lk::P0), counters(&e)),
        (16, 2),
        "a loss of one"
    );
    assert_eq!(
        lk::cards_in_hand(&e, lk::P0),
        held - 2 + 1 + 1,
        "the Rager's card, and one for the second time"
    );

    activate(&mut e, lk::P0, index::ADARKAR_WASTES, 1);
    e.apply(lk::P0, PlayerAction::ChooseColor(ManaColor::White))
        .expect("white or blue");
    lk::settle(&mut e);
    assert_eq!((lk::life(&e, lk::P0), counters(&e)), (15, 3));
    assert_eq!(lk::cards_in_hand(&e, lk::P0), held, "not for the third");
}
