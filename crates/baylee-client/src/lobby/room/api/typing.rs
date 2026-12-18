use super::{Field, KEY_BYTES, LobbyState, Sheet, Zeroizing, key_fault};
use baylee_client_core::{
    llmseat::shaped_like_a_key,
    textbuf::{Dir, Step, TextBuffer},
};
use bevy::{
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
};

impl Sheet {
    fn insert(&mut self, text: &str) {
        let Some(field) = self.focus else { return };
        if field == Field::Key {
            if key_fault(text).is_none()
                && text.is_ascii()
                && self.key.len() + text.len() <= KEY_BYTES
            {
                self.key.push_str(text);
                self.failure = None;
            } else {
                self.key = Self::blank();
                self.failure = Some(super::Phrase::ApiSeatFailure);
            }
        } else if !shaped_like_a_key(text) && !text.contains("AIza") && text.len() <= 2048 {
            self.edit(|b| {
                if b.text().len() + text.len() - b.selection().map_or(0, |sel| sel.len()) <= 2048 {
                    b.insert(text);
                }
            });
        }
    }

    fn edit(&mut self, f: impl FnOnce(&mut TextBuffer)) {
        let Some(field) = self.focus else { return };
        let b = match field {
            Field::Base => &mut self.base,
            Field::Model => &mut self.model,
            Field::Key => return,
        };
        let rev = b.revision();
        f(b);
        let changed = rev != b.revision();
        if field == Field::Model && changed {
            self.effort = None;
        }
        if field == Field::Base && changed {
            self.invalidate();
        }
    }

    fn poll_clipboard(&mut self) {
        if let Some(result) = self
            .paste
            .as_mut()
            .and_then(bevy::clipboard::ClipboardRead::poll_result)
        {
            self.paste = None;
            if let Ok(text) = result {
                let text = Zeroizing::new(text);
                self.insert(text.trim());
            }
        }
    }
}

pub(in crate::lobby) fn keys(
    keys: &mut MessageReader<KeyboardInput>,
    codes: &ButtonInput<KeyCode>,
    state: &mut ResMut<LobbyState>,
    mut clipboard: Option<&mut bevy::clipboard::Clipboard>,
) {
    if state.menu.is_some() {
        if codes.just_pressed(KeyCode::Escape) {
            state.menu = None;
        }
        keys.clear();
        return;
    }
    if keys.is_empty() && state.api.as_ref().is_none_or(|s| s.paste.is_none()) {
        return;
    }
    let shift = codes.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let command = codes.any_pressed([
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
    ]);
    let Some(s) = state.api.as_mut() else { return };
    s.poll_clipboard();
    for key in keys.read().filter(|k| k.state.is_pressed()) {
        if key.logical_key == Key::Escape {
            if s.focus.is_some() {
                s.focus(None);
                s.check();
            } else {
                state.api = None;
                break;
            }
            continue;
        }
        if s.pending.is_some() {
            continue;
        }
        // Outside a field the shell walks the modal stops (including the
        // model list, key management and the Seat button) itself.
        if s.focus.is_none() {
            continue;
        }
        let secret = s.focus == Some(Field::Key);
        match &key.logical_key {
            Key::Tab | Key::Enter => {
                if secret && key.logical_key == Key::Enter {
                    s.save();
                    continue;
                }
                let next = match (s.focus, shift) {
                    (Some(Field::Base), false) | (Some(Field::Key), true) => Field::Model,
                    (Some(Field::Model), false) | (Some(Field::Base) | None, true) => Field::Key,
                    _ => Field::Base,
                };
                s.focus(Some(next));
                if next != Field::Base {
                    s.check();
                }
            }
            Key::Character(text) if command => {
                if text.eq_ignore_ascii_case("a") {
                    if secret {
                        s.key = Sheet::blank();
                    } else {
                        s.edit(TextBuffer::select_all);
                    }
                } else if text.eq_ignore_ascii_case("v")
                    && s.focus.is_some()
                    && let Some(cb) = clipboard.as_deref_mut()
                {
                    s.paste = Some(cb.fetch_text());
                    s.poll_clipboard();
                }
            }
            Key::Backspace | Key::Delete if secret => {
                s.key.pop();
            }
            Key::Backspace => s.edit(TextBuffer::delete_back),
            Key::Delete => s.edit(TextBuffer::delete_forward),
            Key::ArrowLeft => s.edit(|b| b.move_caret(Step::Char, Dir::Left, shift)),
            Key::ArrowRight => s.edit(|b| b.move_caret(Step::Char, Dir::Right, shift)),
            Key::Home => s.edit(|b| b.move_caret(Step::Line, Dir::Left, shift)),
            Key::End => s.edit(|b| b.move_caret(Step::Line, Dir::Right, shift)),
            _ => {
                if let Some(text) = key.text.as_ref() {
                    s.insert(text);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_the_destination_forgets_typed_and_stored_status() {
        let mut s = Sheet::new(String::new(), 0, 1, 0);
        s.focus(Some(Field::Key));
        s.insert("synthetic-value");
        s.kept = Some(true);
        s.focus(Some(Field::Model));
        s.insert("-2");
        assert!(!s.key.is_empty());
        s.focus(Some(Field::Base));
        s.insert("/other");
        assert!(s.key.is_empty() && s.kept.is_none());
    }
    #[test]
    fn each_preset_is_accepted_by_the_request_builder() {
        for i in 0..super::super::PRESETS.len() {
            let sheet = Sheet::new(String::new(), 0, 1, i);
            assert!(sheet.valid());
            assert!(sheet.models().contains(&sheet.model.text()), "preset {i}");
        }
    }

    #[test]
    fn effort_is_scoped_to_the_current_model_and_endpoint() {
        let mut s = Sheet::new(String::new(), 0, 1, 0);
        s.effort = s.efforts().first().copied();
        assert!(s.effort.is_some());
        s.focus(Some(Field::Model));
        s.insert("-custom");
        assert!(s.config().effort.is_none() && s.efforts().is_empty());
        s.focus(Some(Field::Key));
        s.insert("two lines\n");
        assert!(s.key.is_empty());
        s.insert(&"a".repeat(KEY_BYTES + 1));
        assert!(s.key.is_empty());
    }
}
