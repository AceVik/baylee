//! Synthetic first-priority probes. No automatic replies, model, or outcome labels.
use super::super::choice_indices;
use super::{Pending, PlayerAction, SEAT, ScenarioStartStep, authored, check_menu};
use crate::TEAMS;
use anyhow::{Context as _, Result, bail};
use baylee_core::{ids::PlayerId, mana::ManaPool};
use baylee_gamehost::Session;
use baylee_train::features4::{
    SeatKnowledge4, decode_action4, encode_executed_action4, pack_object_id,
    supports_behavior_probability4,
};
use baylee_train::features7::{encode_candidates7, encode_state7};
use baylee_train::features11::{encode_candidates11, encode_state11};
use serde_json::{Value, json};

fn position(step: ScenarioStartStep, spell: &str, board: &[&str]) -> Value {
    json!({
        "name": "priority probe", "life": [20, 20], "hand": [spell],
        "board": [board, []], "library": ["Island", "Forest"],
        "max_turns": 2, "start_step": step,
    })
}

fn launch(step: ScenarioStartStep, spell: &str, board: &[&str]) -> Result<Session> {
    let bytes = serde_json::to_vec(&position(step, spell, board))?;
    let (_, preset) = authored::opening(&bytes, step)?;
    let mut game = Session::new(&preset).context("open scenario")?;
    game.discard_frames();
    assert!(!game.needs_pump());
    assert_eq!(game.state().players[0].mana_pool, ManaPool::new());
    Ok(game)
}

fn pass_or_cast(step: ScenarioStartStep, spell: &str, board: &[&str]) -> Result<Session> {
    let mut game = launch(step, spell, board)?;
    let mut knowledge = SeatKnowledge4::from_own_cards(SEAT, TEAMS.len(), &[]);
    let _ = knowledge.observe(&game.observe_view_with_context(SEAT));
    let (pending, view) = game.view_for_with_context(SEAT).context("seat priority")?;
    let Pending::Priority {
        player: SEAT,
        legal,
    } = &pending
    else {
        bail!("missing first priority");
    };
    assert!(view.casting.is_none() && view.owed.is_none() && view.stack.is_empty());
    assert_eq!(view.hand.len(), 1);
    let card = view.hand[0].id;
    assert!(legal.can_pass);
    assert_eq!(legal.castable, [card], "{spell}");
    assert!(legal.payable.is_empty() && legal.lands.is_empty());
    assert!(legal.mana_abilities.is_empty() && legal.abilities.is_empty());
    assert!(legal.unpaid_abilities.is_empty() && legal.granted_actions.is_empty());
    assert!(legal.foretellable.is_empty() && legal.suspendable.is_empty());

    let pass = PlayerAction::PassPriority;
    let cast = PlayerAction::CastSpell { card };
    let raw = encode_state7(&view, Some(&pending), Some(&knowledge), &TEAMS);
    let policy = encode_state11(&view, Some(&pending), Some(&knowledge), &TEAMS);
    let raw_menu = encode_candidates7(&raw, &view, &pending)?;
    let policy_menu = encode_candidates11(&policy, &view, &pending);
    let active_step = match step {
        ScenarioStartStep::FirstMain => 4,
        ScenarioStartStep::CombatBegin => 5,
    };
    for (state, menu) in [(&raw, &raw_menu), (&policy, &policy_menu)] {
        let mut expected = [0.0; 13];
        expected[active_step - 1] = 1.0;
        assert_eq!(&state.global_feat[1..14], &expected);
        check_menu(menu, &pass, &cast)?;
        assert!(supports_behavior_probability4(menu, &view, &pending));
        assert_eq!(choice_indices(menu, &pending, &pass, &cast), Ok((0, 1)));
        assert_eq!(choice_indices(menu, &pending, &cast, &pass), Ok((1, 0)));
        let entity = usize::try_from(menu.candidates[1].entity_idx)?;
        assert_eq!(state.entity_object_ids[entity], pack_object_id(card));
        for action in [&pass, &cast] {
            let target =
                encode_executed_action4(menu, &pending, action).context("missing index")?;
            assert_eq!(
                decode_action4(menu, &view, &pending, &target).as_ref(),
                Some(action)
            );
        }
    }

    // Start the other branch from the same public question, without a prior tap.
    let mut other = launch(step, spell, board)?;
    assert_eq!(other.snapshot_hash(), game.snapshot_hash());
    let (again, visible) = other
        .view_for_with_context(SEAT)
        .context("repeat opening")?;
    assert_eq!(serde_json::to_vec(&pending)?, serde_json::to_vec(&again)?);
    assert_eq!(serde_json::to_vec(&view)?, serde_json::to_vec(&visible)?);
    other.act_slice(SEAT, pass, 0).map_err(anyhow::Error::msg)?;
    game.act_slice(SEAT, cast, 0).map_err(anyhow::Error::msg)?;
    Ok(game)
}

