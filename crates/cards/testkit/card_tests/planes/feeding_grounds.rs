//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn feeding_grounds() {
    let plane = card_index("b1eff630-b56c-48a5-ac21-836a60157b35");
    let mut e = game(plane, "Grizzly Bears;Gray Ogre", "Forest;Mountain;Mountain");
    main_phase(&mut e);
    cast(&mut e, "Grizzly Bears");
    cast(&mut e, "Gray Ogre");
    let ogre = perm(&e, P0, "Gray Ogre");
    chaos(&mut e);
    target(&mut e, ogre);
    settle(&mut e);
    assert_eq!(counters_on(&e, ogre, CounterKind::P1P1), 3);
    leave(&mut e);
    assert_eq!(power_of(&e, ogre), Some(5));
}
