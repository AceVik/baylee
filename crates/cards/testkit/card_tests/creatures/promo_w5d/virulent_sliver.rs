#[allow(clippy::wildcard_imports)]
use super::*;

fn virulent_sliver() -> CardIndex {
    card_index("767c896d-4ff6-4cd4-b3a4-80179e84e1cd")
}

fn sidewinder_sliver() -> CardIndex {
    card_index("de8ccd32-f537-4a11-8dc4-e48836a0b139")
}

#[test]
fn virulent_sliver_gives_all_slivers_poisonous_one() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[virulent_sliver(), sidewinder_sliver()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let vir = on_battlefield(&engine, p0, virulent_sliver()).expect("Virulent Sliver out");
    let side = on_battlefield(&engine, p0, sidewinder_sliver()).expect("Sidewinder Sliver out");
    assert_eq!(engine.state().players[1].poison, 0);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(vir, Defender::Player(p1)), (side, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert_eq!(engine.state().players[1].life, 18);
    assert_eq!(engine.state().players[1].poison, 2);
}
