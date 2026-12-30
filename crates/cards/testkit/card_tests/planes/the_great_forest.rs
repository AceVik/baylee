//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn the_great_forest() {
    let plane = card_index("8c56bb41-a8d8-4b0f-bbb7-be8466dc9ed1");
    let mut e = game(plane, "", "Grizzly Bears;1:Grizzly Bears");
    main_phase(&mut e);
    let bear = perm(&e, P0, "Grizzly Bears");
    chaos(&mut e);
    settle(&mut e);
    assert!(keywords(&e, bear).contains(KeywordSet::TRAMPLE));
    assert!(!keywords(&e, perm(&e, P1, "Grizzly Bears")).contains(KeywordSet::TRAMPLE));
    attack(&mut e, bear);
    assert_eq!(life(&e, P1), 16);
    leave(&mut e);
}

#[test]
fn chaos_uses_the_ability_controller_even_on_another_players_turn() {
    let plane = card_index("8c56bb41-a8d8-4b0f-bbb7-be8466dc9ed1");
    let mut e = game(plane, "", "Grizzly Bears;1:Grizzly Bears");
    main_phase(&mut e);
    fire_for(&mut e, Trigger::ChaosEnsues, P1);
    settle(&mut e);
    assert!(!keywords(&e, perm(&e, P0, "Grizzly Bears")).contains(KeywordSet::TRAMPLE));
    assert!(keywords(&e, perm(&e, P1, "Grizzly Bears")).contains(KeywordSet::TRAMPLE));
    leave(&mut e);
}
