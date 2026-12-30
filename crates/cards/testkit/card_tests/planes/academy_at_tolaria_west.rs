//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn academy_at_tolaria_west() {
    let plane = card_index("15b979de-c8ee-4664-9ca7-6c4eb3346967");
    let mut e = game(plane, "Island;Swamp", "");
    main_phase(&mut e);
    chaos(&mut e);
    settle(&mut e);
    assert_eq!((hand(&e, P0), yard(&e, P0)), (0, 2));
    pass_until(&mut e, |e| hand(e, P0) == 7);
    leave(&mut e);
}
