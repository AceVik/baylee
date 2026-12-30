//! The two standing orders on the shelf, pressed where they stand.
use super::table::{FINGER, Shelf, decision, game, priority};
use super::*;
use crate::shellkit::InputClass;
use baylee_client_core::prefs::AutoRule;
use baylee_core::ids::PlayerId;
use baylee_engine::choice::PlayerAction;
use bevy::picking::pointer::PointerId;

const DESK: UVec2 = UVec2::new(1440, 900);
const PHONE: UVec2 = UVec2::new(844, 390);
const TURNS: AutoRule = AutoRule::SkipOpponentTurns;
const STACK: AutoRule = AutoRule::PassStack;

fn hidden(role: baylee_core::preset::Role) -> Duel {
    let mut view = baylee_client_core::test_support::ViewBuilder::new(5)
        .with_hidden_role(role)
        .build();
    view.active = PlayerId::new(1);
    let mut duel = Duel::default();
    duel.receive_view(view);
    duel
}

fn reveal() -> baylee_engine::choice::Pending {
    use baylee_core::ids::{DamageSourceRef, GrantedActionId, ObjectId};
    use baylee_engine::choice::{GrantedActionKind, GrantedActionOffer, Pending};
    let mut window = priority(0);
    let Pending::Priority { legal, .. } = &mut window else {
        unreachable!()
    };
    legal.granted_actions.push(GrantedActionOffer {
        id: GrantedActionId::new(1 << 63),
        source: DamageSourceRef {
            object: ObjectId::NO_SOURCE,
            version: 0,
        },
        ability: None,
        timing: baylee_cards_dsl::SpecialActionTiming::Priority,
        cost: baylee_cards_dsl::SpecialActionCost::Mana(baylee_core::mana::ManaCost::ZERO),
        effect: GrantedActionKind::RevealTraitor {
            choice: None,
            counter: false,
        },
    });
    window
}

fn eye(shelf: &mut Shelf) -> Option<Entity> {
    let world = shelf.app.world_mut();
    world
        .query::<(Entity, &switches::ShelfSwitch)>()
        .iter(world)
        .find(|(_, switch)| **switch == switches::ShelfSwitch::KeepRevealReady)
        .map(|(entity, _)| entity)
}

#[test]
fn only_the_hidden_traitor_can_keep_a_reveal_ready_between_questions() {
    use baylee_core::preset::Role;
    let mut loyal = Shelf::new(hidden(Role::Peasant), DESK, InputClass::Pointer);
    assert_eq!(eye(&mut loyal), None);
    for (id, size, input) in [
        (PointerId::Mouse, DESK, InputClass::Pointer),
        (FINGER, PHONE, InputClass::Touch),
    ] {
        let mut shelf = Shelf::new(hidden(Role::Traitor), size, input);
        shelf.set(AutoRule::PassWhenNothingToDo, true);
        shelf.set(TURNS, true);
        shelf.set(STACK, true);
        let before = shelf.orders();
        shelf.ask(priority(1));
        shelf.settle();
        let switch = eye(&mut shelf).unwrap();
        let hint = &shelf.app.world().get::<crate::hud::Hint>(switch).unwrap().0;
        assert!(hint.contains("waiting for you"));
        let at = shelf.stands(switch).center();
        assert_eq!(shelf.duel().reveal_switch(), Some(false));
        shelf.rest_at(id, at);
        shelf.ask(reveal());
        shelf.press(id, at);
        shelf.release(id, at);
        shelf.settle();
        assert_eq!(shelf.duel().reveal_switch(), Some(true));
        assert!(shelf.switch(TURNS).is_some());
        assert_eq!(eye(&mut shelf), Some(switch));
        assert_eq!(shelf.sent(), []);
        assert_eq!(shelf.orders(), before);
        shelf.ask(priority(0));
        shelf.frames(1);
        assert_eq!(
            shelf.sent(),
            [PlayerAction::PassPriority],
            "no reveal offered"
        );
        let mut view = shelf.duel().view.clone().unwrap();
        view.table
            .as_mut()
            .unwrap()
            .roles
            .as_mut()
            .unwrap()
            .revealed = Some(view.seat);
        view.seq += 1;
        shelf.duel().receive_view(view);
        shelf.settle();
        assert_eq!(eye(&mut shelf), None);
    }
}

