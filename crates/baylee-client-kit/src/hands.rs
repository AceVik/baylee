//! What the player has in hand, and the rules by which that changes
//! (`docs/client/input.md`).
//!
//! Two small values, and not one. [`InputClass`] is the **density**: how large
//! a target is and whether anything may depend on hovering. It lays every
//! screen out anew, so it changes only between two gestures. [`Hands`] is what
//! a prompt draws: a key cap, nothing, or a controller's button. Nothing is
//! laid out by it, and a controller picked up at a desk keeps the desk's
//! layout.
//!
//! [`Follow`] holds the rules and knows no Bevy: it is told what happened in a
//! frame and answers with both values. [`follow_the_input`] tells it.

use baylee_client_core::padfamily::PadFamily;
use baylee_client_core::padmap::Side;
use bevy::input::ButtonState;
use bevy::input::keyboard::{KeyCode, KeyboardInput, NativeKeyCode};
use bevy::input::mouse::MouseMotion;
use bevy::input::touch::TouchInput;
use bevy::prelude::*;

use crate::size::{InputClass, PinnedInput, Platform, touch_first};

/// The kind of input in use, as a prompt draws it.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hands {
    /// The keyboard.
    Keys,
    /// A mouse or a trackpad.
    Mouse,
    /// A finger.
    Touch,
    /// A controller, and which pictures its buttons have.
    Pad(PadFamily),
}

impl Default for Hands {
    fn default() -> Self {
        if touch_first() {
            Self::Touch
        } else {
            Self::Mouse
        }
    }
}

/// What the player has said about the controller. Until then both follow it.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct PadChoice {
    /// The pictures of its buttons.
    pub family: Option<PadFamily>,
    /// The button that accepts.
    pub side: Option<Side>,
}

impl PadChoice {
    /// The button that accepts on a controller of `family`.
    #[must_use]
    pub fn side(self, family: PadFamily) -> Side {
        self.side.unwrap_or_else(|| Side::of(family))
    }
}

/// What a prompt shows for an action.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shown {
    /// The key's cap.
    Key,
    /// The controller's button, in this family's pictures.
    Button(PadFamily),
    /// Nothing: the control itself is what one presses.
    Nothing,
}

impl Hands {
    /// The family of the controller in hand.
    #[must_use]
    pub const fn pad(self) -> Option<PadFamily> {
        match self {
            Self::Pad(family) => Some(family),
            Self::Keys | Self::Mouse | Self::Touch => None,
        }
    }

    /// What a prompt shows in this layout. A layout for fingers has no key
    /// caps (`docs/client/input.md`), whatever was pressed last: a
    /// telephone's own keyboard and its Back button arrive as keys too.
    #[must_use]
    pub const fn shown(self, density: InputClass) -> Shown {
        match (self, density) {
            (Self::Pad(family), _) => Shown::Button(family),
            (Self::Touch, _) | (_, InputClass::Touch) => Shown::Nothing,
            (Self::Keys | Self::Mouse, InputClass::Pointer) => Shown::Key,
        }
    }

    /// The stable name `/state` reports.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Keys => "keys",
            Self::Mouse => "mouse",
            Self::Touch => "touch",
            Self::Pad(_) => "pad",
        }
    }
}

/// What a controller did, told by whoever reads controllers.
#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PadSign {
    /// A button went down on a controller of this family.
    Used(PadFamily),
    /// So many of the keys that go down in this frame are its own
    /// (`pad::shell`), and nobody's fingers on a keyboard.
    Keys(usize),
    /// The controller in hand is gone.
    Lost,
}

/// A text field has the caret. The layout waits: laid out anew, the field
/// would lose the caret and a phone its keyboard.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Writing(pub bool);

/// How far a mouse travels before it counts, in the device's own pixels. A
/// table that is leant on moves one by less.
pub const MOUSE_TRAVEL: f32 = 6.0;
/// A mouse that rests this long starts its travel afresh, in seconds.
pub const MOUSE_RESTS: f64 = 0.5;
/// For how long after a touch a mouse is not believed, in seconds: browsers
/// send a tap's mouse events after it.
pub const GHOST_MOUSE: f64 = 0.7;

