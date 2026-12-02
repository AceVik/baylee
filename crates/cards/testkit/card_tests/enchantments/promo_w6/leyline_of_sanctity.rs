//! Tests for `Leyline of Sanctity` (`492e0e6c-8c27-4376-938b-f8a8b6205810`).
use super::*;

fn leyline_of_sanctity() -> CardIndex {
    card_index("492e0e6c-8c27-4376-938b-f8a8b6205810")
}

#[test]
fn leyline_of_sanctity_opens_in_play_and_gives_you_hexproof() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(626, plains())
        .battlefield(1, &[mountain()])
        .hand(0, &[leyline_of_sanctity()])
        .hand(1, &[shock()])
        .start();
    keep_mulligans(&mut engine);
    w6_answer_may(&mut engine, p0, true);
    reach_main_phase(&mut engine, p0);

    assert!(on_battlefield(&engine, p0, leyline_of_sanctity()).is_some());

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, shock());
    let Pending::ChooseTargets { player_options, .. } = engine.pending() else {
        panic!("expected ChooseTargets")
    };
    assert!(!player_options.contains(&p0));
    assert!(player_options.contains(&p1));
}
