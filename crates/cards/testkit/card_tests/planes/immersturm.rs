//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn immersturm() {
    let plane = card_index("ece3b5ed-3c07-4586-bf99-72bc1aa6ccef");
    let mut e = game(plane, "Grizzly Bears", "Forest;Forest");
    main_phase(&mut e);
    cast_from_hand(&mut e, P0, named("Grizzly Bears"));
    question(&mut e);
    player(&mut e, P1);
    settle(&mut e);
    assert_eq!(life(&e, P1), 18);
    let id = perm(&e, P0, "Grizzly Bears");
    let old = e.state.object(id).unwrap().version;
    chaos(&mut e);
    target(&mut e, id);
    question(&mut e);
    player(&mut e, P1);
    settle(&mut e);
    assert!(e.state.object(id).unwrap().version > old);
    assert_eq!(life(&e, P1), 16);
    leave(&mut e);
}
