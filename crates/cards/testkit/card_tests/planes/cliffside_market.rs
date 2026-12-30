//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn cliffside_market() {
    let plane = card_index("b21a71d7-f236-43e2-b576-0b5c9280f0cc");
    let mut e = game(plane, "", "Forest;1:Island");
    e.state.players[0].life = 12;
    question(&mut e);
    player(&mut e, P1);
    main_phase(&mut e);
    assert_eq!((life(&e, P0), life(&e, P1)), (20, 12));
    fire(&mut e, Trigger::PlaneswalkedTo);
    player(&mut e, P1);
    settle(&mut e);
    assert_eq!((life(&e, P0), life(&e, P1)), (12, 20));
    let lands = vec![perm(&e, P0, "Forest"), perm(&e, P1, "Island")];
    chaos(&mut e);
    for land in lands {
        target(&mut e, land);
    }
    settle(&mut e);
    leave(&mut e);
    assert!(on_battlefield(&e, P0, island()).is_some());
    assert!(on_battlefield(&e, P1, forest()).is_some());
}
