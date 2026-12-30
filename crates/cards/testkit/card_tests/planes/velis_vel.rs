//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn velis_vel() {
    let plane = card_index("1c4e174e-19fb-4c0a-b762-ef6d927392c9");
    let mut e = game(plane, "", "Grizzly Bears;Gray Ogre;1:Runeclaw Bear");
    main_phase(&mut e);
    let bear = perm(&e, P0, "Grizzly Bears");
    let ogre = perm(&e, P0, "Gray Ogre");
    assert_eq!(power_of(&e, bear), Some(3));
    assert_eq!(power_of(&e, ogre), Some(2));
    chaos(&mut e);
    target(&mut e, ogre);
    settle(&mut e);
    for id in [bear, ogre] {
        assert_eq!(power_of(&e, id), Some(4));
    }
    leave(&mut e);
    assert_eq!(power_of(&e, bear), Some(2));
}
