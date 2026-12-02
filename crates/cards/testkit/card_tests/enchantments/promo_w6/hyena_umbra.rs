//! Tests for `Hyena Umbra` (`354affb3-1be7-4a9e-91da-2989eb54f62d`).
use super::*;

fn hyena_umbra() -> CardIndex {
    card_index("354affb3-1be7-4a9e-91da-2989eb54f62d")
}

#[test]
fn hyena_umbra_grants_first_strike_and_umbra_armor() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(620, plains())
        .battlefield(0, &[plains(), grizzly_bears()])
        .battlefield(1, &[grizzly_bears(), swamp(), forest(), forest()])
        .hand(0, &[hyena_umbra()])
        .hand(1, &[putrefy()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mine = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let theirs = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    w6_cast_aura(&mut engine, p0, hyena_umbra(), mine);

    assert_eq!(pt(&engine, mine), (3, 3));
    assert!(keywords(&engine, mine).contains(KeywordSet::FIRST_STRIKE));

    attack_with_all(&mut engine, &[mine], p1);
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(theirs, mine)],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
    assert_eq!(engine.state().object(mine).unwrap().damage, 0);

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, putrefy());
    aim_at(&mut engine, p1, mine);
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p0, hyena_umbra()).is_some());
}
