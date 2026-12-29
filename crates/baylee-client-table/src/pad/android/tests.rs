use super::*;

const PAD: i32 = 7;

fn pad(id: i32) -> Device {
    Device {
        id,
        sources: GAMEPAD | JOYSTICK | 0x201,
        name: "Wireless Controller".into(),
        vendor: 0x054c,
        product: 0x0ce6,
    }
}

fn keyboard(id: i32) -> Device {
    Device {
        id,
        sources: 0x101,
        ..Device::default()
    }
}

/// A connected controller that has nothing pressed.
fn connected() -> Controllers {
    let mut all = Controllers::default();
    all.hears(PAD, Said::Key(96, false));
    assert_eq!(all.listed(&[pad(PAD)]), [Do::Connect(pad(PAD))]);
    all
}

fn changes(all: &mut Controllers, said: Said) -> Vec<Change> {
    let out = all.hears(PAD, said).into_iter();
    out.map(|one| match one {
        Do::Change(PAD, change) => change,
        other => panic!("{other:?}"),
    })
    .collect()
}

#[test]
fn sticks_point_up_where_android_counts_down() {
    use GamepadAxis::{LeftStickX, LeftStickY, RightStickX, RightStickY};
    let mut all = connected();
    for (axis, of, sign) in [
        (0, LeftStickX, 1.0),
        (1, LeftStickY, -1.0),
        (11, RightStickX, 1.0),
        (14, RightStickY, -1.0),
    ] {
        assert_eq!(changes(&mut all, Said::Axis(axis, 0.0)), [], "at rest");
        let pushed = changes(&mut all, Said::Axis(axis, 0.75));
        assert_eq!(pushed, [Change::Axis(of, 0.75 * sign)]);
        assert_eq!(changes(&mut all, Said::Axis(axis, 0.75)), [], "again");
        let back = changes(&mut all, Said::Axis(axis, 0.0));
        assert_eq!(back, [Change::Axis(of, 0.0)]);
    }
}

/// Most controllers send the cross as an axis, some as keys.
#[test]
fn the_cross_is_heard_as_axes_and_as_keys() {
    use GamepadButton::{DPadDown, DPadLeft, DPadRight, DPadUp};
    for (axis, to, key, button) in [
        (15, -1.0, 21, DPadLeft),
        (15, 1.0, 22, DPadRight),
        (16, -1.0, 19, DPadUp),
        (16, 1.0, 20, DPadDown),
    ] {
        let mut all = connected();
        let down = [Change::Button(button, 1.0)];
        let up = [Change::Button(button, 0.0)];
        assert_eq!(changes(&mut all, Said::Axis(axis, to)), down);
        assert_eq!(changes(&mut all, Said::Axis(axis, 0.0)), up);
        assert_eq!(changes(&mut all, Said::Key(key, true)), down);
        assert_eq!(changes(&mut all, Said::Key(key, false)), up);
    }
    // From one side straight to the other.
    let mut all = connected();
    changes(&mut all, Said::Axis(15, -1.0));
    assert_eq!(
        changes(&mut all, Said::Axis(15, 1.0)),
        [
            Change::Button(DPadLeft, 0.0),
            Change::Button(DPadRight, 1.0)
        ]
    );
}

/// A trigger is a key, an axis, another axis, or two of these at once: then it
/// goes down once and comes up once.
#[test]
fn a_trigger_is_one_button_however_it_is_sent() {
    use GamepadButton::{LeftTrigger2, RightTrigger2};
    for (key, axes, button) in [
        (104, [17, 23], LeftTrigger2),
        (105, [18, 22], RightTrigger2),
    ] {
        for axis in axes {
            let mut all = connected();
            assert_eq!(
                changes(&mut all, Said::Axis(axis, 0.5)),
                [Change::Button(button, 0.5)]
            );
            assert_eq!(
                changes(&mut all, Said::Key(key, true)),
                [Change::Button(button, 1.0)]
            );
            assert_eq!(changes(&mut all, Said::Axis(axis, 1.0)), []);
            assert_eq!(changes(&mut all, Said::Axis(axis, 0.0)), []);
            assert_eq!(
                changes(&mut all, Said::Key(key, false)),
                [Change::Button(button, 0.0)]
            );
        }
    }
}

