use std::time::Duration;

use baylee_client_core::padmap::{PadButton, Side};
use bevy::input::InputPlugin;
use bevy::input::gamepad::{
    GamepadConnection, GamepadConnectionEvent, RawGamepadButtonChangedEvent, RawGamepadEvent,
};
use bevy::time::{TimePlugin, TimeUpdateStrategy};

use super::*;
use crate::outside::OuterKeys;
use crate::shellkit::InputClass;
use crate::shellkit::hands::Hands;
use crate::{Duel, DuelPhase};

/// One frame of these tests, in milliseconds.
const FRAME: u64 = 50;

/// A window, a duel and a controller plugged in, read as the client reads it.
struct Bench {
    app: App,
    pad: Entity,
    window: Entity,
}

impl Bench {
    fn new(phase: DuelPhase) -> Self {
        let mut app = App::new();
        app.add_plugins((InputPlugin, TimePlugin, bevy::state::app::StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                FRAME,
            )))
            .insert_state(phase)
            .init_resource::<Duel>()
            .init_resource::<OuterKeys>()
            .init_resource::<Hands>()
            .init_resource::<InputClass>()
            .add_systems(
                PreUpdate,
                hands::follow_the_input.after(bevy::input::InputSystems),
            );
        install(&mut app);
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        let pad = app.world_mut().spawn_empty().id();
        app.world_mut().write_message(GamepadConnectionEvent::new(
            pad,
            GamepadConnection::Connected {
                name: "Wireless Controller".into(),
                vendor_id: Some(0x054c),
                product_id: None,
            },
        ));
        let mut bench = Self { app, pad, window };
        for _ in 0..3 {
            bench.app.update();
        }
        bench
    }

    fn set(&mut self, of: PadButton, down: bool) {
        let value = if down { 1.0 } else { 0.0 };
        self.app.world_mut().write_message(RawGamepadEvent::from(
            RawGamepadButtonChangedEvent::new(self.pad, button(of), value),
        ));
        self.app.update();
    }

    /// Presses a button for one frame and says what the table was asked for.
    fn press(&mut self, of: PadButton) -> Vec<Action> {
        self.set(of, true);
        let asked = self.app.world().resource::<PadAsks>().table.clone();
        self.set(of, false);
        asked
    }

    fn wait(&mut self, frames: usize) {
        for _ in 0..frames {
            self.app.update();
        }
    }

    fn keys(&self) -> &ButtonInput<KeyCode> {
        self.app.world().resource()
    }

    fn hands(&self) -> Hands {
        *self.app.world().resource()
    }
}

/// The accepting button presses what the cursor stands on. It is never the
/// one that sends, whatever stands on the ledge.
#[test]
fn accepting_and_sending_are_two_buttons_at_the_table() {
    let mut bench = Bench::new(DuelPhase::Playing);
    bench.wait(10);
    assert_eq!(bench.press(PadButton::South), [Action::ActivateCard]);
    assert_eq!(bench.press(PadButton::East), [Action::Cancel]);
    assert_eq!(bench.press(PadButton::North), [Action::Confirm]);
    assert_eq!(bench.press(PadButton::Left), [Action::CursorLeft]);
    assert_eq!(bench.hands(), Hands::Pad(PadFamily::Shapes));
    bench.wait(2);
    assert!(
        bench.keys().get_pressed().next().is_none(),
        "the table hears actions, not keys"
    );
}

/// A press that was on its way to the last question does not answer the next.
#[test]
fn a_question_that_has_just_come_is_not_sent() {
    let mut bench = Bench::new(DuelPhase::Playing);
    bench.wait(10);
    bench.app.world_mut().resource_mut::<Duel>().question_number += 1;
    assert!(bench.press(PadButton::North).is_empty());
    assert_eq!(
        bench.press(PadButton::South),
        [Action::ActivateCard],
        "choosing is no answer yet"
    );
    bench.wait(8);
    assert_eq!(bench.press(PadButton::North), [Action::Confirm]);
}

/// In the shell a button is the key every sheet and list there knows, for one
/// frame, and it does not put the keyboard in the player's hand.
#[test]
fn in_the_shell_a_button_is_a_key_for_one_frame() {
    let mut bench = Bench::new(DuelPhase::Closed);
    for (of, key) in [
        (PadButton::South, KeyCode::Enter),
        (PadButton::East, KeyCode::Escape),
    ] {
        assert!(bench.press(of).is_empty(), "{of:?}");
        assert!(bench.keys().just_pressed(key), "{of:?}");
        assert_eq!(bench.hands(), Hands::Pad(PadFamily::Shapes), "{of:?}");
        bench.wait(1);
        assert!(!bench.keys().pressed(key), "{of:?}");
        assert_eq!(bench.hands(), Hands::Pad(PadFamily::Shapes), "{of:?}");
    }
}

/// A page of the shell over the table has the buttons, as it has the keys.
#[test]
fn a_page_over_the_table_has_the_buttons() {
    let mut bench = Bench::new(DuelPhase::Playing);
    bench.app.world_mut().resource_mut::<OuterKeys>().report = true;
    bench.wait(10);
    assert!(bench.press(PadButton::East).is_empty());
    assert!(bench.keys().just_pressed(KeyCode::Escape));
}

/// Behind other windows the controller plays the game in front, and a button
/// that is still down as this one comes back is no press here.
#[test]
fn a_window_behind_others_hears_nothing() {
    let mut bench = Bench::new(DuelPhase::Playing);
    bench.wait(10);
    let focus = |bench: &mut Bench, focused| {
        let window = bench.window;
        bench
            .app
            .world_mut()
            .get_mut::<Window>(window)
            .expect("the window")
            .focused = focused;
    };
    focus(&mut bench, false);
    assert!(bench.press(PadButton::South).is_empty());
    bench.set(PadButton::South, true);
    focus(&mut bench, true);
    bench.wait(3);
    assert!(bench.app.world().resource::<PadAsks>().table.is_empty());
    assert_ne!(bench.hands(), Hands::Pad(PadFamily::Shapes));
    bench.set(PadButton::South, false);
    assert_eq!(bench.press(PadButton::South), [Action::ActivateCard]);
}

/// Held on, the skipping button goes a phase ahead and then a turn, once each.
#[test]
fn the_skip_is_held_to() {
    let mut bench = Bench::new(DuelPhase::Playing);
    bench.wait(10);
    let mut asked = Vec::new();
    bench.set(PadButton::TriggerRight, true);
    for _ in 0..40 {
        bench.app.update();
        asked.extend(bench.app.world().resource::<PadAsks>().table.clone());
    }
    bench.set(PadButton::TriggerRight, false);
    asked.extend(bench.app.world().resource::<PadAsks>().table.clone());
    assert_eq!(asked, [Action::NextPhase, Action::NextTurn]);
}

/// The player's own choice of side and pictures stands before the maker's.
#[test]
fn the_players_choice_stands_before_the_makers() {
    let mut bench = Bench::new(DuelPhase::Playing);
    bench.wait(10);
    *bench.app.world_mut().resource_mut::<PadChoice>() = PadChoice {
        family: Some(PadFamily::Letters),
        side: Some(Side::Right),
    };
    assert_eq!(bench.press(PadButton::East), [Action::ActivateCard]);
    assert_eq!(bench.press(PadButton::South), [Action::Cancel]);
    assert_eq!(bench.hands(), Hands::Pad(PadFamily::Letters));
}
