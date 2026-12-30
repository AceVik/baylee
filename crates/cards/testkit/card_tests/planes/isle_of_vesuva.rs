//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn copies_the_entrant_once_and_destroys_creatures_by_name() {
    let plane = card_index("f017380f-97db-4a36-b111-b257aa17ebaf");
    let mut e = game(plane, "Grizzly Bears", "Forest;Forest;1:Runeclaw Bear");
    main_phase(&mut e);
    cast(&mut e, "Grizzly Bears");
    let bear = perm(&e, P0, "Grizzly Bears");
    assert_eq!(tokens_of(&e, P0).len(), 1);
    let copy = tokens_of(&e, P0)[0];
    assert_eq!(power_of(&e, copy), Some(2));
    chaos(&mut e);
    target(&mut e, bear);
    settle(&mut e);
    assert_eq!(yard(&e, P0), 1);
    assert!(tokens_of(&e, P0).is_empty());
    assert!(on_battlefield(&e, P1, named("Runeclaw Bear")).is_some());
    leave(&mut e);
}
