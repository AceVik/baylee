//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn krosa() {
    let plane = card_index("2732b605-7c88-4995-b46e-62dc09e68919");
    let mut e = game(plane, "", "Grizzly Bears;1:Grizzly Bears");
    main_phase(&mut e);
    let bears =
        [P0, P1].map(|p| on_battlefield(&e, p, decks::by_name("Grizzly Bears").unwrap()).unwrap());
    for id in bears {
        assert_eq!(power_of(&e, id), Some(4));
    }
    chaos(&mut e);
    settle(&mut e);
    for c in [
        ManaColor::White,
        ManaColor::Blue,
        ManaColor::Black,
        ManaColor::Red,
        ManaColor::Green,
    ] {
        assert_eq!(e.state.players[0].mana_pool.available(c), 1);
    }
    leave(&mut e);
    for id in bears {
        assert_eq!(power_of(&e, id), Some(2));
    }
}
