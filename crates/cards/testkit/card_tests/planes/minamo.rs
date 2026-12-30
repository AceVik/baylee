//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn each_player_may_choose_a_blue_card_before_either_card_returns() {
    let plane = card_index("6491f511-87e6-4504-84f5-fe5cf44768d7");
    let mut e = game(
        plane,
        "Sol Ring;Divination;Grizzly Bears;1:Merfolk of the Pearl Trident",
        "Forest",
    );
    main_phase(&mut e);
    let mine = hand_to_graveyard(&mut e, P0, named("Divination"));
    hand_to_graveyard(&mut e, P0, named("Grizzly Bears"));
    let theirs = hand_to_graveyard(&mut e, P1, named("Merfolk of the Pearl Trident"));
    cast(&mut e, "Sol Ring");
    assert_eq!(hand(&e, P0), 1);
    chaos(&mut e);
    for (who, card) in [(P0, mine), (P1, theirs)] {
        let Pending::ChooseCards {
            player,
            options,
            min,
            ..
        } = pass_to_card_choice(&mut e)
        else {
            unreachable!()
        };
        assert_eq!((player, options, min), (who, vec![card], 0));
        assert_eq!(e.state.object(mine).unwrap().zone, Zone::Graveyard);
        choose(&mut e, card);
    }
    settle(&mut e);
    assert_eq!((yard(&e, P0), yard(&e, P1)), (1, 0));
    assert_eq!((hand(&e, P0), hand(&e, P1)), (2, 1));
    leave(&mut e);
}
