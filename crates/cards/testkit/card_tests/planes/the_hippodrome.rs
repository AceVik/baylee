//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn the_hippodrome() {
    let plane = card_index("cde8d8c4-5e2b-452f-b3e9-bb9f2e745ec9");
    let mut e = game(plane, "", "Grizzly Bears;1:Grizzly Bears");
    main_phase(&mut e);
    let victim = perm(&e, P1, "Grizzly Bears");
    let survivor = perm(&e, P0, "Grizzly Bears");
    assert_eq!(power_of(&e, victim), Some(-3));
    chaos(&mut e);
    target(&mut e, victim);
    settle(&mut e);
    assert_eq!(yard(&e, P1), 1);
    leave(&mut e);
    assert_eq!(power_of(&e, survivor), Some(2));
}
