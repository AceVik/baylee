//! What a seat says when nobody has asked it anything. A draw offer, a concession and a priority hold are statements rather than answers, so each carries its own guard: a draw only from this seat's own priority, because the engine refuses the rest; a concession only on a second press with nothing in between; and a hold that either key *takes back* rather than replaces, because a player who has stopped being asked should not have to remember which one they pressed. Both doors to each are held here — the `MenuButton` through the real `pointer` and `menu_click` straight — since an empty prompt bar is also what an idle turn looks like, and the outbox is the only place a hold and a pass differ at all. The zone panel's own controls are `tray`.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

/// The engine refuses a draw offer outside the offerer's own priority, so
/// the button used to be a live button whose usual answer was an error.
#[test]
fn a_draw_is_only_offered_from_this_seats_own_priority() {
    use bevy::prelude::*;

    // A choice that is not priority: the offer is not sent.
    let (mut app, draw, _) = menu_app(crate::Duel {
        interaction: Some(baylee_client_core::interaction::Interaction::new(
            Pending::YesNo {
                player: PlayerId::new(0),
                prompt: baylee_engine::choice::YesNoPrompt::Generic,
                source: None,
            },
            PlayerId::new(0),
        )),
        ..Default::default()
    });
    click(&mut app, draw);
    assert!(
        app.world().resource::<crate::Duel>().outbox().is_empty(),
        "a draw was offered without priority, which the engine refuses"
    );

    // And with priority it goes.
    let (mut app, draw, _) = menu_app(crate::Duel {
        interaction: Some(baylee_client_core::interaction::Interaction::new(
            Pending::Priority {
                player: PlayerId::new(0),
                legal: Box::new(LegalActions {
                    unpaid_abilities: vec![],
                    payable: vec![],
                    cast_ways: vec![],
                    spell_increases: vec![],
                    spell_reductions: vec![],
                    buyback_less: 0,
                    activation_increases: vec![],
                    can_pass: true,
                    lands: vec![],
                    castable: vec![],
                    mana_abilities: vec![],
                    abilities: vec![],
                    suspendable: vec![],
                    foretellable: vec![],
                    unpaid_foretell: vec![],
                    unpaid_suspend: vec![],
                    restricted_taps: vec![],
                    restricted_floating: vec![],
                    spell_spending: vec![],
                    granted_actions: vec![],
                }),
            },
            PlayerId::new(0),
        )),
        ..Default::default()
    });
    click(&mut app, draw);
    assert_eq!(
        app.world().resource::<crate::Duel>().outbox(),
        [PlayerAction::OfferDraw]
    );
}

/// One misclick used to end a ranked game.
#[test]
fn conceding_takes_two_presses_and_anything_else_forgets_the_first() {
    let (mut app, draw, concede) = menu_app(crate::Duel::default());

    click(&mut app, concede);
    assert!(
        app.world().resource::<crate::Duel>().outbox().is_empty(),
        "one press conceded the game"
    );
    assert!(app.world().resource::<crate::Duel>().concede_armed);

    // Anything else in between and the first press is forgotten.
    click(&mut app, draw);
    assert!(!app.world().resource::<crate::Duel>().concede_armed);
    click(&mut app, concede);
    assert!(app.world().resource::<crate::Duel>().outbox().is_empty());

    // Twice in a row, and it goes.
    click(&mut app, concede);
    assert_eq!(
        app.world().resource::<crate::Duel>().outbox(),
        [PlayerAction::Concede]
    );
}

