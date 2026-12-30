//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn otaria() {
    let plane = card_index("29e3371d-aa41-46a9-921a-96565be47eff");
    let mut e = game(plane, "Divination", "Island;Island;Island");
    main_phase(&mut e);
    let card = hand_to_graveyard(&mut e, P0, named("Divination"));
    tap_all_mana(&mut e, P0);
    answer(&mut e, PlayerAction::CastSpell { card });
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let mode = choose_cast_kind(&e, CastModeKind::Flashback);
        answer(&mut e, PlayerAction::ChooseMode(mode));
    }
    settle(&mut e);
    assert_eq!(e.state.object(card).unwrap().zone, Zone::Exile);
    assert_eq!(hand(&e, P0), 2);
    chaos(&mut e);
    settle(&mut e);
    leave(&mut e);
    pass_until(&mut e, |e| e.state.turn.phase == Phase::Beginning);
    assert_eq!(e.state.turn.active, P0);
}
