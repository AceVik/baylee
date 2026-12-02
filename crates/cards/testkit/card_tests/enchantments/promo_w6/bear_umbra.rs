//! Tests for `Bear Umbra` (`44661108-d72f-4d02-9303-7e4b0ecf7e9c`).
use super::*;

fn bear_umbra() -> CardIndex {
    card_index("44661108-d72f-4d02-9303-7e4b0ecf7e9c")
}

#[test]
fn bear_umbra_buffs_untaps_all_lands_on_attack_and_has_umbra_armor() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(602, forest())
        .battlefield(
            0,
            &[forest(), forest(), forest(), forest(), grizzly_bears()],
        )
        .battlefield(1, &[swamp(), forest(), forest()])
        .hand(0, &[bear_umbra()])
        .hand(1, &[putrefy()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    w6_cast_aura(&mut engine, p0, bear_umbra(), bears);
    assert_eq!(pt(&engine, bears), (4, 4));
    let lands = all_on_battlefield(&engine, p0, forest());
    assert!(lands.iter().all(|id| {
        engine
            .state()
            .object(*id)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    }));

    attack_with_all(&mut engine, &[bears], p1);
    assert!(lands.iter().all(|id| {
        !engine
            .state()
            .object(*id)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    }));
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 16);

    // Putrefy destroys Bear Umbra instead via umbra armor.
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, putrefy());
    aim_at(&mut engine, p1, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p0, bear_umbra()).is_some());
    assert_eq!(pt(&engine, bears), (2, 2));
}
