//! Hive Mind, played: one spell, everybody else's copies.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as kit, seats_kit as seats};
use baylee_core::generated::index;
use kit::{P0, P1};
use seats::P2;

fn card() -> CardIndex {
    card_index("f97e405d-4c24-4d4d-9e19-e349c073113c")
}

#[test]
fn everybody_draws_off_one_divination() {
    let mut e = seats::table(
        SEED,
        &[
            (&[card()], &[index::DIVINATION, index::GRIZZLY_BEARS]),
            (&[], &[]),
            (&[], &[]),
        ],
    );
    let before = seats::hands(&e);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    kit::cast_at(&mut e, P0, index::GRIZZLY_BEARS, &[], &[]);
    assert!(seats::tokens(&e, P1).is_empty(), "no creature spells");
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P0, index::DIVINATION, &[], &[]);
    assert_eq!(seats::hands(&e), [before[0], before[1] + 2, before[2] + 2]);
}

#[test]
fn each_of_them_aims_their_own_copy() {
    let mut e = seats::table(
        SEED,
        &[
            (&[card()], &[]),
            (&[], &[index::LIGHTNING_BOLT]),
            (&[], &[]),
        ],
    );
    seats::main_of(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P1, index::LIGHTNING_BOLT);
    kit::aim(&mut e, &[], &[P0]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { player, min, .. } = e.pending() else {
        unreachable!()
    };
    assert_eq!(
        (*player, *min),
        (P2, 0),
        "turn order, and the target may stay"
    );
    kit::aim(&mut e, &[], &[]);
    let Pending::ChooseTargets { player, .. } = e.pending() else {
        panic!("the next copy: {:?}", e.pending());
    };
    assert_eq!(*player, P0);
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(seats::lives(&e), [14, 17, 20]);
}
