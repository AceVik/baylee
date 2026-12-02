//! Tests for `Mire Blight` (`fcfbe3b8-a955-45d8-9329-3af565a3b53c`).
use super::*;

fn mire_blight() -> CardIndex {
    card_index("fcfbe3b8-a955-45d8-9329-3af565a3b53c")
}

#[test]
fn mire_blight_destroys_enchanted_creature_when_dealt_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(633, swamp())
        .battlefield(0, &[swamp(), mountain()])
        .battlefield(1, &[moss_kami()])
        .hand(0, &[mire_blight(), shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let kami = on_battlefield(&engine, p1, moss_kami()).unwrap();
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, mire_blight());
    aim_at(&mut engine, p0, kami);
    pass_until(&mut engine, stack_is_empty);

    cast_with_floating(&mut engine, p0, shock());
    aim_at(&mut engine, p0, kami);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, moss_kami()).is_some());
    assert!(in_graveyard(&engine, p0, mire_blight()).is_some());
}