/// Report 33: *Leave the table* takes two presses with nothing in between.
/// The first arms it; the second sets `departing` (the lobby tells the
/// gateway) and `leave_asked`, and closes the menu; any other click
/// disarms. Nothing is conceded: the outbox stays empty. On the old code the
/// row did not exist, so the first assertion fails.
#[test]
fn leaving_takes_two_presses_and_anything_else_forgets_the_first() {
    use crate::hud::MenuAction;
    let (mut app, draw, _) = menu_app(crate::Duel {
        game_menu: true,
        ..Default::default()
    });
    let leave = app
        .world_mut()
        .spawn(crate::hud::MenuButton {
            action: MenuAction::LeaveGame,
        })
        .id();
    let duel = |app: &bevy::app::App| {
        let d = app.world().resource::<crate::Duel>();
        (d.leave_armed, d.departing, d.leave_asked, d.game_menu)
    };

    click(&mut app, leave);
    assert_eq!(duel(&app), (true, false, false, true), "one press arms");

    // Anything else in between and the first press is forgotten.
    click(&mut app, draw);
    assert!(!duel(&app).0, "another click disarms it");
    click(&mut app, leave);
    assert_eq!(
        duel(&app),
        (true, false, false, true),
        "so the next press is a first one again"
    );

    // Twice in a row, and the player gets up: the menu closes.
    click(&mut app, leave);
    assert_eq!(
        duel(&app),
        (false, true, true, false),
        "the second press leaves, tells the lobby to say so, and shuts the menu"
    );
    let outbox = app.world().resource::<crate::Duel>().outbox().to_vec();
    assert!(
        !outbox.contains(&PlayerAction::Concede),
        "leaving concedes nothing: {outbox:?}"
    );
}

/// Leaving and conceding arm separately: pressing one forgets the other, so
/// the second press of a pair is never the second press of a different row.
#[test]
fn leaving_and_conceding_do_not_share_their_first_press() {
    use crate::hud::MenuAction;
    let (mut app, _, concede) = menu_app(crate::Duel::default());
    let leave = app
        .world_mut()
        .spawn(crate::hud::MenuButton {
            action: MenuAction::LeaveGame,
        })
        .id();
    click(&mut app, concede);
    click(&mut app, leave);
    let d = app.world().resource::<crate::Duel>();
    assert!(d.leave_armed && !d.concede_armed && !d.departing);
    assert!(d.outbox().is_empty(), "the concession was not completed");
    click(&mut app, concede);
    let d = app.world().resource::<crate::Duel>();
    assert!(d.concede_armed && !d.leave_armed && !d.departing);
    assert!(d.outbox().is_empty());
}

/// A hold is the one statement a seat makes while it is *not* being asked,
/// which is also what makes it dangerous: the prompt bar is empty because
/// the seat is not being asked, and an empty prompt bar is what an idle
/// turn looks like too. So the key that sets a hold has to be the key that
/// takes it back, and it has to work from a view alone.
#[test]
fn the_hold_keys_stop_the_questions_and_take_it_back() {
    use baylee_engine::choice::PriorityHold;
    use bevy::input::ButtonInput;
    use bevy::input::keyboard::KeyboardInput;
    use bevy::prelude::*;

    use crate::host::{DuelHost, HostMessage, LocalHost};
    let mut host = LocalHost::new(
        &crate::host::tests::duel_preset(),
        PlayerId::new(0),
        &["You", "AI"],
    )
    .expect("host");
    // A real view rather than a hand-built one: `hold_action` reads the
    // turn number and the stack depth off it, and a view assembled by the
    // test would only ever agree with the test.
    let view = host
        .poll()
        .into_iter()
        .find_map(|m| match m {
            HostMessage::View(v, _) => Some(*v),
            _ => None,
        })
        .expect("a view");
    let turn = view.turn;
    assert!(view.stack.is_empty(), "the opening's stack is empty");

    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::table::CameraRig>()
        .init_resource::<crate::settings::ClientSettings>()
        .add_message::<KeyboardInput>()
        .insert_resource(crate::Duel {
            view: Some(view),
            ..Default::default()
        })
        .add_systems(Update, keyboard);

    // `reset_all` and not `clear`: a key still held is not pressed again.
    let press = |app: &mut App, key: KeyCode| {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(key);
        app.update();
    };
    let held = |app: &mut App, held: bool| {
        app.world_mut()
            .resource_mut::<crate::Duel>()
            .view
            .as_mut()
            .expect("the view is still there")
            .priority_held = held;
    };

    // "Let the stack resolve" over an empty stack is a hold over before it
    // begins, which the engine answers with no frame at all (#18): F6 says
    // nothing there, and F7 holds to the end of the turn.
    press(&mut app, KeyCode::F6);
    press(&mut app, KeyCode::F7);
    assert_eq!(
        app.world().resource::<crate::Duel>().outbox(),
        [PlayerAction::SetPriorityHold(
            PriorityHold::UntilEndOfTurn { turn }
        )],
        "the two hold keys must say two different things"
    );

    // The engine took it; the view says so. Now either key is the way out,
    // because a player who has stopped being asked should not have to
    // remember which one they pressed.
    held(&mut app, true);
    press(&mut app, KeyCode::F7);
    held(&mut app, true);
    press(&mut app, KeyCode::F6);
    assert_eq!(
        app.world().resource::<crate::Duel>().outbox()[1..],
        [
            PlayerAction::SetPriorityHold(PriorityHold::Always),
            PlayerAction::SetPriorityHold(PriorityHold::Always),
        ],
        "a running hold must be cancelled by either key, never replaced"
    );
}

