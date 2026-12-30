//! A candidate selection belongs to the input method, even if it is
//! confirmed or cancelled with one of the lobby's own shortcuts.
use super::SoftKey;
use super::strokes::{Mods, Unit};
use bevy::input::keyboard::{Key, KeyCode};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Action {
    #[default]
    None,
    Submit,
    Dismiss,
}

impl Action {
    /// Return true only if the page should suppress the browser's default
    /// behaviour. Key code 229 covers the edges of a composition when a
    /// browser delivers the last keydown after compositionend.
    pub(super) fn listen(&mut self, key: &str, composing: bool, code: u32, repeat: bool) -> bool {
        if composing || code == 229 {
            return false;
        }
        let next = match key {
            "Enter" => Self::Submit,
            "Escape" => Self::Dismiss,
            _ => return false,
        };
        // A held key must not submit the next field or close another dialog.
        // Cancellation also wins over a submit queued in this same frame.
        if !repeat && *self != Self::Dismiss {
            *self = next;
        }
        true
    }

    pub(super) fn event(self) -> Option<SoftKey> {
        match self {
            Self::None => None,
            Self::Submit => Some(SoftKey::Submit),
            Self::Dismiss => Some(SoftKey::Dismiss),
        }
    }
}

/// Whether a pressed key is the game's and not the element's: `None` leaves it
/// to the element, which types, deletes, copies and takes pastes better than
/// this client could.
///
/// `composing` and code 229 mean an input method has the key, whichever it is.
pub(super) fn for_the_game(
    key: &str,
    code: &str,
    mods: Mods,
    composing: bool,
    legacy: u32,
    repeat: bool,
) -> Option<Unit> {
    if composing || legacy == 229 {
        return None;
    }
    let command = mods.meta || (mods.control && !mods.alt);
    let (code, key) = if let Some(named) = named(key) {
        // The element edits, and the change is heard.
        if matches!(named.0, KeyCode::Backspace | KeyCode::Delete) {
            return None;
        }
        named
    } else if command && key.chars().count() == 1 {
        // Copying, cutting and pasting are the browser's, which asks nobody.
        if matches!(key.to_ascii_lowercase().as_str(), "c" | "x" | "v") {
            return None;
        }
        (letter(code)?, Key::Character(key.into()))
    } else {
        return None;
    };
    Some(Unit {
        mods,
        repeat,
        ..Unit::plain(code, key)
    })
}

/// The keys with names. A phone's keyboard gives the name and no code.
fn named(key: &str) -> Option<(KeyCode, Key)> {
    Some(match key {
        "Enter" => (KeyCode::Enter, Key::Enter),
        "Escape" => (KeyCode::Escape, Key::Escape),
        "Tab" => (KeyCode::Tab, Key::Tab),
        "Backspace" => (KeyCode::Backspace, Key::Backspace),
        "Delete" => (KeyCode::Delete, Key::Delete),
        "ArrowLeft" => (KeyCode::ArrowLeft, Key::ArrowLeft),
        "ArrowRight" => (KeyCode::ArrowRight, Key::ArrowRight),
        "ArrowUp" => (KeyCode::ArrowUp, Key::ArrowUp),
        "ArrowDown" => (KeyCode::ArrowDown, Key::ArrowDown),
        "Home" => (KeyCode::Home, Key::Home),
        "End" => (KeyCode::End, Key::End),
        "PageUp" => (KeyCode::PageUp, Key::PageUp),
        "PageDown" => (KeyCode::PageDown, Key::PageDown),
        "F1" => (KeyCode::F1, Key::F1),
        "F2" => (KeyCode::F2, Key::F2),
        "F3" => (KeyCode::F3, Key::F3),
        "F4" => (KeyCode::F4, Key::F4),
        "F6" => (KeyCode::F6, Key::F6),
        "F7" => (KeyCode::F7, Key::F7),
        "F8" => (KeyCode::F8, Key::F8),
        "F9" => (KeyCode::F9, Key::F9),
        "F10" => (KeyCode::F10, Key::F10),
        _ => return None,
    })
}

