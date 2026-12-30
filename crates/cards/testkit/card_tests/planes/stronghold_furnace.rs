//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn stronghold_furnace() {
    let plane = card_index("ff76b576-8ad3-44f9-8043-80003a078e84");
    let mut e = game(plane, "", "");
    main_phase(&mut e);
    chaos(&mut e);
    player(&mut e, P1);
    settle(&mut e);
    assert_eq!(life(&e, P1), 18);
    leave(&mut e);
}
