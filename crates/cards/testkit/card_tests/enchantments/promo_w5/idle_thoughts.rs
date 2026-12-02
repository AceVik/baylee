//! Tests for `Idle Thoughts` (`a2a40a19-8704-42fe-b9a6-5ae37c110303`).
use super::*;

fn idle_thoughts() -> CardIndex {
    card_index("a2a40a19-8704-42fe-b9a6-5ae37c110303")
}

#[test]
fn idle_thoughts_draws_only_with_empty_hand() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(530, island())
        .battlefield(
            0,
            &[idle_thoughts(), island(), island(), island(), island()],
        )
        .hand(0, &[island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Non-empty hand: activation resolves with no card drawn.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, idle_thoughts(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(hand_count(&engine, p0), 1);

    // Empty hand: draws 1 card.
    let card_in_hand = in_hand(&engine, p0, island()).unwrap();
    engine
        .apply(p0, PlayerAction::PlayLand { card: card_in_hand })
        .unwrap();
    assert_eq!(hand_count(&engine, p0), 0);

    activate(&mut engine, p0, idle_thoughts(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(hand_count(&engine, p0), 1);
}
