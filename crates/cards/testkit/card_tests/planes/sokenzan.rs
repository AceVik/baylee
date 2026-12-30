//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn sokenzan() {
    let plane = card_index("c09d304a-87d0-4a2a-bcb2-e81341b2dbf2");
    let mut e = game(plane, "Grizzly Bears", "Forest;Forest");
    main_phase(&mut e);
    cast(&mut e, "Grizzly Bears");
    let bear = perm(&e, P0, "Grizzly Bears");
    assert!(keywords(&e, bear).contains(KeywordSet::HASTE));
    attack(&mut e, bear);
    assert!(is_tapped(&e, bear));
    chaos(&mut e);
    settle(&mut e);
    assert!(!is_tapped(&e, bear));
    attack(&mut e, bear);
    assert_eq!(life(&e, P1), 14);
    leave(&mut e);
    assert_eq!(power_of(&e, bear), Some(2));
}
