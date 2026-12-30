//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn lethe_lake() {
    let plane = card_index("85592710-8637-4726-8b92-552b9be677c0");
    let mut e = game(plane, "", "");
    main_phase(&mut e);
    assert_eq!(yard(&e, P0), 10);
    chaos(&mut e);
    player(&mut e, P1);
    settle(&mut e);
    assert_eq!(yard(&e, P1), 10);
    leave(&mut e);
    next_turn(&mut e);
    assert_eq!(yard(&e, P0), 10);
}
