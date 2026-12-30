//! A controller at the table's own controls: the buttons go in as a controller
//! sends them, and what comes out is the click the table reads. Only the
//! places are given, since nothing is laid out here.

use baylee_client_core::Interaction;
use baylee_client_core::test_support::{ViewBuilder, token};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::Pending;
use bevy::picking::events::PointerClick;
use bevy::ui::{ComputedStackIndex, UiGlobalTransform};

use super::super::reach::{Reached, Zone};
use super::super::wheel::Wheel;
use super::*;
use crate::hud::{ChoiceButton, LedgeShelf, PromptAction, PromptButton, TrayCard, TrayPanel};
use crate::ui_button::{Clicks, UiButton};

const ME: PlayerId = PlayerId::new(0);

/// What was pressed, as the table's own reader hears it.
#[derive(Resource, Default)]
struct Heard(Vec<Entity>);

/// A deed a reader of [`Clicks`] knows.
#[derive(Component, Clone, PartialEq, Debug)]
struct Deed(u8);

#[derive(Resource, Default)]
struct Done(Vec<Deed>);

fn bench(pending: Pending) -> Bench {
    let mut bench = Bench::new(DuelPhase::Playing);
    bench
        .app
        .init_resource::<Heard>()
        .init_resource::<Done>()
        .add_systems(
            Update,
            (
                |mut clicks: MessageReader<PointerClick>, mut heard: ResMut<Heard>| {
                    heard.0.extend(clicks.read().map(|click| click.entity));
                },
                |mut clicks: Clicks<Deed>, mut done: ResMut<Done>| {
                    done.0.extend(clicks.read());
                },
            ),
        );
    ask(&mut bench, pending);
    bench
}

fn ask(bench: &mut Bench, pending: Pending) {
    let mut duel = bench.app.world_mut().resource_mut::<Duel>();
    duel.interaction = Some(Interaction::new(pending, ME));
    duel.question_number += 1;
}

fn mulligan() -> Pending {
    Pending::Mulligan {
        player: ME,
        taken: 0,
        next_is_free: false,
        can_take: true,
    }
}

/// Something drawn at a place, over what was drawn before it.
fn drawn(bench: &mut Bench, at: (f32, f32), size: (f32, f32), what: impl Bundle) -> Entity {
    let world = bench.app.world_mut();
    let over = world.query::<&ComputedStackIndex>().iter(world).count();
    let node = ComputedNode {
        size: Vec2::from(size),
        inverse_scale_factor: 1.0,
        ..ComputedNode::default()
    };
    world
        .spawn((Node::default(), what))
        .insert((
            node,
            UiGlobalTransform::from_xy(at.0, at.1),
            InheritedVisibility::VISIBLE,
            ComputedStackIndex(u32::try_from(over).expect("few")),
        ))
        .id()
}

fn answer(action: PromptAction) -> impl Bundle {
    let button = PromptButton {
        decision_id: None,
        action,
    };
    (button, UiButton)
}

impl Bench {
    fn stands(&self) -> Option<Entity> {
        let reached = self.app.world().resource::<Reached>();
        reached.0.map(|at| at.control)
    }

    fn heard(&mut self) -> Vec<Entity> {
        std::mem::take(&mut self.app.world_mut().resource_mut::<Heard>().0)
    }
}

/// The hand is kept with a controller alone: the ring stands on *Keep*, the
/// first Accept is heard only once the question has stood, and the other
/// answer lies beside it.
#[test]
fn keeping_a_hand_needs_no_mouse() {
    let mut bench = bench(mulligan());
    let shelf = drawn(&mut bench, (400.0, 300.0), (800.0, 60.0), LedgeShelf);
    let take = drawn(
        &mut bench,
        (300.0, 300.0),
        (120.0, 40.0),
        (answer(PromptAction::Mulligan), ChildOf(shelf)),
    );
    let keep = drawn(
        &mut bench,
        (500.0, 300.0),
        (120.0, 40.0),
        (answer(PromptAction::Keep), ChildOf(shelf)),
    );
    assert_eq!(bench.stands(), None, "no controller is in hand yet");
    bench.press(PadButton::TriggerLeft);
    assert_eq!(bench.stands(), Some(keep), "never the refusal");
    ask(&mut bench, mulligan());
    bench.press(PadButton::South);
    assert!(bench.heard().is_empty(), "the question has only just come");
    bench.wait(8);
    assert!(bench.press(PadButton::South).is_empty(), "a click, no key");
    assert_eq!(bench.heard(), [keep]);
    bench.press(PadButton::Left);
    assert_eq!(bench.stands(), Some(take));
    bench.press(PadButton::South);
    assert_eq!(bench.heard(), [take]);
}

