//! `crates/cards/sets/2007/src/lrw/faultgrinder.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn faultgrinder() -> CardIndex {
    card_index("4aa34391-d532-48e5-a125-2619d04f27ff")
}

#[test]
fn faultgrinder_evoke_destroys_target_land_and_sacrifices_self() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(1, &[mountain()])
            .hand(0, &[faultgrinder()]),
    );
    let land = on_battlefield(&e, p1, mountain()).expect("opp Mountain");
    float_all_mana(&mut e, p0, 5);
    cast_with_floating(&mut e, p0, faultgrinder());
    let evoke = choose_cast_kind(&e, CastModeKind::Alternative(0));
    e.apply(p0, PlayerAction::ChooseMode(evoke)).unwrap();

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![land], vec![]);
    pass_until(&mut e, stack_is_empty);

    assert!(on_battlefield(&e, p0, faultgrinder()).is_none());
    assert_eq!(
        e.state().object(land).expect("destroyed land").zone,
        Zone::Graveyard
    );
}
