//! Stack selection is navigation, not a target choice or a priority answer.
use super::*;
use baylee_client_core::automation::AbilityOrder;
use baylee_client_core::recall as memory;
use baylee_client_core::test_support::{ViewBuilder, printed, token};
use baylee_core::ids::{AbilityRef, CardIndex};
use baylee_engine::choice::{LegalActions, PriorityHold, TargetPrompt};

fn duel_with_stack() -> Duel {
    let mut view = ViewBuilder::new(2).build();
    view.stack = (100..120)
        .map(|id| {
            let mut object = token(id, 0, "Stack source", 1, 1);
            object.stack_item = Some(baylee_view::StackItem::Spell);
            object
        })
        .collect();
    view.awaiting = Some(view.seat);
    let mut duel = Duel::default();
    duel.receive_view(view);
    duel.receive_choice(Pending::Priority {
        player: PlayerId::new(0),
        legal: Box::new(LegalActions {
            can_pass: true,
            ..default()
        }),
    });
    duel
}

#[test]
fn archenemy_never_skips_an_empty_window_based_on_a_private_hand() {
    let mut duel = duel_with_stack();
    let [lead, mate, boss] = [0, 1, 2].map(PlayerId::new);
    let mut view = ViewBuilder::new(3).build();
    view.awaiting = Some(lead);
    view.table = Some(baylee_view::TableFacts {
        game_type: baylee_core::preset::GameType::Archenemy,
        roles: None,
        division: None,
        final_traitor: None,
        emperor: None,
        winners: baylee_core::ids::SeatSet::new(),
        archenemy: Some(baylee_view::ArchenemyTable {
            boss,
            primary: lead,
            ally_primary: Some(lead),
            active_members: [lead, mate].into_iter().collect(),
        }),
    });
    duel.view = Some(view);
    let mut prefs = prefs::Prefs::default();
    prefs.edit().auto.pass_when_nothing_to_do = true;
    let mut app = App::new();
    app.insert_resource(duel)
        .insert_resource(prefs)
        .add_systems(Update, run_autopilot);
    app.update();
    assert!(app.world().resource::<Duel>().outbox().is_empty());
    app.world_mut()
        .resource_mut::<Duel>()
        .view
        .as_mut()
        .unwrap()
        .table = None;
    app.update();
    assert_eq!(
        app.world().resource::<Duel>().outbox(),
        &[PlayerAction::PassPriority]
    );
}

#[test]
fn priority_stop_vetoes_only_a_matching_automatic_pass() {
    use baylee_client_core::automation::stops::Stop;
    let mut duel = duel_with_stack();
    duel.priority_stops.set(Stop::Spell, true);
    let mut prefs = prefs::Prefs::default();
    prefs.edit().auto.pass_when_nothing_to_do = true;
    let mut app = App::new();
    app.insert_resource(duel)
        .insert_resource(prefs)
        .add_systems(Update, run_autopilot);
    app.update();
    assert!(app.world().resource::<Duel>().outbox().is_empty());
    app.world_mut()
        .resource_mut::<Duel>()
        .priority_stops
        .set(Stop::Spell, false);
    app.update();
    assert_eq!(
        app.world().resource::<Duel>().outbox(),
        &[PlayerAction::PassPriority]
    );
}

#[test]
fn selecting_a_stack_row_marks_a_stop_without_sending_an_action() {
    let mut duel = duel_with_stack();
    let mark = duel.view.as_ref().unwrap().stack[3].id;
    crate::input::activate_card(&mut duel, mark);
    assert_eq!(duel.stack_selected, Some(mark));
    assert!(duel.outbox().is_empty());
    assert_eq!(
        duel.hold_action(false),
        Some(PlayerAction::SetPriorityHold(
            PriorityHold::UntilTopOfStack { object: mark }
        ))
    );
    crate::input::activate_card(&mut duel, mark);
    assert_eq!(duel.stack_selected, None);
    assert_eq!(
        duel.hold_action(false),
        Some(PlayerAction::SetPriorityHold(
            PriorityHold::UntilStackEmpty { depth: 20 }
        ))
    );
}

