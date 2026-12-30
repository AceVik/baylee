//! A role swap must not move one byte for a bystander.
use super::Session;
use baylee_core::ids::PlayerId;
use baylee_core::preset::{HouseRules, Role, SeatController, SpecialGameType};
use baylee_engine::choice::{GrantedActionKind, Pending, PlayerAction};
use baylee_view::{
    AdministratorReader, AdministratorSender, ViewFrame, ViewReader, ViewSender, digest,
};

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

fn check_administrator(game: &Session, stream: &mut (AdministratorSender, AdministratorReader)) {
    use baylee_protocol::v1::envelope::Msg;
    if let Some(envelope) = game.administrator_envelope(&mut stream.0, &[]) {
        let Some(Msg::AdministratorTable(table)) = envelope.msg else {
            panic!("wrong envelope")
        };
        stream.1.read(table.layout, &table.frame).unwrap().unwrap();
    }
    let hidden = stream.1.view().unwrap();
    assert_eq!(hidden.seats.len(), 5);
    for seat in &hidden.seats {
        assert_eq!(seat.role, game.state().own_role(seat.player));
    }
}

#[test]
fn a_face_down_seats_roll_has_the_same_public_frames_for_either_card() {
    use baylee_core::ids::GrantedActionId;
    use baylee_core::preset::{RoomSetup, TableModes};
    use baylee_engine::choice::timeout_answer;
    let mut preset = preset();
    let setup = RoomSetup {
        game_type: preset.house_rules.game_type.clone(),
        modes: TableModes::supported(),
        ..RoomSetup::default()
    };
    baylee_cards::decks::apply_room_setup(&mut preset, &setup).unwrap();
    preset
        .house_rules
        .planar_deck
        .retain(|p| p.card == baylee_core::generated::index::THE_EON_FOG);
    let (mut a, mut b) = (
        Session::new(&preset).unwrap(),
        Session::new(&preset).unwrap(),
    );
    let seat = |role| {
        (0..5)
            .map(PlayerId::new)
            .find(|&p| a.state().own_role(p) == Some(role))
            .unwrap()
    };
    let (roller, other) = (seat(Role::Traitor), seat(Role::Peasant));
    b.engine.state.swap_traitor_for_tests(other);
    for _ in 0..500 {
        let player = a.pending().asked().unwrap();
        assert_eq!(b.pending().asked(), Some(player));
        let roll = player == roller
            && matches!(a.pending(), Pending::Priority { legal, .. }
            if legal.granted_actions.iter().any(|g| g.id == GrantedActionId::PLANAR_ROLL));
        let action = if roll {
            PlayerAction::TakeGrantedAction {
                id: GrantedActionId::PLANAR_ROLL,
            }
        } else {
            timeout_answer(a.pending()).unwrap()
        };
        let left = a.act(player, action.clone()).unwrap();
        let right = b.act(player, action).unwrap();
        if roll {
            let bystander = |(seat, _): &(PlayerId, baylee_protocol::v1::Envelope)| {
                ![roller, other].contains(seat)
            };
            assert!(
                left.iter()
                    .filter(|row| bystander(row))
                    .eq(right.iter().filter(|row| bystander(row)))
            );
            assert_eq!(a.spectator_envelopes(), b.spectator_envelopes());
            assert_eq!(a.unseen_envelopes(), b.unseen_envelopes());
            for game in [&a, &b] {
                assert_eq!(game.spectator_view().table.unwrap().role(roller), None);
                assert_eq!(game.seat_view(other).table.unwrap().role(roller), None);
            }
            return;
        }
    }
    panic!("no roll offered");
}