/// The same way out, for a player who never finds a function key.
#[test]
fn the_prompt_bar_can_take_a_hold_back_too() {
    use baylee_engine::choice::PriorityHold;

    use crate::host::{DuelHost, HostMessage, LocalHost};
    use crate::hud::MenuAction;
    let mut host = LocalHost::new(
        &crate::host::tests::duel_preset(),
        PlayerId::new(0),
        &["You", "AI"],
    )
    .expect("host");
    let mut view = host
        .poll()
        .into_iter()
        .find_map(|m| match m {
            HostMessage::View(v, _) => Some(*v),
            _ => None,
        })
        .expect("a view");
    view.priority_held = true;
    let mut duel = crate::Duel {
        view: Some(view),
        ..Default::default()
    };

    menu_click(&mut duel, MenuAction::ReleaseHold, false);
    assert_eq!(
        duel.outbox(),
        [PlayerAction::SetPriorityHold(PriorityHold::Always)]
    );

    // And with nothing to release it sends nothing, rather than setting a
    // hold from the button that exists to cancel one.
    duel.view.as_mut().expect("the view").priority_held = false;
    let mut fresh = crate::Duel {
        view: duel.view.clone(),
        ..Default::default()
    };
    menu_click(&mut fresh, MenuAction::ReleaseHold, false);
    assert!(fresh.outbox().is_empty());
}

/// And it can ask for one, against the stack standing over it.
///
/// The twin of the test above, and the half that was missing: `ledge.rs`
/// draws a button carrying [`MenuAction::HoldForStack`] and nothing said
/// the press reached [`Duel::hold_action`]. It cannot be read off a
/// running game either — a hold and a pass both leave the stack resolved
/// and this seat asked again on an empty one — so the outbox is the only
/// place the two differ at all.
///
/// Three states, because the predicate has three answers and two of them
/// are refusals. A hold over a stack of one is `UntilStackEmpty { depth:
/// 1 }`; an empty stack would be `depth: 0`, a hold that is over before it
/// begins; and a hold already running would send `Always`, which cancels
/// the very thing the label promises to set. That last one is what the
/// predicate is for — the other two could have been a greyed-out button.
///
/// [`Duel::hold_action`]: crate::Duel::hold_action
#[test]
fn the_prompt_bar_can_ask_for_a_hold_as_well() {
    use baylee_engine::choice::PriorityHold;

    use crate::host::{DuelHost, HostMessage, LocalHost};
    use crate::hud::MenuAction;
    let mut host = LocalHost::new(
        &crate::host::tests::duel_preset(),
        PlayerId::new(0),
        &["You", "AI"],
    )
    .expect("host");
    let view = host
        .poll()
        .into_iter()
        .find_map(|m| match m {
            HostMessage::View(v, _) => Some(*v),
            _ => None,
        })
        .expect("a view");

    let seated = |on_stack: bool, held: bool| {
        let mut view = view.clone();
        view.stack = if on_stack {
            vec![baylee_client_core::test_support::token(9, 1, "Shock", 0, 0)]
        } else {
            Vec::new()
        };
        view.priority_held = held;
        crate::Duel {
            view: Some(view),
            ..Default::default()
        }
    };

    let mut duel = seated(true, false);
    menu_click(&mut duel, MenuAction::HoldForStack, false);
    assert_eq!(
        duel.outbox(),
        [PlayerAction::SetPriorityHold(
            PriorityHold::UntilStackEmpty { depth: 1 }
        )]
    );

    // Nothing on the stack: the same press would ask for a hold that is
    // already over, so it asks for nothing at all.
    let mut nothing = seated(false, false);
    menu_click(&mut nothing, MenuAction::HoldForStack, false);
    assert!(nothing.outbox().is_empty());

    // And with one already running it sends nothing either, rather than
    // the `Always` that would end it — cancelling is `ReleaseHold`'s job.
    let mut running = seated(true, true);
    menu_click(&mut running, MenuAction::HoldForStack, false);
    assert!(running.outbox().is_empty());
}

