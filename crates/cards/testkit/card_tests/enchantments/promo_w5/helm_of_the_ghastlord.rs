//! Tests for `Helm of the Ghastlord` (`66fa528f-0e3a-450f-9035-1ba5a8a921e6`).
use super::*;

fn helm_of_the_ghastlord() -> CardIndex {
    card_index("66fa528f-0e3a-450f-9035-1ba5a8a921e6")
}

#[test]
fn helm_of_the_ghastlord_grants_color_pt_bonuses() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(527, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                sol_ring(),
                sol_ring(),
                sol_ring(),
                sol_ring(),
                coral_commando(),
                dauthi_marauder(),
                baleful_strix(),
            ],
        )
        .hand(
            0,
            &[
                helm_of_the_ghastlord(),
                helm_of_the_ghastlord(),
                helm_of_the_ghastlord(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let blue_only = on_battlefield(&engine, p0, coral_commando()).unwrap();
    let black_only = on_battlefield(&engine, p0, dauthi_marauder()).unwrap();
    let both = on_battlefield(&engine, p0, baleful_strix()).unwrap();

    tap_all_mana(&mut engine, p0);
    for (target, expected) in [(blue_only, (4, 3)), (black_only, (4, 2)), (both, (3, 3))] {
        cast_with_floating(&mut engine, p0, helm_of_the_ghastlord());
        aim_at(&mut engine, p0, target);
        pass_until(&mut engine, stack_is_empty);
        assert_eq!(pt(&engine, target), expected);
    }
}

#[test]
fn helm_of_the_ghastlord_draws_and_forces_discard_on_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(528, island())
        .battlefield(0, &[island(), island(), swamp(), swamp(), baleful_strix()])
        .hand(0, &[helm_of_the_ghastlord()])
        .hand(1, &[island(), swamp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let strix = on_battlefield(&engine, p0, baleful_strix()).unwrap();
    w5_cast_aura(&mut engine, p0, helm_of_the_ghastlord(), strix);

    let hand_before = hand_count(&engine, p0);
    let opp_before = hand_count(&engine, p1);
    attack_with_all(&mut engine, &[strix], p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected discard prompt")
    };
    assert_eq!(player, p1);
    assert_eq!((min, max), (1, 1));
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p1), 17);
    assert_eq!(hand_count(&engine, p0), hand_before + 1);
    assert_eq!(hand_count(&engine, p1), opp_before - 1);
}
