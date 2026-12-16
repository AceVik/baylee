//! Adventure openings pass through the real compiled session registry.

use super::{Blocks, NoLoopDetection, PlayerId, Session, opponents, player, scenario, table};
use baylee_engine::{choice::PlayerAction, object::Status, zone::ZoneLocation};
use baylee_world_protocol::{BossOpening, EnemySetup, Opening, Reinforcement, decks::CARDS};

#[test]
fn each_enemy_uses_its_own_difficulty_life_and_opening() {
    let players = [player(0), player(1)];
    let setups = [
        (0, None, BossOpening::Treasure),
        (2, Some(30), BossOpening::Wisdom),
        (1, Some(1), BossOpening::Insight),
    ];
    let mut foes = opponents(setups.len(), 0);
    for (foe, (tier, life, opening)) in foes.iter_mut().zip(setups) {
        foe.tier = tier;
        foe.enemy = EnemySetup {
            life,
            opening: Some(opening),
        };
    }
    let (preset, seats) = scenario::table(&players, &foes, 9, 60, &Blocks::default()).unwrap();
    assert_eq!(seats.len(), 5);
    for (i, profile) in ["novice", "expert", "sharp"].into_iter().enumerate() {
        let seat = players.len() + i;
        assert_eq!(seats[seat].ai.as_deref(), Some(profile));
        assert_eq!(
            preset.seats[seat].controller,
            super::SeatController::Ai(baylee_core::preset::AIProfile::named(profile).unwrap())
        );
    }
    let session = Session::<NoLoopDetection>::with_detection(&preset).unwrap();
    let state = session.state();
    let expected = [(5, 7), (5, 7), (5, 7), (30, 8), (1, 7)];
    for (i, player) in state.players.iter().enumerate() {
        let seat = PlayerId::new(u8::try_from(i).unwrap());
        let cards = state.zones.list(ZoneLocation::Hand(seat)).len();
        assert_eq!((player.life, cards), expected[i]);
    }
    let board = state.zones.list(ZoneLocation::Battlefield);
    assert_eq!(board.len(), 1);
    let treasure = state.object(board[0]).unwrap();
    assert_eq!(treasure.owner, PlayerId::new(2));
    assert_eq!(treasure.token.unwrap().name, "Treasure");
    assert!(treasure.status.contains(Status::TAPPED));
    let effects = &preset.house_rules.adventure;
    assert_eq!(effects.len(), 2);
    assert_eq!((effects[0].seat, effects[0].scry), (2, 0));
    assert_eq!((effects[1].seat, effects[1].scry), (4, 2));
}

#[test]
fn any_invalid_reinforcement_rejects_the_whole_encounter() {
    let players = [player(0)];
    let launch =
        |foes: &[Reinforcement]| scenario::table(&players, foes, 9, 60, &Blocks::default());
    assert!(launch(&[]).is_err());
    assert!(launch(&opponents(5, 0)).is_err());
    let mut foes = opponents(2, 0);
    for bad in [0, 31, u8::MAX] {
        foes[1].enemy.life = Some(bad);
        assert!(launch(&foes).is_err());
    }
    foes[1].enemy.life = None;
    foes[1].tier = 3;
    assert!(launch(&foes).is_err());
}

#[test]
fn a_signature_is_private_even_in_a_teammates_reconnect_snapshot() {
    let game = |signature| {
        let mut hero = player(0);
        hero.opening.signature = signature;
        let (preset, _) = table(&[hero, player(1)], 0, 7, 60, &Blocks::default()).unwrap();
        Session::<NoLoopDetection>::with_detection(&preset).unwrap()
    };
    let mut elves = game(Some(2));
    let mut growth = game(Some(6));
    let mut ordinary = game(None);
    assert_ne!(elves.snapshot_hash(), growth.snapshot_hash());
    for seat in [1, 2, 3].map(PlayerId::new) {
        assert_eq!(elves.observe_view(seat), growth.observe_view(seat));
        assert_eq!(elves.observe_view(seat), ordinary.observe_view(seat));
        assert_eq!(elves.game_static(seat), growth.game_static(seat));
        let snapshot = elves.snapshot(seat);
        assert_eq!(snapshot, growth.snapshot(seat));
        assert_eq!(snapshot, ordinary.snapshot(seat));
    }
}

