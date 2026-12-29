//! A controller at the table's own controls: the buttons go in as a controller
//! sends them, and what comes out is the click the table reads. Only the
//! places are given, since nothing is laid out here.

use baylee_client_core::Interaction;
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
    bench.set(PadButton::TriggerLeft, true);
    bench.set(PadButton::Right, true);
    let asks = |bench: &Bench| bench.app.world().resource::<PadAsks>().table.clone();
    assert!(asks(&bench).is_empty());
    assert!(bench.app.world().resource::<Wheel>().open);
    bench.set(PadButton::TriggerLeft, false);
    assert_eq!(asks(&bench), [Action::AutoPassStack]);
    bench.set(PadButton::Right, false);
    assert!(!bench.app.world().resource::<Wheel>().open);
    bench.set(PadButton::TriggerLeft, true);
    bench.set(PadButton::Right, true);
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
    bench.set(PadButton::TriggerLeft, true);
    bench.set(PadButton::Right, true);
    assert!(bench.app.world().resource::<Wheel>().open);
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