#[test]
fn the_forced_action_stops_all_pass_switches_without_the_eye() {
    use baylee_engine::choice::{GrantedActionKind, Pending};
    let mut duel = hidden(baylee_core::preset::Role::Traitor);
    let view = duel.view.as_mut().unwrap();
    view.table
        .as_mut()
        .unwrap()
        .roles
        .as_mut()
        .unwrap()
        .revealed = Some(view.seat);
    let mut shelf = Shelf::new(duel, DESK, InputClass::Pointer);
    for rule in [TURNS, STACK, AutoRule::PassWhenNothingToDo] {
        shelf.set(rule, true);
    }
    let mut window = reveal();
    let Pending::Priority { legal, .. } = &mut window else {
        unreachable!()
    };
    let grant = &mut legal.granted_actions[0];
    grant.effect = GrantedActionKind::ForcedTraitor {
        choice: grant.source,
        counter: true,
    };
    shelf.ask(window);
    shelf.settle();
    assert_eq!(eye(&mut shelf), None);
    assert_eq!(shelf.sent(), []);
}

#[test]
fn a_fresh_table_passes_a_reveal_alone() {
    let mut shelf = Shelf::new(
        hidden(baylee_core::preset::Role::Traitor),
        DESK,
        InputClass::Pointer,
    );
    shelf.set(AutoRule::PassWhenNothingToDo, true);
    shelf.ask(reveal());
    shelf.frames(1);
    assert_eq!(shelf.sent(), [PlayerAction::PassPriority]);
}

fn both(shelf: &mut Shelf) -> Vec<Rect> {
    switches::SWITCHES
        .iter()
        .filter_map(|rule| shelf.switch(*rule))
        .collect::<Vec<_>>()
        .into_iter()
        .map(|switch| shelf.stands(switch))
        .collect()
}

/// Whatever is asked, whoever's turn it is and whatever stands over the
/// table: the switches are there and have not moved by a pixel.
#[test]
fn no_question_moves_a_switch() {
    for (size, input) in [(DESK, InputClass::Pointer), (PHONE, InputClass::Touch)] {
        let mut shelf = Shelf::new(game(5, 1), size, input);
        let before = both(&mut shelf);
        assert_eq!(before.len(), 2, "{size}");
        let still = |shelf: &mut Shelf, when: &str| {
            shelf.settle();
            assert_eq!(both(shelf), before, "{size}: {when}");
        };
        shelf.ask(priority(1));
        still(&mut shelf, "another seat is asked");
        shelf.ask(priority(0));
        still(&mut shelf, "this seat has priority");
        shelf.ask(decision());
        still(&mut shelf, "a decision");
        shelf.duel().ability_menu = Some(baylee_core::ids::ObjectId::new(3, 1));
        still(&mut shelf, "a sheet is open");
        shelf.duel().ability_menu = None;
        shelf.duel().cast_menu = Some(crate::CastMenu {
            card: baylee_core::ids::ObjectId::new(4, 1),
            modes: Vec::new(),
            suspend_cost: None,
            pick: 0,
        });
        still(&mut shelf, "a cast is being chosen");
        shelf.duel().cast_menu = None;
        shelf.duel().game_menu = true;
        shelf.duel().log_open = true;
        still(&mut shelf, "the menu and the log are open");
        shelf.duel().game_menu = false;
        let mut view = shelf.duel().view.clone().expect("a game");
        view.active = view.seat;
        view.seq = 90;
        shelf.duel().receive_view(view);
        still(&mut shelf, "the own turn");
        shelf.ask(priority(2));
        still(&mut shelf, "the question is gone");
    }
}

/// Only a player with a seat in a game that goes on has orders to give.
#[test]
fn the_switches_leave_with_the_seat() {
    let mut watching = game(3, 1);
    watching.watching = true;
    let mut out = game(3, 1);
    let mut view = out.view.clone().expect("a game");
    view.seats[0].loss = Some(baylee_view::LossCause::Conceded);
    view.seq = 2;
    out.receive_view(view);
    let mut over = game(2, 1);
    over.receive_choice(baylee_engine::choice::Pending::GameOver(
        baylee_engine::win::GameResult {
            winner: None,
            reason: baylee_engine::win::EndReason::Draw,
        },
    ));
    let mut replayed = game(3, 1);
    replayed.replay = Some(crate::replay::status_tests::status(
        0,
        2,
        baylee_client_core::replay::Perspective::Seat(PlayerId::new(0)),
        baylee_client_core::replay::Perspectives::LOCAL,
    ));
    let none = |duel: Duel, what: &str| {
        assert!(!switches::stand(&duel), "{what}");
        let mut shelf = Shelf::new(duel, DESK, InputClass::Pointer);
        assert!(both(&mut shelf).is_empty(), "{what}");
        let doors = shelf.all::<tray::TrayZones>();
        assert_eq!(doors.len(), 1, "{what}: the doors stay");
    };
    none(Duel::default(), "no game yet");
    none(watching, "a spectator");
    none(out, "a seat that is out");
    none(over, "after the game");
    none(replayed, "a replay");
    // And they go with it from a table where they stood.
    let mut shelf = Shelf::new(game(3, 1), DESK, InputClass::Pointer);
    assert_eq!(both(&mut shelf).len(), 2);
    shelf.duel().watching = true;
    shelf.settle();
    assert!(both(&mut shelf).is_empty());
}

