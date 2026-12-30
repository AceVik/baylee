//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn naar_isle() {
    let plane = card_index("3e0bcf65-1eaf-440f-a59b-0b11e1106135");
    let mut e = game(plane, "", "");
    main_phase(&mut e);
    assert_eq!(life(&e, P0), 19);
    chaos(&mut e);
    player(&mut e, P1);
    settle(&mut e);
    assert_eq!(life(&e, P1), 17);
    next_turn(&mut e);
    assert_eq!(life(&e, P0), 17);
    leave(&mut e);
}
