#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn ill_gotten_gains_exiles_self_before_discard_and_each_player_returns_from_own_graveyard() {
    let mut e = Duel::new(SEED, index::SWAMP)
        .hand(0, &[index::ILL_GOTTEN_GAINS, index::DARK_RITUAL])
        .hand(1, &[index::SHOCK])
        .battlefield(0, &[index::SWAMP, index::SWAMP, index::SWAMP, index::SWAMP])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let igg = in_hand(&e, P0, index::ILL_GOTTEN_GAINS).unwrap();
    let ritual = in_hand(&e, P0, index::DARK_RITUAL).unwrap();
    let shock = in_hand(&e, P1, index::SHOCK).unwrap();
    let p0_extra = e
        .dev_state_mut(P0)
        .unwrap()
        .zones
        .list(ZoneLocation::Library(P0))[0];
    let p1_extra = e
        .dev_state_mut(P1)
        .unwrap()
        .zones
        .list(ZoneLocation::Library(P1))[0];
    e.dev_state_mut(P0)
        .unwrap()
        .move_object(
            p0_extra,
            ZoneLocation::Graveyard(P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    e.dev_state_mut(P1)
        .unwrap()
        .move_object(
            p1_extra,
            ZoneLocation::Graveyard(P1),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    e.refresh_offer();
    cast_from_hand(&mut e, P0, index::ILL_GOTTEN_GAINS);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, P0);
    assert!(
        !options.contains(&igg),
        "Ill-Gotten Gains exiled before choices"
    );
    assert!(options.contains(&ritual));
    choose(&mut e, vec![ritual, p0_extra]);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, P1);
    assert!(options.contains(&shock));
    e.apply(
        P1,
        PlayerAction::ChooseObjects {
            objects: vec![shock],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, igg), Zone::Exile);
    assert_eq!(kit2::zone_of(&e, ritual), Zone::Hand);
    assert_eq!(kit2::zone_of(&e, shock), Zone::Hand);
    assert_eq!(kit2::zone_of(&e, p1_extra), Zone::Graveyard);
}