/// The ring goes to the answer that sends, though another stands before it, as
/// on a telephone, where what sends is at the right thumb.
#[test]
fn the_ring_comes_to_what_sends_wherever_it_is_drawn() {
    let mut bench = bench(Pending::Priority {
        player: ME,
        legal: Box::default(),
    });
    let shelf = drawn(&mut bench, (400.0, 300.0), (800.0, 60.0), LedgeShelf);
    let mut last = None;
    for (at, says) in [
        (100.0, None),
        (300.0, Some(PromptAction::SkipTurn)),
        (500.0, Some(PromptAction::Confirm)),
    ] {
        let (at, size) = ((at, 300.0), (120.0, 40.0));
        last = Some(match says {
            Some(says) => drawn(&mut bench, at, size, (answer(says), ChildOf(shelf))),
            None => drawn(&mut bench, at, size, (UiButton, ChildOf(shelf))),
        });
    }
    bench.press(PadButton::TriggerLeft);
    assert_eq!(bench.stands(), None, "the cards come first");
    bench.press(PadButton::BumperRight);
    assert_eq!(bench.stands(), last);
}

/// A button whose reader asks who held it hears the controller too, once for
/// each press.
#[test]
fn a_button_with_a_reader_of_its_own_is_pressed() {
    let mut bench = bench(mulligan());
    let shelf = drawn(&mut bench, (400.0, 300.0), (800.0, 60.0), LedgeShelf);
    drawn(
        &mut bench,
        (300.0, 300.0),
        (120.0, 40.0),
        (UiButton, Deed(7), ChildOf(shelf)),
    );
    bench.press(PadButton::TriggerLeft);
    bench.press(PadButton::BumperRight);
    bench.wait(8);
    for _ in 0..2 {
        bench.press(PadButton::South);
        bench.wait(2);
    }
    assert_eq!(bench.app.world().resource::<Done>().0, [Deed(7), Deed(7)]);
}

#[test]
fn both_bumpers_page_a_reveal_and_leave_a_question_alone() {
    use baylee_client_core::reveals::Action as Reading;
    use baylee_client_core::test_support::{hear_live, revealed_line};
    let mut bench = bench(mulligan());
    {
        let duel = &mut *bench.app.world_mut().resource_mut::<Duel>();
        duel.interaction = None;
        hear_live(
            &mut duel.log,
            &mut duel.reveals,
            vec![revealed_line(1, 40, 7), revealed_line(1, 41, 8)],
        );
    }
    bench.wait(3);
    for (button, next) in [
        (PadButton::BumperRight, true),
        (PadButton::BumperLeft, false),
    ] {
        assert!(bench.press(button).is_empty());
        let duel = bench.app.world().resource::<Duel>();
        assert_eq!(
            crate::hud::revealed::keys(bench.keys(), duel),
            Some(crate::hud::MenuAction::Reveal(Reading::Page(next)))
        );
        bench.wait(2);
    }
    ask(&mut bench, mulligan());
    bench.press(PadButton::BumperRight);
    assert!(!bench.keys().just_pressed(KeyCode::ArrowRight));
}

#[test]
fn a_controller_can_reach_and_press_type_filters_even_with_a_pager() {
    use crate::hud::{MenuAction, MenuButton};
    use baylee_client_core::deckbuilder::Group;
    use baylee_client_core::reveals::Action as Reading;
    use baylee_client_core::test_support::{hear_live, revealed_line};

    let mut bench = bench(Pending::Priority {
        player: ME,
        legal: Box::default(),
    });
    {
        let duel = &mut *bench.app.world_mut().resource_mut::<Duel>();
        hear_live(
            &mut duel.log,
            &mut duel.reveals,
            vec![revealed_line(1, 40, 7), revealed_line(1, 41, 8)],
        );
    }
    let filters = [Group::Sorcery, Group::Land].map(|kind| {
        let x = if kind == Group::Land { 600. } else { 480. };
        drawn(
            &mut bench,
            (x, 200.),
            (102., 28.),
            (
                UiButton,
                MenuButton {
                    action: MenuAction::Reveal(Reading::Kind(kind)),
                },
            ),
        )
    });
    bench.press(PadButton::TriggerLeft);
    bench.set(PadButton::TriggerLeft, true);
    bench.press(PadButton::BumperRight);
    bench.set(PadButton::TriggerLeft, false);
    bench.wait(8);
    assert_eq!(bench.stands(), Some(filters[0]));
    bench.press(PadButton::Right);
    bench.press(PadButton::South);
    assert_eq!(bench.heard(), [filters[1]]);
}

