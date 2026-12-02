#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn panoptic_mirror_imprints_with_x_and_casts_copy_at_upkeep() {
    let mut e = prepared(&[index::PANOPTIC_MIRROR, index::LIGHTNING_BOLT], &[], &[]);
    cast_from_hand(&mut e, P0, index::PANOPTIC_MIRROR);
    pass_until(&mut e, stack_is_empty);
    let bolt = in_hand(&e, P0, index::LIGHTNING_BOLT).unwrap();
    let mirror = on_battlefield(&e, P0, index::PANOPTIC_MIRROR).unwrap();
    let idx = kit1::offered(&e, mirror)[0];
    kit1::activate_object(&mut e, P0, mirror, idx);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    e.apply(P0, PlayerAction::ChooseNumber(1)).unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    e.apply(P0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    choose(&mut e, vec![bolt]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, bolt), Zone::Exile);

    // Advance to P0's next upkeep and cast copy targeting P1.
    let turn = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > turn
            && e.state().turn.active == P0
            && matches!(e.pending(), Pending::YesNo { player, .. } if *player == P0)
    });
    e.apply(P0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards { .. } | Pending::YesNo { .. }
        )
    });
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        choose(&mut e, vec![bolt]);
    }
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::YesNo { .. } | Pending::ChooseTargets { .. }
        )
    });
    if matches!(e.pending(), Pending::YesNo { .. }) {
        e.apply(P0, PlayerAction::YesNo(true)).unwrap();
    }
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![P1],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::life(&e, P1), 17);
}

#[test]
fn panoptic_mirror_imprint_can_be_declined() {
    let mut e = prepared(&[index::PANOPTIC_MIRROR, index::LIGHTNING_BOLT], &[], &[]);
    cast_from_hand(&mut e, P0, index::PANOPTIC_MIRROR);
    pass_until(&mut e, stack_is_empty);
    let bolt = in_hand(&e, P0, index::LIGHTNING_BOLT).unwrap();
    let mirror = on_battlefield(&e, P0, index::PANOPTIC_MIRROR).unwrap();
    let idx = kit1::offered(&e, mirror)[0];
    kit1::activate_object(&mut e, P0, mirror, idx);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    e.apply(P0, PlayerAction::ChooseNumber(1)).unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    e.apply(P0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, bolt), Zone::Hand);
}
