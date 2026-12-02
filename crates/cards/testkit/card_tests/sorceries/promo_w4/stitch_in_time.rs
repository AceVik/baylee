//! `cards/sorceries/promo_w4/stitch_in_time.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "59b2a90e-542f-4fb0-b290-ac79dc2892a4"
fn stitch_in_time() -> CardIndex {
    card_index("59b2a90e-542f-4fb0-b290-ac79dc2892a4")
}

fn play_stitch_in_time(seed: u64) -> bool {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(seed, island())
        .battlefield(0, &[island(), mountain(), forest()])
        .hand(0, &[stitch_in_time()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, stitch_in_time());
    pass_until(&mut engine, stack_is_empty);

    let flips: Vec<bool> = engine
        .journal()
        .entries()
        .iter()
        .filter_map(|entry| match entry.event {
            GameEvent::CoinFlipped { won, .. } => Some(won),
            _ => None,
        })
        .collect();
    assert_eq!(flips.len(), 1, "Stitch in Time flips exactly one coin");
    let won = flips[0];

    pass_until(&mut engine, |e| {
        e.state().turn.number == 2 && e.state().turn.phase == Phase::FirstMain
    });
    assert_eq!(
        engine.state().turn.active,
        if won { p0 } else { p1 },
        "winning the flip grants P0 an extra turn; losing passes turn 2 to P1"
    );
    won
}

/// `Stitch in Time` (`{1}{U}{R}`): flips a coin and grants you an extra turn
/// after this one if and only if you win the flip.
#[test]
fn stitch_in_time_grants_extra_turn_on_win_and_passes_turn_on_loss() {
    let mut saw_win = false;
    let mut saw_loss = false;
    for seed in 1_u64..64 {
        if play_stitch_in_time(seed) {
            saw_win = true;
        } else {
            saw_loss = true;
        }
        if saw_win && saw_loss {
            break;
        }
    }
    assert!(
        saw_win && saw_loss,
        "exercised both winning and losing flips"
    );
}
