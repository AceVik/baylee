#[allow(clippy::wildcard_imports)]
use super::*;

fn subterranean_shambler() -> CardIndex {
    card_index("d06be0a6-0d45-4e95-b132-88ce80dd7cb6")
}

#[test]
fn subterranean_shambler_sweeps_nonflyers_on_etb_and_echo_sacrifice() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .battlefield(1, &[llanowar_elves(), grizzly_bears(), storm_crow()])
        .hand(0, &[subterranean_shambler()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, subterranean_shambler());
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, subterranean_shambler()).is_some());
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, p1, storm_crow()).is_some());

    reach_their_main_phase(&mut engine, p1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, subterranean_shambler()).is_some());
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, p1, storm_crow()).is_some());
}
