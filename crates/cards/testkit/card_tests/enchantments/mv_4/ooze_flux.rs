//! Ooze Flux: +1/+1 counters come off several creatures you control and
//! become the size of one Ooze.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("631d0de7-4810-4bc3-b86b-8e2505ed91f4")
}

/// "{1}{G}, Remove one or more +1/+1 counters from among creatures you
/// control: Create an X/X green Ooze creature token, where X is the number of
/// +1/+1 counters removed this way."
#[test]
fn the_ooze_is_as_large_as_the_counters_removed_from_two_creatures() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card(), bears, bears], &[bears], &[], &[]);
    let mine = all_on_battlefield(&e, P0, bears);
    let theirs = kit::obj(&e, P1, bears);
    kit::set_counters(&mut e, theirs, CounterKind::P1P1, 3);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    assert!(
        !kit::offered(&e, card(), P0, 0),
        "only counters of your creatures"
    );
    kit::set_counters(&mut e, mine[0], CounterKind::P1P1, 2);
    kit::set_counters(&mut e, mine[1], CounterKind::P1P1, 1);
    activate(&mut e, P0, card(), 0);
    let Pending::ChooseNumber { min, max, .. } = e.pending().clone() else {
        panic!("how many counters is asked: {:?}", e.pending());
    };
    assert_eq!((min, max), (1, 3), "one or more");
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    kit::choose(&mut e, &[mine[0]]);
    kit::choose(&mut e, &[mine[1]]);
    kit::settle(&mut e);
    let oozes = tokens_of(&e, P0);
    assert_eq!(oozes.len(), 1);
    assert_eq!(pt(&e, oozes[0]), (2, 2));
    assert_eq!((pt(&e, mine[0]), pt(&e, mine[1])), ((3, 3), (2, 2)));
}