#[test]
fn a_controller_toggles_the_reveal_switch_once_per_press() {
    let mut bench = bench(mulligan());
    bench
        .app
        .init_resource::<crate::prefs::Prefs>()
        .add_systems(Update, crate::hud::press_switches);
    let view = ViewBuilder::new(5)
        .with_hidden_role(baylee_core::preset::Role::Traitor)
        .build();
    bench
        .app
        .world_mut()
        .resource_mut::<Duel>()
        .receive_view(view);
    let shelf = drawn(&mut bench, (400.0, 300.0), (800.0, 60.0), LedgeShelf);
    drawn(
        &mut bench,
        (300.0, 300.0),
        (40.0, 40.0),
        (
            UiButton,
            crate::hud::ShelfSwitch::KeepRevealReady,
            ChildOf(shelf),
        ),
    );
    bench.press(PadButton::TriggerLeft);
    bench.press(PadButton::BumperRight);
    bench.wait(8);
    for on in [true, false] {
        bench.press(PadButton::South);
        bench.wait(2);
        assert_eq!(
            bench.app.world().resource::<Duel>().reveal_switch(),
            Some(on)
        );
    }
}

/// The buttons behind go round the parts that have anything to press, and past
/// the cards. Back leads to the cards at once.
#[test]
fn the_buttons_behind_go_round_the_parts_of_the_table() {
    let mut bench = bench(Pending::Priority {
        player: ME,
        legal: Box::default(),
    });
    let shelf = drawn(&mut bench, (400.0, 500.0), (800.0, 60.0), LedgeShelf);
    let pass = drawn(
        &mut bench,
        (500.0, 500.0),
        (120.0, 40.0),
        (answer(PromptAction::Confirm), ChildOf(shelf)),
    );
    let corner = drawn(&mut bench, (30.0, 30.0), (40.0, 40.0), UiButton);
    bench.press(PadButton::TriggerLeft);
    assert_eq!(bench.stands(), None, "cards are pointed at");
    let zone = |bench: &Bench| {
        let reached = bench.app.world().resource::<Reached>();
        reached.0.map_or(Zone::Cards, |at| at.zone)
    };
    for (button, there) in [
        (PadButton::BumperRight, Some(pass)),
        (PadButton::BumperRight, Some(corner)),
        (PadButton::BumperRight, None),
        (PadButton::BumperLeft, Some(corner)),
        (PadButton::BumperLeft, Some(pass)),
    ] {
        bench.press(button);
        assert_eq!(bench.stands(), there);
    }
    assert_eq!(zone(&bench), Zone::Answers);
    assert!(bench.press(PadButton::East).is_empty(), "no cancel");
    assert_eq!(zone(&bench), Zone::Cards);
    assert_eq!(bench.press(PadButton::Left), [Action::CursorLeft]);
}

/// What a dialog covers is not reached, nor what takes no click, and in the
/// dialog a card is ticked by Accept while Send gives the answer.
#[test]
fn a_dialog_covers_what_is_under_it() {
    let mut bench = bench(mulligan());
    let under = drawn(&mut bench, (300.0, 300.0), (80.0, 40.0), UiButton);
    drawn(
        &mut bench,
        (300.0, 200.0),
        (80.0, 40.0),
        (UiButton, Pickable::IGNORE),
    );
    let row = |index| ChoiceButton {
        decision_id: None,
        index,
    };
    let panel = drawn(&mut bench, (300.0, 300.0), (400.0, 160.0), TrayPanel);
    let first = drawn(
        &mut bench,
        (200.0, 260.0),
        (80.0, 40.0),
        (row(0), UiButton, ChildOf(panel)),
    );
    let second = drawn(
        &mut bench,
        (200.0, 320.0),
        (80.0, 40.0),
        (row(1), UiButton, ChildOf(panel)),
    );
    bench.press(PadButton::TriggerLeft);
    assert_eq!(bench.stands(), Some(first));
    let mut met = std::collections::BTreeSet::new();
    for way in [
        PadButton::Down,
        PadButton::Right,
        PadButton::Up,
        PadButton::BumperRight,
    ] {
        bench.press(way);
        met.extend(bench.stands());
    }
    assert!(met.contains(&second) && !met.contains(&under), "{met:?}");
}