/// "Skip turn" includes the stack already standing, through both the shelf
/// button and Shift+Tab. A selected response point is a different request and
/// must not shorten this one; an empty stack needs no engine hold at all.
#[test]
fn skip_turn_lets_the_whole_current_stack_resolve_first() {
    use baylee_client_core::automation::AutoPilot;
    use baylee_client_core::prefs::Keymap;
    use baylee_client_core::test_support::{ViewBuilder, token};
    use baylee_engine::choice::PriorityHold;
    use bevy::input::ButtonInput;
    use bevy::prelude::KeyCode;

    use crate::hud::PromptButton;
    use crate::input::look_around;
    use crate::keys::Fired;

    let view = |stacked: bool| {
        let mut view = ViewBuilder::new(2).build();
        view.turn = 8;
        view.stack = if stacked {
            vec![token(9, 1, "Shock", 0, 0)]
        } else {
            Vec::new()
        };
        view
    };
    let button = |app: &mut bevy::app::App| {
        app.world_mut()
            .spawn(PromptButton {
                decision_id: None,
                action: crate::hud::PromptAction::SkipTurn,
            })
            .id()
    };
    let assert_skipped = |duel: &crate::Duel, held: bool| {
        let expected = held.then_some(PlayerAction::SetPriorityHold(
            PriorityHold::UntilStackEmpty { depth: 1 },
        ));
        assert_eq!(duel.outbox(), expected.as_slice());
        let row = duel
            .view
            .as_ref()
            .map(|v| baylee_client_core::automation::RailRow::current(v.phase, v.step))
            .expect("a view");
        assert_eq!(
            duel.autopilot,
            Some(AutoPilot::ToNextTurn { from_turn: 8, row })
        );
    };

    let mut clicked = crate::Duel {
        view: Some(view(true)),
        ..Default::default()
    };
    clicked.stack_selected = clicked.view.as_ref().map(|v| v.stack[0].id);
    let mut app = pointer_app(clicked);
    let skip = button(&mut app);
    click(&mut app, skip);
    assert_skipped(app.world().resource::<crate::Duel>(), true);

    let mut keyed = crate::Duel {
        view: Some(view(true)),
        ..Default::default()
    };
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::ShiftLeft);
    keys.press(KeyCode::Tab);
    let fired = Fired::of(&keys, &Keymap::standard());
    look_around(
        fired,
        &mut keyed,
        &mut crate::settings::ClientSettings::default(),
        &mut crate::prefs::Prefs::default(),
    );
    assert_skipped(&keyed, true);

    let mut app = pointer_app(crate::Duel {
        view: Some(view(false)),
        ..Default::default()
    });
    let skip = button(&mut app);
    click(&mut app, skip);
    assert_skipped(app.world().resource::<crate::Duel>(), false);
}

/// `Esc` walks the screen from the top down, and the game menu is a rung on
/// that ladder rather than something only its own button can shut.
///
/// It stands **above** the zone browser and below the preview, which is the
/// only part of the order that had to be decided: both can be up at once, and
/// the browser is the one that can stand open for a whole turn while nobody
/// opens the menu and then forgets it. The counter-test is the same press
/// with no menu open — "Escape now closes nothing" would pass the first half
/// on its own.
#[test]
fn escape_puts_the_game_menu_away_before_it_reaches_the_browser() {
    use crate::keys::Fired;
    use baylee_client_core::prefs::Keymap;

    let keymap = Keymap::standard();
    let escape = Fired::of(&press(bevy::prelude::KeyCode::Escape), &keymap);
    let mut prefs = crate::prefs::Prefs::default();

    let mut duel = crate::Duel::default();
    duel.browser.open();
    duel.game_menu = true;

    answer_the_question(escape, &mut duel, &mut prefs);
    assert!(!duel.game_menu, "the menu was the top thing on the screen");
    assert!(
        duel.browser.is_open(),
        "and the press stopped there: a panel and the sheet behind it must \
         not both go on one key"
    );

    answer_the_question(escape, &mut duel, &mut prefs);
    assert!(
        !duel.browser.is_open(),
        "the next press reaches the browser"
    );

    // The counter-test.
    let mut duel = crate::Duel::default();
    duel.browser.open();
    answer_the_question(escape, &mut duel, &mut prefs);
    assert!(
        !duel.browser.is_open(),
        "with no menu up the browser is what the first press closes, which is \
         what this test asserts the menu got in front of"
    );
}

