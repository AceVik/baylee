//! Tests for `Crab Umbra` (`7d3d1c90-a5fb-44ff-a85b-27c037ca6753`).
use super::*;

fn crab_umbra() -> CardIndex {
    card_index("7d3d1c90-a5fb-44ff-a85b-27c037ca6753")
}

#[test]
fn crab_umbra_untaps_enchanted_creature_and_has_umbra_armor() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(608, island())
        .battlefield(
            0,
            &[island(), island(), island(), island(), prodigal_sorcerer()],
        )
        .battlefield(1, &[swamp(), forest(), forest()])
        .hand(0, &[crab_umbra()])
        .hand(1, &[putrefy()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tim = on_battlefield(&engine, p0, prodigal_sorcerer()).unwrap();
    let islands = all_on_battlefield(&engine, p0, island());
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: islands[0] })
        .unwrap();
    cast_with_floating(&mut engine, p0, crab_umbra());
    aim_at(&mut engine, p0, tim);
    pass_until(&mut engine, stack_is_empty);

    activate(&mut engine, p0, prodigal_sorcerer(), 0);
    w6_aim_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 19);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, crab_umbra(), 1);
    pass_until(&mut engine, stack_is_empty);

    activate(&mut engine, p0, prodigal_sorcerer(), 0);
    w6_aim_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 18);

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, putrefy());
    aim_at(&mut engine, p1, tim);
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, prodigal_sorcerer()).is_some());
    assert!(in_graveyard(&engine, p0, crab_umbra()).is_some());
}
