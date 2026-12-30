//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn the_dark_barony() {
    let plane = card_index("5503c308-560d-4d5f-a86a-4b06d9947ddc");
    let mut e = game(plane, "1:Forest", "");
    main_phase(&mut e);
    let land = in_hand(&e, P1, forest()).unwrap();
    chaos(&mut e);
    pass_until(&mut e, |e| {
        !matches!(e.pending(), Pending::Priority { .. }) || hand(e, P1) == 0
    });
    if hand(&e, P1) > 0 {
        choose(&mut e, land);
    }
    settle(&mut e);
    assert_eq!((yard(&e, P1), life(&e, P1)), (1, 19));
    leave(&mut e);
}