/// Cards another seat revealed stand up unasked, so they are the first
/// standing thing `Esc` puts away, one reveal a press, before the menu the
/// player opened. The counter-test is the menu alone, closed by the first.
#[test]
fn escape_puts_a_reveal_away_first_one_at_a_time() {
    use crate::keys::Fired;
    use baylee_client_core::prefs::Keymap;
    use baylee_client_core::test_support::{hear_live, revealed_line};

    let keymap = Keymap::standard();
    let escape = Fired::of(&press(bevy::prelude::KeyCode::Escape), &keymap);
    let mut prefs = crate::prefs::Prefs::default();

    let mut duel = crate::Duel::default();
    {
        let duel = &mut duel;
        hear_live(
            &mut duel.log,
            &mut duel.reveals,
            vec![revealed_line(1, 40, 7), revealed_line(1, 41, 8)],
        );
    }
    duel.game_menu = true;
    assert_eq!(duel.reveals.waiting(), 1, "the premise: two reveals");

    answer_the_question(escape, &mut duel, &mut prefs);
    assert!(duel.game_menu, "the menu went before the reveal over it");
    assert_eq!(duel.reveals.waiting(), 0, "one press, one reveal");
    assert!(duel.reveals.current().is_some());
    answer_the_question(escape, &mut duel, &mut prefs);
    assert!(duel.reveals.current().is_none());
    assert!(duel.game_menu, "and the press stopped there");
    answer_the_question(escape, &mut duel, &mut prefs);
    assert!(!duel.game_menu, "the next press reaches the menu");
}

/// A reveal standing holds up no answer: the question in front of it is
/// answered by its own key, through the real keyboard system, and the reveal
/// is still standing afterwards. And between two questions `Esc` still puts
/// it away, through the same system.
#[test]
fn a_reveal_standing_holds_up_no_answer() {
    use baylee_client_core::test_support::{hear_live, revealed_line};
    use baylee_engine::choice::YesNoPrompt;
    use bevy::input::ButtonInput;
    use bevy::input::keyboard::KeyboardInput;
    use bevy::prelude::*;

    let keyboard_app = |duel: crate::Duel| {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::prefs::Prefs>()
            .init_resource::<crate::table::CameraRig>()
            .init_resource::<crate::settings::ClientSettings>()
            .add_message::<KeyboardInput>()
            .insert_resource(duel)
            .add_systems(Update, keyboard);
        app
    };
    let revealing = |duel: &mut crate::Duel| {
        hear_live(
            &mut duel.log,
            &mut duel.reveals,
            vec![revealed_line(1, 40, 7)],
        );
    };

    let mut duel = crate::Duel {
        interaction: Some(baylee_client_core::interaction::Interaction::new(
            Pending::YesNo {
                player: PlayerId::new(0),
                prompt: YesNoPrompt::Generic,
                source: None,
            },
            PlayerId::new(0),
        )),
        ..Default::default()
    };
    revealing(&mut duel);
    let mut app = keyboard_app(duel);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyY);
    app.update();
    let duel = app.world().resource::<crate::Duel>();
    assert_eq!(
        duel.outbox(),
        [PlayerAction::YesNo(true)],
        "Y answered the question in front of the reveal"
    );
    assert!(duel.reveals.current().is_some(), "and took nothing else");

    let mut duel = crate::Duel::default();
    revealing(&mut duel);
    let mut app = keyboard_app(duel);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert!(
        app.world()
            .resource::<crate::Duel>()
            .reveals
            .current()
            .is_none(),
        "with no question, Esc puts the reveal away"
    );
}

