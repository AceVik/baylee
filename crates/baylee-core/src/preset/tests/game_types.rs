use super::*;
use crate::{ids::PlayerId, wire};

/// The legacy house and room JSON is pinned by `modes_absent_write_no_byte`.
/// Pin the positional bytes too, including the fields after the house rules.
#[test]
fn legacy_table_bytes() {
    assert_eq!(wire::encode(&RoomSetup::default()), [80, 1, 0]);
    let house = [1, 0, 0, 0, 180, 1, 60, 0, 1, 1, 0, 1];
    assert_eq!(wire::encode(&HouseRules::default()), house);
    assert_eq!(
        wire::encode(&HouseRules::for_a_table()),
        [1, 0, 0, 0, 180, 1, 60, 0, 1, 1, 0, 1, 1, 1]
    );
    for (mut rules, bytes) in [
        (
            HouseRules::new_table(),
            &[1, 0, 0, 2, 180, 1, 60, 0, 1, 1, 0, 1, 1, 1, 1, 1, 8][..],
        ),
        (
            HouseRules::ranked(),
            &[1, 1, 1, 0, 1, 172, 2, 60, 0, 1, 1, 0, 0, 1, 1, 1, 1, 8, 1],
        ),
    ] {
        rules.rules_revision = 8;
        assert_eq!(wire::encode(&rules), bytes);
        let json = serde_json::to_string(&rules).unwrap();
        assert!(!json.contains("game_type"));
        assert_eq!(serde_json::from_str::<HouseRules>(&json).unwrap(), rules);
    }
    let mut game = preset(2, 1, 0);
    for seat in &mut game.seats {
        if let SeatController::Ai(profile) = &mut seat.controller {
            profile.generation = 41;
        }
    }
    let seat = [
        1, 0, 100, 2, 1, 1, 0, 41, 3, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    let bytes = [
        &[0, 1][..],
        &house,
        &[0, 1, 16],
        &[0; 16],
        &[2, 69, 78, 0, 0, 0, 2],
        &seat,
        &seat,
    ]
    .concat();
    assert_eq!(wire::encode(&game), bytes);
}

#[test]
fn types_are_resolved_without_changing_the_old_fields() {
    for (chairs, teams, giant, expected) in [
        (2, false, false, GameType::Duel),
        (5, false, false, GameType::FreeForAll),
        (2, true, false, GameType::Teams),
        (4, true, true, GameType::TwoHeadedGiant),
    ] {
        let mut game = preset(chairs, 1, 0);
        game.house_rules.two_headed_giant = giant;
        for (seat, team) in game
            .seats
            .iter_mut()
            .zip(expected.initial_teams(chairs).unwrap())
        {
            seat.team = team;
        }
        assert_eq!(GameType::resolve(chairs, teams, giant, None), expected);
        assert_eq!(GameType::validate_seats(&game), Ok(expected));
        assert!(expected.hosted());
        game.validate().unwrap();
        let json = serde_json::to_string(&game).unwrap();
        assert!(!json.contains("game_type"));
        assert_eq!(serde_json::from_str::<GamePreset>(&json).unwrap(), game);
    }
}

#[test]
fn the_create_sheet_and_presets_use_the_same_combinations() {
    let modes = with_modes(1).house_rules.modes;
    for kind in GameType::ALL {
        for chairs in 0..=9 {
            assert_eq!(
                kind.initial_teams(chairs).is_some(),
                kind.seat_bounds().contains(&chairs)
            );
        }
        assert!(kind.compatible_modes(&TableModes {
            five_lands: true,
            ..TableModes::default()
        }));
        assert_eq!(kind.compatible_modes(&modes), kind.rules().planechase);
        assert!(kind.rules().commander);
    }
    assert_eq!(GameType::TwoHeadedGiant.rules().same_deck, SameDeck::Any);
    assert_eq!(GameType::Traitor.seat_bounds(), 4..=8);
    assert_eq!(GameType::Star.initial_teams(5), Some(vec![None; 5]));
    let mut room = RoomSetup {
        game_type: Some(SpecialGameType::Star),
        ..RoomSetup::default()
    };
    for chairs in 2..=8 {
        let mut game = preset(chairs, 1, 0);
        game.house_rules.game_type = room.game_type.clone();
        assert_eq!(game.validate().is_ok(), chairs == 5);
        assert_eq!(room.validate(chairs).is_ok(), chairs == 5);
    }
    assert!(GameType::validate_room(&room, 5, true).is_err());
    room.two_headed_giant = true;
    assert!(room.validate(5).is_err());
    room.two_headed_giant = false;
    room.modes = modes;
    room.validate_for_host(5).unwrap();
    room.game_type = Some(SpecialGameType::Traitor(TraitorSettings::default()));
    room.validate_for_host(5).unwrap();
}

#[test]
fn hosts_and_engine_accept_star_only_on_its_own_terms() {
    let setup: RoomSetup = serde_json::from_str(r#"{"game_type":"Star"}"#).unwrap();
    assert_eq!(setup.game_type, Some(SpecialGameType::Star));
    setup.validate_for_host(5).unwrap();
    let mut game = preset(5, 1, 0);
    game.house_rules.game_type = setup.game_type;
    game.house_rules.modes.five_lands = true;
    game.validate().unwrap();
    assert_eq!(
        serde_json::from_slice::<GamePreset>(&serde_json::to_vec(&game).unwrap()).unwrap(),
        game
    );
    let conflicts: &[fn(&mut GamePreset)] = &[
        |p| p.seats[0].team = Some(1),
        |p| p.house_rules.two_headed_giant = true,
        |p| p.house_rules.starting_player = Some(0),
        |p| p.house_rules.challenge_policy_seed = Some(0),
        |p| {
            p.house_rules.rule_pack = Some(RulePackSetup {
                pack: 1,
                revision: 1,
                seats: vec![],
            });
        },
        |p| p.format = FormatId::Custom,
    ];
    for conflict in conflicts {
        let mut bad = game.clone();
        conflict(&mut bad);
        assert_eq!(bad.validate(), Err(PresetError::GameTypeConflict));
    }
    game.house_rules = HouseRules {
        game_type: Some(SpecialGameType::Star),
        ..HouseRules::ranked()
    };
    assert!(!game.house_rules.is_ranked());
    assert_eq!(game.validate(), Err(PresetError::GameTypeConflict));
}

#[test]
fn a_future_type_never_becomes_an_ordinary_table() {
    for bad in [
        r#"{"game_type":"Unknown"}"#,
        r#"{"game_type":{"Star":{"team":1}}}"#,
    ] {
        assert!(serde_json::from_str::<RoomSetup>(bad).is_err());
    }
    let game = preset(5, 1, 0);
    let mut json = serde_json::to_value(&game).unwrap();
    json["house_rules"]["game_type"] = "Unknown".into();
    assert!(serde_json::from_value::<GamePreset>(json).is_err());
}

#[test]
fn archenemy_chairs_and_individual_totals_are_checked_at_both_boundaries() {
    for (count, boss, life, valid) in [
        (2, 0, 20, false),
        (3, 2, 1, true),
        (4, 3, 999, true),
        (4, 4, 10, false),
        (5, 0, 20, false),
        (3, 0, 0, false),
        (4, 1, 1000, false),
    ] {
        let settings = ArchenemySettings {
            boss,
            boss_life: None,
            ally_life: Some(life),
        };
        let room = RoomSetup {
            game_type: Some(SpecialGameType::Archenemy(settings)),
            ..RoomSetup::default()
        };
        let mut game = preset(count, 1, 0);
        game.house_rules.game_type = room.game_type.clone();
        assert_eq!(room.validate(count).is_ok(), valid);
        assert_eq!(game.validate().is_ok(), valid);
        assert_eq!(
            serde_json::from_slice::<RoomSetup>(&serde_json::to_vec(&room).unwrap()).unwrap(),
            room
        );
        assert_eq!(settings.life(usize::from(boss), 40), 80);
    }
}

#[test]
fn hidden_teams_allow_every_partition_of_the_seats_and_no_assigned_teams_or_giants() {
    for count in 2_u8..=8 {
        for cuts in 1_u8..(1 << (count - 1)) {
            let mut sizes = vec![1];
            for i in 0..count - 1 {
                if cuts & (1 << i) == 0 {
                    *sizes.last_mut().unwrap() += 1;
                } else {
                    sizes.push(1);
                }
            }
            let setup = RoomSetup {
                game_type: Some(SpecialGameType::HiddenTeams(HiddenTeamsSettings {
                    sizes,
                    top_cards: 10,
                })),
                modes: TableModes::supported(),
                ..RoomSetup::default()
            };
            let n = usize::from(count);
            setup.validate_for_host(n).unwrap();
            assert!(GameType::validate_room(&setup, n, true).is_err());
            let mut game = preset(n, 1, 0);
            game.house_rules.game_type = setup.game_type;
            game.validate().unwrap();
            game.house_rules.two_headed_giant = true;
            assert!(game.validate().is_err());
        }
    }
    for (sizes, top_cards) in [
        (vec![2, 2], 0),
        (vec![0, 4], 10),
        (vec![4], 10),
        (vec![2, 1], 10),
    ] {
        let mut game = preset(4, 1, 0);
        game.house_rules.game_type = Some(SpecialGameType::HiddenTeams(HiddenTeamsSettings {
            sizes,
            top_cards,
        }));
        assert!(game.validate().is_err());
    }
}

#[test]
fn emperor_defaults_to_wide_and_accepts_all_modes_and_loop_policies() {
    let mut room: RoomSetup = serde_json::from_str(r#"{"game_type":{"Emperor":{}}}"#).unwrap();
    assert_eq!(
        room.game_type,
        Some(SpecialGameType::Emperor(EmperorSettings::default()))
    );
    assert_eq!(
        serde_json::to_value(&room).unwrap()["game_type"]["Emperor"]["range"],
        "wide"
    );
    room.modes = TableModes::supported();
    for policy in [
        LoopPolicy::Off,
        LoopPolicy::RunOnceThenBreak,
        LoopPolicy::CompRulesDraw,
    ] {
        room.loop_policy = Some(policy);
        room.validate_for_host(6).unwrap();
    }
    let mut game = preset(6, 1, 0);
    game.house_rules.game_type = room.game_type;
    game.house_rules.loop_policy = LoopPolicy::Off;
    assert!(game.validate().is_ok());
    let official: RoomSetup =
        serde_json::from_str(r#"{"game_type":{"Emperor":{"range":"official"}}}"#).unwrap();
    game.house_rules.game_type = official.game_type;
    assert_eq!(game.validate(), Err(PresetError::GameTypeConflict));
    assert!(
        serde_json::from_str::<RoomSetup>(r#"{"game_type":{"Emperor":{"range":"other"}}}"#)
            .is_err()
    );
}

#[test]
fn emperor_chairs_determine_the_teams() {
    let mut room = RoomSetup {
        game_type: Some(SpecialGameType::Emperor(EmperorSettings {
            range: EmperorRange::Official,
        })),
        ..RoomSetup::default()
    };
    room.validate_for_host(6).unwrap();
    room.loop_policy = Some(LoopPolicy::Off);
    assert!(room.validate_for_host(6).is_err());
    room.loop_policy = None;
    room.modes = TableModes::supported();
    assert_eq!(
        room.validate_for_host(6).unwrap_err(),
        "Planechase needs wide range because planes ignore range limits."
    );
    let mut game = preset(6, 1, 0);
    game.house_rules.game_type = room.game_type;
    game.house_rules.loop_policy = LoopPolicy::CompRulesDraw;
    assert!(game.validate().is_ok());
    let teams = GameType::Emperor.initial_teams(6).unwrap();
    assert_eq!(teams, [1, 1, 1, 2, 2, 2].map(Some));
    for (seat, team) in game.seats.iter_mut().zip(teams) {
        seat.team = team;
    }
    assert!(game.validate().is_ok());
    game.seats[0].team = Some(2);
    assert_eq!(game.validate(), Err(PresetError::GameTypeConflict));
    game.seats[0].team = Some(1);
    game.seats.pop();
    assert_eq!(
        game.validate(),
        Err(PresetError::GameTypeSeats(GameType::Emperor))
    );
}

#[test]
fn each_type_keeps_its_own_public_settings() {
    let room: RoomSetup = serde_json::from_str(r#"{"game_type":{"Traitor":{}}}"#).unwrap();
    assert_eq!(
        room.game_type,
        Some(SpecialGameType::Traitor(TraitorSettings::default()))
    );
    assert_eq!(TraitorSettings::default().truce_rounds, 3);
    assert!(room.validate(4).is_ok());
    let room: RoomSetup =
        serde_json::from_str(r#"{"game_type":{"HiddenTeams":{"sizes":[1,2,2]}}}"#).unwrap();
    assert_eq!(
        room.game_type,
        Some(SpecialGameType::HiddenTeams(HiddenTeamsSettings {
            sizes: vec![1, 2, 2],
            top_cards: 10,
        }))
    );
    assert!(room.validate(5).is_ok());
    assert!(room.validate(6).is_err());
    room.validate_for_host(5).unwrap();
    for bad in [
        r#"{"game_type":{"Traitor":{"role":"Baron"}}}"#,
        r#"{"game_type":{"HiddenTeams":{"sizes":[2,2],"teams":[0,1,1,0]}}}"#,
        r#"{"game_type":{"HiddenTeams":{"sizes":[2,2],"truce_rounds":0}}}"#,
    ] {
        assert!(serde_json::from_str::<RoomSetup>(bad).is_err());
    }
}

#[test]
fn the_star_is_symmetric_and_has_no_sixth_seat() {
    for i in 0..5 {
        let seat = PlayerId::new(i);
        let enemies = star_enemies(seat);
        assert_eq!(enemies.len(), 2);
        for other in enemies.iter() {
            assert!(star_enemies(other).contains(seat));
        }
    }
    assert!(star_enemies(PlayerId::new(u8::MAX)).is_empty());
}