/// With both on and a question up, what stands in the middle of the shelf is
/// the question's.
#[test]
fn the_answers_row_holds_answers_only() {
    let mut shelf = Shelf::new(game(4, 0), DESK, InputClass::Pointer);
    for rule in switches::SWITCHES {
        shelf.set(rule, true);
    }
    shelf.ask(decision());
    shelf.settle();
    let row = shelf.all::<LedgeShelf>()[0];
    let strip = shelf.all::<tray::TrayStrip>()[0];
    let answers = shelf.all::<PromptButton>();
    assert_eq!(answers.len(), 2, "keep and mulligan");
    for answer in answers {
        assert!(shelf.within(answer, row));
    }
    for rule in switches::SWITCHES {
        let switch = shelf.switch(rule).expect("it stands");
        assert!(shelf.within(switch, strip) && !shelf.within(switch, row));
    }
}

/// The owner's trap of 26.12.2026: turning an order off while asked must
/// turn it off, at once, and be nothing else.
#[test]
fn a_press_while_asked_turns_it_off_and_answers_nothing() {
    for rule in switches::SWITCHES {
        let mut shelf = Shelf::new(game(3, 0), DESK, InputClass::Pointer);
        shelf.set(rule, true);
        shelf.ask(decision());
        shelf.settle();
        let switch = shelf.switch(rule).expect("it stands");
        let at = shelf.stands(switch).center();
        shelf.rest_at(PointerId::Mouse, at);
        shelf.press(PointerId::Mouse, at);
        assert!(!shelf.is_on(rule), "off from the press on");
        shelf.release(PointerId::Mouse, at);
        shelf.settle();
        assert!(!shelf.is_on(rule), "one click is one press");
        assert_eq!(shelf.sent(), [], "a switch is no answer");
        assert_eq!(shelf.switch(rule), Some(switch), "nor is it drawn anew");
    }
}

/// On acts at once, on the question that is up; and a decision is not its to
/// answer.
#[test]
fn a_press_on_it_while_asked_acts_at_once() {
    let mut shelf = Shelf::new(game(3, 1), DESK, InputClass::Pointer);
    shelf.ask(priority(0));
    shelf.settle();
    assert_eq!(shelf.sent(), [], "off, it waits for the player");
    let switch = shelf.switch(TURNS).expect("it stands");
    let at = shelf.stands(switch).center();
    shelf.rest_at(PointerId::Mouse, at);
    shelf.press(PointerId::Mouse, at);
    assert!(shelf.is_on(TURNS));
    assert_eq!(shelf.sent(), [PlayerAction::PassPriority]);

    let mut shelf = Shelf::new(game(3, 1), DESK, InputClass::Pointer);
    shelf.ask(decision());
    shelf.settle();
    for rule in switches::SWITCHES {
        let switch = shelf.switch(rule).expect("it stands");
        let at = shelf.stands(switch).center();
        shelf.rest_at(PointerId::Mouse, at);
        shelf.press(PointerId::Mouse, at);
        shelf.release(PointerId::Mouse, at);
        assert!(shelf.is_on(rule));
    }
    shelf.settle();
    assert_eq!(shelf.sent(), [], "a decision stays the player's");
}

