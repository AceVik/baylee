//! Tests for `Spider Umbra` (`f32aaa81-96bd-4213-b0b8-8c021f3cea57`).
use super::*;

fn spider_umbra() -> CardIndex {
    card_index("f32aaa81-96bd-4213-b0b8-8c021f3cea57")
}

#[test]
fn spider_umbra_grants_reach_one_one_and_umbra_armor() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(645, forest())
        .battlefield(0, &[forest(), grizzly_bears()])
        .battlefield(1, &[serra_angel(), swamp(), forest(), forest()])
        .hand(0, &[spider_umbra()])
        .hand(1, &[putrefy()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let angel = on_battlefield(&engine, p1, serra_angel()).unwrap();
    w6_cast_aura(&mut engine, p0, spider_umbra(), bears);
    assert_eq!(pt(&engine, bears), (3, 3));
    assert!(keywords(&engine, bears).contains(KeywordSet::REACH));

    // P1 attacks on Turn 2 with flying Serra Angel -> Reach Bears can block!
    w6_advance_to_turn_main(&mut engine, 2, p1);
    let blockers = attack_and_collect_blocks(&mut engine, angel, p0);
    assert!(blockers.iter().any(|b| b.blocker == bears));
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    cast_from_hand(&mut engine, p1, putrefy());
    aim_at(&mut engine, p1, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p0, spider_umbra()).is_some());
}
