#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn merieke_destroys_stolen_creature_without_regeneration_when_untapped_or_leaving() {
    // 1) Untap triggers a single non-regenerable destroy.
    let mut e = prepared(
        &[index::TWIDDLE],
        &[index::MERIEKE_RI_BERIT],
        &[index::DRUDGE_SKELETONS],
    );
    let merieke = on_battlefield(&e, P0, index::MERIEKE_RI_BERIT).unwrap();
    let skel = on_battlefield(&e, P1, index::DRUDGE_SKELETONS).unwrap();
    let idx = kit1::offered(&e, merieke)[0];
    kit1::activate_object(&mut e, P0, merieke, idx);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![skel],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit1::controller_of(&e, skel), P0);

    // P0 activates Drudge Skeletons regen shield first, then untaps Merieke with Twiddle.
    let skel_regen = kit1::offered(&e, skel)[0];
    kit1::activate_object(&mut e, P0, skel, skel_regen);
    pass_until(&mut e, stack_is_empty);
    cast_from_hand(&mut e, P0, index::TWIDDLE);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![merieke],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    e.apply(P0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, skel), Zone::Graveyard);

    // 2) Merieke leaving the battlefield also triggers destroy once.
    let mut e2 = prepared(
        &[index::LIGHTNING_BOLT],
        &[index::MERIEKE_RI_BERIT],
        &[index::HILL_GIANT],
    );
    let m2 = on_battlefield(&e2, P0, index::MERIEKE_RI_BERIT).unwrap();
    let giant = on_battlefield(&e2, P1, index::HILL_GIANT).unwrap();
    let i2 = kit1::offered(&e2, m2)[0];
    kit1::activate_object(&mut e2, P0, m2, i2);
    e2.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![giant],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e2, stack_is_empty);
    cast_from_hand(&mut e2, P0, index::LIGHTNING_BOLT);
    e2.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![m2],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e2, stack_is_empty);
    assert_eq!(kit2::zone_of(&e2, m2), Zone::Graveyard);
    assert_eq!(kit2::zone_of(&e2, giant), Zone::Graveyard);
}