#[test]
fn the_ring_reaches_the_scales_the_cards_and_the_two_columns() {
    use crate::hud::tray::TrayAct;
    use baylee_core::ids::ObjectId;
    let mut bench = bench(mulligan());
    let panel = drawn(&mut bench, (300.0, 300.0), (400.0, 200.0), TrayPanel);
    let card = drawn(
        &mut bench,
        (300.0, 320.0),
        (100.0, 60.0),
        (
            TrayCard {
                object: ObjectId::new(1, 0),
            },
            UiButton,
            ChildOf(panel),
        ),
    );
    let scales = drawn(
        &mut bench,
        (300.0, 250.0),
        (40.0, 40.0),
        (TrayAct::Compare, UiButton, ChildOf(panel)),
    );
    let sides = drawn(
        &mut bench,
        (240.0, 250.0),
        (40.0, 40.0),
        (TrayAct::Sides, UiButton, ChildOf(panel)),
    );
    bench.press(PadButton::TriggerLeft);
    bench.press(PadButton::Down);
    for (direction, expected) in [
        (PadButton::Up, scales),
        (PadButton::Left, sides),
        (PadButton::Down, card),
    ] {
        bench.press(direction);
        assert_eq!(bench.stands(), Some(expected));
        bench.wait(8);
        bench.press(PadButton::South);
        assert_eq!(bench.heard(), [expected]);
    }
}

/// A card of an order is taken up by Accept, moved by the directions and put
/// down by Accept again, with the ring on it all the while.
#[test]
fn a_card_that_is_taken_up_is_moved_and_put_down() {
    use baylee_core::ids::ObjectId;
    use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt};
    let cards = [ObjectId::new(3, 0), ObjectId::new(4, 0)];
    let mut bench = bench(Pending::Arrange {
        player: ME,
        cards: cards.to_vec(),
        piles: vec![ArrangePile::all_of(ArrangePlace::Stack, 2)],
        prompt: ArrangePrompt::TriggerOrder,
    });
    bench.wait(8);
    let panel = drawn(&mut bench, (300.0, 300.0), (400.0, 200.0), TrayPanel);
    let [first, second] = [(cards[0], 260.0), (cards[1], 320.0)].map(|(object, down)| {
        let row = (TrayCard { object }, UiButton, ChildOf(panel));
        drawn(&mut bench, (300.0, down), (300.0, 40.0), row)
    });
    let hold = |bench: &mut Bench, card| {
        let mut duel = bench.app.world_mut().resource_mut::<Duel>();
        let question = duel.interaction.as_mut().expect("the order");
        let _ = question.toggle(card);
    };
    bench.press(PadButton::TriggerLeft);
    bench.press(PadButton::BumperRight);
    assert_eq!(bench.stands(), Some(first));
    assert!(bench.press(PadButton::Down).is_empty(), "the ring goes on");
    assert_eq!(bench.stands(), Some(second));
    bench.press(PadButton::South);
    assert_eq!(bench.heard(), [second]);
    hold(&mut bench, cards[1]);
    assert_eq!(
        bench.press(PadButton::Up),
        [Action::CursorUp],
        "it is moved"
    );
    assert_eq!(bench.stands(), Some(second));
    bench.press(PadButton::South);
    assert_eq!(bench.heard(), [second]);
}

/// The ring stays where it is when the shelf is drawn anew, and goes with its
/// question.
#[test]
fn the_ring_outlives_a_redraw_and_not_its_question() {
    let mut bench = bench(mulligan());
    let shelf = drawn(&mut bench, (400.0, 300.0), (800.0, 60.0), LedgeShelf);
    let place = |bench: &mut Bench| {
        let keep = answer(PromptAction::Keep);
        drawn(bench, (500.0, 300.0), (120.0, 40.0), (keep, ChildOf(shelf)))
    };
    let old = place(&mut bench);
    bench.press(PadButton::TriggerLeft);
    assert_eq!(bench.stands(), Some(old));
    bench.app.world_mut().despawn(old);
    let new = place(&mut bench);
    bench.press(PadButton::Down);
    assert_eq!(bench.stands(), Some(new));
    ask(
        &mut bench,
        Pending::Priority {
            player: ME,
            legal: Box::default(),
        },
    );
    bench.press(PadButton::Down);
    assert_eq!(bench.stands(), None);
}

