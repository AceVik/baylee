//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn izzet_steam_maze() {
    let plane = card_index("e5f8b2bb-e9bb-4a0a-aa88-7fa0299f52a9");
    let mut e = game(plane, "Divination", "Island");
    main_phase(&mut e);
    chaos(&mut e);
    settle(&mut e);
    cast(&mut e, "Divination");
    assert_eq!((hand(&e, P0), yard(&e, P0)), (4, 1));
    leave(&mut e);
}