/// The letter and digit keys, for the shortcuts with Ctrl or Cmd.
fn letter(code: &str) -> Option<KeyCode> {
    Some(match code {
        "KeyA" => KeyCode::KeyA,
        "KeyB" => KeyCode::KeyB,
        "KeyD" => KeyCode::KeyD,
        "KeyE" => KeyCode::KeyE,
        "KeyF" => KeyCode::KeyF,
        "KeyG" => KeyCode::KeyG,
        "KeyH" => KeyCode::KeyH,
        "KeyI" => KeyCode::KeyI,
        "KeyJ" => KeyCode::KeyJ,
        "KeyK" => KeyCode::KeyK,
        "KeyM" => KeyCode::KeyM,
        "KeyN" => KeyCode::KeyN,
        "KeyO" => KeyCode::KeyO,
        "KeyP" => KeyCode::KeyP,
        "KeyQ" => KeyCode::KeyQ,
        "KeyS" => KeyCode::KeyS,
        "KeyT" => KeyCode::KeyT,
        "KeyU" => KeyCode::KeyU,
        "KeyY" => KeyCode::KeyY,
        "KeyZ" => KeyCode::KeyZ,
        "Digit0" => KeyCode::Digit0,
        "Digit1" => KeyCode::Digit1,
        "Digit2" => KeyCode::Digit2,
        "Digit3" => KeyCode::Digit3,
        "Digit4" => KeyCode::Digit4,
        "Digit5" => KeyCode::Digit5,
        "Digit6" => KeyCode::Digit6,
        "Digit7" => KeyCode::Digit7,
        "Digit8" => KeyCode::Digit8,
        "Digit9" => KeyCode::Digit9,
        "Minus" => KeyCode::Minus,
        "Equal" => KeyCode::Equal,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choosing_or_dismissing_an_ime_candidate_leaves_the_form_alone() {
        for key in ["Enter", "Escape"] {
            let mut action = Action::default();
            assert!(!action.listen(key, true, 13, false));
            assert!(!action.listen(key, false, 229, false));
            assert!(action.listen(key, false, 13, true));
            assert_eq!(action.event(), None);
        }
    }

    #[test]
    fn only_a_fresh_action_reaches_the_editor_and_cancellation_wins() {
        let mut action = Action::default();
        assert!(!action.listen("a", false, 65, false));
        assert!(action.listen("Enter", false, 13, false));
        assert_eq!(action.event(), Some(SoftKey::Submit));
        assert!(action.listen("Escape", false, 27, false));
        assert!(action.listen("Enter", false, 13, false));
        assert_eq!(action.event(), Some(SoftKey::Dismiss));
    }

    #[test]
    fn the_element_keeps_the_keys_it_types_with() {
        let none = Mods::default();
        let game = |key: &str, code: &str, mods| for_the_game(key, code, mods, false, 0, false);
        for (key, code) in [
            ("a", "KeyA"),
            ("Backspace", "Backspace"),
            ("Delete", "Delete"),
        ] {
            assert_eq!(game(key, code, none), None, "{key}");
        }
        let control = Mods {
            control: true,
            ..none
        };
        for key in ["c", "x", "v", "V"] {
            assert_eq!(game(key, "KeyV", control), None, "{key}");
        }
        // AltGr is Ctrl and Alt at once, and types.
        let alt_gr = Mods {
            alt: true,
            ..control
        };
        assert_eq!(game("@", "KeyQ", alt_gr), None);

        for key in ["Enter", "Escape", "Tab", "ArrowUp", "Home", "F8"] {
            // A phone's keyboard gives no code.
            assert!(game(key, "", none).is_some(), "{key}");
            assert_eq!(
                for_the_game(key, "", none, true, 0, false),
                None,
                "composing"
            );
            assert_eq!(for_the_game(key, "", none, false, 229, false), None, "229");
        }
        let sent = game("Enter", "Enter", control).unwrap();
        assert!(sent.mods.control);
        assert_eq!(game("a", "KeyA", control).unwrap().code, KeyCode::KeyA);
    }
}
