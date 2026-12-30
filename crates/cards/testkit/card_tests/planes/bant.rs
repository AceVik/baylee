//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn bant() {
    let plane = card_index("82e67c57-6d7a-44cc-ba63-77ce887ab075");
    let mut e = game(plane, "", "Grizzly Bears");
    main_phase(&mut e);
    let bear = perm(&e, P0, "Grizzly Bears");
    chaos(&mut e);
    target(&mut e, bear);
    settle(&mut e);
    assert!(keywords(&e, bear).contains(KeywordSet::INDESTRUCTIBLE));
    attack(&mut e, bear);
    assert_eq!(life(&e, P1), 17);
    leave(&mut e);
    assert!(keywords(&e, bear).contains(KeywordSet::INDESTRUCTIBLE));
}
