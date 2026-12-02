#[allow(clippy::wildcard_imports)]
use super::*;

fn sangrophage() -> CardIndex {
    card_index("5d03e6a7-81ea-47d3-add7-8dfdbbfec6d3")
}

#[test]
fn sangrophage_taps_at_upkeep_unless_controller_pays_two_life() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    for pay in [true, false] {
        let mut engine = Duel::new(SEED, swamp())
            .battlefield(0, &[sangrophage()])
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, p0);

        let phage = on_battlefield(&engine, p0, sangrophage()).expect("Sangrophage out");
        assert_eq!(pt(&engine, phage), (3, 3));
        assert!(!is_tapped(&engine, phage));

        reach_their_main_phase(&mut engine, p1);
        pass_until(&mut engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
        });
        engine.apply(p0, PlayerAction::YesNo(pay)).unwrap();
        pass_until(&mut engine, stack_is_empty);

        assert_eq!(is_tapped(&engine, phage), !pay);
        assert_eq!(engine.state().players[0].life, if pay { 18 } else { 20 });
    }
}
