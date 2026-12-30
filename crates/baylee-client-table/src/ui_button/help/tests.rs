use super::*;

const ID: PointerId = PointerId::Touch(1);
const BUTTON: Target = Target {
    entity: Entity::PLACEHOLDER,
    disabled: false,
};

fn press(target: Option<Target>) -> TouchHelp {
    let mut help = TouchHelp::default();
    help.start(ID, Vec2::ZERO, Duration::ZERO, target);
    help
}

#[test]
fn a_hold_claims_release_once_and_allows_time_to_read() {
    let mut help = press(Some(BUTTON));
    help.motion(ID, Vec2::X * TOUCH_SLOP);
    help.tick(TOUCH_HOLD.checked_sub(Duration::from_millis(1)).unwrap());
    assert!(help.shown().is_none());
    help.tick(TOUCH_HOLD);
    assert_eq!(help.shown(), Some((BUTTON.entity, Vec2::ZERO)));
    help.end(ID, TOUCH_HOLD, false);
    assert!(help.consumed(ID));
    help.tick(
        (TOUCH_HOLD + READ)
            .checked_sub(Duration::from_millis(1))
            .unwrap(),
    );
    assert!(help.shown().is_some());
    help.tick(TOUCH_HOLD + READ);
    assert!(help.shown().is_none());
}

#[test]
fn disabled_tap_explains_but_a_normal_tap_or_an_unlabelled_hold_still_acts() {
    for (target, duration, explained) in [
        (
            Some(Target {
                disabled: true,
                ..BUTTON
            }),
            Duration::ZERO,
            true,
        ),
        (Some(BUTTON), Duration::ZERO, false),
        (None, TOUCH_HOLD, false),
        // A slow frame can cross the threshold on the release itself.
        (Some(BUTTON), TOUCH_HOLD, true),
    ] {
        let mut help = press(target);
        help.end(ID, duration, false);
        assert_eq!(help.consumed(ID), explained);
        assert_eq!(help.shown().is_some(), explained);
    }
}

#[test]
fn returning_to_the_origin_never_resurrects_a_swipe_or_a_pinch() {
    let other = PointerId::Touch(2);
    for pinch in [true, false] {
        let mut help = press(Some(BUTTON));
        if pinch {
            help.start(other, Vec2::X, Duration::ZERO, Some(BUTTON));
            help.end(other, Duration::ZERO, false);
            assert!(help.consumed(other));
        } else {
            help.motion(ID, Vec2::Y * 26.);
            help.motion(ID, Vec2::ZERO);
        }
        help.tick(TOUCH_HOLD);
        help.end(ID, TOUCH_HOLD, false);
        assert!(help.consumed(ID));
        assert!(help.shown().is_none());
    }
}

#[test]
fn interruption_and_the_next_press_dismiss_the_old_explanation() {
    for cancel in [false, true] {
        let mut help = press(Some(BUTTON));
        help.tick(TOUCH_HOLD);
        help.end(ID, TOUCH_HOLD, cancel);
        assert_eq!(help.shown().is_some(), !cancel);
        help.start(ID, Vec2::X, TOUCH_HOLD, None);
        assert!(help.shown().is_none());
    }
}

#[test]
fn a_tap_a_slow_frame_hands_over_is_no_hold() {
    let slow = Duration::from_millis(700);
    let mut help = press(Some(BUTTON));
    help.end(ID, let_go(Duration::ZERO, slow), false);
    assert!(!help.consumed(ID), "the tap was read as a hold");
    assert_eq!(help.held(ID), Some(false));

    // Found down by a frame that late, it is one.
    let mut help = press(Some(BUTTON));
    help.tick(slow);
    help.end(ID, let_go(slow, slow), false);
    assert!(help.consumed(ID));
    assert_eq!(help.held(ID), Some(true));
}
