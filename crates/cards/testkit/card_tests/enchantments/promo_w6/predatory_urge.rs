//! Tests for `Predatory Urge` (`f6175cca-0e19-4db8-a175-3369fb650f24`).
use super::*;

fn predatory_urge() -> CardIndex {
    card_index("f6175cca-0e19-4db8-a175-3369fb650f24")
}

#[test]
fn predatory_urge_grants_fight_tap_ability() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(634, forest())
        .battlefield(
            0,
            &[forest(), forest(), forest(), forest(), grizzly_bears()],
        )
        .battlefield(1, &[llanowar_elves()])
        .hand(0, &[predatory_urge()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let elf = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    w6_cast_aura(&mut engine, p0, predatory_urge(), bears);

    w6_activate_granted(&mut engine, p0, bears);
    aim_at(&mut engine, p0, elf);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert_eq!(engine.state().object(bears).unwrap().damage, 1);
}