/// The menu round the stick at the table: held, pushed and let go of. The
/// cursor does not walk meanwhile, and nothing is done when the window goes
/// behind another.
#[test]
fn the_menu_round_the_stick_does_what_it_points_at() {
    let mut bench = Bench::new(DuelPhase::Playing);
    bench.wait(10);
    let opens = |bench: &mut Bench, way| {
        bench.set(PadButton::TriggerLeft, true);
        bench.wait(6);
        bench.set(way, true);
    };
    opens(&mut bench, PadButton::Right);
    let asks = |bench: &Bench| bench.app.world().resource::<PadAsks>().table.clone();
    assert!(asks(&bench).is_empty());
    assert!(bench.app.world().resource::<Wheel>().open);
    bench.set(PadButton::TriggerLeft, false);
    assert_eq!(asks(&bench), [Action::AutoPassStack]);
    bench.set(PadButton::Right, false);
    assert!(!bench.app.world().resource::<Wheel>().open);
    // What says how the game goes on is no answer to a question that has only
    // just come. What opens something to be read is none at all.
    for (way, deed) in [
        (PadButton::Right, None),
        (PadButton::Left, Some(Action::ToggleLog)),
    ] {
        opens(&mut bench, way);
        bench.app.world_mut().resource_mut::<Duel>().question_number += 1;
        bench.set(PadButton::TriggerLeft, false);
        assert_eq!(asks(&bench), Vec::from_iter(deed));
        bench.set(way, false);
    }
    opens(&mut bench, PadButton::Right);
    let window = bench.window;
    bench
        .app
        .world_mut()
        .get_mut::<Window>(window)
        .expect("the window")
        .focused = false;
    bench.wait(1);
    assert!(asks(&bench).is_empty());
    assert!(!bench.app.world().resource::<Wheel>().open);
    // The harness's controller is heard there, its menu too.
    bench.set(PadButton::TriggerLeft, false);
    bench.set(PadButton::Right, false);
    let pad = bench.pad;
    bench.app.world_mut().entity_mut(pad).insert(Harness);
    bench.wait(2);
    opens(&mut bench, PadButton::Right);
    assert!(bench.app.world().resource::<Wheel>().open);
}

/// The trigger as it is tapped for a whole group, with the cross or the stick
/// pushed already: a step of the cursor and nothing else.
#[test]
fn a_tap_of_the_trigger_on_the_way_is_no_deed() {
    let mut bench = Bench::new(DuelPhase::Playing);
    bench.wait(10);
    bench.set(PadButton::Right, true);
    bench.wait(8);
    for frames in [0, 2, 12] {
        bench.set(PadButton::TriggerLeft, true);
        bench.wait(frames);
        bench.set(PadButton::TriggerLeft, false);
        let asked = bench.app.world().resource::<PadAsks>().table.clone();
        let steps = asked.iter().all(|deed| *deed == Action::CursorRight);
        assert!(steps, "{frames}: {asked:?}");
    }
}

/// Of two controllers the one leads on which a button went down last. What the
/// other holds down does nothing, neither with the stick of this one nor when it
/// is let go of.
#[test]
fn two_controllers_are_not_one() {
    use bevy::input::gamepad::{GamepadAxis, RawGamepadAxisChangedEvent};
    let mut bench = Bench::new(DuelPhase::Playing);
    let (first, second) = (bench.pad, plug_in(&mut bench.app));
    bench.wait(10);
    let asks = |bench: &Bench| bench.app.world().resource::<PadAsks>().table.clone();
    // Both have been used, so the sticks of both are read.
    bench.set_on(second, PadButton::East, true);
    bench.set_on(second, PadButton::East, false);
    bench.set_on(first, PadButton::TriggerLeft, true);
    bench.wait(8);
    let tilts = |bench: &mut Bench, far| {
        let stick = RawGamepadAxisChangedEvent::new(second, GamepadAxis::LeftStickX, far);
        bench
            .app
            .world_mut()
            .write_message(RawGamepadEvent::from(stick));
        bench.wait(2);
    };
    tilts(&mut bench, 1.0);
    let wheel = *bench.app.world().resource::<Wheel>();
    assert!(wheel.open && wheel.at.is_none(), "{wheel:?}");
    assert!(asks(&bench).is_empty());
    tilts(&mut bench, 0.0);
    // Now the other one takes over: the menu that was held open is gone.
    bench.set_on(second, PadButton::Up, true);
    assert!(!bench.app.world().resource::<Wheel>().open);
    bench.set_on(first, PadButton::TriggerLeft, false);
    assert!(asks(&bench).is_empty());
    bench.set_on(second, PadButton::Up, false);
    // The skip as well.
    bench.set_on(first, PadButton::TriggerRight, true);
    bench.wait(16);
    bench.set_on(second, PadButton::TriggerLeft, true);
    bench.set_on(second, PadButton::TriggerLeft, false);
    bench.set_on(first, PadButton::TriggerRight, false);
    assert!(asks(&bench).is_empty());
    // And each is heard when it leads.
    for pad in [first, second] {
        bench.set_on(pad, PadButton::East, true);
        assert_eq!(asks(&bench), [Action::Cancel]);
        bench.set_on(pad, PadButton::East, false);
    }
}

