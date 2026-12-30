//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn turri_island() {
    let plane = card_index("1300b5e7-d741-4723-bb15-dabd04cb0c11");
    let mut e = game(
        plane,
        "Centaur Courser;Grizzly Bears;Island;Gray Ogre",
        "Forest",
    );
    main_phase(&mut e);
    cast(&mut e, "Centaur Courser");
    for name in ["Grizzly Bears", "Island", "Gray Ogre"] {
        hand_to_library_top(&mut e, P0, named(name));
    }
    chaos(&mut e);
    settle(&mut e);
    for name in ["Grizzly Bears", "Gray Ogre"] {
        assert!(in_hand(&e, P0, named(name)).is_some());
    }
    assert_eq!(yard(&e, P0), 1);
    leave(&mut e);
}
