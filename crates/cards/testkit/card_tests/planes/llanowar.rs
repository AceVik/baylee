//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn llanowar() {
    let plane = card_index("11b3fcb2-0b66-4d8b-8e66-a21a5da1c1f5");
    let mut e = game(plane, "", "Grizzly Bears");
    main_phase(&mut e);
    let bear = perm(&e, P0, "Grizzly Bears");
    grant(&mut e, bear);
    assert!(is_tapped(&e, bear));
    assert_eq!(e.state.players[0].mana_pool.available(ManaColor::Green), 2);
    chaos(&mut e);
    settle(&mut e);
    assert!(!is_tapped(&e, bear));
    leave(&mut e);
    assert_eq!(tap_all_mana(&mut e, P0), 0);
}
