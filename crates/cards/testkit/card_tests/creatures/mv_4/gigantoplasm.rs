//! Gigantoplasm: whatever it copies, it can be blown up to any size.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("52fdfe4b-10a7-421d-80ea-f6c39013062b")
}

/// It copies the opponent's Serra Angel and pays seven: a 7/7 that still flies,
/// not only until end of turn; a counter comes on top.
#[test]
fn the_copy_keeps_the_size_it_was_given() {
    let mut e = kit::game_now(SEED, &[], &[serra_angel()], &[card()], &[]);
    let angel = kit::obj(&e, P1, serra_angel());
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[angel], &[]);
    kit::settle(&mut e);
    let copy = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, copy), (4, 4));
    assert!(keywords(&e, copy).contains(KeywordSet::FLYING));

    kit::float(&mut e, P0, &[(ManaColor::Blue, 7)]);
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("priority: {:?}", e.pending())
    };
    let own: Vec<_> = legal
        .abilities
        .iter()
        .filter(|(id, _)| *id == copy)
        .collect();
    let [&(_, resize)] = own[..] else {
        panic!("one ability beside the Angel's keywords: {own:?}")
    };
    activate(&mut e, P0, card(), resize);
    e.apply(P0, PlayerAction::ChooseNumber(7)).unwrap();
    kit::settle(&mut e);
    assert_eq!(pt(&e, copy), (7, 7));
    assert_eq!(pt(&e, angel), (4, 4), "the original has no such ability");

    kit::set_counters(&mut e, copy, CounterKind::P1P1, 1);
    kit::next_main(&mut e, P0);
    assert_eq!(
        pt(&e, copy),
        (8, 8),
        "base power and toughness, and for good"
    );
    assert!(keywords(&e, copy).contains(KeywordSet::FLYING));
}