/// A mark on top of the stack has been reached, and "resolve" resolves.
///
/// "Until it is on top" for the entry that is already on top is a hold the
/// engine drops before it begins (`Engine::expire_holds`), so the press
/// passed nothing and the seat stayed asked. A player who had clicked their
/// own fetchland's ability to read it and then pressed "resolve" met exactly
/// that (report 01a2383b).
#[test]
fn a_mark_already_on_top_resolves_the_stack_rather_than_holding_for_it() {
    let mut duel = duel_with_stack();
    let top = duel.view.as_ref().unwrap().stack.last().unwrap().id;
    crate::input::activate_card(&mut duel, top);
    assert_eq!(duel.stack_selected, Some(top), "the entry is marked");
    assert!(duel.at_marked_stack_top());
    assert_eq!(duel.stack_mark_ahead(), None, "and has been reached");
    assert_eq!(
        duel.hold_action(false),
        Some(PlayerAction::SetPriorityHold(
            PriorityHold::UntilStackEmpty { depth: 20 }
        ))
    );
}

#[test]
fn target_selection_takes_precedence_over_stack_navigation() {
    let mut duel = duel_with_stack();
    let target = duel.view.as_ref().unwrap().stack[5].id;
    duel.receive_choice(Pending::ChooseTargets {
        player: PlayerId::new(0),
        options: vec![target],
        player_options: vec![],
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    });
    crate::input::activate_card(&mut duel, target);
    assert!(duel.interaction.as_ref().unwrap().is_selected(target));
    assert_eq!(duel.stack_selected, None);
}

#[test]
fn removed_marks_cannot_redirect_a_later_stack_hold() {
    let mut duel = duel_with_stack();
    duel.stack_selected = Some(duel.view.as_ref().unwrap().stack[0].id);
    let mut view = duel.view.clone().unwrap();
    view.stack.remove(0);
    duel.receive_view(view);
    assert_eq!(duel.stack_selected, None);
    assert_eq!(
        duel.hold_action(false),
        Some(PlayerAction::SetPriorityHold(
            PriorityHold::UntilStackEmpty { depth: 19 }
        ))
    );
}

#[test]
fn reaching_a_mark_does_not_fall_through_to_client_autopassing() {
    let mut duel = duel_with_stack();
    duel.stack_selected = Some(duel.view.as_ref().unwrap().stack[0].id);
    duel.submit(duel.hold_action(false).unwrap());
    duel.take_outbox();
    let mut app = App::new();
    app.insert_resource(duel)
        .init_resource::<prefs::Prefs>()
        .add_systems(Update, run_autopilot);
    app.update();
    assert!(app.world().resource::<Duel>().outbox().is_empty());
    let mut duel = app.world_mut().resource_mut::<Duel>();
    duel.submit(PlayerAction::PassPriority);
    assert!(!duel.stack_stop_requested);
}

/// Passes one ability of `card` for this long.
fn passes(card: u32, index: u32, span: memory::Span) -> memory::Entry {
    memory::Entry {
        pass: true,
        ..memory::Entry::empty(AbilityRef::new(CardIndex::new(card), index).into(), span)
    }
}

/// What the engine is told for it, or that it is over.
fn policy(card: u32, index: u32, pass: bool) -> PlayerAction {
    AbilityOrder {
        pass,
        ..AbilityOrder::manual(AbilityRef::new(CardIndex::new(card), index))
    }
    .action()
}

