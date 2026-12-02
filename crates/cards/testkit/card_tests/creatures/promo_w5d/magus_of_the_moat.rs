#[allow(clippy::wildcard_imports)]
use super::*;

fn magus_of_the_moat() -> CardIndex {
    card_index("a035f865-b4db-4b9f-bccc-8572acd2033c")
}

#[test]
fn magus_of_the_moat_forbids_non_flyers_from_attacking_for_both_players() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[magus_of_the_moat(), grizzly_bears(), wind_drake()])
        .battlefield(1, &[grizzly_bears(), storm_crow()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let magus = on_battlefield(&engine, p0, magus_of_the_moat()).expect("Magus out");
    let my_bear = on_battlefield(&engine, p0, grizzly_bears()).expect("P0 Bear out");
    let drake = on_battlefield(&engine, p0, wind_drake()).expect("Wind Drake out");
    let their_bear = on_battlefield(&engine, p1, grizzly_bears()).expect("P1 Bear out");
    let crow = on_battlefield(&engine, p1, storm_crow()).expect("Storm Crow out");

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let Pending::ChooseAttackers { attackers, .. } = engine.pending().clone() else {
        panic!("expected ChooseAttackers");
    };
    assert!(attackers.contains(&drake));
    assert!(!attackers.contains(&my_bear));
    assert!(!attackers.contains(&magus));
    engine
        .apply(p0, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();

    reach_their_main_phase(&mut engine, p1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let Pending::ChooseAttackers { attackers, .. } = engine.pending().clone() else {
        panic!("expected P1 ChooseAttackers");
    };
    assert!(attackers.contains(&crow));
    assert!(!attackers.contains(&their_bear));
}
