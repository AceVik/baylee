//! Tests for `Cast Through Time` (`0a911cb2-caae-4378-bf09-1c5b0751dd35`).
use super::*;

fn cast_through_time() -> CardIndex {
    card_index("0a911cb2-caae-4378-bf09-1c5b0751dd35")
}

#[test]
fn cast_through_time_gives_rebound_to_instants_from_hand() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(606, island())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[cast_through_time(), mountain()])
        .hand(0, &[shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, shock());
    w6_aim_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p1), 18);
    assert!(w6_in_exile(&engine, p0, shock()).is_some());

    // At next upkeep, cast Shock from exile without paying its mana cost.
    accept_free_cast(&mut engine, p0);
    w6_aim_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 16);
    assert!(in_graveyard(&engine, p0, shock()).is_some());
}