/// The press that says a controller is there is not lost while Android is asked
/// what it is, and one that Android does not name is a controller all the same.
#[test]
fn the_first_press_waits_for_the_name() {
    for listed in [vec![keyboard(1), pad(PAD)], vec![keyboard(1)]] {
        let mut all = Controllers::default();
        assert!(!all.asks() && !all.any());
        assert_eq!(all.hears(PAD, Said::Key(96, true)), []);
        assert_eq!(all.hears(PAD, Said::Key(96, false)), []);
        assert!(all.asks());
        let out = all.listed(&listed);
        assert!(matches!(&out[..], [Do::Connect(device)] if device.id == PAD));
        assert_eq!(
            all.late(),
            [1.0, 0.0].map(|far| Do::Change(PAD, Change::Button(GamepadButton::South, far)))
        );
        assert_eq!(all.late(), []);
        assert!(!all.asks() && all.is_one(PAD));
    }
}

/// Android may not answer, or not list a device that speaks. Neither ends what
/// is connected, and the device plays without its name.
#[test]
fn no_answer_unplugs_nothing() {
    let mut all = connected();
    all.hears(8, Said::Key(96, true));
    assert!(all.asks());
    let nameless = Device {
        id: 8,
        ..Device::default()
    };
    assert_eq!(all.unanswered(), [Do::Connect(nameless)]);
    assert_eq!(all.late().len(), 1);
    assert!(!all.asks() && all.is_one(PAD) && all.is_one(8));
    // The lists never have it, and it stays. Once one had it, it can go.
    assert_eq!(all.listed(&[pad(PAD)]), []);
    assert_eq!(all.listed(&[pad(PAD)]), []);
    assert_eq!(all.listed(&[pad(PAD), pad(8)]), []);
    assert_eq!(all.listed(&[pad(PAD)]), [Do::Drop(8)]);
}

/// A controller whose cross is keys, and whose player begins with it: that
/// first press was an arrow, and from then on it is a controller.
#[test]
fn a_controller_may_begin_with_its_cross() {
    let mut all = Controllers::default();
    assert_eq!(all.hears(PAD, Said::Key(20, true)), []);
    assert_eq!(all.listed(&[pad(PAD)]), [Do::Connect(pad(PAD))]);
    assert_eq!(all.late(), [], "the keyboard had it");
    assert_eq!(changes(&mut all, Said::Key(20, false)), []);
    assert_eq!(
        changes(&mut all, Said::Key(20, true)),
        [Change::Button(GamepadButton::DPadDown, 1.0)]
    );
}

/// A keyboard's arrows stay a keyboard's, and it is asked for once.
#[test]
fn a_keyboard_is_no_controller() {
    let mut all = Controllers::default();
    assert_eq!(all.hears(1, Said::Key(19, true)), []);
    assert!(all.asks());
    assert_eq!(all.listed(&[keyboard(1), pad(PAD)]), []);
    assert_eq!(all.hears(1, Said::Key(20, true)), []);
    assert!(!all.asks() && !all.any() && !all.is_one(1));
}

/// Each device is a controller of its own, by its number, so that the one that
/// was pressed last can lead; and one that is unplugged is gone alone.
#[test]
fn two_controllers_are_two_and_one_is_unplugged_alone() {
    let mut all = connected();
    all.hears(8, Said::Axis(0, 1.0));
    assert_eq!(all.listed(&[pad(PAD), pad(8)]), [Do::Connect(pad(8))]);
    assert_eq!(
        all.late(),
        [Do::Change(8, Change::Axis(GamepadAxis::LeftStickX, 1.0))]
    );
    assert_eq!(all.listed(&[pad(8)]), [Do::Drop(PAD)]);
    assert!(all.any() && !all.is_one(PAD));
    // It comes back under the same number, and holds nothing any more.
    all.hears(PAD, Said::Key(97, true));
    assert_eq!(all.listed(&[pad(PAD), pad(8)]), [Do::Connect(pad(PAD))]);
    assert_eq!(all.late().len(), 1);
}

#[test]
fn winits_number_is_read() {
    assert_eq!(number("DeviceId(DeviceId(7))"), Some(7));
    assert_eq!(number("DeviceId(DeviceId(-1))"), Some(-1));
    assert_eq!(number("DeviceId"), None);
}
