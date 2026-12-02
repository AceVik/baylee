#[allow(clippy::wildcard_imports)]
use super::*;

fn mask_of_intolerance() -> CardIndex {
    card_index("990d4798-3f59-462d-952c-777da5af1c41")
}

#[test]
fn mask_of_intolerance_checks_distinct_basic_land_types_per_active_player() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[mask_of_intolerance(), plains(), island(), swamp(), swamp()],
        )
        .hand(0, &[mountain()])
        .battlefield(1, &[plains(), island(), swamp(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // P1 upkeep: 4 distinct basic land types -> 3 damage (20 -> 17).
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(legends_kit::life(&engine, p1), 17);

    // P0 upkeep: 4 lands (Plains, Island, Swamp, Swamp) = only 3 distinct types -> 0 damage.
    assert!(walk_to_own_main(&mut engine, p0));
    assert_eq!(legends_kit::life(&engine, p0), 20);

    // Playing Mountain gives P0 4 distinct basic land types; both players now take 3 on upkeep.
    let _ = play_land(&mut engine, p0, mountain());
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(legends_kit::life(&engine, p1), 14);
    assert!(walk_to_own_main(&mut engine, p0));
    assert_eq!(legends_kit::life(&engine, p0), 17);
}

#[test]
fn mask_of_intolerance_intervening_if_checks_land_types_again_on_resolution() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[living_plane(), mox_ruby()])
        .hand(0, &[lightning_bolt()])
        .battlefield(
            1,
            &[mask_of_intolerance(), plains(), island(), swamp(), mountain()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_mountain = on_battlefield(&engine, p1, mountain()).unwrap();
    let ruby = on_battlefield(&engine, p0, mox_ruby()).unwrap();

    // Wait until P1's upkeep trigger is on the stack and P0 gets priority to respond.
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
    let _ = aim_at(&mut engine, p0, p1_mountain);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, mountain()).is_some());
    assert_eq!(
        legends_kit::life(&engine, p1),
        20,
        "intervening-if sees only 3 basic land types on resolution and deals 0 damage"
    );
}