fn yes_or_no() -> Pending {
    Pending::YesNo {
        player: ME,
        prompt: baylee_engine::choice::YesNoPrompt::Generic,
        source: None,
    }
}

/// Yes and No side by side on the shelf.
fn yes_and_no(bench: &mut Bench) -> [Entity; 2] {
    let shelf = drawn(bench, (400.0, 300.0), (800.0, 60.0), LedgeShelf);
    [(300.0, PromptAction::Yes), (500.0, PromptAction::No)].map(|(at, says)| {
        let button = (answer(says), ChildOf(shelf));
        drawn(bench, (at, 300.0), (120.0, 40.0), button)
    })
}

/// Accept as a player taps it, five times in a second, and what the table was
/// asked for.
fn taps(bench: &mut Bench, times: usize) -> Vec<Action> {
    let mut asked = Vec::new();
    for _ in 0..times {
        asked.extend(bench.press(PadButton::South));
        bench.wait(2);
    }
    asked
}

/// A player who taps five times in a second does not say yes to what comes up
/// before it has stood, nor takes a card with the tap that comes after *Yes*.
/// They need not stop for it either: the first tap after that is heard.
#[test]
fn tapping_answers_nothing_that_has_come_up_meanwhile() {
    let mut bench = bench(Pending::Priority {
        player: ME,
        legal: Box::default(),
    });
    bench.wait(8);
    assert_eq!(taps(&mut bench, 3), [Action::ActivateCard; 3]);
    ask(&mut bench, yes_or_no());
    let [yes, _] = yes_and_no(&mut bench);
    bench.wait(1);
    assert!(taps(&mut bench, 2).is_empty());
    assert_eq!(bench.stands(), Some(yes));
    assert!(bench.heard().is_empty());
    assert!(taps(&mut bench, 1).is_empty());
    assert_eq!(bench.heard(), [yes]);
    ask(
        &mut bench,
        Pending::Priority {
            player: ME,
            legal: Box::default(),
        },
    );
    assert!(taps(&mut bench, 2).is_empty(), "no card");
    assert_eq!(bench.stands(), None);
    assert_eq!(taps(&mut bench, 2), [Action::ActivateCard; 2]);
}

/// Several passes in a row are one decision: the next one waits an eighth of a
/// second. With a new spell on the stack it is a question like any other.
#[test]
fn a_pass_that_follows_a_pass_hardly_waits() {
    let priority = || Pending::Priority {
        player: ME,
        legal: Box::default(),
    };
    let mut bench = bench(priority());
    let shows = |bench: &mut Bench, stack: &[u32]| {
        let spells = stack.iter().map(|id| token(*id, 1, "Spell", 0, 0));
        let view = ViewBuilder::new(2).with_stack(spells.collect()).build();
        bench.app.world_mut().resource_mut::<Duel>().view = Some(view);
    };
    shows(&mut bench, &[7, 8]);
    bench.wait(8);
    for (stack, hears) in [(&[7][..], true), (&[], true), (&[9], false), (&[], true)] {
        assert_eq!(bench.press(PadButton::North), [Action::Confirm]);
        shows(&mut bench, stack);
        ask(&mut bench, priority());
        bench.wait(3);
        let heard = bench.press(PadButton::North).len();
        assert_eq!(heard, usize::from(hears), "{stack:?}");
        bench.wait(8);
    }
}

/// The send button also pays, and that is no pass: the question after it is to
/// be read, though the stack is as it was.
#[test]
fn a_payment_is_no_pass() {
    use baylee_core::mana::{ManaCost, ManaPayment};
    let priority = || Pending::Priority {
        player: ME,
        legal: Box::default(),
    };
    for pays in [false, true] {
        let mut bench = bench(priority());
        let mut view = ViewBuilder::new(2).build();
        view.awaiting = Some(view.seat);
        view.owed = pays.then(|| ManaPayment::Fixed(ManaCost::parse("{1}")));
        bench.app.world_mut().resource_mut::<Duel>().view = Some(view);
        bench.wait(8);
        assert_eq!(bench.press(PadButton::North), [Action::Confirm]);
        ask(&mut bench, priority());
        bench.wait(3);
        let heard = bench.press(PadButton::North).len();
        assert_eq!(heard, usize::from(!pays));
    }
}

