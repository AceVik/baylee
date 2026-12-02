//! Behavioral test for `cards/enchantments/kindred/mv_2/merrow_commerce.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn merrow_commerce() -> CardIndex {
    card_index("a931b609-1486-447b-9479-61a45d64f2ef")
}

#[test]
fn merrow_commerce_untaps_all_merfolk_you_control_at_end_step_and_skips_non_merfolk() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[merrow_commerce(), coral_commando(), grizzly_bears()])
        .battlefield(1, &[coral_commando()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let my_merfolk = on_battlefield(&engine, p0, coral_commando()).unwrap();
    let my_bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let opp_merfolk = on_battlefield(&engine, p1, coral_commando()).unwrap();

    // Tap P1's Merfolk via combat on Turn 2 after tapping P0's attackers on Turn 1.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (my_merfolk, Defender::Player(p1)),
                    (my_bears, Defender::Player(p1)),
                ],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::PostCombatMain
    });
    assert!(is_tapped(&engine, my_merfolk));
    assert!(is_tapped(&engine, my_bears));

    // P1 takes Turn 2 combat with opp_merfolk (which taps) -> advance past P0's Turn 1 end step.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    // Check right at Turn 2 combat: P0's Merfolk already untapped on Turn 1 end step, Bears did not!
    assert!(
        !is_tapped(&engine, my_merfolk),
        "Merrow Commerce untapped your Merfolk at your end step"
    );
    assert!(
        is_tapped(&engine, my_bears),
        "non-Merfolk creature stayed tapped through end step"
    );

    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(opp_merfolk, Defender::Player(p0))],
            },
        )
        .unwrap();
    // On P0's Turn 3, opp_merfolk stays tapped through P1's own end step.
    next_turn_main(&mut engine, p0);
    assert!(
        is_tapped(&engine, opp_merfolk),
        "Merrow Commerce untaps only Merfolk you control, not opponent's"
    );
}
