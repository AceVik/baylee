use super::*;
use baylee_core::preset::TableModes;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::session::Session;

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
