use super::*;
use baylee_core::preset::LoopPolicy;
use baylee_engine::engine::NoLoopDetection;

#[test]
fn a_special_game_type_is_preserved_in_a_complete_engine_order() {
    let mut preset = duel(60);
    preset.seats.resize(5, preset.seats[1].clone());
    preset.house_rules.game_type = Some(baylee_core::preset::SpecialGameType::Star);
    preset.validate().unwrap();
    let mut runner = EngineRunner::new();
    setup(&mut runner, &preset);
    assert!(runner.session().unwrap().state().has_variant());
}

#[test]
fn traitor_and_hidden_teams_never_broadcast_a_seats_private_reasoning() {
    use baylee_core::preset::{HiddenTeamsSettings, SpecialGameType, TraitorSettings};
    for kind in [
        SpecialGameType::Traitor(TraitorSettings::default()),
        SpecialGameType::HiddenTeams(HiddenTeamsSettings {
            sizes: vec![2, 3],
            top_cards: 8,
        }),
    ] {
        let mut preset = duel(60);
        preset.seats.resize(5, preset.seats[1].clone());
        preset.house_rules.game_type = Some(kind);
        let mut runner = EngineRunner::new();
        setup(&mut runner, &preset);
        assert!(runner.session().unwrap().state().has_variant());
        runner.attached.push(1);
        assert!(
            runner
                .reasoning(baylee_core::ids::PlayerId::new(0), v1::AiLog::default())
                .is_empty()
        );
    }
}

#[test]
fn a_ranked_duel_with_either_table_mode_is_refused_by_name() {
    for lands in [false, true] {
        let mut preset = duel(60);
        preset.house_rules.ranked_duel = true;
        if lands {
            preset.house_rules.modes.five_lands = true;
        } else {
            preset.house_rules.modes.planechase =
                baylee_core::preset::TableModes::supported().planechase;
        }
        let mut runner = EngineRunner::new();
        let refused = setup(&mut runner, &preset);
        assert!(runner.session().is_none());
        assert!(
            matches!(refused[0].msg.as_ref(), Some(v1::envelope::Msg::GameEnded(end)) if end.reason.contains("table modes"))
        );
    }
}

#[test]
fn the_off_transport_driver_admits_only_off_games() {
    let mut runner = EngineRunner::<NoLoopDetection>::default();
    let legacy = duel(60);
    let refused = setup(&mut runner, &legacy);
    assert!(runner.session().is_none());
    assert!(matches!(
        refused.as_slice(),
        [Envelope {
            msg: Some(v1::envelope::Msg::GameEnded(_))
        }]
    ));
    let mut off = legacy;
    off.house_rules.loop_policy = LoopPolicy::Off;
    let mut runner = EngineRunner::<NoLoopDetection>::default();
    setup(&mut runner, &off);
    assert!(runner.session().is_some());
}

#[test]
fn the_enabled_transport_driver_does_not_silently_enable_an_off_game() {
    let mut preset = duel(60);
    preset.house_rules.loop_policy = LoopPolicy::Off;
    let mut runner = EngineRunner::new();
    let refused = setup(&mut runner, &preset);
    assert!(runner.session().is_none());
    assert!(matches!(
        refused.as_slice(),
        [Envelope {
            msg: Some(v1::envelope::Msg::GameEnded(_))
        }]
    ));
}
