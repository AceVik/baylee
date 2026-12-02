//! `Dragonscale Boon` — `{3}{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dragonscale_boon() -> CardIndex {
    card_index("629b3aee-b8fd-495a-a988-815a0aaf3e82")
}

/// Oracle: "Put two +1/+1 counters on target creature and untap it."
#[test]
fn dragonscale_boon_adds_two_counters_permanently_and_untaps_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[dragonscale_boon()])
        .battlefield(
            0,
            &[forest(), forest(), forest(), forest(), index::GRIZZLY_BEARS],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    partials_w1b_kit::declare_attack(&mut engine, &[bears], p1);
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == p0)
    });
    assert!(is_tapped(&engine, bears));

    cast_from_hand(&mut engine, p0, dragonscale_boon());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(!is_tapped(&engine, bears));
    assert_eq!(pt(&engine, bears), (4, 4));
    assert_eq!(
        engine
            .state()
            .object(bears)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        2
    );

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (4, 4));
}
