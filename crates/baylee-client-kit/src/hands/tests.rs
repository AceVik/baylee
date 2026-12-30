use super::*;

const PAD: Hands = Hands::Pad(PadFamily::Shapes);
const DESK: (InputClass, Hands) = (InputClass::Pointer, Hands::Mouse);

/// A run of the rules: a clock, both values, and one call for each frame.
struct Run {
    rules: Follow,
    at: f64,
    is: (InputClass, Hands),
    pinned: Option<InputClass>,
    mobile: bool,
    writing: bool,
}

impl Run {
    fn from(is: (InputClass, Hands)) -> Self {
        Self {
            rules: Follow {
                before_pad: is.1,
                ..Follow::default()
            },
            at: 10.0,
            is,
            pinned: None,
            mobile: false,
            writing: false,
        }
    }

    /// Time that passes with nothing happening.
    fn wait(&mut self, seconds: f64) -> &mut Self {
        self.at += seconds;
        self
    }

    fn frame(&mut self, facts: Facts) -> (InputClass, Hands) {
        self.at += 0.016;
        let facts = Facts {
            now: Some(self.at),
            writing: self.writing,
            ..facts
        };
        self.is = self.rules.step(facts, self.is, self.pinned, self.mobile);
        self.is
    }

    /// A finger comes down, lifts, and the frame after it.
    fn tap(&mut self) -> (InputClass, Hands) {
        let touch = Facts {
            touched: true,
            pressing: true,
            ..Facts::default()
        };
        self.frame(touch);
        self.frame(touch);
        self.frame(Facts::default())
    }

    fn mouse(&mut self, travel: f32) -> (InputClass, Hands) {
        self.frame(Facts {
            travel,
            ..Facts::default()
        })
    }

    fn click(&mut self) -> (InputClass, Hands) {
        self.frame(Facts {
            clicked: true,
            pressing: true,
            ..Facts::default()
        });
        self.frame(Facts::default())
    }

    fn key(&mut self) -> (InputClass, Hands) {
        self.frame(Facts {
            key: true,
            ..Facts::default()
        })
    }

    fn pad(&mut self, sign: PadSign) -> (InputClass, Hands) {
        self.frame(Facts {
            pad: Some(sign),
            ..Facts::default()
        })
    }
}

/// Each kind of input sets what is in hand; a finger and a mouse set the
/// layout too, a key and a controller leave it.
#[test]
fn what_is_used_is_in_hand_and_only_pointers_lay_out() {
    let mut run = Run::from(DESK);
    assert_eq!(run.key(), (InputClass::Pointer, Hands::Keys));
    assert_eq!(
        run.pad(PadSign::Used(PadFamily::Shapes)),
        (InputClass::Pointer, PAD),
        "a pad at a desk keeps the desk's layout"
    );
    assert_eq!(run.tap(), (InputClass::Touch, Hands::Touch));
    assert_eq!(run.key(), (InputClass::Touch, Hands::Keys));
    assert_eq!(
        run.pad(PadSign::Used(PadFamily::Shapes)),
        (InputClass::Touch, PAD),
        "a pad at a phone keeps the phone's"
    );
    assert_eq!(run.wait(1.0).mouse(20.0), DESK);
}

/// Whoever types looks at the keys, whatever a controller beside the keyboard
/// says in the same frame.
#[test]
fn a_key_wins_over_a_controller_in_its_frame() {
    let mut run = Run::from(DESK);
    let both = Facts {
        key: true,
        pad: Some(PadSign::Used(PadFamily::Shapes)),
        ..Facts::default()
    };
    assert_eq!(run.frame(both), (InputClass::Pointer, Hands::Keys));
    run.pad(PadSign::Used(PadFamily::Shapes));
    assert_eq!(run.frame(both), (InputClass::Pointer, Hands::Keys));
}

/// A browser sends a tap's mouse events after it: neither the way nor the
/// click of that ghost undoes the touch, and a real mouse later does.
#[test]
fn the_mouse_of_a_tap_is_not_believed() {
    let mut run = Run::from(DESK);
    let finger = (InputClass::Touch, Hands::Touch);
    assert_eq!(run.tap(), finger);
    assert_eq!(run.wait(0.2).mouse(400.0), finger);
    assert_eq!(run.click(), finger);
    assert_eq!(run.wait(0.5).mouse(1.0), finger, "the ghost's way is gone");
    assert_eq!(run.wait(0.1).mouse(6.0), DESK);
}

/// A trembling table is not a player, a hand on the mouse is.
#[test]
fn a_mouse_counts_once_it_has_come_a_little_way() {
    let mut run = Run::from((InputClass::Touch, Hands::Touch));
    for _ in 0..40 {
        run.wait(1.0).mouse(1.0);
    }
    assert_eq!(run.is, (InputClass::Touch, Hands::Touch));
    for _ in 0..3 {
        run.mouse(1.5);
    }
    assert_eq!(run.is, (InputClass::Touch, Hands::Touch));
    assert_eq!(run.mouse(1.5), DESK);
}

/// Neither value changes under a finger or a button, nor in the frame of the
/// lift, whatever else is pressed meanwhile.
#[test]
fn nothing_changes_during_a_press() {
    let mut run = Run::from(DESK);
    let down = Facts {
        touched: true,
        pressing: true,
        ..Facts::default()
    };
    for facts in [
        down,
        Facts { key: true, ..down },
        Facts {
            pad: Some(PadSign::Used(PadFamily::Letters)),
            ..down
        },
        down,
    ] {
        assert_eq!(run.frame(facts), DESK);
    }
    assert_eq!(
        run.frame(Facts::default()),
        (InputClass::Touch, Hands::Touch)
    );
}

