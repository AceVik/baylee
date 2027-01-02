//! Run the same search with different hands, hidden faces, libraries and
//! printings. Compare every public frame, including the complete log on return.
use super::*;
use baylee_cards_dsl::FaceDownSpec;
use baylee_engine::{event::Cause, object::ObjectKind, zone::ZonePosition};
use baylee_view::LogObject;

fn table(card: &str, print: u128) -> Session {
    let mut preset = duel_preset(&[(card, 60)], print, Some(3));
    preset.house_rules = HouseRules::ranked();
    let seat = &mut preset.seats[1];
    seat.capabilities.dev_commands = true;
    seat.starting_battlefield = entries(&[("Evolving Wilds", 1)], 0);
    let mut game = seated(&preset);
    // Both openings are identical in public. Turn a card from the library
    // face down before the first frame, as a nameless 2/2 (CR 708.2a).
    let state = game.engine.dev_state_mut(THEM).unwrap();
    let card = state.zones.list(ZoneLocation::Library(THEM))[0];
    let down = state
        .move_object(
            card,
            ZoneLocation::Battlefield,
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    state.object_mut(down).unwrap().kind = ObjectKind::Permanent;
    assert!(state.turn_permanent_face_down(down, FaceDownSpec::DEFAULT));
    state.refresh_characteristics();
    game
}

fn snapshot(pair: &mut Pair) {
    let frames = pair.one.spectator_snapshot();
    assert_eq!(frames, pair.two.spectator_snapshot());
    let mut saw_table = false;
    let mut saw_prints = false;
    for frame in frames {
        match frame.msg.unwrap() {
            v1::envelope::Msg::GameStatic(msg) => {
                let info: GameStatic = baylee_core::wire::decode(&msg.statics).unwrap();
                assert!(info.print(PrintRef::new(1)).is_none());
                saw_prints = true;
            }
            v1::envelope::Msg::StateDelta(delta) => {
                if !delta.view_frame.is_empty() {
                    let view = baylee_view::ViewFrame::whole(&delta.view_frame).unwrap();
                    assert!(view.hand.is_empty() && view.looking_at.is_empty());
                    assert!(view.shared_hands.is_empty() && view.controlled_hands.is_empty());
                    assert!(
                        view.seats
                            .iter()
                            .all(|s| s.hand_count > 0 && s.library_count > 0)
                    );
                    assert!(
                        view.battlefield
                            .iter()
                            .any(|o| o.card.is_none() && o.name == "Face-down")
                    );
                    saw_table = true;
                }
                if !delta.log.is_empty() {
                    let log: LogTail = baylee_core::wire::decode(&delta.log).unwrap();
                    for object in log.entries.iter().flat_map(|e| e.event.objects()) {
                        if let LogObject::Known { id, .. } = object {
                            for seat in [ME, THEM] {
                                for zone in [ZoneLocation::Hand(seat), ZoneLocation::Library(seat)]
                                {
                                    assert!(!pair.one.state().zones.list(zone).contains(id));
                                }
                            }
                        }
                    }
                }
            }
            _ => panic!("a visitor gets only the public table"),
        }
    }
    assert!(saw_prints && saw_table);
}

#[test]
fn a_ranked_visit_sees_no_private_cards_even_on_return_during_a_search() {
    let mut pair = Pair::new(table("Forest", 2), table("Mountain", 3));
    snapshot(&mut pair);
    for _ in 0..100 {
        if matches!(pair.one.pending(), Pending::Priority { player, .. } if *player == THEM) {
            break;
        }
        pair.step();
    }
    let source = seat_view(&pair.one, THEM)
        .battlefield
        .iter()
        .find(|o| o.name == "Evolving Wilds")
        .unwrap()
        .id;
    let search = PlayerAction::ActivateAbility {
        source,
        ability_index: 0,
    };
    pair.act(THEM, search.clone(), search);
    for _ in 0..12 {
        if matches!(pair.one.pending(), Pending::ChooseCards { .. }) {
            break;
        }
        pair.step();
    }
    assert!(pair.told_apart);
    for game in [&pair.one, &pair.two] {
        assert!(seat_view(game, THEM).looking_at.len() > 40);
    }
    snapshot(&mut pair);
    for game in [&mut pair.one, &mut pair.two] {
        game.set_spectators(0);
        game.set_spectators(1);
    }
    snapshot(&mut pair);
    let leave_hidden = PlayerAction::ChooseObjects { objects: vec![] };
    pair.act(THEM, leave_hidden.clone(), leave_hidden);
    snapshot(&mut pair);
}
