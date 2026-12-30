//! A plane follows its controller's turn and the table's public sides.
use super::*;
use baylee_core::generated::index::{STRONGHOLD_FURNACE, THE_DARK_BARONY, THE_EON_FOG};
use baylee_core::ids::SeatSet;
use baylee_core::preset::{Role, SpecialGameType, TraitorSettings, star_enemies};

fn five(kind: SpecialGameType, plane: CardIndex) -> Bench {
    let mut settings = table(&[plane.get()], &[]);
    settings.house_rules.starting_player = None;
    settings.house_rules.game_type = Some(kind);
    settings.seats.resize(5, settings.seats[0].clone());
    let hand = vec![entry(&settings, forest())];
    for seat in &mut settings.seats {
        seat.starting_hand = Some(hand.clone());
    }
    let mut game = game(&settings, vec![]);
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.apply(player, PlayerAction::MulliganKeep).unwrap();
    }
    game
}

fn traitor() -> SpecialGameType {
    SpecialGameType::Traitor(TraitorSettings::default())
}

#[test]
fn archenemy_allies_roll_separately_and_the_next_lead_inherits_the_plane() {
    let mut settings = four_seats(false);
    settings.house_rules.starting_player = None;
    settings.house_rules.game_type = Some(SpecialGameType::Archenemy(
        baylee_core::preset::ArchenemySettings {
            boss: B.get(),
            ..Default::default()
        },
    ));
    let mut game = game(&settings, vec![plane(HILL, "Hill", &[])]);
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.apply(player, PlayerAction::MulliganKeep).unwrap();
    }
    while let Pending::ChooseCards {
        player,
        prompt: crate::choice::ChoicePrompt::OpeningHandAction,
        ..
    } = *game.pending()
    {
        game.apply(player, PlayerAction::ChooseObjects { objects: vec![] })
            .unwrap();
    }
    to_main(&mut game, B);
    check_owner(&game, B);
    to_main(&mut game, A);
    check_owner(&game, A);
    let plane = up(&game);
    for seat in [A, C, D] {
        if seat == D {
            // C's action reopened the priority round for the entire team.
            assert_eq!(offer(&game).0, A);
            game.apply(A, PlayerAction::PassPriority).unwrap();
        }
        assert_eq!(offer(&game).0, seat);
        assert_eq!(cost(&game), Some(0));
        add_pool(&mut game, seat, ManaColor::Green, 1);
        next_face(&mut game, 2);
        game.apply(seat, ROLL).unwrap();
        assert_eq!(cost(&game), Some(1));
        game.apply(seat, PlayerAction::PassPriority).unwrap();
    }
    game.apply(A, PlayerAction::Concede).unwrap();
    assert_eq!(game.state.turn.active, C);
    assert_eq!(up(&game), plane);
    check_owner(&game, C);
}

fn holder(game: &Bench, role: Role) -> PlayerId {
    (0..5)
        .map(PlayerId::new)
        .find(|&p| game.state.own_role(p) == Some(role))
        .unwrap()
}

#[test]
fn chaos_on_the_dark_barony_asks_only_the_controllers_opponents_to_discard() {
    for kind in [SpecialGameType::Star, traitor()] {
        let mut game = five(kind, THE_DARK_BARONY);
        let (roller, opponents) = if let Some(roles) = game.state.traitor_table() {
            (
                holder(&game, Role::Traitor),
                [roles.baron].into_iter().collect(),
            )
        } else {
            (A, star_enemies(A))
        };
        to_main(&mut game, roller);
        check_owner(&game, roller);
        next_face(&mut game, 1);
        game.apply(roller, ROLL).unwrap();
        assert_eq!(top(&game).controller, roller);
        let mut asked = SeatSet::new();
        for _ in 0..12 {
            let pending = game.pending();
            let player = pending.asked().unwrap();
            if let Pending::ChooseCards { options, .. } = pending {
                asked.insert(player);
                let action = PlayerAction::ChooseObjects {
                    objects: vec![options[0]],
                };
                game.apply(player, action).unwrap();
            } else if asked.is_empty() {
                game.apply(player, PlayerAction::PassPriority).unwrap();
            } else {
                break;
            }
        }
        assert_eq!(asked, opponents);
        for player in (0..5).map(PlayerId::new) {
            assert_eq!(
                game.state.zones.list(ZoneLocation::Graveyard(player)).len(),
                usize::from(opponents.contains(player))
            );
        }
    }
}

#[test]
fn the_next_seat_in_turn_order_inherits_the_plane_when_its_controller_leaves() {
    for kind in [SpecialGameType::Star, traitor()] {
        let mut game = five(kind, THE_EON_FOG);
        let active = game.state.turn.active;
        to_main(&mut game, active);
        let id = up(&game);
        game.apply(active, PlayerAction::Concede).unwrap();
        check_owner(&game, PlayerId::new((active.get() + 1) % 5));
        assert_eq!(up(&game), id);
    }
}

#[test]
fn the_truce_keeps_the_baron_out_of_the_furnaces_chaos_targets() {
    let mut game = five(traitor(), STRONGHOLD_FURNACE);
    let roller = holder(&game, Role::Traitor);
    let baron = holder(&game, Role::Baron);
    let loyal = holder(&game, Role::Peasant);
    to_main(&mut game, roller);
    assert!(game.state.truce(roller, baron));
    next_face(&mut game, 1);
    game.apply(roller, ROLL).unwrap();
    let Pending::ChooseTargets {
        player,
        player_options,
        ..
    } = game.pending()
    else {
        panic!("no chaos targets");
    };
    assert_eq!(*player, roller);
    assert!(!player_options.contains(&baron));
    assert!(player_options.contains(&loyal));
    let aim = |p| PlayerAction::ChooseTargets {
        objects: vec![],
        players: vec![p],
    };
    assert!(game.apply(roller, aim(baron)).is_err());
    game.apply(roller, aim(loyal)).unwrap();
    settle(&mut game, roller);
    assert_eq!(game.state.players[usize::from(loyal.get())].life, 18);
}
