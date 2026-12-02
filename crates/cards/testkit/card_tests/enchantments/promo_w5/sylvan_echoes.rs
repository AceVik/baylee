//! Tests for `Sylvan Echoes` (`6d19e2bb-2e5f-4e55-bb86-de01ea35263d`).
use super::*;

fn sylvan_echoes() -> CardIndex {
    card_index("6d19e2bb-2e5f-4e55-bb86-de01ea35263d")
}

#[test]
fn sylvan_echoes_draws_when_winning_a_clash() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(552, forest())
        .battlefield(0, &[sylvan_echoes(), mountain(), mountain()])
        .battlefield(1, &[wall_of_swords()])
        .hand(0, &[lash_out(), moss_kami()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wall = on_battlefield(&engine, p1, wall_of_swords()).unwrap();
    let top_win = hand_to_library_top(&mut engine, p0, moss_kami());
    let hand_before = hand_count(&engine, p0);

    cast_from_hand(&mut engine, p0, lash_out());
    aim_at(&mut engine, p0, wall);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p1, PlayerAction::YesNo(false)).unwrap();

    w5_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p1), 17);
    assert_eq!(hand_count(&engine, p0), hand_before);
    assert!(in_hand(&engine, p0, moss_kami()).is_some_and(|id| id == top_win));
}

#[test]
fn sylvan_echoes_does_not_trigger_on_clash_tie() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(553, forest())
        .battlefield(0, &[sylvan_echoes(), mountain(), mountain()])
        .battlefield(1, &[wall_of_swords()])
        .hand(0, &[lash_out()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wall = on_battlefield(&engine, p1, wall_of_swords()).unwrap();
    let hand_before = hand_count(&engine, p0);

    cast_from_hand(&mut engine, p0, lash_out());
    aim_at(&mut engine, p0, wall);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p1, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p1), 20);
    assert_eq!(hand_count(&engine, p0), hand_before - 1);
}
