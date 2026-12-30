//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn the_extra_mana_matches_the_land_and_the_lock_lasts_until_a_walk() {
    let plane = card_index("23fe1c21-c396-4ebf-a8b0-22d697952b34");
    let mut e = game(plane, "Grizzly Bears", "Forest");
    main_phase(&mut e);
    tap_all_mana(&mut e, P0);
    assert_eq!(e.state.players[0].mana_pool.available(ManaColor::Green), 2);
    let spell = in_hand(&e, P0, named("Grizzly Bears")).unwrap();
    assert!(priority_offer(&e).castable.contains(&spell));
    chaos(&mut e);
    player(&mut e, P0);
    settle(&mut e);
    assert!(!priority_offer(&e).castable.contains(&spell));
    next_turn(&mut e);
    tap_all_mana(&mut e, P0);
    assert!(!priority_offer(&e).castable.contains(&spell));
    leave(&mut e);
    assert!(priority_offer(&e).castable.contains(&spell));
}