/// The game log is a rung on the same ladder: under the menu, which the
/// player opened over it, and over the browser, which a question may be
/// holding.
#[test]
fn escape_puts_the_log_away_between_the_menu_and_the_browser() {
    use crate::keys::Fired;
    use baylee_client_core::prefs::Keymap;

    let keymap = Keymap::standard();
    let escape = Fired::of(&press(bevy::prelude::KeyCode::Escape), &keymap);
    let mut prefs = crate::prefs::Prefs::default();

    let mut duel = crate::Duel::default();
    duel.browser.open();
    duel.game_menu = true;
    duel.log_open = true;

    answer_the_question(escape, &mut duel, &mut prefs);
    assert!(!duel.game_menu, "the menu was the top thing on the screen");
    assert!(duel.log_open, "and one press put two panels away");
    answer_the_question(escape, &mut duel, &mut prefs);
    assert!(!duel.log_open, "the next press reaches the log");
    assert!(duel.browser.is_open(), "and stops there");
    answer_the_question(escape, &mut duel, &mut prefs);
    assert!(!duel.browser.is_open(), "the browser is last");
}

/// The shelf's two switches have a row in the keymap and no key. The key a
/// player gives one turns it on and off, and the other stays as it was.
#[test]
fn a_key_bound_to_a_shelf_switch_turns_it() {
    use crate::keys::Fired;
    use baylee_client_core::prefs::{AutoRule, Chord};

    let mut duel = crate::Duel::default();
    let mut settings = crate::settings::ClientSettings::default();
    for (rule, other) in [
        (AutoRule::SkipOpponentTurns, AutoRule::PassStack),
        (AutoRule::PassStack, AutoRule::SkipOpponentTurns),
    ] {
        let mut prefs = crate::prefs::Prefs::default();
        let action = rule.action().expect("a row in the keymap");
        let y = press(bevy::prelude::KeyCode::KeyY);
        assert!(!Fired::of(&y, prefs.keymap()).has(action), "it has no key");
        prefs.edit().keymap.bind(action, vec![Chord::key("KeyY")]);
        for on in [true, false] {
            let fired = Fired::of(&y, prefs.keymap());
            crate::input::look_around(fired, &mut duel, &mut settings, &mut prefs);
            assert_eq!(rule.get(prefs.auto()), on, "{rule:?}");
            assert!(!other.get(prefs.auto()), "{rule:?} turned {other:?}");
        }
    }
}

#[test]
fn a_key_bound_to_the_reveal_switch_is_local_to_the_hidden_traitor() {
    use baylee_client_core::prefs::{Action, Chord};
    use baylee_client_core::test_support::ViewBuilder;
    use baylee_core::preset::Role;
    let mut prefs = crate::prefs::Prefs::default();
    let mut settings = crate::settings::ClientSettings::default();
    prefs
        .edit()
        .keymap
        .bind(Action::KeepRevealReady, vec![Chord::key("KeyY")]);
    let y = press(bevy::prelude::KeyCode::KeyY);
    for role in [Role::Peasant, Role::Traitor] {
        let mut duel = crate::Duel::default();
        duel.receive_view(ViewBuilder::new(5).with_hidden_role(role).build());
        for on in [true, false] {
            let fired = crate::keys::Fired::of(&y, prefs.keymap());
            crate::input::look_around(fired, &mut duel, &mut settings, &mut prefs);
            assert_eq!(duel.keep_reveal_ready, on && role == Role::Traitor);
            assert!(duel.outbox().is_empty());
        }
    }
}

/// `L` opens the log and shuts it, the way `G` does the browser.
#[test]
fn the_log_key_opens_the_log_and_shuts_it() {
    use crate::keys::Fired;
    use baylee_client_core::prefs::Keymap;

    let keymap = Keymap::standard();
    let l = Fired::of(&press(bevy::prelude::KeyCode::KeyL), &keymap);
    let mut duel = crate::Duel::default();
    let mut settings = crate::settings::ClientSettings::default();
    let mut prefs = crate::prefs::Prefs::default();

    crate::input::look_around(l, &mut duel, &mut settings, &mut prefs);
    assert!(duel.log_open, "L did not open the log");
    crate::input::look_around(l, &mut duel, &mut settings, &mut prefs);
    assert!(!duel.log_open, "L did not shut it again");
}

