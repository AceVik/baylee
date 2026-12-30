//! Deployment uses the existing card click, tap and controller commands.
use super::{
    LegalActions, Pending, PlayerAction, PlayerId, activate_card, armed_keys, cursor_grid, obj,
};
use baylee_client_core::{
    prefs::Action,
    test_support::{ViewBuilder, printed},
};
use baylee_engine::choice::{DEPLOY_CREATURE, TargetPrompt, granted_slot};

fn ready() -> crate::Duel {
    let mut bear = printed(7, 0, "Grizzly Bears", 2);
    bear.grants = vec![baylee_view::GrantSource {
        slot: granted_slot(DEPLOY_CREATURE).unwrap(),
        taps: true,
        ..Default::default()
    }];
    let mut duel = crate::Duel::default();
    duel.receive_view(ViewBuilder::new(6).with_battlefield(0, [bear]).build());
    duel.receive_choice(Pending::Priority {
        player: PlayerId::new(0),
        legal: Box::new(LegalActions {
            can_pass: true,
            abilities: vec![(obj(7), DEPLOY_CREATURE)],
            ..Default::default()
        }),
    });
    crate::rebuild_board(&mut duel);
    duel
}

fn choose_teammate(mut duel: crate::Duel) {
    let emperor = PlayerId::new(1);
    assert_eq!(
        duel.outbox(),
        [PlayerAction::ActivateAbility {
            source: obj(7),
            ability_index: DEPLOY_CREATURE
        }]
    );
    duel.receive_choice(Pending::ChooseTargets {
        player: PlayerId::new(0),
        options: vec![],
        player_options: vec![emperor],
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    });
    let question = duel.interaction.as_mut().unwrap();
    let _ = question.toggle_player(emperor);
    assert_eq!(
        question.confirm(),
        Some(PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![emperor]
        })
    );
}

#[test]
fn click_and_touch_open_the_row_then_confirm() {
    for touch in [false, true] {
        let mut duel = ready();
        duel.lands_take_two = touch;
        activate_card(&mut duel, obj(7));
        assert_eq!(duel.ability_menu, Some(obj(7)));
        assert!(duel.outbox().is_empty());
        activate_card(&mut duel, obj(7));
        choose_teammate(duel);
    }
}

#[test]
fn distant_players_and_cards_explain_the_rejection_locally() {
    use baylee_client_core::i18n::{Phrase, Refusal};
    use baylee_core::ids::SeatSet;
    let [me, near, far] = [0, 5, 4].map(PlayerId::new);
    let mut view = ViewBuilder::new(6)
        .with_battlefield(4, [printed(7, 4, "Grizzly Bears", 2)])
        .build();
    let mut reach = [SeatSet::new(); 6];
    reach[0] = [me, PlayerId::new(1), near].into_iter().collect();
    view.table = Some(baylee_view::TableFacts {
        game_type: baylee_core::preset::GameType::Emperor,
        roles: None,
        winners: SeatSet::new(),
        final_traitor: None,
        archenemy: None,
        emperor: Some(baylee_view::EmperorTable {
            limited: true,
            choosing_defender: false,
            reach,
            adjacent: [SeatSet::new(); 6],
            defender: None,
            drawn: SeatSet::new(),
        }),
        division: None,
    });
    let mut duel = crate::Duel::default();
    duel.receive_view(view);
    duel.receive_choice(Pending::ChooseTargets {
        player: me,
        options: vec![],
        player_options: vec![near],
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    });
    crate::rebuild_board(&mut duel);
    activate_card(&mut duel, obj(7));
    assert_eq!(
        duel.last_error,
        Some(Refusal::Said(Phrase::EmperorOutOfRange))
    );
    duel.last_error = None;
    assert!(super::super::range::aim_at(&mut duel, far));
    assert_eq!(
        duel.last_error,
        Some(Refusal::Said(Phrase::EmperorOutOfRange))
    );
    assert!(duel.outbox().is_empty());
    assert!(super::super::range::aim_at(&mut duel, near));
    assert!(duel.last_error.is_none());
}

#[test]
fn controller_can_focus_the_creature_and_confirm() {
    let mut duel = ready();
    assert!(cursor_grid(&duel).iter().flatten().any(|id| *id == obj(7)));
    duel.hovered = Some(obj(7));
    activate_card(&mut duel, obj(7));
    assert!(armed_keys(
        crate::keys::Fired::of_actions(&[Action::Primary]),
        &mut duel
    ));
    choose_teammate(duel);
}