#[test]
fn each_deal_reserves_a_real_card_without_changing_the_opponent() {
    let mut hero = player(0);
    hero.life = 2;
    hero.opening = Opening {
        signature: Some(6),
        extra_card: true,
        extra_hand: true,
        free_mulligan: true,
        ..Opening::default()
    };
    let card = baylee_cards::decks::by_name(CARDS[6]).unwrap();
    let (preset, _) = table(&[hero], 0, 7, 60, &Blocks::default()).unwrap();
    let opening = preset.house_rules.opening_for(0);
    assert_eq!(opening.maximum_hand, 8);
    assert_eq!(opening.free_mulligans, 2);
    assert_eq!(preset.house_rules.opening_for(1).cards, 7);
    let mut session = Session::<NoLoopDetection>::with_detection(&preset).unwrap();
    let seat = PlayerId::new(0);
    for draw in 0..=2 {
        if draw > 0 {
            session.act(seat, PlayerAction::MulliganTake).unwrap();
        }
        let state = session.state();
        assert_eq!(state.players[0].life, 2);
        let hand = state.zones.list(ZoneLocation::Hand(seat));
        let library = state.zones.list(ZoneLocation::Library(seat));
        assert_eq!((hand.len(), library.len()), (8, 52));
        assert!(
            hand.iter()
                .any(|&id| state.object(id).unwrap().card.unwrap().index == card)
        );
    }
}

#[test]
fn a_selected_creature_moves_out_of_the_deck_and_tokens_are_real_permanents() {
    let mut first = player(1);
    first.opening.permanent = Some(14);
    let mut second = player(2);
    second.opening = Opening {
        companion: true,
        treasure: true,
        food: true,
        ..Opening::default()
    };
    let (preset, _) = table(&[first, second], 0, 9, 60, &Blocks::default()).unwrap();
    let seat = &preset.seats[0];
    let lions = baylee_cards::decks::by_name(CARDS[14]).unwrap();
    assert_eq!(seat.deck.len(), 59);
    assert_eq!(seat.starting_battlefield.len(), 1);
    assert_eq!(seat.starting_battlefield[0].card, lions);
    let session = Session::<NoLoopDetection>::with_detection(&preset).unwrap();
    let state = session.state();
    let board = state.zones.list(ZoneLocation::Battlefield);
    assert_eq!(board.len(), 4);
    let mut tokens = Vec::new();
    for &id in board {
        let object = state.object(id).unwrap();
        if let Some(def) = object.token {
            assert_eq!(object.owner, PlayerId::new(1));
            assert_eq!(
                object.status.contains(Status::TAPPED),
                def.name == "Treasure"
            );
            tokens.push(def.name);
        } else {
            assert_eq!(object.owner, PlayerId::new(0));
            assert_eq!(object.card.unwrap().index, lions);
        }
    }
    tokens.sort_unstable();
    assert_eq!(tokens, ["Food", "Soldier", "Treasure"]);
}

#[test]
fn the_gateway_rechecks_catalogue_choices_and_the_actual_deck() {
    let mut hero = player(0);
    hero.life = 0;
    let rejected = |hero| table(&[hero], 0, 7, 60, &Blocks::default()).is_err();
    assert!(rejected(hero));
    for (signature, permanent, scry) in [
        (Some(255), None, 0), // invalid catalogue offset
        (Some(7), None, 0),   // in deck, forbidden
        (Some(14), None, 0),  // allowed, absent
        (None, Some(14), 0),
        (None, Some(6), 0), // not a creature
        (Some(6), Some(2), 0),
        (None, None, 4),
    ] {
        let mut hero = player(0);
        hero.opening = Opening {
            signature,
            permanent,
            scry,
            ..Opening::default()
        };
        assert!(rejected(hero));
    }
}
