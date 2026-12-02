#[allow(clippy::wildcard_imports)]
use super::*;

fn myr_servitor() -> CardIndex {
    card_index("b6a50858-a013-4703-a9d7-5b69ef9bd9ae")
}

#[test]
fn myr_servitor_returns_all_graveyard_servitors_for_each_player() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[myr_servitor()])
        .hand(0, &[myr_servitor()])
        .hand(1, &[myr_servitor()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let _ = hand_to_graveyard(&mut engine, p0, myr_servitor());
    let _ = hand_to_graveyard(&mut engine, p1, myr_servitor());

    assert!(walk_to_own_main(&mut engine, p0));
    assert_eq!(all_on_battlefield(&engine, p0, myr_servitor()).len(), 2);
    assert_eq!(
        all_on_battlefield(&engine, p1, myr_servitor()).len(),
        1,
        "each player returns their own Myr Servitors under their control"
    );
    assert!(in_graveyard(&engine, p0, myr_servitor()).is_none());
    assert!(in_graveyard(&engine, p1, myr_servitor()).is_none());
}

#[test]
fn myr_servitor_intervening_if_aborts_if_source_leaves_before_resolution() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[mox_ruby()])
        .hand(0, &[lightning_bolt()])
        .battlefield(1, &[myr_servitor()])
        .hand(1, &[myr_servitor()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let _ = hand_to_graveyard(&mut engine, p1, myr_servitor());
    let bf_servitor = on_battlefield(&engine, p1, myr_servitor()).unwrap();
    let ruby = on_battlefield(&engine, p0, mox_ruby()).unwrap();

    pass_until(&mut engine, |e| {
        e.state().turn.active == p1
            && e.state().turn.step == Step::Upkeep
            && !stack_is_empty(e)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == p0)
    });

    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: ruby })
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    let _ = aim_at(&mut engine, p0, bf_servitor);
    pass_until(&mut engine, stack_is_empty);

    assert!(
        all_on_battlefield(&engine, p1, myr_servitor()).is_empty(),
        "killing the triggering Myr Servitor before resolution cancels returning any Servitor"
    );
    assert_eq!(engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(), 2);
}
