use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

#[test]
fn flash_in_response_to_a_search_and_draw_only_for_the_opponents_own_search() {
    let card = card_index("08b13e1f-27ca-40a8-b5ed-88ac933d24bf");
    let mut e = kit::game_now(SEED, &[], &[], &[rampant_growth()], &[card]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    kit::float(&mut e, P1, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, rampant_growth());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::Priority { player: P1, .. })
    });
    cast_with_floating(&mut e, P1, card);
    let life = kit::life(&e, P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), life + 1);
    assert_eq!(draw_kit::hand(&e, P1).len(), 1);
}
