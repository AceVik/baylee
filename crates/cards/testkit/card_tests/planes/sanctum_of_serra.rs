//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn sanctum_of_serra() {
    let plane = card_index("f0c8ce35-b627-485c-bd64-d7eae47b8efa");
    let mut e = game(plane, "", "Forest;Grizzly Bears;1:Sol Ring");
    main_phase(&mut e);
    e.state.players[0].life = 7;
    chaos(&mut e);
    settle(&mut e);
    assert_eq!(life(&e, P0), 20);
    fire(&mut e, Trigger::PlaneswalkedAway);
    leave(&mut e);
    settle(&mut e);
    assert_eq!((yard(&e, P0), yard(&e, P1)), (1, 1));
    assert!(on_battlefield(&e, P0, forest()).is_some());
}