/// The next question may come while the answers of the one before are still
/// drawn. The ring that was put there goes on to the new ones.
#[test]
fn the_ring_comes_to_the_answers_wherever_they_are_drawn_next() {
    let mut bench = bench(yes_or_no());
    let old = yes_and_no(&mut bench);
    bench.press(PadButton::TriggerLeft);
    assert_eq!(bench.stands(), Some(old[0]));
    ask(&mut bench, yes_or_no());
    bench.wait(1);
    for button in old {
        bench.app.world_mut().despawn(button);
    }
    bench.wait(1);
    assert_eq!(bench.stands(), None);
    let shelf = drawn(&mut bench, (400.0, 500.0), (800.0, 60.0), LedgeShelf);
    let yes = (answer(PromptAction::Yes), ChildOf(shelf));
    let yes = drawn(&mut bench, (700.0, 500.0), (120.0, 40.0), yes);
    bench.wait(1);
    assert_eq!(bench.stands(), Some(yes));
    bench.press(PadButton::South);
    assert!(bench.heard().is_empty(), "it was put there this moment");
}

/// In the last seconds of a clock there is no time to wait for.
#[test]
fn a_clock_that_runs_out_shortens_the_wait() {
    let priority = || Pending::Priority {
        player: ME,
        legal: Box::default(),
    };
    for (left, heard) in [(20_000, 0), (2_500, 1)] {
        let mut bench = bench(priority());
        let mut duel = bench.app.world_mut().resource_mut::<Duel>();
        duel.clock.sync(Some(left), true);
        ask(&mut bench, priority());
        bench.wait(4);
        assert_eq!(bench.press(PadButton::North).len(), heard, "{left}");
    }
}

/// A stick that is held takes another controller in hand, and one that only
/// twitches does not.
#[test]
fn a_stick_that_is_held_takes_over() {
    use bevy::input::gamepad::{GamepadAxis, RawGamepadAxisChangedEvent};
    let mut bench = Bench::new(DuelPhase::Playing);
    let second = plug_in(&mut bench.app);
    bench.wait(3);
    bench.press(PadButton::East);
    let first = bench.pad;
    let leads = |bench: &Bench| bench.app.world().resource::<Pads>().leads;
    let tilts = |bench: &mut Bench, far, frames| {
        let stick = RawGamepadAxisChangedEvent::new(second, GamepadAxis::LeftStickX, far);
        let world = bench.app.world_mut();
        world.write_message(RawGamepadEvent::from(stick));
        bench.wait(frames);
    };
    for _ in 0..3 {
        tilts(&mut bench, 1.0, 3);
        tilts(&mut bench, 0.0, 1);
    }
    assert_eq!(leads(&bench), Some(first));
    tilts(&mut bench, 1.0, 6);
    assert_eq!(leads(&bench), Some(second));
}

/// Where the ring stands was chosen for the words that stood there: with
/// others the first press is not heard, with the same ones it is.
#[test]
fn words_that_change_under_the_ring_are_to_be_read_first() {
    // What ticks or counts on it is no other word.
    for (before, words, heard) in [
        ("Leave", "Leave", 1),
        ("Leave", "Leave now?", 0),
        ("Leave 0:09", "Leave 0:08", 1),
        ("Leave 10", "Leave 9", 1),
    ] {
        let mut bench = bench(Pending::Priority {
            player: ME,
            legal: Box::default(),
        });
        bench.wait(8);
        let row = |bench: &mut Bench, says: &str| {
            let row = drawn(bench, (300.0, 300.0), (120.0, 40.0), UiButton);
            bench.app.world_mut().spawn((Text::new(says), ChildOf(row)));
            row
        };
        let old = row(&mut bench, before);
        bench.press(PadButton::TriggerLeft);
        bench.press(PadButton::BumperRight);
        assert_eq!(bench.stands(), Some(old));
        bench.app.world_mut().despawn(old);
        let new = row(&mut bench, words);
        bench.press(PadButton::South);
        assert_eq!(bench.heard().len(), heard, "{words}");
        bench.wait(8);
        bench.press(PadButton::South);
        assert_eq!(bench.heard(), [new], "{words}");
    }
}

