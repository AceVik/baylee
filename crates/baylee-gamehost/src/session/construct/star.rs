//! A complete game behind the admission check. Only the house plays, from
//! its normal views. The recorder and replay reader are the ones a host uses.

use super::Session;
use crate::record::{self, Checked, Line, Recorder, Source};
use baylee_core::ids::{PlayerId, SeatSet};
use baylee_core::preset::{HouseRules, SpecialGameType};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::win::EndReason;

#[test]
fn five_house_players_finish_star_and_every_input_replays_exactly() {
    play(&SpecialGameType::Star);
}

#[test]
fn five_house_players_finish_traitor_and_every_input_replays_exactly() {
    play(&SpecialGameType::Traitor(
        baylee_core::preset::TraitorSettings::default(),
    ));
}

fn play(kind: &SpecialGameType) {
    use baylee_cards::decks::{load_acceptance, preset_for_all};
    let text = include_str!("../../../../../data/acceptance-decks.txt");
    let a = load_acceptance(text, "Allytifact").unwrap();
    let b = load_acceptance(text, "Victory").unwrap();
    let mut preset = preset_for_all(11, &[&a, &b, &a, &b, &a]);
    preset.house_rules = HouseRules {
        game_type: Some(kind.clone()),
        rules_revision: baylee_core::preset::RULES_REVISION,
        ..HouseRules::for_a_table()
    };
    preset.validate().unwrap();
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
    } else {
        assert_eq!(result.reason, EndReason::LastTeamStanding);
        assert!(game.state().traitor_table().unwrap().revealed.is_some());
    }
    let bytes = game.take_record();
    assert_eq!(
        Session::resume_recorded(&bytes).unwrap().snapshot_hash(),
        game.snapshot_hash()
    );
    let mut answered = SeatSet::new();
    let mut inputs = 0;
    for line in record::tests::lines(&bytes) {
        if let Line::Input {
            seat, by, action, ..
        } = line
        {
            assert_eq!(by, Source::House);
            assert!(!matches!(action, PlayerAction::Concede));
            answered.insert(PlayerId::new(seat));
            inputs += 1;
        }
    }
    assert_eq!(answered.len(), 5);
    let replayed = record::replay_exact(&bytes).unwrap();
    assert_eq!(replayed.checked, Checked::Exact);
    assert!(replayed.ended);
    assert_eq!(replayed.inputs, inputs);
    assert_eq!(replayed.engine.snapshot_hash(), game.snapshot_hash());
    assert!(matches!(replayed.engine.pending(), Pending::GameOver(end) if *end == result));
    eprintln!(
        "{kind:?} finished on turn {} with {winners:?}, {inputs} inputs replayed",
        game.state().turn.number
    );
}
