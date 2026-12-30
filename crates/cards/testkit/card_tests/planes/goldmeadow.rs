//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn goldmeadow() {
    let plane = card_index("f12400e5-8288-48e1-b3b7-0cc4f8d9ca67");
    let mut e = game(plane, "Island", "");
    main_phase(&mut e);
    play_land(&mut e, P0, island());
    settle(&mut e);
    assert_eq!(tokens_of(&e, P0).len(), 3);
    chaos(&mut e);
    settle(&mut e);
    let goats = tokens_of(&e, P0);
    assert_eq!(goats.len(), 4);
    for id in goats {
        assert_eq!(power_of(&e, id), Some(0));
    }
    leave(&mut e);
    next_turn(&mut e);
    let land = e.state.zones.list(ZoneLocation::Hand(P0))[0];
    let card = e.state.object(land).unwrap().card.unwrap().index;
    play_land(&mut e, P0, card);
    settle(&mut e);
    assert_eq!(tokens_of(&e, P0).len(), 4);
}