/// The sheet of the next question is entered at its first row, wherever the ring
/// stood in the one before. The button of the game menu keeps it.
#[test]
fn a_new_question_in_a_sheet_is_entered_anew() {
    use crate::hud::{AbilitySheetRoot, MenuAction, MenuButton};
    let question = || Pending::ChooseColor {
        player: ME,
        options: vec![baylee_core::mana::ManaColor::White; 3],
    };
    let mut bench = bench(question());
    let sheet = |bench: &mut Bench| {
        let root = drawn(bench, (300.0, 300.0), (400.0, 300.0), AbilitySheetRoot);
        let rows = [200.0, 300.0, 400.0].map(|down| {
            let row = ChoiceButton {
                decision_id: None,
                index: 0,
            };
            let row = (row, UiButton, ChildOf(root));
            drawn(bench, (300.0, down), (300.0, 40.0), row)
        });
        (root, rows)
    };
    let (root, rows) = sheet(&mut bench);
    bench.press(PadButton::TriggerLeft);
    bench.press(PadButton::Down);
    bench.press(PadButton::Down);
    assert_eq!(bench.stands(), Some(rows[2]));
    ask(&mut bench, question());
    bench.app.world_mut().despawn(root);
    let (root, rows) = sheet(&mut bench);
    bench.wait(2);
    assert_eq!(bench.stands(), Some(rows[0]));
    bench.app.world_mut().despawn(root);
    let menu = MenuButton {
        action: MenuAction::ToggleGameMenu,
    };
    let corner = drawn(&mut bench, (900.0, 40.0), (40.0, 40.0), (menu, UiButton));
    bench.wait(1);
    bench.press(PadButton::BumperRight);
    assert_eq!(bench.stands(), Some(corner));
    ask(&mut bench, question());
    bench.wait(2);
    assert_eq!(bench.stands(), Some(corner));
}

/// A mouse that is bumped takes the ring off the screen, and the next press
/// brings it back to where it stood. Only the one after that is an answer, and
/// none is the card's under the cursor.
#[test]
fn a_bumped_mouse_does_not_turn_an_answer_into_a_card() {
    let mut bench = bench(yes_or_no());
    let [_, no] = yes_and_no(&mut bench);
    bench.press(PadButton::TriggerLeft);
    bench.press(PadButton::Right);
    bench.wait(8);
    assert_eq!(bench.stands(), Some(no));
    bench.app.insert_resource(Hands::Mouse);
    bench.wait(3);
    assert_eq!(bench.stands(), None);
    assert!(bench.press(PadButton::South).is_empty(), "no card");
    assert_eq!(bench.stands(), Some(no));
    assert!(bench.heard().is_empty());
    bench.wait(8);
    bench.press(PadButton::South);
    assert_eq!(bench.heard(), [no]);
}

/// A plate is drawn smaller the farther off it is, and the ring fits what is
/// drawn.
#[test]
fn a_plate_that_is_drawn_small_is_found_where_it_is_drawn() {
    let node = ComputedNode {
        size: Vec2::new(200.0, 40.0),
        ..ComputedNode::DEFAULT
    };
    let small = bevy::math::Affine2::from_scale_angle_translation(
        Vec2::splat(0.5),
        0.0,
        Vec2::new(300.0, 100.0),
    );
    assert_eq!(
        super::super::reach::drawn_at(&node, &small.into()),
        Rect::new(250.0, 90.0, 350.0, 110.0)
    );
}

/// A letter of the controller's writes into the field like a typed one, and
/// presses no shortcut.
#[test]
fn a_letter_is_typed_and_is_no_shortcut() {
    use bevy::input::keyboard::{Key, KeyboardInput};
    let mut bench = Bench::new(DuelPhase::Playing);
    let mut keys = bench
        .app
        .world_mut()
        .resource_mut::<super::super::shell::PadKeys>();
    keys.write(Some('e'));
    keys.write(Some(' '));
    keys.write(None);
    bench.app.update();
    let mut all = bench
        .app
        .world_mut()
        .resource_mut::<Messages<KeyboardInput>>();
    let typed: Vec<_> = all
        .drain()
        .filter(|key| key.state.is_pressed())
        .map(|key| (key.logical_key, key.text))
        .collect();
    assert_eq!(
        typed,
        [
            (Key::Character("e".into()), Some("e".into())),
            (Key::Space, Some(" ".into())),
            (Key::Backspace, None),
        ]
    );
    assert!(!bench.keys().pressed(KeyCode::KeyE));
}
