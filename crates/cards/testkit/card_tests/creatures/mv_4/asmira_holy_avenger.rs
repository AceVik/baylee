//! `cards/creatures/mv_4/asmira_holy_avenger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{GRIZZLY_BEARS, LIGHTNING_BOLT};

fn asmira_holy_avenger() -> CardIndex {
    card_index("a0397f06-d557-4c9f-af89-238ab38ada3e")
}

/// Asmira flies and grows at the end step after your creature dies.
#[test]
fn asmira_holy_avenger_is_a_flyer_and_grows_at_the_end_step() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[LIGHTNING_BOLT])
        .battlefield(0, &[asmira_holy_avenger(), GRIZZLY_BEARS, mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    let asmira = on_battlefield(&engine, p0, asmira_holy_avenger()).unwrap();
    let bear = on_battlefield(&engine, p0, GRIZZLY_BEARS).unwrap();
    assert!(keywords(&engine, asmira).contains(baylee_cards_dsl::KeywordSet::FLYING));
    assert_eq!(pt(&engine, asmira), (2, 3));
    // One of p0's own creatures goes to p0's graveyard.
    cast_from_hand(&mut engine, p0, LIGHTNING_BOLT);
    aim_at(&mut engine, p0, bear);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(bear).unwrap().zone, Zone::Graveyard);
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(
        engine
            .state()
            .object(asmira)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1,
        "one creature went to Asmira's controller's graveyard"
    );
    assert_eq!(pt(&engine, asmira), (3, 4));
}
