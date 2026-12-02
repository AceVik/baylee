//! Tests for `Leyline of Anticipation` (`9dc65ffe-17fc-4280-b4bd-78073ac7e12b`).
use super::*;

fn leyline_of_anticipation() -> CardIndex {
    card_index("9dc65ffe-17fc-4280-b4bd-78073ac7e12b")
}

#[test]
fn leyline_of_anticipation_opens_in_play_and_grants_flash() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(625, forest())
        .battlefield(0, &[forest(), forest()])
        .hand(0, &[leyline_of_anticipation(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    w6_answer_may(&mut engine, p0, true);
    reach_main_phase(&mut engine, p0);

    assert!(on_battlefield(&engine, p0, leyline_of_anticipation()).is_some());

    // Cast Grizzly Bears as though it had flash during P1's main phase.
    reach_their_main_phase(&mut engine, p1);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p0, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
}