/// A press anywhere else puts the menu away, and a press on the panel, on a
/// row inside it or on the burger does not.
///
/// The burger is the whole reason the system has an exclusion list at all. A
/// press and a click land on **different frames** — picking turns a press and
/// a release over one entity into a `PointerClick` — so this system sees
/// the press first and would shut the panel, and `menu_click` would read the
/// toggle a frame later and open it again. The burger would have stopped
/// working while still looking like it was doing something.
///
/// Three spares and not one, because they are spared for two different
/// reasons — the row by its **lineage** and the burger by its **action** —
/// and either of them working alone would hide the other being broken.
#[test]
fn a_press_outside_the_panel_puts_it_away_and_three_presses_do_not() {
    use crate::hud::{MenuAction, MenuButton, MenuPanel};
    use bevy::input::ButtonInput;
    use bevy::input::touch::{TouchInput, TouchPhase, touch_screen_input_system};
    use bevy::picking::backend::HitData;
    use bevy::picking::hover::HoverMap;
    use bevy::picking::pointer::PointerId;
    use bevy::prelude::*;

    /// Which of the four things the press landed on.
    enum Aim {
        Table,
        Panel,
        Row,
        Burger,
    }

    let pressed_on = |aim: &Aim, finger: bool| {
        let mut app = App::new();
        app.insert_resource(crate::Duel {
            game_menu: true,
            ..Default::default()
        })
        .add_message::<TouchInput>()
        .init_resource::<Touches>()
        .add_systems(PreUpdate, touch_screen_input_system)
        .add_systems(Update, crate::input::close_the_menu_on_a_press_outside_it);

        let panel = app.world_mut().spawn(MenuPanel).id();
        let row = app
            .world_mut()
            .spawn((
                MenuButton {
                    action: MenuAction::Concede,
                },
                ChildOf(panel),
            ))
            .id();
        let burger = app
            .world_mut()
            .spawn(MenuButton {
                action: MenuAction::ToggleGameMenu,
            })
            .id();
        let table = app.world_mut().spawn_empty().id();
        let camera = app.world_mut().spawn_empty().id();

        let mut mouse = ButtonInput::<MouseButton>::default();
        if finger {
            app.world_mut().write_message(TouchInput {
                phase: TouchPhase::Started,
                position: Vec2::ZERO,
                window: Entity::PLACEHOLDER,
                force: None,
                id: 1,
            });
        } else {
            mouse.press(MouseButton::Left);
        }
        app.insert_resource(mouse);

        let target = match aim {
            Aim::Table => table,
            Aim::Panel => panel,
            Aim::Row => row,
            Aim::Burger => burger,
        };
        let mut hovers = HoverMap::default();
        hovers.insert(
            if finger {
                PointerId::Touch(1)
            } else {
                PointerId::Mouse
            },
            [(target, HitData::new(camera, 0.0, None, None))]
                .into_iter()
                .collect(),
        );
        app.insert_resource(hovers);
        app.update();
        app.world().resource::<crate::Duel>().game_menu
    };

    for finger in [false, true] {
        assert!(
            !pressed_on(&Aim::Table, finger),
            "a press on the table puts the menu away, a finger's {finger}"
        );
        for (aim, what) in [
            (Aim::Panel, "the panel"),
            (Aim::Row, "a row inside the panel"),
            (Aim::Burger, "the burger"),
        ] {
            assert!(
                pressed_on(&aim, finger),
                "a press on {what} closed the menu, and it must not, a finger's {finger}"
            );
        }
    }
}

