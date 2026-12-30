use super::*;
use baylee_core::preset::TableModes;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::session::Session;

#[test]
fn only_the_hosts_deck_is_needed_and_every_copy_uses_its_own_chair() {
    let mut game = lobby::LobbyGame::blank("shared".into(), 1);
    game.setup.modes.same_deck = true;
    let mut list = deck(&["30 Forest # personal", "30 Island"], &[]);
    list.sideboard = vec!["1 Mountain # private".into()];
    game.seats = vec![
        chair(0, SeatKind::Human, None),
        chair(1, SeatKind::Human, Some(list)),
        chair(2, SeatKind::Ai, None),
    ];
    game.host = game.seats[1].account_id.clone();
    for seat in &mut game.seats[..2] {
        seat.seat_token_hash = Some("taken".into());
        seat.said_ready = true;
    }
    let public = game.shared_list().unwrap();
    assert_eq!(public.cards, ["30 Forest", "30 Island"]);
    assert_eq!(public.sideboard, ["1 Mountain"]);
    assert!(game.all_ready());
    let preset = table_preset(&Blocks::default(), &game, 4).ok().unwrap();
    assert!(
        preset
            .seats
            .iter()
            .all(|seat| seat.deck == preset.seats[0].deck && seat.sideboard.len() == 1)
    );
    assert!(matches!(
        preset.seats[2].controller,
        baylee_core::preset::SeatController::Ai(_)
    ));
    let mut session =
        Session::<baylee_engine::engine::NoLoopDetection>::with_detection(&preset).unwrap();
    session.pump();
    let hand = |i| {
        session
            .observe_view(baylee_core::ids::PlayerId::new(i))
            .hand
            .iter()
            .map(|card| card.card)
            .collect::<Vec<_>>()
    };
    assert_ne!(hand(0), hand(1));
    game.state = crate::LobbyState::Over;
    assert!(crate::routes::rematch::may_rematch(&game, "account-0").is_ok());
    game.state = crate::LobbyState::Waiting;
    game.reset_shared_ready();
    assert!(!game.all_ready());
    game.hand_to("account-0".into());
    assert!(game.shared_list().is_none());
    assert!(table_preset(&Blocks::default(), &game, 4).is_err());
}

#[test]
fn same_deck_keeps_each_chairs_appearance_and_the_list_for_a_rematch() {
    let mut game = lobby::LobbyGame::blank("shared".into(), 1);
    game.setup.modes.same_deck = true;
    game.seats = ["60 Forest", "60 Island"]
        .into_iter()
        .enumerate()
        .map(|(at, row)| {
            let mut personal = deck(&[row], &[]);
            personal.sleeve = Some(format!("sleeve-{at}"));
            personal.playmat = Some(format!("mat-{at}"));
            chair(at, SeatKind::Human, Some(personal))
        })
        .collect();
    game.host = game.seats[0].account_id.clone();
    let again = lobby::LobbyGame::rematch_of(&game, "again".into(), 2);
    for room in [&game, &again] {
        let preset = table_preset(&Blocks::default(), room, 4).ok().unwrap();
        assert_eq!(preset.seats[0].deck, preset.seats[1].deck);
        assert_eq!(room.shared_list().unwrap().cards, ["60 Forest"]);
        let worn = crate::routes::table_view::dressed(room, false, false);
        assert_eq!(worn[&0].sleeve.as_deref(), Some("sleeve-0"));
        assert_eq!(worn[&1].sleeve.as_deref(), Some("sleeve-1"));
        assert_eq!(worn[&0].playmat.as_deref(), Some("mat-0"));
        assert_eq!(worn[&1].playmat.as_deref(), Some("mat-1"));
    }
}

#[test]
fn a_table_mode_cannot_deal_a_blocked_card_beside_the_decks() {
    let mut game = lobby::LobbyGame::blank("table".into(), 1);
    game.seats = (0..2)
        .map(|at| chair(at, SeatKind::Human, Some(deck(&["60 Forest"], &[]))))
        .collect();
    let blocks = Blocks::default();
    for name in ["Island", "Shiv"] {
        blocks.set(vec![Block {
            index: index(name).get(),
            name: name.into(),
            reason: "a fault".into(),
            until: None,
        }]);
        game.setup.modes = TableModes::default();
        assert!(table_preset(&blocks, &game, 4).is_ok());
        game.setup.modes = TableModes::supported();
        game.setup.modes.same_deck = false;
        assert!(table_preset(&blocks, &game, 4).is_err());
    }
}

#[test]
fn five_lands_and_planechase_and_two_heads_start_together() {
    let mut game = lobby::LobbyGame::blank("table".into(), 1);
    game.seats = [2, 1, 2, 1]
        .into_iter()
        .enumerate()
        .map(|(at, team)| {
            let mut seat = chair(at, SeatKind::Human, Some(deck(&["60 Forest"], &[])));
            seat.team = Some(team);
            seat
        })
        .collect();
    game.setup.two_headed_giant = true;
    game.setup.starting_life = 30;
    game.host = Some("host".into());
    game.seats[0].account_id = game.host.clone();
    game.setup.modes = TableModes::supported();
    let blocks = Blocks::default();
    let preset = table_preset(&blocks, &game, 4).ok().unwrap();
    assert!(preset.house_rules.two_headed_giant);
    assert_eq!(preset.house_rules.modes, game.setup.modes);
    assert_eq!(
        preset.house_rules.planar_deck.len(),
        baylee_cards::planes().count()
    );
    let mut session =
        Session::<baylee_engine::engine::NoLoopDetection>::with_detection(&preset).unwrap();
    session.pump();
    for seat in 0..4 {
        let view = session.observe_view(baylee_core::ids::PlayerId::new(seat));
        assert_eq!(view.battlefield_of(view.seat).count(), 5);
        assert!(
            view.battlefield_of(view.seat)
                .all(|land| !land.status.contains(baylee_view::ObjectStatus::TAPPED))
        );
    }
    let roll = baylee_core::ids::GrantedActionId::PLANAR_ROLL;
    for _ in 0..96 {
        let seat = session.pending().asked().unwrap();
        let action = match session.pending() {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { legal, .. }
                if legal.granted_actions.iter().any(|g| g.id == roll) =>
            {
                break;
            }
            Pending::Priority { .. } => PlayerAction::PassPriority,
            _ => session.house_action(seat).unwrap(),
        };
        session.act(seat, action).unwrap();
    }
    let roller = session.pending().asked().unwrap();
    session
        .act(roller, PlayerAction::TakeGrantedAction { id: roll })
        .expect("a head may roll");
    let mut rematch = lobby::LobbyGame::rematch_of(&game, "again".into(), 2);
    assert_eq!(rematch.setup.modes, game.setup.modes);
    rematch.host.clone_from(&game.host);
    rematch.seats = game.seats.clone();
    let second = table_preset(&blocks, &rematch, 5).ok().unwrap();
    assert_eq!(
        second.house_rules.planar_deck,
        preset.house_rules.planar_deck
    );
    assert!(
        second
            .seats
            .iter()
            .all(|seat| seat.starting_battlefield.len() == 5)
    );
}