/// The question comes in the very frame of the press. The order is off
/// before it could pass, and no answer stands under the pointer.
#[test]
fn a_press_in_the_frame_a_question_arrives_reaches_the_switch() {
    let mut shelf = Shelf::new(game(3, 1), DESK, InputClass::Pointer);
    shelf.set(TURNS, true);
    let switch = shelf.switch(TURNS).expect("it stands");
    let at = shelf.stands(switch).center();
    shelf.rest_at(PointerId::Mouse, at);
    shelf.ask(priority(0));
    shelf.press(PointerId::Mouse, at);
    assert!(!shelf.is_on(TURNS));
    assert_eq!(shelf.sent(), [], "passed under the finger that stopped it");
    shelf.settle();
    let under = shelf.under(PointerId::Mouse).expect("something");
    assert!(shelf.within(under, switch), "the pointer is still on it");
    assert!(!shelf.all::<PromptButton>().is_empty(), "the pass stands");
    shelf.release(PointerId::Mouse, at);
    shelf.settle();
    assert_eq!(shelf.sent(), []);

    // The control: left on, it passes that question in that frame.
    let mut shelf = Shelf::new(game(3, 1), DESK, InputClass::Pointer);
    shelf.set(TURNS, true);
    shelf.settle();
    shelf.ask(priority(0));
    shelf.frames(1);
    assert_eq!(shelf.sent(), [PlayerAction::PassPriority]);
}

/// A view a frame, as a busy table sends them, between press and release: the
/// switch is the same one all along and turns once.
#[test]
fn a_switch_outlives_every_view_between_press_and_release() {
    for (id, size, input) in [
        (PointerId::Mouse, DESK, InputClass::Pointer),
        (FINGER, PHONE, InputClass::Touch),
    ] {
        let mut shelf = Shelf::new(game(3, 1), size, input);
        let switch = shelf.switch(STACK).expect("it stands");
        let at = shelf.stands(switch).center();
        shelf.rest_at(id, at);
        let log = shelf.door(MenuAction::ToggleLog);
        shelf.press(id, at);
        for player in [1, 0, 2, 0] {
            shelf.ask(priority(player));
            shelf.frames(1);
            assert_eq!(shelf.switch(STACK), Some(switch), "{id:?}");
        }
        // The doors beside it are drawn anew as well.
        shelf.duel().log_open = true;
        shelf.frames(1);
        assert_ne!(shelf.door(MenuAction::ToggleLog), log, "{id:?}");
        assert_eq!(shelf.switch(STACK), Some(switch), "{id:?}");
        shelf.release(id, at);
        shelf.settle();
        assert!(shelf.is_on(STACK), "{id:?}: turned once");
    }
}

/// A finger that rests asks what the switch is. It presses nothing then, and
/// nothing is passed under it before it has made up its mind.
#[test]
fn a_finger_that_rests_reads_the_switch_and_presses_nothing() {
    let mut shelf = Shelf::new(game(3, 1), PHONE, InputClass::Touch);
    shelf.set(TURNS, true);
    let switch = shelf.switch(TURNS).expect("it stands");
    let at = shelf.stands(switch).center();
    shelf.press(FINGER, at);
    shelf.ask(priority(0));
    shelf.frames(30);
    assert_eq!(shelf.sent(), [], "it waits for the finger");
    let help = shelf
        .app
        .world()
        .resource::<crate::ui_button::TouchHelp>()
        .shown()
        .map(|(control, _)| control);
    assert_eq!(help, Some(switch), "the hold is answered with its words");
    shelf.release(FINGER, at);
    shelf.settle();
    assert!(shelf.is_on(TURNS), "a hold is not a press");
    assert_eq!(
        shelf.sent(),
        [PlayerAction::PassPriority],
        "and the order goes on"
    );

    // A tap is.
    let mut shelf = Shelf::new(game(3, 1), PHONE, InputClass::Touch);
    shelf.set(TURNS, true);
    let switch = shelf.switch(TURNS).expect("it stands");
    let at = shelf.stands(switch).center();
    shelf.press(FINGER, at);
    shelf.ask(priority(0));
    shelf.frames(3);
    shelf.release(FINGER, at);
    shelf.settle();
    assert!(!shelf.is_on(TURNS));
    assert_eq!(shelf.sent(), []);
}

