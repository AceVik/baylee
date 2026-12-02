//! Tests for `Stormcaller's Boon` (`28ebe75a-cddd-469b-be8a-286776b83388`).
use super::*;

fn stormcaller_s_boon() -> CardIndex {
    card_index("28ebe75a-cddd-469b-be8a-286776b83388")
}

#[test]
fn stormcaller_s_boon_cascades_and_grants_team_flying_on_sacrifice() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(559, plains())
        .battlefield(
            0,
            &[plains(), plains(), plains(), island(), llanowar_elves()],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[stormcaller_s_boon(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears_top = hand_to_library_top(&mut engine, p0, grizzly_bears());
    cast_from_hand(&mut engine, p0, stormcaller_s_boon());

    assert_eq!(w5_cascade_offer(&mut engine), bears_top);
    w5_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    let my_bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let my_elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();

    activate(&mut engine, p0, stormcaller_s_boon(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, stormcaller_s_boon()).is_some());
    assert!(keywords(&engine, my_bears).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, my_elves).contains(KeywordSet::FLYING));

    let blockers = attack_and_collect_blocks(&mut engine, my_elves, p1);
    assert!(blockers.is_empty());
}
