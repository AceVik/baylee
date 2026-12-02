//! Tests for `Quag Sickness` (`c7f2c629-0d3a-4556-951e-6bc5d74fd7bc`).
use super::*;

fn quag_sickness() -> CardIndex {
    card_index("c7f2c629-0d3a-4556-951e-6bc5d74fd7bc")
}

#[test]
fn quag_sickness_shrinks_creature_by_swamps_you_control() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(637, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp()])
        .battlefield(1, &[swamp(), moss_kami()])
        .hand(0, &[quag_sickness(), swamp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let kami = on_battlefield(&engine, p1, moss_kami()).unwrap();
    w6_cast_aura(&mut engine, p0, quag_sickness(), kami);
    assert_eq!(pt(&engine, kami), (2, 2));

    let extra_swamp = in_hand(&engine, p0, swamp()).unwrap();
    engine
        .apply(p0, PlayerAction::PlayLand { card: extra_swamp })
        .unwrap();
    assert_eq!(pt(&engine, kami), (1, 1));
}
