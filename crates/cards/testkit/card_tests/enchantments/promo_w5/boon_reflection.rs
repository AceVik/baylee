//! Tests for `Boon Reflection` (`b86d3142-568a-4eea-b1ae-5fcfc1453533`).
use super::*;

fn boon_reflection() -> CardIndex {
    card_index("b86d3142-568a-4eea-b1ae-5fcfc1453533")
}

#[test]
fn boon_reflection_doubles_life_gain_for_controller_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(510, plains())
        .battlefield(0, &[boon_reflection(), mountain(), plains()])
        .battlefield(1, &[mountain(), plains()])
        .hand(0, &[lightning_helix()])
        .hand(1, &[lightning_helix()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, lightning_helix());
    w5_aim_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 26);
    assert_eq!(life_of(&engine, p1), 17);

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, lightning_helix());
    w5_aim_player(&mut engine, p1, p0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 20);
    assert_eq!(life_of(&engine, p0), 23);
}
