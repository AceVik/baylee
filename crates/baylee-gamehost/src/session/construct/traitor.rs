//! A role swap must not move one byte for a bystander.
use super::Session;
use baylee_core::ids::PlayerId;
use baylee_core::preset::{HouseRules, Role, SeatController, SpecialGameType};
use baylee_engine::choice::{GrantedActionKind, Pending, PlayerAction};
use baylee_view::{AdministratorSender, ViewFrame, ViewReader, ViewSender, digest};

fn table() -> Session {
    Session::with_detection(&preset()).unwrap()
}

fn preset() -> baylee_core::preset::GamePreset {
    use baylee_cards::decks::{load_acceptance, preset_for_all};
    let text = include_str!("../../../../../data/acceptance-decks.txt");
    let deck = load_acceptance(text, "Victory").unwrap();
    let mut preset = preset_for_all(11, &[&deck; 5]);
    preset.house_rules = HouseRules {
        game_type: Some(SpecialGameType::Traitor(
            baylee_core::preset::TraitorSettings::default(),
        )),
        ..HouseRules::for_a_table()
    };
    for seat in &mut preset.seats {
        seat.controller = SeatController::Open;
    }
    preset
}

#[test]
fn an_all_hands_replay_never_carries_the_hidden_card_or_the_private_offer() {
    use crate::record::Recorder;
    use crate::replay::{Perspective, Verify, project};
    use baylee_protocol::v1::envelope::Msg;
    use std::ops::ControlFlow;

    let mut game = table();
    let traitor = (0..5)
        .map(PlayerId::new)
        .find(|&p| game.state().own_role(p) == Some(Role::Traitor))
        .unwrap();
    let mut reader = ViewReader::default();
    let mut frames = 0;
    let mut saw_priority = false;
    game.record = Some(Recorder::new(
        &preset(),
        crate::record::this_build(),
        &game.engine,
        None,
    ));
    for _ in 0..30 {
        let player = game.pending().asked().unwrap();
        let action = match game.pending() {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => {
                if player == traitor {
                    saw_priority = true;
                }
                PlayerAction::PassPriority
            }
            _ => break,
        };
        game.act(player, action).unwrap();
        if saw_priority {
            break;
        }
    }
    assert!(saw_priority);
    project(
        &game.take_record(),
        vec![String::new(); 5],
        Perspective::AllHands(traitor),
        Verify::Stop,
        |moment| {
            for frame in moment.frames {
                match frame.msg {
                    Some(Msg::StateDelta(delta)) => {
                        if let Some(view) = reader.read(&delta.view_frame).unwrap() {
                            assert_eq!(view.my_role, None);
                            assert_eq!(view.table.unwrap().roles.unwrap().revealed, None);
                            frames += 1;
                        }
                    }
                    Some(Msg::ChoiceRequest(_)) => panic!("a replay has no live priority menu"),
                    _ => {}
                }
            }
            ControlFlow::Continue(())
        },
    )
    .unwrap();
    assert!(frames > 0);
}

#[test]
fn from_deal_to_reveal_only_the_two_swapped_cards_change_any_view_bytes() {
    let (mut a, mut b) = (table(), table());
    let seats = [0, 1, 2, 3, 4].map(PlayerId::new);
    let find = |role| {
        seats
            .into_iter()
            .find(|&p| a.state().own_role(p) == Some(role))
            .unwrap()
    };
    let t = find(Role::Traitor);
    let p = find(Role::Peasant);
    b.engine.state.swap_traitor_for_tests(p);
    let mut admins = [
        AdministratorSender::default(),
        AdministratorSender::default(),
    ];
    let mut streams = vec![
        (
            ViewSender::default(),
            ViewSender::default(),
            ViewReader::default()
        );
        5
    ];
    let mut passed = 0;
    for _ in 0..50 {
        assert_ne!(a.snapshot_hash(), b.snapshot_hash());
        assert_eq!(
            crate::record::seen(a.state()),
            crate::record::seen(b.state())
        );
        assert_eq!(a.spectator_envelopes(), b.spectator_envelopes());
        assert_eq!(a.unseen_envelopes(), b.unseen_envelopes());
        assert_eq!(
            a.administrator_envelope(&mut admins[0], &[]),
            b.administrator_envelope(&mut admins[1], &[])
        );
        for seat in seats {
            let (mut va, mut vb) = (a.seat_view(seat), b.seat_view(seat));
            assert_eq!(va.my_role, a.state().own_role(seat));
            assert_eq!(vb.my_role, b.state().own_role(seat));
            assert_eq!(
                ViewFrame::whole(&ViewFrame::snapshot_of(&va)).as_ref(),
                Some(&va)
            );
            if [p, t].contains(&seat) {
                assert_ne!(digest(&va), digest(&vb));
                va.my_role = None;
                vb.my_role = None;
            } else {
                assert_eq!(a.snapshot(seat), b.snapshot(seat));
            }
            assert_eq!(digest(&va), digest(&vb));
            let (left, right, reader) = &mut streams[usize::from(seat.get())];
            let bytes = left.next(&va);
            assert_eq!(bytes, right.next(&vb));
            assert_eq!(reader.read(&bytes).unwrap(), Some(&va));
        }
        let seat = a.pending().asked().unwrap();
        assert_eq!(Some(seat), b.pending().asked());
        let action = match a.pending() {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { legal, .. } if seat == t && passed >= 5 => {
                let grant = legal
                    .granted_actions
                    .iter()
                    .find(|o| matches!(o.effect, GrantedActionKind::RevealTraitor { .. }))
                    .unwrap();
                a.act(t, PlayerAction::TakeGrantedAction { id: grant.id })
                    .unwrap();
                let roles = a.spectator_view().table.unwrap().roles.unwrap();
                assert_eq!(roles.revealed, Some(t));
                assert!(roles.shared);
                assert_eq!(
                    b.spectator_view().table.unwrap().roles.unwrap().revealed,
                    None
                );
                return;
            }
            Pending::Priority { .. } => {
                passed += 1;
                PlayerAction::PassPriority
            }
            _ => panic!("unexpected opening choice"),
        };
        let other = |(seat, _): &(PlayerId, baylee_protocol::v1::Envelope)| ![p, t].contains(seat);
        let left = a.act(seat, action.clone()).unwrap();
        let right = b.act(seat, action).unwrap();
        assert!(
            left.iter()
                .filter(|row| other(row))
                .eq(right.iter().filter(|row| other(row)))
        );
    }
    panic!("no reveal");
}
