//! `cards/2001/src/ody/battle_of_wits.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn battle_of_wits() -> CardIndex {
    card_index("9b544415-841d-4038-841b-efb0cede5c24")
}

/// `Battle of Wits` ({3}{U}{U}, Enchantment):
/// Upkeep intervening-if wins the game only when you have 200 or more cards
/// in your library (below 200 does not trigger).
#[test]
fn battle_of_wits_wins_at_upkeep_with_two_hundred_or_more_cards() {
    let p0 = PlayerId::new(0);
    let islands = vec![island(); 200];
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[battle_of_wits()])
        .hand(0, &islands)
        .start();
    keep_mulligans(&mut engine);

    // Turn 1 upkeep: library is below 200 -> game continues to Turn 1 main phase.
    reach_main_phase(&mut engine, p0);
    assert!(library_size(&engine, p0) < 200);
    assert!(!matches!(engine.pending(), Pending::GameOver(_)));

    // Move all 200 Islands from hand onto library top so Turn 2 upkeep sees >= 200 cards.
    while in_hand(&engine, p0, island()).is_some() {
        hand_to_library_top(&mut engine, p0, island());
    }
    assert!(library_size(&engine, p0) >= 200);

    pass_until(&mut engine, |e| matches!(e.pending(), Pending::GameOver(_)));
    let Pending::GameOver(result) = engine.pending().clone() else {
        unreachable!()
    };
    assert_eq!(result.winner, Some(baylee_engine::win::Victor::Player(p0)));
}
