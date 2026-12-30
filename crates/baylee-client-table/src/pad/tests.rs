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

mod answers;
mod seen;
mod table;
mod whole;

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
            .add_plugins(crate::ui_button::UiButtonPlugin)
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
        Self::with_a_pad(app, window)
    }

    fn with_a_pad(mut app: App, window: Entity) -> Self {
        let pad = plug_in(&mut app);
        let mut bench = Self { app, pad, window };
        bench.wait(3);
        bench
    }

    fn set(&mut self, of: PadButton, down: bool) {
        self.set_on(self.pad, of, down);
    }

    fn set_on(&mut self, pad: Entity, of: PadButton, down: bool) {
        let value = if down { 1.0 } else { 0.0 };
        self.app.world_mut().write_message(RawGamepadEvent::from(
            RawGamepadButtonChangedEvent::new(pad, button(of), value),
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

/// Another controller in the machine.
fn plug_in(app: &mut App) -> Entity {
    let pad = app.world_mut().spawn_empty().id();
    app.world_mut().write_message(GamepadConnectionEvent::new(
        pad,
        GamepadConnection::Connected {
            name: "Wireless Controller".into(),
            vendor_id: Some(0x054c),
            product_id: None,
        },
    ));
    pad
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

/// Android's Back leaves the two places no Escape leaves, and only while nothing
/// is open there. Everywhere else it is the Escape alone.
#[test]
fn the_systems_back_leaves_what_no_escape_leaves() {
    use crate::shellkit::keys::ShellStack;
    use baylee_client_core::shellkeys::{Context, ShellAction, Stack};
    let went = |phase, screen, bare| {
        let mut bench = Bench::new(phase);
        let mut shell = ShellStack {
            bare,
            ..ShellStack::default()
        };
        shell.stack = Stack {
            screen: Some(screen),
            ..shell.stack
        };
        bench.app.insert_resource(shell);
        bench.app.world_mut().write_message(WentBack);
        bench.app.update();
        let asked = bench.app.world().resource::<PadAsks>().shell.clone();
        bench.app.update();
        let after = &bench.app.world().resource::<PadAsks>().shell;
        assert!(after.is_empty(), "one press asks once");
        asked
    };
    let shell = DuelPhase::Closed;
    assert_eq!(
        went(shell.clone(), Context::Builder, true),
        [Ask::Act(ShellAction::Back)]
    );
    assert_eq!(went(shell.clone(), Context::Settings, true), [Ask::Leave]);
    assert_eq!(went(shell.clone(), Context::Builder, false), []);
    assert_eq!(went(shell, Context::Decks, false), []);
    assert_eq!(went(DuelPhase::Playing, Context::Builder, true), []);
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

/// What the skipping button asks for, held for so many frames. The question may
/// change after the first of them.
fn held(bench: &mut Bench, frames: usize, another: bool) -> Vec<Action> {
    let mut asked = Vec::new();
    bench.set(PadButton::TriggerRight, true);
    for frame in 0..frames {
        if another && frame == 1 {
            bench.app.world_mut().resource_mut::<Duel>().question_number += 1;
        }
        bench.app.update();
        asked.extend(bench.app.world().resource::<PadAsks>().table.clone());
    }
    bench.set(PadButton::TriggerRight, false);
    asked.extend(bench.app.world().resource::<PadAsks>().table.clone());
    asked
}

/// Let go of after a while the skipping button goes a phase ahead, and held on
/// a turn.
#[test]
fn the_skip_is_held_to() {
    let mut bench = Bench::new(DuelPhase::Playing);
    bench.wait(10);
    assert!(held(&mut bench, 5, false).is_empty());
    assert_eq!(held(&mut bench, 16, false), [Action::NextPhase]);
    assert_eq!(held(&mut bench, 40, false), [Action::NextTurn]);
}

/// The phase is asked for as the button is let go of and not at its mark, so
/// that a game that goes on at once does not take the turn's from under it.
#[test]
fn the_turn_is_reached_past_the_phase() {
    let mut bench = Bench::new(DuelPhase::Playing);
    bench
        .app
        .add_systems(Update, |asks: Res<PadAsks>, mut duel: ResMut<Duel>| {
            if !asks.table.is_empty() {
                duel.question_number += 1;
            }
        });
    bench.wait(10);
    let number = |bench: &Bench| bench.app.world().resource::<Duel>().question_number;
    let before = number(&bench);
    bench.set(PadButton::TriggerRight, true);
    for frame in 1..40 {
        bench.app.update();
        let asked = bench.app.world().resource::<PadAsks>().table.clone();
        let filled = bench.app.world().resource::<Pads>().filling();
        match frame {
            ..=11 => assert!(filled < Some(1.0) && asked.is_empty(), "{frame}"),
            13..=28 => assert!(filled > Some(1.0) && asked.is_empty(), "{frame}"),
            _ => {}
        }
        if !asked.is_empty() {
            assert_eq!(asked, [Action::NextTurn], "{frame}");
            assert_eq!(number(&bench), before + 1);
            return;
        }
        assert_eq!(number(&bench), before, "{frame}");
    }
    panic!("the turn was never skipped");
}

/// Held for one question it answers no other.
#[test]
fn a_held_skip_ends_with_its_question() {
    let mut bench = Bench::new(DuelPhase::Playing);
    bench.wait(10);
    assert!(held(&mut bench, 16, true).is_empty());
    assert!(held(&mut bench, 40, true).is_empty());
    assert_eq!(held(&mut bench, 16, false), [Action::NextPhase]);
}

/// A tap that begins and ends between two frames is a press all the same.
#[test]
fn a_tap_within_a_frame_counts() {
    let mut bench = Bench::new(DuelPhase::Playing);
    bench.wait(10);
    for value in [1.0, 0.0] {
        bench.app.world_mut().write_message(RawGamepadEvent::from(
            RawGamepadButtonChangedEvent::new(bench.pad, button(PadButton::South), value),
        ));
    }
    let mut asked = Vec::new();
    for _ in 0..3 {
        bench.app.update();
        asked.extend(bench.app.world().resource::<PadAsks>().table.clone());
    }
    assert_eq!(asked, [Action::ActivateCard]);
}

/// Where no ring shows what has the focus, or it is behind a sheet, the button
/// that accepts asks for the ring and presses nothing.
#[test]
fn what_is_not_seen_is_not_pressed() {
    use crate::shellkit::focus::{FocusReport, TabOrder, TabTables, register};
    static SHEET: TabOrder = TabOrder {
        name: "sheet",
        stops: &["yes"],
        modal: true,
    };
    let stop = |table| Some(Stop::new(table, "yes"));
    let mut bench = Bench::new(DuelPhase::Closed);
    bench.app.init_resource::<TabTables>();
    register(&mut bench.app, &[&SHEET]);
    for (visible, at, pressed) in [
        (false, stop("sheet"), false),
        (true, stop("page"), false),
        (true, None, false),
        (true, stop("sheet"), true),
    ] {
        bench.app.insert_resource(FocusReport {
            table: Some("sheet"),
            stop: at,
            visible,
            field: false,
        });
        bench.press(PadButton::South);
        let enter = bench.keys().just_pressed(KeyCode::Enter);
        assert_eq!(enter, pressed, "{visible} {at:?}");
        let mut asked = bench.app.world_mut().resource_mut::<Messages<Steer>>();
        assert_eq!(asked.drain().any(|s| s == Steer::Show), !pressed, "{at:?}");
        bench.wait(2);
    }
}

/// The send button presses the one answer that is drawn, and not in the moment
/// in which it appears.
#[test]
fn the_send_button_waits_for_the_answer_to_stand() {
    use crate::shellkit::focus::{Activated, FocusReport};
    use crate::shellkit::prompt::{Lead, LeadStop};
    let mut bench = Bench::new(DuelPhase::Closed);
    let world = bench.app.world_mut();
    world.insert_resource(FocusReport {
        table: Some("page"),
        ..FocusReport::default()
    });
    let seen = InheritedVisibility::VISIBLE;
    let sheet = world
        .spawn(Node {
            display: Display::None,
            ..default()
        })
        .id();
    let folded = world
        .spawn((
            Node::default(),
            Stop::new("page", "old"),
            Lead,
            seen,
            ChildOf(sheet),
        ))
        .id();
    let shown = world
        .spawn((Node::default(), Stop::new("page", "go"), Lead, seen))
        .id();
    let sent = |bench: &mut Bench| {
        bench.press(PadButton::North);
        let mut all = bench.app.world_mut().resource_mut::<Messages<Activated>>();
        all.drain().map(|a| a.entity).collect::<Vec<_>>()
    };
    bench.wait(2);
    assert_eq!(bench.app.world().resource::<LeadStop>().0, Some(shown));
    assert!(sent(&mut bench).is_empty(), "it has only just come");
    bench.wait(8);
    assert_eq!(sent(&mut bench), [shown]);
    // The sheet opens: two answers are none.
    bench
        .app
        .world_mut()
        .get_mut::<Node>(sheet)
        .expect("the sheet")
        .display = Display::Flex;
    bench.wait(10);
    assert!(sent(&mut bench).is_empty());
    bench.app.world_mut().despawn(shown);
    bench.wait(1);
    assert!(sent(&mut bench).is_empty(), "another answer than before");
    bench.wait(8);
    assert_eq!(sent(&mut bench), [folded]);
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

/// What a phone hears of a controller plays the table as on any computer: the
/// first press is not lost, the cross is an axis, and the triggers are heard as
/// Android sends them. The pictures follow the maker's number.
#[test]
fn a_controller_on_android_plays_the_table() {
    use crate::pad::android::{Controllers, Device, Do, Said};
    let mut bench = Bench::new(DuelPhase::Playing);
    let pad = bench.app.world_mut().spawn_empty().id();
    let mut phone = Controllers::default();
    let mut says = |bench: &mut Bench, said: &[Said]| {
        let mut todo = phone.late();
        todo.extend(said.iter().flat_map(|said| phone.hears(7, *said)));
        if phone.asks() {
            todo.extend(phone.listed(&[Device {
                id: 7,
                sources: 0x0100_0611,
                name: "Xbox Wireless Controller".into(),
                vendor: 0x045e,
                product: 0x0b13,
            }]));
        }
        for one in todo {
            let world = bench.app.world_mut();
            match one {
                Do::Connect(device) => {
                    let known = GamepadConnectionEvent::new(pad, device.connected());
                    world.write_message(known);
                }
                Do::Change(_, change) => {
                    world.write_message(change.of(pad));
                }
                Do::Drop(_) => panic!("nobody unplugged it"),
            }
        }
        bench.app.update();
        bench.app.world().resource::<PadAsks>().table.clone()
    };
    says(&mut bench, &[Said::Key(96, true)]);
    says(&mut bench, &[Said::Key(96, false)]);
    bench.wait(8);
    assert_eq!(bench.hands(), Hands::Pad(PadFamily::Letters));
    let left = says(&mut bench, &[Said::Axis(15, -1.0), Said::Axis(16, 0.0)]);
    assert_eq!(left, [Action::CursorLeft]);
    says(&mut bench, &[Said::Axis(15, 0.0)]);
    let accept = says(&mut bench, &[Said::Key(96, true)]);
    assert_eq!(accept, [Action::ActivateCard]);
    says(&mut bench, &[Said::Key(96, false)]);
    // The trigger as an axis, held for the next phase.
    says(&mut bench, &[Said::Axis(18, 1.0), Said::Axis(22, 1.0)]);
    bench.wait(14);
    let skip = says(&mut bench, &[Said::Axis(18, 0.0), Said::Axis(22, 0.0)]);
    assert_eq!(skip, [Action::NextPhase]);
}