/// The pass goes out when its card is seen, and once: keeping it for longer
/// tells the engine nothing new. The answer beside it never goes to the
/// engine, which would give it before anybody has seen the question.
#[test]
fn a_pass_never_leaks_an_unseen_card_and_an_answer_never_leaves_the_client() {
    let mut duel = duel_with_stack();
    duel.interaction = None;
    let turn = duel.view.as_ref().unwrap().turn;
    let entry = memory::Entry {
        answer: Some(memory::Answer::No),
        ..passes(12, 2, memory::Span::Game)
    };
    let mut kept = memory::Kept::default();
    assert!(!duel.recall.session.learn(&mut kept, turn, entry.clone()));
    let mut app = App::new();
    app.insert_resource(duel)
        .init_resource::<prefs::Prefs>()
        .add_systems(Update, run_autopilot);
    app.update();
    assert!(app.world().resource::<Duel>().outbox().is_empty());
    shows(&mut app.world_mut().resource_mut::<Duel>(), &[12]);
    app.update();
    let mut duel = app.world_mut().resource_mut::<Duel>();
    assert_eq!(duel.take_outbox(), [policy(12, 2, true)]);
    assert!(
        duel.recall
            .session
            .respan(&mut kept, turn, &entry, memory::Span::Always)
    );
    app.world_mut().resource_mut::<prefs::Prefs>().edit().recall = kept;
    app.update();
    assert!(app.world().resource::<Duel>().outbox().is_empty());
}

#[test]
fn a_kept_pass_is_installed_once_and_cleared_in_the_engine() {
    let mut prefs = prefs::Prefs::default();
    prefs
        .edit()
        .recall
        .push(passes(12, 2, memory::Span::Always));
    let mut app = App::new();
    let mut duel = duel_with_stack();
    duel.interaction = None;
    shows(&mut duel, &[12]);
    app.insert_resource(duel)
        .insert_resource(prefs)
        .add_systems(Update, run_autopilot);
    app.update();
    let sent = |app: &mut App| app.world_mut().resource_mut::<Duel>().take_outbox();
    assert_eq!(sent(&mut app), [policy(12, 2, true)]);
    app.update();
    assert_eq!(sent(&mut app), []);
    app.world_mut()
        .resource_mut::<prefs::Prefs>()
        .edit()
        .recall
        .clear();
    app.update();
    assert_eq!(sent(&mut app), [policy(12, 2, false)]);
}

/// The duel's view again, with a permanent of each of `cards` on the
/// battlefield, received as the host would hand it over.
fn shows(duel: &mut Duel, cards: &[u16]) {
    let mut view = duel.view.clone().expect("a view");
    for (slot, card) in (200..).zip(cards) {
        view.battlefield.push(printed(slot, 1, "Shown", *card));
    }
    duel.receive_view(view);
}

/// A standing order goes out the view its card first shows up in, and not
/// before (#285): the host learns nothing about the account's other decks,
/// and a join sends only what this table can use.
#[test]
fn an_order_goes_out_the_view_its_card_first_shows_up_in() {
    let mut prefs = prefs::Prefs::default();
    for card in [12, 13] {
        prefs
            .edit()
            .recall
            .push(passes(card, 0, memory::Span::Always));
    }
    let mut duel = duel_with_stack();
    duel.interaction = None;
    let mut app = App::new();
    app.insert_resource(duel)
        .insert_resource(prefs)
        .add_systems(Update, run_autopilot);
    let sent = |app: &mut App| app.world_mut().resource_mut::<Duel>().take_outbox();

    app.update();
    assert_eq!(sent(&mut app), [], "neither card has been shown");
    shows(&mut app.world_mut().resource_mut::<Duel>(), &[12]);
    app.update();
    assert_eq!(sent(&mut app), [policy(12, 0, true)]);
    shows(&mut app.world_mut().resource_mut::<Duel>(), &[12, 13]);
    app.update();
    assert_eq!(sent(&mut app), [policy(13, 0, true)], "only the new card's");
    shows(&mut app.world_mut().resource_mut::<Duel>(), &[12, 13]);
    app.update();
    assert_eq!(sent(&mut app), [], "nothing twice");
}

#[test]
fn an_intervening_optional_answer_keeps_the_requested_stack_boundary() {
    let mut duel = duel_with_stack();
    duel.stack_selected = Some(duel.view.as_ref().unwrap().stack[0].id);
    duel.submit(duel.hold_action(false).unwrap());
    duel.take_outbox();
    duel.interaction = None;
    duel.submit(PlayerAction::YesNo(true));
    assert!(duel.stack_stop_requested);
    duel.submit(PlayerAction::SetPriorityHold(PriorityHold::Always));
    assert!(
        duel.stack_stop_requested,
        "cancel also requires a manual priority response"
    );
}
