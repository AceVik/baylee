//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn grixis() {
    let plane = card_index("1aaa60e4-47a8-4255-8a09-5f00922ccf6d");
    let mut e = game(
        plane,
        "Merfolk of the Pearl Trident;Grizzly Bears;1:Grizzly Bears",
        "Island",
    );
    main_phase(&mut e);
    let blue = hand_to_graveyard(&mut e, P0, named("Merfolk of the Pearl Trident"));
    let green = hand_to_graveyard(&mut e, P0, named("Grizzly Bears"));
    let theirs = hand_to_graveyard(&mut e, P1, named("Grizzly Bears"));
    e.sync_static_effects_for_tests();
    e.refresh_offer();
    tap_all_mana(&mut e, P0);
    assert!(
        !priority_offer(&e)
            .abilities
            .iter()
            .any(|&(id, _)| id == green)
    );
    grant(&mut e, blue);
    settle(&mut e);
    assert!(keywords(&e, blue).contains(KeywordSet::HASTE));
    chaos(&mut e);
    target(&mut e, theirs);
    settle(&mut e);
    assert_eq!(perm(&e, P0, "Grizzly Bears"), theirs);
    leave(&mut e);
    next_turn(&mut e);
    assert_eq!(e.state.object(blue).unwrap().zone, Zone::Exile);
}