/// The settings and a key turn the same order
/// (`input::tests::menu`), and it shows on the frame after: the same button,
/// lit.
#[test]
fn a_switch_turned_elsewhere_is_lit_in_place() {
    use baylee_client_core::prefs::Chord;
    let mut shelf = Shelf::new(game(3, 1), DESK, InputClass::Pointer);
    let switch = shelf.switch(STACK).expect("it stands");
    let face = |shelf: &Shelf| {
        let world = shelf.app.world();
        (
            world.get::<BorderColor>(switch).expect("a ring").top,
            world.get::<Feel>(switch).expect("a ground").base,
            world
                .get::<bevy::a11y::AccessibilityNode>(switch)
                .and_then(|spoken| spoken.toggled()),
        )
    };
    let lit = |on: bool| {
        let look = icons::Look::lit(on);
        (
            look.edge(),
            look.ground(),
            Some(accesskit::Toggled::from(on)),
        )
    };
    assert_eq!(face(&shelf), lit(false));
    shelf.set(STACK, true);
    shelf.frames(1);
    assert_eq!(face(&shelf), lit(true));
    assert_eq!(shelf.switch(STACK), Some(switch), "the same button");
    let other = shelf.switch(TURNS).expect("it stands");
    assert_eq!(
        shelf
            .app
            .world()
            .get::<BorderColor>(other)
            .expect("a ring")
            .top,
        icons::Look::Quiet.edge(),
        "only the one that was turned"
    );

    // Off again, and with a key of the player's own.
    let action = STACK.action().expect("a row in the keymap");
    let mut prefs = shelf.app.world_mut().resource_mut::<crate::prefs::Prefs>();
    prefs.edit().keymap.bind(action, vec![Chord::key("KeyY")]);
    shelf.set(STACK, false);
    shelf.frames(1);
    assert_eq!(face(&shelf), lit(false));
    let hint = shelf.app.world().get::<crate::hud::Hint>(switch);
    let first = hint.and_then(|hint| hint.0.lines().next()).expect("a name");
    assert!(first.ends_with("(Y)"), "its key is in its tooltip: {first}");
}

/// On and off are apart without their colour: the ground is lighter, the
/// ring twice as wide, and the mark at least half as bright again.
#[test]
fn on_and_off_are_told_apart_without_colour() {
    fn light(color: Color) -> f32 {
        let c = color.to_linear();
        0.2126 * c.red + 0.7152 * c.green + 0.0722 * c.blue
    }
    let (on, off) = (icons::Look::On, icons::Look::Quiet);
    assert!(light(on.ground()) > light(off.ground()));
    assert!(on.rim() >= 2. * off.rim());
    assert!(light(on.edge()) > 2. * light(off.edge()));
    assert!(
        light(on.ink()) > 1.5 * light(off.ink()),
        "{} and {}",
        light(on.ink()),
        light(off.ink())
    );
}

/// A sheet closes on a press beside it. The switches are used with it open.
#[test]
fn a_press_on_a_switch_leaves_a_sheet_open() {
    let mut shelf = Shelf::new(game(3, 1), DESK, InputClass::Pointer);
    let object = baylee_core::ids::ObjectId::new(3, 1);
    shelf.duel().ability_menu = Some(object);
    shelf.settle();
    let switch = shelf.switch(STACK).expect("it stands");
    let at = shelf.stands(switch).center();
    shelf.rest_at(PointerId::Mouse, at);
    shelf.press(PointerId::Mouse, at);
    shelf.release(PointerId::Mouse, at);
    assert!(shelf.is_on(STACK));
    assert_eq!(shelf.duel().ability_menu, Some(object));

    let felt = Vec2::new(700., 300.);
    shelf.rest_at(PointerId::Mouse, felt);
    shelf.press(PointerId::Mouse, felt);
    assert_eq!(shelf.duel().ability_menu, None, "the control");
}

/// A shelf nobody touches is left alone: neither the switches nor their
/// words are written on a frame that changed nothing.
#[test]
fn a_shelf_at_rest_is_not_written() {
    #[derive(Resource, Default)]
    struct Writes(usize);
    type Written = Or<(
        Changed<crate::hud::Hint>,
        Changed<BorderColor>,
        Changed<Node>,
        Changed<Text>,
        Changed<crate::hud::hint::HintBubble>,
        Changed<bevy::a11y::AccessibilityNode>,
    )>;
    fn count(written: Query<(), Written>, mut writes: ResMut<Writes>) {
        writes.0 += written.iter().count();
    }
    let mut shelf = Shelf::new(game(3, 1), DESK, InputClass::Pointer);
    let at = {
        let switch = shelf.switch(STACK).expect("it stands");
        shelf.stands(switch).center()
    };
    shelf.rest_at(PointerId::Mouse, at);
    shelf.frames(60);
    shelf.app.init_resource::<Writes>().add_systems(Last, count);
    shelf.frames(1);
    shelf.app.world_mut().resource_mut::<Writes>().0 = 0;
    shelf.frames(20);
    assert_eq!(shelf.app.world().resource::<Writes>().0, 0);
}
