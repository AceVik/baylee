//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn the_entrant_finds_a_land_and_chaos_animates_it() {
    let plane = card_index("07cc253d-e23c-450c-bfaf-5cb6a3a588ce");
    let mut e = game(plane, "Grizzly Bears", "Forest;Forest");
    main_phase(&mut e);
    cast_from_hand(&mut e, P0, named("Grizzly Bears"));
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending()
    else {
        unreachable!()
    };
    assert_eq!(*player, P0);
    let land = options[0];
    choose(&mut e, land);
    settle(&mut e);
    assert!(is_tapped(&e, land));
    chaos(&mut e);
    target(&mut e, land);
    settle(&mut e);
    leave(&mut e);
    let chars = e.state.object(land).unwrap().characteristics();
    assert!(chars.types.contains(TypeSet::LAND));
    assert!(chars.types.contains(TypeSet::CREATURE));
    assert_eq!((chars.power, chars.toughness), (Some(4), Some(4)));
}
