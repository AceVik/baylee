//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn naya() {
    let plane = card_index("5ed6be01-af06-4f3d-8b43-ef8993c52c97");
    let mut e = game(plane, "Island;Forest;Plains;Forest;Plains", "Grizzly Bears");
    main_phase(&mut e);
    for land in [island(), forest(), plains()] {
        play_land(&mut e, P0, land);
    }
    let bear = perm(&e, P0, "Grizzly Bears");
    chaos(&mut e);
    target(&mut e, bear);
    settle(&mut e);
    assert_eq!(power_of(&e, bear), Some(5));
    e.dev_state_mut(P0).unwrap().players[0].lands_played_this_turn = u8::MAX - 1;
    e.refresh_offer();
    play_land(&mut e, P0, forest());
    assert_eq!(e.state.players[0].lands_played_this_turn, u8::MAX);
    leave(&mut e);
    assert!(priority_offer(&e).lands.is_empty());
    next_turn(&mut e);
    assert_eq!(power_of(&e, bear), Some(2));
}