/// One frame, as the rules read it.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // independent facts, any of them at once
pub struct Facts {
    /// Seconds since the start. Without a clock no rule waits.
    pub now: Option<f64>,
    /// A finger came down, moved or lifted.
    pub touched: bool,
    /// How far the mouse moved.
    pub travel: f32,
    /// A mouse button went down.
    pub clicked: bool,
    /// A key went down that is more than a modifier.
    pub key: bool,
    /// What a controller did.
    pub pad: Option<PadSign>,
    /// A finger or a mouse button is down, or lifted in this very frame: the
    /// frame of the lift still belongs to the press it ends.
    pub pressing: bool,
    /// A text field has the caret.
    pub writing: bool,
}

/// The rules by which the two values follow the input.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Follow {
    /// When a finger was last heard of.
    touched_at: Option<f64>,
    /// How far the mouse has come since it last rested, and when it moved.
    travel: f32,
    moved_at: Option<f64>,
    /// What to change to once nothing is held back any more.
    density: Option<InputClass>,
    hands: Option<Hands>,
    /// What was in hand before the controller.
    before_pad: Hands,
}

impl Default for Follow {
    fn default() -> Self {
        Self {
            touched_at: None,
            travel: 0.0,
            moved_at: None,
            density: None,
            hands: None,
            before_pad: Hands::default(),
        }
    }
}

impl Follow {
    /// Takes one frame and answers what both values are after it.
    ///
    /// `pinned` is the density the player or a test has fixed; what is in hand
    /// is followed all the same. On a `mobile` platform the density stays
    /// Touch, as [`Platform::Mobile`] says.
    pub fn step(
        &mut self,
        facts: Facts,
        (density, hands): (InputClass, Hands),
        pinned: Option<InputClass>,
        mobile: bool,
    ) -> (InputClass, Hands) {
        if facts.touched {
            self.touched_at = facts.now;
            self.travel = 0.0;
            self.density = Some(InputClass::Touch);
            self.hands = Some(Hands::Touch);
        } else if self.mouse_counts(facts) {
            if !mobile {
                self.density = Some(InputClass::Pointer);
            }
            self.hands = Some(Hands::Mouse);
        }
        match facts.pad {
            Some(PadSign::Used(family)) => self.hands = Some(Hands::Pad(family)),
            Some(PadSign::Lost) if self.hands.unwrap_or(hands).pad().is_some() => {
                self.hands = Some(self.before_pad);
            }
            Some(PadSign::Lost | PadSign::Keys(_)) | None => {}
        }
        // Last: whoever types looks at the keys, whatever else moves.
        if facts.key {
            self.hands = Some(Hands::Keys);
        }
        let density = if let Some(pinned) = pinned {
            self.density = None;
            pinned
        } else if facts.pressing || facts.writing {
            density
        } else {
            self.density.take().unwrap_or(density)
        };
        // Under a finger too: a key cap that goes from under it takes the
        // answer beside it along.
        let hands = if facts.pressing {
            hands
        } else {
            self.hands.take().unwrap_or(hands)
        };
        if hands.pad().is_none() {
            self.before_pad = hands;
        }
        (density, hands)
    }

    /// Whether the mouse did something a player meant: a click, or a way of
    /// [`MOUSE_TRAVEL`] without a rest, and neither right after a touch.
    fn mouse_counts(&mut self, facts: Facts) -> bool {
        let within = |since: Option<f64>, time: f64| {
            since
                .zip(facts.now)
                .is_some_and(|(then, now)| now - then < time)
        };
        if within(self.touched_at, GHOST_MOUSE) {
            self.travel = 0.0;
            return false;
        }
        if facts.travel > 0.0 {
            if self.moved_at.is_some() && !within(self.moved_at, MOUSE_RESTS) {
                self.travel = 0.0;
            }
            self.moved_at = facts.now;
            self.travel += facts.travel;
        }
        let far = facts.travel > 0.0 && self.travel >= MOUSE_TRAVEL;
        if far {
            self.travel = 0.0;
        }
        far || facts.clicked
    }
}

