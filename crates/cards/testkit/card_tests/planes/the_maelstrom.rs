//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn the_maelstrom() {
    let plane = card_index("e28deac5-d3c4-48e9-974c-093e3122f317");
    let mut e = game(plane, "Grizzly Bears;Island;Gray Ogre", "");
    let bear = hand_to_graveyard(&mut e, P0, named("Grizzly Bears"));
    let land = hand_to_library_top(&mut e, P0, island());
    let ogre = hand_to_library_top(&mut e, P0, named("Gray Ogre"));
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    choose(&mut e, ogre);
    main_phase(&mut e);
    assert_eq!(perm(&e, P0, "Gray Ogre"), ogre);
    fire(&mut e, Trigger::PlaneswalkedTo);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    answer(&mut e, PlayerAction::ChooseObjects { objects: vec![] });
    settle(&mut e);
    assert_eq!(e.state.zones.list(ZoneLocation::Library(P0))[0], land);
    chaos(&mut e);
    target(&mut e, bear);
    settle(&mut e);
    assert_eq!(perm(&e, P0, "Grizzly Bears"), bear);
    leave(&mut e);
}
