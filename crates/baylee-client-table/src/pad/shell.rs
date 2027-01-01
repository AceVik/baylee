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
use bevy::input::keyboard::{Key, KeyboardInput, NativeKeyCode};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::shellkit::hands::PadSign;

/// The keys that are due in the next frame, and the ones to let go of.
#[derive(Resource, Debug, Default)]
pub struct PadKeys {
    due: Vec<ShellKey>,
    /// What the letters of a controller write, `None` for one letter back.
    letters: Vec<Option<char>>,
    down: Vec<(KeyCode, Key)>,
}

impl PadKeys {
    /// Presses `key` as the next frame begins.
    pub fn press(&mut self, key: ShellKey) {
        self.due.push(key);
    }

    /// Writes a letter into the field that has the keyboard as the next frame
    /// begins, or takes the last one back.
    pub fn write(&mut self, letter: Option<char>) {
        self.letters.push(letter);
    }
}

/// The key of a letter: none that a shortcut could lie on.
const LETTER: KeyCode = KeyCode::Unidentified(NativeKeyCode::Unidentified);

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
        ShellKey::ShiftRight => vec![shift, (KeyCode::ArrowRight, Key::ArrowRight)],
        ShellKey::ShiftSpace => vec![shift, (KeyCode::Space, Key::Space)],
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
/// The shell's own carry no text: none of them writes into a field. A letter
/// does, and stands for no key, or it would be the shortcut on that key. They are all said to
/// be the controller's own, or they would put a key cap where its button stands.
pub(super) fn deliver(
    mut keys: ResMut<PadKeys>,
    window: Query<Entity, With<PrimaryWindow>>,
    mut events: MessageWriter<KeyboardInput>,
    mut signs: MessageWriter<PadSign>,
) {
    if keys.due.is_empty() && keys.letters.is_empty() && keys.down.is_empty() {
        return;
    }
    let window = window.single().unwrap_or(Entity::PLACEHOLDER);
    let event = |(key_code, logical_key): (KeyCode, Key), state| KeyboardInput {
        key_code,
        state,
        text: match &logical_key {
            Key::Character(text) if key_code == LETTER && state.is_pressed() => Some(text.clone()),
            Key::Space if key_code == LETTER && state.is_pressed() => Some(" ".into()),
            _ => None,
        },
        logical_key,
        repeat: false,
        window,
    };
    for key in std::mem::take(&mut keys.down) {
        events.write(event(key, ButtonState::Released));
    }
    let due = std::mem::take(&mut keys.due);
    let letters = std::mem::take(&mut keys.letters);
    if due.is_empty() && letters.is_empty() {
        return;
    }
    let letters = letters.into_iter().map(|letter| match letter {
        Some(' ') => (LETTER, Key::Space),
        Some(letter) => (LETTER, Key::Character(letter.to_string().into())),
        None => (KeyCode::Backspace, Key::Backspace),
    });
    for key in due.into_iter().flat_map(strokes).chain(letters) {
        events.write(event(key.clone(), ButtonState::Pressed));
        keys.down.push(key);
    }
    signs.write(PadSign::Keys(keys.down.len()));
}