/// The layout waits for an open text field, a prompt does not.
#[test]
fn a_text_field_holds_the_layout() {
    let mut run = Run::from(DESK);
    run.writing = true;
    assert_eq!(run.tap(), (InputClass::Pointer, Hands::Touch));
    assert_eq!(run.wait(5.0).key(), (InputClass::Pointer, Hands::Keys));
    run.writing = false;
    assert_eq!(
        run.frame(Facts::default()),
        (InputClass::Touch, Hands::Keys)
    );
}

/// A controller that leaves gives the prompts back to what was in hand before
/// it, and one that nobody used takes nothing along.
#[test]
fn a_lost_controller_hands_back() {
    for before in [Hands::Keys, Hands::Mouse, Hands::Touch] {
        let mut run = Run::from((InputClass::Pointer, before));
        run.pad(PadSign::Used(PadFamily::Letters));
        run.pad(PadSign::Used(PadFamily::Shapes));
        assert_eq!(run.is.1, PAD);
        assert_eq!(run.pad(PadSign::Lost).1, before);
    }
    let mut run = Run::from((InputClass::Pointer, Hands::Mouse));
    run.pad(PadSign::Used(PadFamily::Shapes));
    run.key();
    assert_eq!(run.pad(PadSign::Lost).1, Hands::Keys);
}

/// The setting fixes the layout and nothing else.
#[test]
fn a_pinned_layout_stays_and_the_prompts_follow() {
    let mut run = Run::from(DESK);
    run.pinned = Some(InputClass::Touch);
    assert_eq!(
        run.frame(Facts::default()),
        (InputClass::Touch, Hands::Mouse)
    );
    assert_eq!(
        run.pad(PadSign::Used(PadFamily::Shapes)),
        (InputClass::Touch, PAD)
    );
    assert_eq!(run.click(), (InputClass::Touch, Hands::Mouse));
    // Nothing that was asked for meanwhile waits behind the pin.
    run.pinned = None;
    assert_eq!(
        run.frame(Facts::default()),
        (InputClass::Touch, Hands::Mouse)
    );
}

/// An app on a phone or tablet is laid out for fingers, whatever is plugged in.
#[test]
fn a_mobile_app_keeps_the_layout_for_fingers() {
    let mut run = Run::from((InputClass::Touch, Hands::Touch));
    run.mobile = true;
    assert_eq!(run.mouse(50.0), (InputClass::Touch, Hands::Mouse));
    assert_eq!(run.click(), (InputClass::Touch, Hands::Mouse));
}

/// What a prompt draws: a controller's button in every layout, a key cap only
/// where the layout is a pointer's.
#[test]
fn a_prompt_draws_what_is_in_hand() {
    use InputClass::{Pointer, Touch};
    for (hands, density, want) in [
        (Hands::Keys, Pointer, Shown::Key),
        (Hands::Mouse, Pointer, Shown::Key),
        (Hands::Touch, Pointer, Shown::Nothing),
        (Hands::Keys, Touch, Shown::Nothing),
        (Hands::Mouse, Touch, Shown::Nothing),
        (Hands::Touch, Touch, Shown::Nothing),
        (PAD, Pointer, Shown::Button(PadFamily::Shapes)),
        (PAD, Touch, Shown::Button(PadFamily::Shapes)),
    ] {
        assert_eq!(hands.shown(density), want, "{hands:?} {density:?}");
    }
}

/// The system itself: a key event sets the prompts, `Shift` alone does not,
/// and a controller's sign reaches them.
#[test]
fn the_system_hears_keys_and_controllers() {
    use bevy::input::keyboard::{Key, NativeKey, NativeKeyCode};
    use bevy::input::{InputPlugin, InputSystems};
    let mut app = App::new();
    app.add_plugins(InputPlugin)
        .add_message::<PadSign>()
        .insert_resource(InputClass::Pointer)
        .insert_resource(Hands::Mouse)
        .add_systems(PreUpdate, follow_the_input.after(InputSystems));
    let press = |app: &mut App, key_code, logical_key| {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        *app.world().resource::<Hands>()
    };
    assert_eq!(
        press(&mut app, KeyCode::ShiftLeft, Key::Shift),
        Hands::Mouse
    );
    // A controller's button on Android is a key too, and nobody's keyboard.
    let button = press(
        &mut app,
        KeyCode::Unidentified(NativeKeyCode::Android(96)),
        Key::Unidentified(NativeKey::Android(96)),
    );
    assert_eq!(button, Hands::Mouse);
    assert_eq!(press(&mut app, KeyCode::Tab, Key::Tab), Hands::Keys);
    app.world_mut()
        .write_message(PadSign::Used(PadFamily::Shapes));
    app.update();
    assert_eq!(*app.world().resource::<Hands>(), PAD);
    assert_eq!(*app.world().resource::<InputClass>(), InputClass::Pointer);
    app.world_mut().write_message(PadSign::Keys(1));
    assert_eq!(
        press(&mut app, KeyCode::Enter, Key::Enter),
        PAD,
        "the controller's own key"
    );
    assert_eq!(press(&mut app, KeyCode::Enter, Key::Enter), Hands::Keys);
}
