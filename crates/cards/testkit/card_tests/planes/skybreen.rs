//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn both_library_tops_limit_casting_until_the_plane_leaves() {
    let plane = card_index("61006acf-de38-420b-ab7a-685fbd64141c");
    let mut e = game(
        plane,
        "Grizzly Bears;Divination;Divination;Sol Ring;Island;1:Gray Ogre;1:Plains;1:Mountain",
        "Island;Island;Forest",
    );
    main_phase(&mut e);
    for p in [P0, P1] {
        assert!(e.state.library_top_revealed(p));
    }
    hand_to_library_top(&mut e, P0, island());
    hand_to_library_top(&mut e, P1, named("Gray Ogre"));
    tap_all_mana(&mut e, P0);
    let bear = in_hand(&e, P0, named("Grizzly Bears")).unwrap();
    let ring = in_hand(&e, P0, sol_ring()).unwrap();
    assert!(!priority_offer(&e).castable.contains(&bear));
    assert!(priority_offer(&e).castable.contains(&ring));
    let sorcery = hand_to_library_top(&mut e, P0, named("Divination"));
    let other = in_hand(&e, P0, named("Divination")).unwrap();
    e.refresh_offer();
    assert!(!priority_offer(&e).castable.contains(&bear));
    assert_ne!(sorcery, other);
    assert!(!priority_offer(&e).castable.contains(&other));
    chaos(&mut e);
    player(&mut e, P1);
    settle(&mut e);
    assert_eq!(life(&e, P1), 18);
    leave(&mut e);
    assert!(priority_offer(&e).castable.contains(&bear));
    assert!(priority_offer(&e).castable.contains(&other));
    for p in [P0, P1] {
        assert!(!e.state.library_top_revealed(p));
    }
}
