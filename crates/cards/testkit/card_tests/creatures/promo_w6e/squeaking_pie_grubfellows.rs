//! `crates/cards/sets/2008/src/mor/squeaking_pie_grubfellows.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn squeaking_pie_grubfellows() -> CardIndex {
    card_index("bb4107f8-817c-43b2-b64c-f3b4c64eb3f0")
}

#[test]
fn squeaking_pie_grubfellows_kinship_makes_opponent_discard() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, swamp())
            .battlefield(0, &[squeaking_pie_grubfellows()])
            .hand(0, &[festering_goblin()])
            .hand(1, &[swamp(), swamp()]),
    );
    let gob = hand_to_library_top(&mut e, p0, festering_goblin());

    reach_their_main_phase(&mut e, p1);
    let opp_hand = e.state().zones.list(ZoneLocation::Hand(p1)).len();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![gob]);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    choose_objects(&mut e, p1, vec![options[0]]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p1)).len(),
        opp_hand - 1
    );
}