fn check_paid(game: &Session, life: i32) {
    let view = game.observe_view_with_context(SEAT);
    assert!(view.owed.is_none() && view.casting.is_none());
    assert!(view.hand.is_empty());
    assert_eq!(view.stack.len(), 1);
    assert_eq!(game.state().players[0].mana_pool, ManaPool::new());
    assert_eq!(game.state().players[0].life, life);
}

fn target_opponent(mut game: Session, life: i32) -> Result<()> {
    assert!(matches!(game.pending(), Pending::ChooseTargets { .. }));
    let target = PlayerAction::ChooseTargets {
        objects: Vec::new(),
        players: vec![PlayerId::new(1)],
    };
    game.act_slice(SEAT, target, 0)
        .map_err(anyhow::Error::msg)?;
    check_paid(&game, life);
    Ok(())
}

#[test]
fn reduced_spell_needs_no_preparatory_mana_action() -> Result<()> {
    use ScenarioStartStep::FirstMain;
    check_paid(
        &pass_or_cast(FirstMain, "Meekstone", &["Helm of Awakening"])?,
        20,
    );
    check_paid(
        &pass_or_cast(FirstMain, "Frogmite", &["Ornithopter"; 4])?,
        20,
    );
    for game in [
        launch(FirstMain, "Meekstone", &[])?,
        launch(FirstMain, "Frogmite", &["Ornithopter"; 3])?,
    ] {
        let Pending::Priority { legal, .. } = game.pending() else {
            bail!("expected priority");
        };
        assert!(legal.can_pass && legal.castable.is_empty() && legal.payable.is_empty());
    }
    Ok(())
}

#[test]
fn alternative_cost_preserves_the_combat_window() -> Result<()> {
    use ScenarioStartStep::CombatBegin;
    target_opponent(
        pass_or_cast(CombatBegin, "Lightning Bolt", &["Omniscience"])?,
        20,
    )?;
    target_opponent(pass_or_cast(CombatBegin, "Gut Shot", &[])?, 18)?;
    let game = launch(CombatBegin, "Grizzly Bears", &["Omniscience"])?;
    let Pending::Priority { legal, .. } = game.pending() else {
        bail!("expected priority");
    };
    assert!(legal.castable.is_empty() && legal.payable.is_empty());
    Ok(())
}

#[test]
fn another_source_cannot_be_hidden_by_the_opening_pair() -> Result<()> {
    let game = launch(
        ScenarioStartStep::FirstMain,
        "Meekstone",
        &["Helm of Awakening", "Island"],
    )?;
    let (pending, view) = game.view_for_with_context(SEAT).context("seat priority")?;
    let Pending::Priority { legal, .. } = &pending else {
        bail!("expected priority");
    };
    let card = view.hand[0].id;
    assert_eq!(legal.castable, [card]);
    assert_eq!(legal.mana_abilities.len(), 1);
    let state = encode_state11(&view, Some(&pending), None, &TEAMS);
    let menu = encode_candidates11(&state, &view, &pending);
    assert!(menu.candidates.len() > 2);
    assert!(
        check_menu(
            &menu,
            &PlayerAction::PassPriority,
            &PlayerAction::CastSpell { card }
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn authored_opening_does_not_inject_mana_or_start_flags() -> Result<()> {
    let step = ScenarioStartStep::FirstMain;
    for field in [
        "starting_mana",
        "mana_pool",
        "starting_tapped",
        "starting_summoning_sick",
    ] {
        let mut input = position(step, "Meekstone", &["Island"]);
        input[field] = json!([{"seat":0,"permanent":0}]);
        let err = authored::opening(&serde_json::to_vec(&input)?, step).unwrap_err();
        assert!(err.to_string().contains("unknown field"), "{err}");
    }
    Ok(())
}
