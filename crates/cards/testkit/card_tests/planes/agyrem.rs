//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn the_protection_lapses_on_walking_but_the_returns_are_still_due() {
    let plane = card_index("38f84e55-049c-441e-b4e2-1e207ab5dbe5");
    let mut e = game(plane, "", "Savannah Lions;Grizzly Bears;1:Gray Ogre");
    main_phase(&mut e);
    chaos(&mut e);
    settle(&mut e);
    let ogre = perm(&e, P1, "Gray Ogre");
    pass_until(&mut e, |e| {
        e.state.turn.active == P1
            && (matches!(e.pending(), Pending::ChooseAttackers { .. })
                || e.state.turn.phase == Phase::SecondMain)
    });
    if let Pending::ChooseAttackers { attackers, .. } = e.pending() {
        assert!(!attackers.contains(&ogre));
    }
    main_phase(&mut e);
    for name in ["Savannah Lions", "Grizzly Bears"] {
        let id = perm(&e, P0, name);
        kill(&mut e, id);
        settle(&mut e);
    }
    assert_eq!(yard(&e, P0), 2);
    leave(&mut e);
    pass_until(&mut e, |e| e.state.turn.active == P1);
    assert!(in_hand(&e, P0, named("Grizzly Bears")).is_some());
    assert!(on_battlefield(&e, P0, named("Savannah Lions")).is_some());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    assert!(
        matches!(e.pending(),Pending::ChooseAttackers{attackers,..} if attackers.contains(&ogre))
    );
}
