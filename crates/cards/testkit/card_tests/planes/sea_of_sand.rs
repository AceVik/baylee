//! PLANE-DIE: the kit supplies the planar event.
use super::*;
use baylee_engine::event::GameEvent;

#[test]
fn each_draw_is_revealed_and_only_its_player_gains_or_loses_life() {
    let plane = card_index("edd21d18-98d2-4e3f-8da1-1ba645b8f69c");
    let mut e = game(
        plane,
        "Divination;Island;Mountain",
        "Island;Island;Island;1:Grizzly Bears",
    );
    main_phase(&mut e);
    let a = hand_to_library_top(&mut e, P0, island());
    let b = hand_to_library_top(&mut e, P0, named("Mountain"));
    cast_from_hand(&mut e, P0, named("Divination"));
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::Arrange { .. }) || life(e, P0) == 26
    });
    if let Pending::Arrange { cards, .. } = e.pending().clone() {
        answer(&mut e, PlayerAction::Arrange { piles: vec![cards] });
    }
    settle(&mut e);
    assert_eq!(life(&e, P0), 26);
    let bear = perm(&e, P1, "Grizzly Bears");
    chaos(&mut e);
    target(&mut e, bear);
    settle(&mut e);
    assert_eq!(
        e.state.zones.list(ZoneLocation::Library(P1)).last(),
        Some(&bear)
    );
    reach_their_main_phase(&mut e, P1);
    settle(&mut e);
    assert_eq!((life(&e, P0), life(&e, P1)), (26, 17));
    let seen: Vec<_> = e
        .state
        .journal
        .entries()
        .iter()
        .filter_map(|entry| match &entry.event {
            GameEvent::Revealed { player, cards } => Some((*player, cards.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(seen, vec![(P0, vec![b]), (P0, vec![a]), (P1, vec![bear])]);
    leave(&mut e);
    main_phase(&mut e);
    assert_eq!(life(&e, P0), 26);
}
