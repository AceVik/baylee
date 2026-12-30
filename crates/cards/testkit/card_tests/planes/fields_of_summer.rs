//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn fields_of_summer() {
    let plane = card_index("81a0d96a-7ac8-4947-8779-2102c9b33d38");
    let mut e = game(plane, "Sol Ring;Grizzly Bears", "Forest;Forest;Forest");
    main_phase(&mut e);
    cast(&mut e, "Sol Ring");
    assert_eq!(life(&e, P0), 22);
    chaos(&mut e);
    settle(&mut e);
    assert_eq!(life(&e, P0), 32);
    leave(&mut e);
    cast(&mut e, "Grizzly Bears");
    assert_eq!(life(&e, P0), 32);
}
