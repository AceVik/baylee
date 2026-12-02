//! `crates/cards/sets/2020/src/thb/ashiok_sculptor_of_fears.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ashiok_sculptor_of_fears() -> CardIndex {
    card_index("ce79bbd2-edf0-4d5e-9aaf-717ec3960c48")
}

#[test]
fn ashiok_mills_reanimates_and_steals_all_opponent_creatures() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, island())
            .battlefield(0, &[ashiok_sculptor_of_fears()])
            .battlefield(1, &[gray_ogre(), llanowar_elves()])
            .hand(1, &[serra_angel()]),
    );
    let ashiok = on_battlefield(&e, p0, ashiok_sculptor_of_fears()).expect("Ashiok");
    let angel = hand_to_graveyard(&mut e, p1, serra_angel());
    let foe_ogre = on_battlefield(&e, p1, gray_ogre()).expect("foe Ogre");
    let foe_elf = on_battlefield(&e, p1, llanowar_elves()).expect("foe Elf");

    let hand_before = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    let lib0_before = library_size(&e, p0);
    let lib1_before = library_size(&e, p1);
    activate(&mut e, p0, ashiok_sculptor_of_fears(), 0);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, ashiok, CounterKind::Loyalty), 6);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );
    assert_eq!(library_size(&e, p0), lib0_before - 3);
    assert_eq!(library_size(&e, p1), lib1_before - 2);

    set_loyalty(&mut e, p0, ashiok, 6);
    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, ashiok_sculptor_of_fears(), 1);
    choose_targets(&mut e, p0, vec![angel], vec![]);
    pass_until(&mut e, stack_is_empty);
    let revived = e.state().object(angel).expect("reanimated Angel");
    assert_eq!(revived.zone, Zone::Battlefield);
    assert_eq!(revived.controller, p0);

    set_loyalty(&mut e, p0, ashiok, 11);
    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, ashiok_sculptor_of_fears(), 2);
    e.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(foe_ogre).expect("Ogre").controller, p0);
    assert_eq!(e.state().object(foe_elf).expect("Elf").controller, p0);
}
