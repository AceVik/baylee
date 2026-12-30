//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn the_aether_flues() {
    let plane = card_index("8eb442a9-5e61-4e2e-983d-b49b04be2575");
    let mut e = game(
        plane,
        "Grizzly Bears;Hill Giant;Gray Ogre;Island",
        "Runeclaw Bear",
    );
    for name in ["Gray Ogre", "Island", "Hill Giant"] {
        hand_to_library_top(&mut e, P0, named(name));
    }
    for (from, to) in [("Runeclaw Bear", "Hill Giant"), ("Hill Giant", "Gray Ogre")] {
        if from == "Hill Giant" {
            fire(&mut e, Trigger::PlaneswalkedTo);
        }
        let id = perm(&e, P0, from);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
                || on_battlefield(e, P0, named(to)).is_some()
        });
        if matches!(e.pending(), Pending::ChooseCards { .. }) {
            choose(&mut e, id);
        }
        main_phase(&mut e);
        assert!(on_battlefield(&e, P0, named(to)).is_some());
    }
    chaos(&mut e);
    pass_to_card_choice(&mut e);
    let bear = in_hand(&e, P0, named("Grizzly Bears")).unwrap();
    choose(&mut e, bear);
    settle(&mut e);
    assert_eq!(perm(&e, P0, "Grizzly Bears"), bear);
    leave(&mut e);
}
