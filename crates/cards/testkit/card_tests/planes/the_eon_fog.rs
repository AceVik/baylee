//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn the_eon_fog() {
    let plane = card_index("a04d05ed-1b9b-4407-8780-c75c102a94dd");
    let mut e = game(plane, "", "Forest");
    main_phase(&mut e);
    let land = perm(&e, P0, "Forest");
    tap_all_mana(&mut e, P0);
    next_turn(&mut e);
    assert!(tapped(&e, land));
    chaos(&mut e);
    settle(&mut e);
    assert!(!tapped(&e, land));
    tap_all_mana(&mut e, P0);
    leave(&mut e);
    next_turn(&mut e);
    assert!(!tapped(&e, land));
}
