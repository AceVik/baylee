//! `crates/cards/sets/2007/src/lrw/merrow_harbinger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn merrow_harbinger() -> CardIndex {
    card_index("035ee753-232f-4ba2-afbf-8d1eb162e6f8")
}

#[test]
fn merrow_harbinger_has_islandwalk_and_tutors_merfolk_to_top() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, island())
            .battlefield(1, &[island(), serra_angel()])
            .hand(0, &[merrow_harbinger(), crib_swap()]),
    );
    let changeling = hand_to_library_top(&mut e, p0, crib_swap());
    float_all_mana(&mut e, p0, 4);
    cast_with_floating(&mut e, p0, merrow_harbinger());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![changeling]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state()
            .zones
            .list(ZoneLocation::Library(p0))
            .last()
            .copied(),
        Some(changeling)
    );

    let merrow = on_battlefield(&e, p0, merrow_harbinger()).expect("Merrow Harbinger");
    cross_turn(&mut e, p0, p1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(merrow, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseBlockers { .. })
    });
    let Pending::ChooseBlockers { blockers, .. } = e.pending().clone() else {
        panic!("expected ChooseBlockers, got {:?}", e.pending());
    };
    assert!(blockers.is_empty());
}