/// A menu, log, hover preview and dismissible zone browser remain dismissible
/// while the engine is waiting on another seat (or in spectator mode).
#[test]
fn escape_closes_menu_and_log_between_questions_without_sending_an_action() {
    use bevy::input::keyboard::KeyboardInput;
    use bevy::prelude::*;
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::settings::ClientSettings>()
        .init_resource::<crate::Duel>()
        .add_message::<KeyboardInput>()
        .add_systems(Update, keyboard);
    for menu in [true, false] {
        {
            let mut duel = app.world_mut().resource_mut::<crate::Duel>();
            duel.game_menu = menu;
            duel.log_open = !menu;
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        let duel = app.world().resource::<crate::Duel>();
        assert!(!duel.game_menu && !duel.log_open);
        assert!(duel.outbox().is_empty());
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
    }

    // Hover preview first, then a dismissible zone browser whose filter box has
    // already released the keyboard.
    {
        let mut duel = app.world_mut().resource_mut::<crate::Duel>();
        duel.hovered = Some(obj(30));
        duel.browser.open();
        duel.browser.stop_typing();
    }
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert_eq!(app.world().resource::<crate::Duel>().hovered, None);
    assert!(app.world().resource::<crate::Duel>().browser.is_open());

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert!(!app.world().resource::<crate::Duel>().browser.is_open());
}

/// QA 06.12.2026, #26: the engine's own "how to cast" question stands on
/// the cast sheet, whose foot says "A digit picks" — and `1` did nothing,
/// because only this client's own chooser read digits. A digit answers the
/// row it names.
#[test]
fn a_digit_answers_the_engines_own_cast_question() {
    use baylee_engine::choice::{CastModeDesc, CastModeKind};
    use bevy::input::ButtonInput;
    use bevy::input::keyboard::KeyboardInput;
    use bevy::prelude::*;

    let ways = [CastModeKind::Normal, CastModeKind::Escape]
        .into_iter()
        .zip(0..)
        .map(|(kind, index)| CastModeDesc {
            index,
            kind,
            cost: baylee_core::mana::ManaCost::parse("{B}"),
        })
        .collect();
    let duel = crate::Duel {
        interaction: Some(baylee_client_core::interaction::Interaction::new(
            Pending::ChooseCastMode {
                player: PlayerId::new(0),
                object: obj(40),
                options: ways,
            },
            PlayerId::new(0),
        )),
        ..Default::default()
    };
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::table::CameraRig>()
        .init_resource::<crate::settings::ClientSettings>()
        .add_message::<KeyboardInput>()
        .insert_resource(duel)
        .init_resource::<Keystrokes>()
        .add_systems(PreUpdate, deliver_keystrokes)
        .add_systems(Update, keyboard);
    let window = app.world_mut().spawn_empty().id();
    type_letter(&mut app, window, KeyCode::Digit2, '2');
    assert_eq!(
        app.world().resource::<crate::Duel>().outbox(),
        [PlayerAction::ChooseMode(1)],
        "`2` answers the second row, escape"
    );
}

/// The letters of the steps on a mat set a stop under a mouse. Under a finger
/// they are too small to choose from and open the sheet that has them large,
/// and there a tap sets the stop.
#[test]
fn a_finger_on_the_small_steps_opens_the_large_ones() {
    use crate::hud::{SeatStep, StepSheet};
    use baylee_client_core::automation::{RailRow, RailSide};
    use bevy::picking::pointer::PointerId;
    use bevy::prelude::*;

    let mut app = pointer_app(crate::Duel::default());
    app.init_resource::<crate::prefs::Prefs>();
    let (side, row) = (RailSide::Mine, RailRow::Upkeep);
    let small = app.world_mut().spawn(SeatStep { side, row }).id();
    let sheet = app.world_mut().spawn(StepSheet).id();
    let large = SeatStep { side, row };
    let large = app.world_mut().spawn((large, ChildOf(sheet))).id();
    let stop = |app: &App| {
        let prefs = app.world().resource::<crate::prefs::Prefs>();
        prefs.all().orders.stop(side, row)
    };
    let open = |app: &App| app.world().resource::<crate::Duel>().steps_open;

    let before = stop(&app);
    click_with(&mut app, small, PointerId::Touch(1));
    app.update();
    assert!(open(&app) && stop(&app) == before, "a stop was set blindly");
    click_with(&mut app, large, PointerId::Touch(1));
    app.update();
    assert_eq!(stop(&app), before.next(), "the large step sets it");

    app.world_mut().resource_mut::<crate::Duel>().steps_open = false;
    click_with(&mut app, small, PointerId::Mouse);
    app.update();
    assert!(!open(&app) && stop(&app) == before.next().next());
}
