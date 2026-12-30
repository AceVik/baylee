//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn undercity_reaches() {
    let plane = card_index("f3f5a033-d063-4250-9cfe-4c3c1a2725f1");
    let mut e = game(
        plane,
        "Island;Island;Island;Island;Island;Island;Island",
        "Grizzly Bears",
    );
    main_phase(&mut e);
    let bear = perm(&e, P0, "Grizzly Bears");
    attack(&mut e, bear);
    assert_eq!(hand(&e, P0), 8);
    chaos(&mut e);
    settle(&mut e);
    leave(&mut e);
    next_turn(&mut e);
    assert_eq!(hand(&e, P0), 9);
}
