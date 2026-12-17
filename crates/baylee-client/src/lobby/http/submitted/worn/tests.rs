use super::*;
use baylee_client_core::lobby::{GameListing, GameSeat, GameSummary};

fn authenticated() -> LobbyState {
    let mut state = LobbyState::default();
    central::restored_for_test(&mut state, Vec::new());
    state.gateway = "https://home.invalid".into();
    let _ = state.lobby.apply(LobbyEvent::LoggedIn {
        token: "1".repeat(64),
        username: None,
    });
    state
}

pub(super) fn change(state: &LobbyState, seat: u32, key: (Uuid, u64)) -> Selection {
    let request = LobbyRequest::SetSeat {
        game_id: state.lobby.table().unwrap().game_id.clone(),
        seat,
        kind: None,
        ai: None,
        deck_id: Some(key.0.to_string()),
        team: None,
    };
    Target::new(state, state.central_handle().unwrap(), &request)
        .unwrap()
        .submitted(key, Equipment::default())
}

fn roster(state: &mut LobbyState, seats: Vec<GameSeat>, playing: bool) {
    let id = state.lobby.table().unwrap().game_id.clone();
    let game = GameSummary {
        id,
        state: if playing { "playing" } else { "waiting" }.into(),
        seats,
        ..GameSummary::default()
    };
    let _ = state
        .lobby
        .apply(LobbyEvent::Games(GameListing::of(vec![game])));
}

fn my_seat(seat: u32) -> GameSeat {
    GameSeat {
        seat,
        you: true,
        taken: true,
        deck: "Lantern".into(),
        ..GameSeat::default()
    }
}

#[test]
fn only_the_original_worker_and_successful_admission_can_bind_a_frozen_look() {
    let mut state = authenticated();
    let game = Uuid::now_v7();
    let handover = SeatHandover {
        game_id: game.to_string(),
        seat: 1,
        seat_token: "b".repeat(64),
        local: false,
    };
    let look = Equipment {
        sleeve: Some(*Uuid::now_v7().as_bytes()),
        playmat: None,
    };
    let key = (Uuid::now_v7(), 23);
    let request = LobbyRequest::JoinGame {
        game_id: game.to_string(),
        seat: Some(1),
        deck_id: key.0.to_string(),
        password: String::new(),
        invite: None,
    };
    let selected = Target::new(&state, state.central_handle().unwrap(), &request)
        .unwrap()
        .submitted(key, look);
    let granted = Reply::Event(LobbyEvent::Seated(handover.clone()));
    assert!(
        selected
            .clone()
            .admit(&mut state, &Reply::Event(LobbyEvent::GatewayLost))
    );
    assert!(state.casual_worn.is_none());
    assert!(confirmed_deck(&state).is_none());
    assert!(selected.clone().admit(&mut state, &granted));
    let bound = state.casual_worn.as_ref().unwrap();
    assert_eq!((bound.look, bound.game, bound.chair), (Some(look), game, 1));
    assert!(confirmed_deck(&state).is_none());
    // The room brought back by SetSeat is not evidence that a specific player owns it.
    let _ = state.lobby.apply(LobbyEvent::Seated(handover));
    assert!(confirmed_deck(&state).is_none());
    roster(&mut state, vec![my_seat(1)], false);
    assert_eq!(confirmed_deck(&state), Some(key));
    let moved = Reply::Event(LobbyEvent::Moved);
    let newer = (key.0, 24);
    assert!(change(&state, 0, newer).admit(&mut state, &moved));
    assert_eq!(confirmed_deck(&state), Some(key));
    assert!(change(&state, 1, newer).admit(&mut state, &Reply::Event(LobbyEvent::GatewayLost)));
    assert_eq!(confirmed_deck(&state), Some(key));
    assert!(change(&state, 1, newer).admit(&mut state, &moved));
    assert_eq!(confirmed_deck(&state), Some(newer));
    assert_eq!(
        state.casual_worn.as_ref().unwrap().look,
        Some(Equipment::default())
    );
    state.central.as_mut().unwrap().handle = Some(central::Handle::unavailable_for_test());
    assert!(confirmed_deck(&state).is_none());
    state.casual_worn = None;
    assert!(!selected.admit(&mut state, &granted));
    assert!(state.casual_worn.is_none());
}

fn bound() -> (LobbyState, SeatHandover, (Uuid, u64)) {
    let mut state = authenticated();
    let ticket = SeatHandover {
        game_id: Uuid::now_v7().to_string(),
        seat: 1,
        seat_token: "b".repeat(64),
        local: false,
    };
    let _ = state.lobby.apply(LobbyEvent::Seated(ticket.clone()));
    roster(&mut state, vec![my_seat(1)], false);
    let key = (Uuid::now_v7(), 3);
    bind_for_test(&mut state, key.0, key.1);
    assert_eq!(confirmed_deck(&state), Some(key));
    (state, ticket, key)
}

#[test]
fn a_reclaim_even_with_the_same_ticket_preserves_only_the_look() {
    let (mut state, seat, _) = bound();
    let old = state.casual_worn.clone().unwrap();
    let take = LobbyRequest::TakeSeat {
        game_id: seat.game_id.clone(),
    };
    let recovery = Selection::recover(&state, &take).unwrap();
    assert!(recovery.admit(&mut state, &Reply::Event(LobbyEvent::Seated(seat))));
    assert!(Arc::ptr_eq(&old, state.casual_worn.as_ref().unwrap()));
    assert!(matches!(old.request(false), table::Request::Begin { .. }));
    assert!(confirmed_deck(&state).is_none());
}

