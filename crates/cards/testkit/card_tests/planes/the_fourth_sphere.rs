//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn the_fourth_sphere() {
    let plane = card_index("13e801cd-e537-4ea6-8c3d-21b142bdc026");
    let mut e = game(plane, "", "Grizzly Bears;Walking Corpse");
    let bear = perm(&e, P0, "Grizzly Bears");
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || yard(e, P0) == 1
    });
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        choose(&mut e, bear);
    }
    main_phase(&mut e);
    assert_eq!(e.state.object(bear).unwrap().zone, Zone::Graveyard);
    chaos(&mut e);
    settle(&mut e);
    let zombie = tokens_of(&e, P0)[0];
    assert_eq!(power_of(&e, zombie), Some(2));
    leave(&mut e);
    next_turn(&mut e);
    assert_eq!(yard(&e, P0), 1);
}
