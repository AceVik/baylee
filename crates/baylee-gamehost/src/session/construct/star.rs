//! A complete game behind the admission check. Only the house plays, from
//! its normal views. The recorder and replay reader are the ones a host uses.

use super::Session;
use crate::record::{self, Checked, Line, Recorder, Source};
use baylee_core::ids::{PlayerId, SeatSet};
use baylee_core::preset::{
    HouseRules, PlanarSet, Planechase, RoomSetup, SpecialGameType, TableModes,
};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::win::EndReason;

#[test]
fn five_house_players_finish_star_and_every_input_replays_exactly() {
    play(&SpecialGameType::Star, TableModes::default());
}

#[test]
fn five_house_players_finish_traitor_and_every_input_replays_exactly() {
    play(
        &SpecialGameType::Traitor(baylee_core::preset::TraitorSettings::default()),
        TableModes::default(),
    );
}

#[test]
fn five_house_players_replay_star_with_planechase_and_five_lands() {
    play(&SpecialGameType::Star, planechase_and_five_lands());
}

#[test]
fn five_house_players_replay_traitor_with_planechase_and_five_lands() {
    play(
        &SpecialGameType::Traitor(baylee_core::preset::TraitorSettings::default()),
        planechase_and_five_lands(),
    );
}

#[test]
fn six_house_players_in_three_hidden_teams_of_two_replay_every_input() {
    play(
        &SpecialGameType::HiddenTeams(baylee_core::preset::HiddenTeamsSettings {
            sizes: vec![2, 2, 2],
            top_cards: 10,
        }),
        TableModes::default(),
    );
}

#[test]
fn six_house_players_in_two_hidden_teams_of_three_replay_every_input_with_both_modes() {
    play(
        &SpecialGameType::HiddenTeams(baylee_core::preset::HiddenTeamsSettings {
            sizes: vec![3, 3],
            top_cards: 10,
        }),
        planechase_and_five_lands(),
    );
}

// The seats alternate two different lists, so Same Deck stays off.
fn planechase_and_five_lands() -> TableModes {
    TableModes {
        planechase: Some(Planechase {
            sets: vec![PlanarSet::First2009],
        }),
        five_lands: true,
        ..TableModes::default()
    }
}

fn deal(kind: &SpecialGameType, modes: TableModes) -> baylee_core::preset::GamePreset {
    use baylee_cards::decks::{load_acceptance, preset_for_all};
    let text = include_str!("../../../../../data/acceptance-decks.txt");
    let a = load_acceptance(text, "Allytifact").unwrap();
    let b = load_acceptance(text, "Victory").unwrap();
    let hidden = matches!(kind, SpecialGameType::HiddenTeams(_));
    let mut decks = vec![&a, &b, &a, &b, &a];
    if hidden {
        decks.push(&b);
    }
    let mut preset = preset_for_all(11, &decks);
    preset.house_rules = HouseRules {
        game_type: Some(kind.clone()),
        rules_revision: baylee_core::preset::RULES_REVISION,
        ..HouseRules::for_a_table()
    };
    let with_modes = !modes.is_none();
    if with_modes {
        let room = RoomSetup {
            game_type: Some(kind.clone()),
            modes,
            ..RoomSetup::default()
        };
        baylee_cards::decks::apply_room_setup(&mut preset, &room).unwrap();
        assert!(
            preset
                .seats
                .iter()
                .all(|seat| seat.starting_battlefield.len() == 5)
        );
        assert!(!preset.house_rules.planar_deck.is_empty());
    }
    preset.validate().unwrap();
    preset
}

fn play(kind: &SpecialGameType, modes: TableModes) {
    let with_modes = !modes.is_none();
    let preset = deal(kind, modes);
    let mut game = Session::new(&preset).unwrap();
    game.record = Some(Recorder::new(
        &preset,
        record::this_build(),
        &game.engine,
        None,
    ));
    game.pump_at_most(20_000);
    let Pending::GameOver(result) = *game.pending() else {
        panic!("the house stopped on {:?}", game.pending());
    };
    let winners = game.winning_seats(result);
    assert!(!winners.is_empty());
    if *kind == SpecialGameType::Star {
        assert_eq!(result.reason, EndReason::Star);
        for seat in &winners {
            assert!(!game.state().has_left(*seat));
            assert!(
                baylee_core::preset::star_enemies(*seat)
                    .iter()
                    .all(|enemy| game.state().has_left(enemy))
            );
        }
    } else if matches!(kind, SpecialGameType::HiddenTeams(_)) {
        assert_eq!(result.reason, EndReason::LastTeamStanding);
        let table = game.spectator_view().table.unwrap().division.unwrap();
        let winner = table.team(winners[0]).unwrap();
        for seat in (0..6).map(PlayerId::new) {
            assert_eq!(table.team(seat).unwrap() == winner, winners.contains(&seat));
        }
    } else {
        assert_eq!(result.reason, EndReason::LastTeamStanding);
        let table = game.spectator_view().table.unwrap();
        assert!(table.final_traitor.is_some());
        if !with_modes {
            assert!(game.state().traitor_table().unwrap().revealed.is_some());
        }
    }
    let bytes = game.take_record();
    assert_eq!(
        Session::resume_recorded(&bytes).unwrap().snapshot_hash(),
        game.snapshot_hash()
    );
    let mut answered = SeatSet::new();
    let mut inputs = 0;
    let mut rolls = 0;
    for line in record::tests::lines(&bytes) {
        if let Line::Input {
            seat, by, action, ..
        } = line
        {
            assert_eq!(by, Source::House);
            assert!(!matches!(action, PlayerAction::Concede));
            if matches!(action, PlayerAction::TakeGrantedAction { id } if id == baylee_core::ids::GrantedActionId::PLANAR_ROLL)
            {
                rolls += 1;
            }
            answered.insert(PlayerId::new(seat));
            inputs += 1;
        }
    }
    assert_eq!(answered.len(), preset.seats.len());
    assert_eq!(rolls > 0, with_modes);
    let replayed = record::replay_exact(&bytes).unwrap();
    assert_eq!(replayed.checked, Checked::Exact);
    assert!(replayed.ended);
    assert_eq!(replayed.inputs, inputs);
    assert_eq!(replayed.engine.snapshot_hash(), game.snapshot_hash());
    assert!(matches!(replayed.engine.pending(), Pending::GameOver(end) if *end == result));
    eprintln!(
        "{kind:?} finished on turn {} with {winners:?}, {rolls} rolls, {inputs} inputs replayed",
        game.state().turn.number
    );
}