#[test]
fn only_the_exact_ticket_in_the_original_login_may_look_up_a_rating() {
    let (mut state, ticket, key) = bound();
    let pending = change(&state, 1, (Uuid::now_v7(), 9));
    state.gateway_epoch += 1;
    assert!(confirmed_deck(&state).is_none());
    assert!(
        !pending
            .clone()
            .admit(&mut state, &Reply::Event(LobbyEvent::Moved))
    );
    state.gateway_epoch -= 1;
    state.gateway.push_str("/other");
    assert!(confirmed_deck(&state).is_none());
    state.gateway = "https://home.invalid".into();
    let _ = state.lobby.apply(LobbyEvent::BearerRenewed {
        token: "3".repeat(64),
        renew_in: 60,
    });
    assert_eq!(confirmed_deck(&state), Some(key));
    for different in [
        SeatHandover {
            game_id: Uuid::now_v7().to_string(),
            ..ticket.clone()
        },
        SeatHandover {
            seat: 0,
            ..ticket.clone()
        },
        SeatHandover {
            seat_token: "d".repeat(64),
            ..ticket.clone()
        },
        SeatHandover {
            local: true,
            ..ticket.clone()
        },
    ] {
        let _ = state.lobby.apply(LobbyEvent::Seated(different));
        assert!(confirmed_deck(&state).is_none());
    }
    let _ = state.lobby.apply(LobbyEvent::Seated(ticket));
    let _ = state.lobby.apply(LobbyEvent::LoggedIn {
        token: "1".repeat(64),
        username: None,
    });
    assert!(confirmed_deck(&state).is_none());
    assert!(!pending.admit(&mut state, &Reply::Event(LobbyEvent::Moved)));
}

#[test]
fn a_seat_swap_while_selecting_a_house_deck_never_claims_it_for_me() {
    let (mut state, _, _) = bound();
    let pending = change(&state, 0, (Uuid::now_v7(), 9));
    roster(&mut state, vec![my_seat(0)], false);
    assert!(pending.admit(&mut state, &Reply::Event(LobbyEvent::Moved)));
    assert!(confirmed_deck(&state).is_none());
}

#[test]
fn only_the_playing_seat_can_outlive_its_lobby_row() {
    let (mut state, _, key) = bound();
    for other in [
        GameSeat {
            you: false,
            ..my_seat(1)
        },
        GameSeat {
            taken: false,
            ..my_seat(1)
        },
        GameSeat {
            guest: true,
            ..my_seat(1)
        },
        GameSeat {
            deck: String::new(),
            ..my_seat(1)
        },
        GameSeat {
            kind: SeatKind::Ai,
            ..my_seat(1)
        },
        GameSeat {
            delegated_by: Some("host".into()),
            ..my_seat(1)
        },
    ] {
        roster(&mut state, vec![other], false);
        assert!(confirmed_deck(&state).is_none());
    }
    roster(&mut state, vec![my_seat(1), my_seat(1)], false);
    assert!(confirmed_deck(&state).is_none());
    roster(&mut state, vec![], false);
    assert!(confirmed_deck(&state).is_none());
    roster(&mut state, vec![], true);
    assert_eq!(confirmed_deck(&state), Some(key));
    let _ = state.lobby.apply(LobbyEvent::Games(GameListing::default()));
    assert_eq!(confirmed_deck(&state), Some(key));
}

#[test]
fn restarted_authenticated_seat_asks_for_its_confirmed_pair_without_reading_a_deck() {
    let mut state = LobbyState::default();
    let game = Uuid::now_v7();
    let take = LobbyRequest::TakeSeat {
        game_id: game.to_string(),
    };
    assert!(Selection::recover(&state, &take).is_none());
    central::restored_for_test(&mut state, Vec::new());
    let _ = state.lobby.apply(LobbyEvent::LoggedIn {
        token: "1".repeat(64),
        username: None,
    });
    let recovery = Selection::recover(&state, &take).unwrap();
    let mut seat = SeatHandover {
        game_id: Uuid::now_v7().to_string(),
        seat: 2,
        seat_token: "b".repeat(64),
        local: false,
    };
    assert!(
        recovery
            .clone()
            .admit(&mut state, &Reply::Event(LobbyEvent::Seated(seat.clone())))
    );
    assert!(state.casual_worn.is_none());
    seat.game_id = game.to_string();
    assert!(recovery.admit(&mut state, &Reply::Event(LobbyEvent::Seated(seat))));
    let binding = state.casual_worn.as_ref().unwrap();
    assert!(
        matches!(binding.request(false),table::Request::Resume{game:id,seat:2,..} if id==*game.as_bytes())
    );
    assert!(matches!(
        binding.request(true),
        table::Request::Resume { .. }
    ));
}

#[test]
fn changing_a_house_chair_or_another_room_never_changes_my_look() {
    let game = Uuid::now_v7().to_string();
    let mut seat = SeatHandover {
        game_id: game.clone(),
        seat: 0,
        seat_token: "a".repeat(64),
        local: false,
    };
    assert!(Destination::Change(game.clone(), 0).accepts(&seat));
    assert!(!Destination::Change(game.clone(), 1).accepts(&seat));
    assert!(!Destination::Join(Uuid::now_v7().to_string(), None).accepts(&seat));
    assert!(ordinary(&seat).is_some());
    seat.seat = SeatHandover::WATCH;
    assert!(ordinary(&seat).is_none());
    seat.seat = 0;
    seat.local = true;
    assert!(ordinary(&seat).is_none());
}