/// Whether a key alone says nothing about what is in hand: `Shift` and a click
/// is a mouse at work.
const fn modifier(key: KeyCode) -> bool {
    matches!(
        key,
        KeyCode::ShiftLeft
            | KeyCode::ShiftRight
            | KeyCode::ControlLeft
            | KeyCode::ControlRight
            | KeyCode::AltLeft
            | KeyCode::AltRight
            | KeyCode::SuperLeft
            | KeyCode::SuperRight
            | KeyCode::CapsLock
            | KeyCode::Fn
    )
}

/// Whether a key is a controller's button: Android sends these as keys, by
/// their numbers. The cross is among them only where the reader has found that
/// it is no keyboard's arrow, and the controller speaks for itself.
const fn controllers(key: KeyCode) -> bool {
    matches!(
        key,
        KeyCode::Unidentified(NativeKeyCode::Android(19..=22 | 96..=110))
    )
}

/// The input as a system reads it, each device where the client has it.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Heard<'w, 's> {
    touches: MessageReader<'w, 's, TouchInput>,
    motion: MessageReader<'w, 's, MouseMotion>,
    keys: Option<MessageReader<'w, 's, KeyboardInput>>,
    pads: Option<MessageReader<'w, 's, PadSign>>,
    fingers: Option<Res<'w, Touches>>,
    mouse: Option<Res<'w, ButtonInput<MouseButton>>>,
    writing: Option<Res<'w, Writing>>,
    clock: Option<Res<'w, Time<Real>>>,
}

impl Heard<'_, '_> {
    fn facts(&mut self) -> Facts {
        let (mut pad, mut own) = (None, 0);
        for sign in self.pads.iter_mut().flat_map(|pads| pads.read()) {
            match sign {
                PadSign::Keys(keys) => own += keys,
                sign => pad = Some(*sign),
            }
        }
        let finger = self.fingers.as_deref().is_some_and(|fingers| {
            fingers.iter().next().is_some()
                || fingers.any_just_released()
                || fingers.any_just_canceled()
        });
        let button = self.mouse.as_deref().is_some_and(|mouse| {
            mouse.get_pressed().next().is_some() || mouse.get_just_released().next().is_some()
        });
        Facts {
            now: self.clock.as_deref().map(Time::elapsed_secs_f64),
            touched: self.touches.read().count() > 0,
            travel: self.motion.read().map(|moved| moved.delta.length()).sum(),
            clicked: self
                .mouse
                .as_deref()
                .is_some_and(|mouse| mouse.get_just_pressed().next().is_some()),
            // Counted to the end: `any` would leave the rest for the next frame.
            key: self.keys.as_mut().is_some_and(|keys| {
                keys.read()
                    .filter(|key| {
                        key.state == ButtonState::Pressed
                            && !modifier(key.key_code)
                            && !controllers(key.key_code)
                    })
                    .count()
                    > own
            }),
            pad,
            pressing: finger || button,
            writing: self.writing.as_deref().is_some_and(|writing| writing.0),
        }
    }
}

/// Both values follow the input used last. Written only when they change, so
/// that screens can rebuild on the density, and never during a press: the
/// first touch after a mouse would otherwise have every screen laid out anew
/// between the finger's coming down and its lifting, and the tap lost with the
/// button it was on.
pub fn follow_the_input(
    mut heard: Heard,
    pinned: Option<Res<PinnedInput>>,
    mut density: ResMut<InputClass>,
    hands: Option<ResMut<Hands>>,
    mut rules: Local<Follow>,
) {
    let facts = heard.facts();
    let was = hands.as_deref().copied().unwrap_or_default();
    let (next, held) = rules.step(
        facts,
        (*density, was),
        pinned.map(|pinned| pinned.0),
        Platform::current().is_mobile(),
    );
    density.set_if_neq(next);
    if let Some(mut hands) = hands {
        hands.set_if_neq(held);
    }
}

#[cfg(test)]
mod tests;