#[test]
fn from_deal_to_reveal_only_the_swapped_players_and_the_administrator_can_tell() {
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
    let mut admins = std::array::from_fn::<_, 2, _>(|_| {
        (
            AdministratorSender::default(),
            AdministratorReader::default(),
        )
    });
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
        check_administrator(&a, &mut admins[0]);
        check_administrator(&b, &mut admins[1]);
        assert_eq!(a.spectator_view().table.unwrap().final_traitor, None);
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

#[test]
fn the_forced_action_replays_after_a_restart_at_the_first_priority() {
    let mut setup = preset();
    setup.house_rules.rules_revision = baylee_core::preset::RULES_REVISION;
    for seat in &mut setup.seats {
        let creature = seat
            .deck
            .iter()
            .find(|c| c.card == baylee_core::generated::index::BALEFUL_STRIX)
            .unwrap();
        seat.starting_battlefield.push(*creature);
    }
    let mut game = Session::new_recorded(&setup, crate::record::this_build()).unwrap();
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.act(player, PlayerAction::MulliganKeep).unwrap();
    }
    let baron = game.state().traitor_table().unwrap().baron;
    game.act(baron, PlayerAction::Concede).unwrap();
    let traitor = game.state().traitor_table().unwrap().revealed.unwrap();
    while game.pending().asked() != Some(traitor) {
        let player = game.pending().asked().unwrap();
        game.act(
            player,
            baylee_engine::choice::timeout_answer(game.pending()).unwrap(),
        )
        .unwrap();
    }
    let mut bytes = game.take_record();
    let mut game = Session::resume_recorded(&bytes).unwrap();
    let Pending::Priority { legal, .. } = game.pending() else {
        panic!("no priority")
    };
    let id = legal
        .granted_actions
        .iter()
        .find(|g| matches!(g.effect, GrantedActionKind::ForcedTraitor { .. }))
        .unwrap()
        .id;
    game.act(traitor, PlayerAction::TakeGrantedAction { id })
        .unwrap();
    assert!(
        matches!(game.pending(), Pending::Priority { legal, .. } if !legal.forced_traitor_action())
    );
    for seat in (0..5)
        .map(PlayerId::new)
        .filter(|p| ![baron, traitor].contains(p))
    {
        game.act(seat, PlayerAction::Concede).unwrap();
    }
    bytes.extend(game.take_record());
    let replay = crate::record::replay_exact(&bytes).unwrap();
    assert!(replay.ended);
    assert_eq!(replay.engine.snapshot_hash(), game.snapshot_hash());
}

#[test]
fn a_draw_shows_the_unplayed_card_only_in_the_last_frame() {
    use crate::replay::{Perspective, Verify, project};
    use baylee_protocol::v1::envelope::Msg;
    use std::ops::ControlFlow;

    let mut game = Session::new_recorded(&preset(), crate::record::this_build()).unwrap();
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.act(player, PlayerAction::MulliganKeep).unwrap();
    }
    game.act(game.pending().asked().unwrap(), PlayerAction::OfferDraw)
        .unwrap();
    while let Pending::YesNo { player, .. } = *game.pending() {
        assert!(game.state().game_end.is_none());
        assert_eq!(game.spectator_view().table.unwrap().final_traitor, None);
        game.act(player, PlayerAction::YesNo(true)).unwrap();
    }
    assert!(matches!(game.pending(), Pending::GameOver(_)));
    let table = game.spectator_view().table.unwrap();
    assert!(table.winners.is_empty());
    assert_eq!(table.roles.unwrap().revealed, None);
    for seat in (0..5).map(PlayerId::new) {
        assert_eq!(table.role(seat), game.state().own_role(seat));
        assert_eq!(game.seat_view(seat).table, Some(table));
    }
    let bytes = game.take_record();
    for lens in [Perspective::Public, Perspective::AllHands(PlayerId::new(0))] {
        let mut reader = ViewReader::default();
        let mut seen = Vec::new();
        project(
            &bytes,
            vec![String::new(); 5],
            lens,
            Verify::Stop,
            |moment| {
                for frame in moment.frames {
                    if let Some(Msg::StateDelta(delta)) = frame.msg
                        && let Some(view) = reader.read(&delta.view_frame).unwrap()
                    {
                        assert_eq!(view.my_role, None);
                        seen.push(view.table.unwrap());
                    }
                }
                ControlFlow::Continue(())
            },
        )
        .unwrap();
        assert_eq!(seen.pop(), Some(table));
        assert!(!seen.is_empty());
        assert!(seen.iter().all(|facts| facts.final_traitor.is_none()));
    }
}
