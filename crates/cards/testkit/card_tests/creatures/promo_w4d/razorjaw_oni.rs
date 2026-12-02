#[allow(clippy::wildcard_imports)]
use super::*;

fn razorjaw_oni() -> CardIndex {
    card_index("ed8bc0f2-5a65-4eb4-bf88-3642a55b6889")
}

fn ashen_skin_zubera() -> CardIndex {
    card_index("af9dc302-0345-402f-8e6b-e9706da14bca")
}

#[test]
fn razorjaw_oni_prevents_black_creatures_from_blocking() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[razorjaw_oni()])
        .battlefield(1, &[ashen_skin_zubera(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let oni = on_battlefield(&engine, p0, razorjaw_oni()).expect("Razorjaw Oni out");
    let black_creature = on_battlefield(&engine, p1, ashen_skin_zubera()).expect("Zubera out");
    let green_bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");
    assert_eq!(pt(&engine, oni), (4, 5));

    let offered = attack_and_collect_blocks(&mut engine, oni, p1);
    assert!(
        !offered.iter().any(|b| b.blocker == black_creature),
        "black creature cannot block: {offered:?}"
    );
    assert!(
        offered.iter().any(|b| b.blocker == green_bear),
        "nonblack creature can still block: {offered:?}"
    );

    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[1].life, 16);
}
