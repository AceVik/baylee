//! Tests for `Drake Umbra` (`2b143ef1-afbb-499c-9189-1009105b406b`).
use super::*;

fn drake_umbra() -> CardIndex {
    card_index("2b143ef1-afbb-499c-9189-1009105b406b")
}

#[test]
fn drake_umbra_grants_stats_flying_and_umbra_armor() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(613, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                grizzly_bears(),
            ],
        )
        .battlefield(1, &[swamp(), forest(), forest()])
        .hand(0, &[drake_umbra()])
        .hand(1, &[putrefy()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    w6_cast_aura(&mut engine, p0, drake_umbra(), bears);
    assert_eq!(pt(&engine, bears), (5, 5));
    assert!(keywords(&engine, bears).contains(KeywordSet::FLYING));

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, putrefy());
    aim_at(&mut engine, p1, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p0, drake_umbra()).is_some());
    assert!(!keywords(&engine, bears).contains(KeywordSet::FLYING));
}
