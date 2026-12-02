//! `dis/novijen_sages.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn novijen_sages() -> CardIndex {
    card_index("6d7f3139-9776-43bb-ae12-12ed4f5c3a51")
}

/// Graft 4 enters with four +1/+1 counters, grafts onto an entering creature, and
/// `{1}`, removing two +1/+1 counters from among creatures you control draws a card.
#[test]
fn novijen_sages_grafts_four_and_removes_two_counters_across_creatures_to_draw() {
    let mut e = lk::game(SEED, &[], &[], &[novijen_sages(), grizzly_bears()], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 5),
            (ManaColor::Blue, 2),
            (ManaColor::Green, 2),
        ],
    );
    lk::cast_at(&mut e, lk::P0, novijen_sages(), &[], &[]);
    let sages = lk::obj(&e, lk::P0, novijen_sages());
    assert_eq!(counters_on(&e, sages, CounterKind::P1P1), 4);

    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    assert_eq!(counters_on(&e, sages, CounterKind::P1P1), 3);
    assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 1);

    let hand_before = hand_size(&e, lk::P0);
    activate(&mut e, lk::P0, novijen_sages(), 1);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![bear],
        },
    )
    .unwrap();
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![sages],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 0);
    assert_eq!(counters_on(&e, sages, CounterKind::P1P1), 2);
    assert_eq!(hand_size(&e, lk::P0), hand_before + 1);
}
