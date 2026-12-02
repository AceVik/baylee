#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn reborn_hero_returns_under_death_controllers_control() {
    let mut e = prepared(&[index::DARK_BANISHING], &[index::REBORN_HERO], &[]);
    let hero = on_battlefield(&e, P0, index::REBORN_HERO).unwrap();
    e.dev_state_mut(P0).unwrap().object_mut(hero).unwrap().owner = P1;
    seed_graveyard(&mut e, P0, 7);
    e.sync_static_effects_for_tests();
    e.state.refresh_characteristics();
    e.refresh_offer();
    cast_from_hand(&mut e, P0, index::DARK_BANISHING);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![hero],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    let Pending::YesNo { player, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert_eq!(player, P0);
    e.apply(P0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, hero), Zone::Battlefield);
    assert_eq!(
        kit1::controller_of(&e, hero),
        P0,
        "must return under trigger controller's control, not owner's"
    );
}

#[test]
fn reborn_hero_declining_cost_leaves_it_in_owners_graveyard() {
    let mut e = prepared(&[index::DARK_BANISHING], &[index::REBORN_HERO], &[]);
    let hero = on_battlefield(&e, P0, index::REBORN_HERO).unwrap();
    e.dev_state_mut(P0).unwrap().object_mut(hero).unwrap().owner = P1;
    seed_graveyard(&mut e, P0, 7);
    e.sync_static_effects_for_tests();
    e.state.refresh_characteristics();
    e.refresh_offer();
    cast_from_hand(&mut e, P0, index::DARK_BANISHING);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![hero],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    e.apply(P0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, hero), Zone::Graveyard);
    assert_eq!(kit1::owner_of(&e, hero), P1);
}
