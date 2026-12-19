//! Desktop editing on the existing search and login text model. The history
//! and clipboard read belong to a single field and die with it.
use crate::filterui::{Chords, gesture};
use baylee_client_core::{
    cardsearch::Gesture,
    textbuf::{Dir, Step, TextBuffer},
};
use bevy::{
    clipboard::{Clipboard, ClipboardRead},
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
};
use std::collections::VecDeque;

const HISTORY: usize = 32;

/// Bound the inserted run, preserving the unselected suffix even at capacity.
pub fn insert(text: &mut TextBuffer, input: &str, limit: usize) {
    let parts = text.segments();
    let remaining = limit.saturating_sub(parts.head.chars().chain(parts.tail.chars()).count());
    let printable: String = input
        .chars()
        .take(4000)
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .filter(|c| !c.is_control())
        .take(remaining)
        .collect();
    if !printable.is_empty() {
        text.replace_selection(&printable);
    }
}

/// Temporary state for a bounded, non-password editor.
#[derive(Default, Debug)]
pub struct Editing {
    paste: Option<ClipboardRead>,
    undo: VecDeque<TextBuffer>,
    redo: Vec<TextBuffer>,
}

impl Editing {
    /// Also used for edits from buttons, e.g. a quote or a question starter.
    pub fn edit(&mut self, field: &mut TextBuffer, edit: impl FnOnce(&mut TextBuffer)) {
        let before = field.clone();
        edit(field);
        if *field != before {
            self.paste = None;
            if field.text() != before.text() {
                if self.undo.len() == HISTORY {
                    self.undo.pop_front();
                }
                self.undo.push_back(before);
                self.redo.clear();
            }
        }
    }

    /// Request paste explicitly, never read the clipboard on focus.
    pub fn paste(&mut self, clipboard: Option<&mut Clipboard>) {
        self.paste = clipboard.map(Clipboard::fetch_text);
    }

    /// Whether a pending read should be polled.
    #[must_use]
    pub fn pending(&self) -> bool {
        self.paste.is_some()
    }

    /// A blur, change of context or pointer selection invalidates a late read.
    pub fn cancel(&mut self) {
        self.paste = None;
    }

    /// Apply a completed clipboard read, preserving the field's length limit.
    pub fn poll(&mut self, field: &mut TextBuffer, limit: usize) {
        if let Some(result) = self.paste.as_mut().and_then(ClipboardRead::poll_result) {
            self.paste = None;
            if let Ok(value) = result {
                self.edit(field, |text| insert(text, &value, limit));
            }
        }
    }

    /// Handle one pressed key. The owner handles Enter, Escape and Tab first.
    pub fn key(
        &mut self,
        field: &mut TextBuffer,
        event: &KeyboardInput,
        keys: &ButtonInput<KeyCode>,
        clipboard: Option<&mut Clipboard>,
        limit: usize,
    ) {
        let chords = Chords::read(keys);
        if chords.command
            && let Key::Character(c) = &event.logical_key
        {
            if c.eq_ignore_ascii_case("z") || c.eq_ignore_ascii_case("y") {
                self.cancel();
                if chords.shift || c.eq_ignore_ascii_case("y") {
                    if let Some(next) = self.redo.pop() {
                        self.undo.push_back(std::mem::replace(field, next));
                    }
                } else if let Some(before) = self.undo.pop_back() {
                    self.redo.push(std::mem::replace(field, before));
                }
                return;
            }
            if c.eq_ignore_ascii_case("v") {
                self.paste(clipboard);
                self.poll(field, limit);
                return;
            }
            if c.eq_ignore_ascii_case("c") || c.eq_ignore_ascii_case("x") {
                let selected = field.segments().selected;
                if !selected.is_empty()
                    && clipboard.is_some_and(|cb| cb.set_text(selected.to_owned()).is_ok())
                    && c.eq_ignore_ascii_case("x")
                {
                    self.edit(field, |f| f.replace_selection(""));
                }
                return;
            }
        }
        if let Some(action) = gesture(event, chords) {
            self.edit(field, |field| {
                if let Gesture::Insert(value) = action {
                    insert(field, &value, limit);
                    return;
                }
                if field.selection().is_none() && chords.reach != Step::Char {
                    match action {
                        Gesture::Back => field.move_caret(chords.reach, Dir::Left, true),
                        Gesture::Forward => field.move_caret(chords.reach, Dir::Right, true),
                        _ => {}
                    }
                }
                action.on_field(field);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_paste_and_history_preserve_the_suffix_and_character_limit() {
        let mut edit = Editing {
            paste: Some(ClipboardRead::Ready(Ok("🌕🌕!".into()))),
            ..default()
        };
        let mut text = TextBuffer::new("AöZ");
        text.place(3, Some(1));
        edit.poll(&mut text, 4);
        assert_eq!(text.text(), "A🌕🌕Z");
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::ControlLeft);
        let event = KeyboardInput {
            key_code: KeyCode::KeyZ,
            logical_key: Key::Character("z".into()),
            state: bevy::input::ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        };
        edit.key(&mut text, &event, &keys, None, 4);
        assert_eq!(text.segments().selected, "ö");
        keys.press(KeyCode::ShiftLeft);
        edit.key(&mut text, &event, &keys, None, 4);
        assert_eq!(text.text(), "A🌕🌕Z");
    }
}
