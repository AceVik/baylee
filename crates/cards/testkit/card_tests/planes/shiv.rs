//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn shiv() {
    let plane = card_index("70edae19-e278-401d-9772-508bd66320a6");
    let mut e = game(plane, "", "Grizzly Bears;Mountain");
    main_phase(&mut e);
    let bear = perm(&e, P0, "Grizzly Bears");
    tap_all_mana(&mut e, P0);
    grant(&mut e, bear);
    settle(&mut e);
    assert_eq!(power_of(&e, bear), Some(3));
    chaos(&mut e);
    settle(&mut e);
    let dragon = tokens_of(&e, P0)[0];
    assert_eq!(power_of(&e, dragon), Some(5));
    assert!(keywords(&e, dragon).contains(KeywordSet::FLYING));
    leave(&mut e);
    next_turn(&mut e);
    assert_eq!(power_of(&e, bear), Some(2));
}
