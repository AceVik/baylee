//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn panopticon() {
    let plane = card_index("cd8ce6f1-9753-40a7-a625-5ed63c15c29e");
    let mut e = game(plane, "", "");
    main_phase(&mut e);
    fire(&mut e, Trigger::PlaneswalkedTo);
    settle(&mut e);
    assert_eq!(hand(&e, P0), 1);
    chaos(&mut e);
    settle(&mut e);
    assert_eq!(hand(&e, P0), 2);
    next_turn(&mut e);
    assert_eq!(hand(&e, P0), 4);
    leave(&mut e);
    next_turn(&mut e);
    assert_eq!(hand(&e, P0), 5);
}
