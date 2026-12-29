// Not part of the published winit: a change of the Baylee project, 2026.
//
//! Which motion events are a controller's, and what is read of them.
//!
//! Android sends a controller's sticks, triggers and cross as motion events
//! that have no place on the screen: x and y are how far the left stick is
//! pushed. The numbers are Android's own (`InputDevice`, `MotionEvent`), so
//! that this can be tested where there is no Android.

/// `SOURCE_CLASS_POINTER`: a finger, a pen or a mouse, which has a place.
const POINTER: u32 = 0x0000_0002;
/// `SOURCE_GAMEPAD`.
const GAMEPAD: u32 = 0x0000_0401;
/// `SOURCE_JOYSTICK`.
const JOYSTICK: u32 = 0x0100_0010;
/// `ACTION_MOVE`, the one action a controller's axes come with.
const MOVE: u32 = 2;

/// The axes that are handed on, by Android's numbers.
pub(super) const AXES: [u32; 10] = [
    0,  // AXIS_X, the left stick
    1,  // AXIS_Y
    11, // AXIS_Z, the right stick
    14, // AXIS_RZ
    15, // AXIS_HAT_X, the cross
    16, // AXIS_HAT_Y
    17, // AXIS_LTRIGGER
    18, // AXIS_RTRIGGER
    22, // AXIS_GAS, the right trigger of some
    23, // AXIS_BRAKE, the left trigger of some
];

/// What becomes of a motion event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Motion {
    /// It has a place on the screen and goes the way it always went.
    Pointer,
    /// A controller's axes moved.
    Axes,
    /// A controller's, and nothing is read of it: Android may use it.
    Unused,
}

/// Tells what a motion event with this source and this action is.
pub(super) const fn motion(source: u32, action: u32) -> Motion {
    let controller = source & GAMEPAD == GAMEPAD || source & JOYSTICK == JOYSTICK;
    if !controller || source & POINTER != 0 {
        Motion::Pointer
    } else if action == MOVE {
        Motion::Axes
    } else {
        Motion::Unused
    }
}
