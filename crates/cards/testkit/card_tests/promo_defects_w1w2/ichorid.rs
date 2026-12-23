#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn ichorid_triggers_from_graveyard_at_upkeep_and_sacrifices_at_end_step() {
    let mut e = prepared(&[index::ICHORID, index::DRUDGE_SKELETONS], &[], &[]);
    let ichorid = hand_to_graveyard(&mut e, P0, index::ICHORID);
    let skel = hand_to_graveyard(&mut e, P0, index::DRUDGE_SKELETONS);
    e.refresh_offer();
    let turn = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > turn
            && e.state().turn.active == P0
            && matches!(e.pending(), Pending::ChooseCards { .. })
    });
    choose(&mut e, vec![skel]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, skel), Zone::Exile);
    assert_eq!(kit2::zone_of(&e, ichorid), Zone::Battlefield);

    // At end step Ichorid sacrifices itself.
    let next_turn = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > next_turn || matches!(e.pending(), Pending::ChooseCards { .. })
    });
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        choose(&mut e, vec![ichorid]);
        pass_until(&mut e, stack_is_empty);
    }
    assert_eq!(kit2::zone_of(&e, ichorid), Zone::Graveyard);
}

#[test]
fn ichorid_upkeep_intervening_if_fails_if_removed_before_resolution() {
    let mut e = prepared(
        &[index::ICHORID, index::DRUDGE_SKELETONS, index::RAISE_DEAD],
        &[],
        &[],
    );
    let ichorid = hand_to_graveyard(&mut e, P0, index::ICHORID);
    let _skel = hand_to_graveyard(&mut e, P0, index::DRUDGE_SKELETONS);
    e.refresh_offer();
    let turn = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > turn && e.state().turn.active == P0 && !stack_is_empty(e)
    });
    // Move Ichorid out of graveyard before its upkeep trigger resolves -> intervening-if fails!
    e.dev_state_mut(P0)
        .unwrap()
        .move_object(
            ichorid,
            ZoneLocation::Hand(P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, ichorid), Zone::Hand);
}
