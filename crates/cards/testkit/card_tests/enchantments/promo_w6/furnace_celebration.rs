//! Tests for `Furnace Celebration` (`af6d6844-c612-4731-86da-59a8fa02956b`).
use super::*;

fn furnace_celebration() -> CardIndex {
    card_index("af6d6844-c612-4731-86da-59a8fa02956b")
}

#[test]
fn furnace_celebration_pays_two_to_deal_two_when_you_sacrifice_another() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(619, mountain())
        .battlefield(
            0,
            &[
                furnace_celebration(),
                seal_of_fire(),
                mountain(),
                mountain(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, seal_of_fire(), 0);
    w6_aim_player(&mut engine, p0, p1);

    // Furnace Celebration triggers off Seal of Fire sacrifice, targeting P1 for 2 more.
    w6_aim_player(&mut engine, p0, p1);
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p1), 16);
}
