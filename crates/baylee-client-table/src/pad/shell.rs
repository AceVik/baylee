//! A button that is one of the shell's own keys.
//!
//! `Escape` closes some forty sheets, menus and pages, each by a reader of its
//! own, and `Enter` and the arrows walk and answer as many lists. A button
//! that meant them by any other way would have to be taught to every one of
//! those, and the next one would forget it. So it arrives where a key does:
//! as a [`KeyboardInput`] ahead of bevy's own reading, which both kinds of
//! reader, by event and by state, see in the same frame. Android's back button
//! reaches them the same way.

use baylee_client_core::padmap::{ShellKey, Way};
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::Pads;
use crate::shellkit::hands::PadSign;

/// The keys that are due in the next frame, and the ones to let go of.
#[derive(Resource, Debug, Default)]
pub struct PadKeys {
    due: Vec<ShellKey>,
    down: Vec<(KeyCode, Key)>,
}

impl PadKeys {
    /// Presses `key` as the next frame begins.
    pub fn press(&mut self, key: ShellKey) {
        self.due.push(key);
    }
}

/// The keys that together are `key`, the modifier first.
fn strokes(key: ShellKey) -> Vec<(KeyCode, Key)> {
    const DIGITS: [KeyCode; 9] = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    let shift = (KeyCode::ShiftLeft, Key::Shift);
    match key {
        ShellKey::Enter => vec![(KeyCode::Enter, Key::Enter)],
        ShellKey::ShiftEnter => vec![shift, (KeyCode::Enter, Key::Enter)],
        ShellKey::Escape => vec![(KeyCode::Escape, Key::Escape)],
        ShellKey::Space => vec![(KeyCode::Space, Key::Space)],
        ShellKey::Minus => vec![(KeyCode::Minus, Key::Character("-".into()))],
        ShellKey::Tab => vec![(KeyCode::Tab, Key::Tab)],
        ShellKey::BackTab => vec![shift, (KeyCode::Tab, Key::Tab)],
        ShellKey::PageUp => vec![(KeyCode::PageUp, Key::PageUp)],
        ShellKey::PageDown => vec![(KeyCode::PageDown, Key::PageDown)],
        ShellKey::Arrow(Way::Up) => vec![(KeyCode::ArrowUp, Key::ArrowUp)],
        ShellKey::Arrow(Way::Down) => vec![(KeyCode::ArrowDown, Key::ArrowDown)],
        ShellKey::Arrow(Way::Left) => vec![(KeyCode::ArrowLeft, Key::ArrowLeft)],
        ShellKey::Arrow(Way::Right) => vec![(KeyCode::ArrowRight, Key::ArrowRight)],
        ShellKey::Digit(digit) => DIGITS
            .get(usize::from(digit).wrapping_sub(1))
            .map(|code| (*code, Key::Character(digit.to_string().into())))
            .into_iter()
            .collect(),
    }
}

/// Hands the keys over, and lets go of the ones of the frame before.
///
/// They carry no text: none of them writes into a field. And the controller is
/// said to be in hand in the same frame, or its own key would put a key cap
/// where its button stands.
pub(super) fn deliver(
    mut keys: ResMut<PadKeys>,
    pads: Res<Pads>,
    window: Query<Entity, With<PrimaryWindow>>,
    mut events: MessageWriter<KeyboardInput>,
    mut signs: MessageWriter<PadSign>,
) {
    if keys.due.is_empty() && keys.down.is_empty() {
        return;
    }
    let window = window.single().unwrap_or(Entity::PLACEHOLDER);
    let event = |(key_code, logical_key): (KeyCode, Key), state| KeyboardInput {
        key_code,
        logical_key,
        state,
        text: None,
        repeat: false,
        window,
    };
    for key in std::mem::take(&mut keys.down) {
        events.write(event(key, ButtonState::Released));
    }
    let due = std::mem::take(&mut keys.due);
    if due.is_empty() {
        return;
    }
    for key in due.into_iter().flat_map(strokes) {
        events.write(event(key.clone(), ButtonState::Pressed));
        keys.down.push(key);
    }
    if let Some(family) = pads.family() {
        signs.write(PadSign::Used(family));
    }
}
