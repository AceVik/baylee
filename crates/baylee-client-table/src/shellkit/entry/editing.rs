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
use web_time::{Duration, Instant};

/// Undo steps kept: a word or a pause each, not a key.
const HISTORY: usize = 32;
/// Typing that stops for this long starts a new step.
const PAUSE: Duration = Duration::from_secs(1);

/// The most characters one line looks at of a paste.
const PASTED: usize = 4000;

/// Bound the inserted run, preserving the unselected suffix even at capacity.
pub fn insert(text: &mut TextBuffer, input: &str, limit: usize) {
    put(text, input, limit, false);
}

fn put(text: &mut TextBuffer, input: &str, limit: usize, lines: bool) {
    let parts = text.segments();
    let remaining = limit.saturating_sub(parts.head.chars().chain(parts.tail.chars()).count());
    let read = if lines { limit.max(PASTED) } else { PASTED };
    let printable: String = input
        .chars()
        .take(read)
        .map(|c| match c {
            '\n' if lines => c,
            c if c.is_whitespace() && !(lines && c == '\r') => ' ',
            c => c,
        })
        .filter(|c| !c.is_control() || *c == '\n')
        .take(remaining)
        .collect();
    if !printable.is_empty() {
        text.replace_selection(&printable);
    }
}

/// What single keys do to the text at the caret.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Run {
    Typed,
    Erased,
}

/// The last step, while the next key may still belong to it.
#[derive(Debug)]
struct Open {
    run: Run,
    at: Instant,
    /// The text and caret it left. Any other edit or movement ends it.
    left: (u64, usize),
}

impl Open {
    fn continues(&self, run: Run, before: &TextBuffer, after: &TextBuffer, now: Instant) -> bool {
        self.run == run
            && now.saturating_duration_since(self.at) < PAUSE
            && self.left == (before.revision(), before.cursor())
            && before.selection().is_none()
            && !(run == Run::Typed && starts_a_word(before, after))
    }
}

/// Whether what was typed at the caret begins a word after a blank.
fn starts_a_word(before: &TextBuffer, after: &TextBuffer) -> bool {
    let caret = before.cursor();
    let blank = |c: Option<char>| c.is_some_and(char::is_whitespace);
    blank(before.text()[..caret].chars().next_back())
        && !blank(after.text()[caret..].chars().next())
}

/// Temporary state for a bounded, non-password editor.
#[derive(Default, Debug)]
pub struct Editing {
    paste: Option<ClipboardRead>,
    undo: VecDeque<TextBuffer>,
    redo: Vec<TextBuffer>,
    open: Option<Open>,
    lines: bool,
    secret: bool,
}

impl Editing {
    /// For a text that keeps its line breaks.
    #[must_use]
    pub fn of_lines() -> Self {
        Self {
            lines: true,
            ..Self::default()
        }
    }

    /// For a text nobody reads: it is never copied, and nothing of it is kept
    /// to go back to.
    #[must_use]
    pub fn of_a_secret() -> Self {
        Self {
            secret: true,
            ..Self::default()
        }
    }

    /// Breaks the line at the caret. Nothing in a field of one line.
    pub fn line_break(&mut self, field: &mut TextBuffer, limit: usize) {
        if self.lines {
            self.edit(field, |text| put(text, "\n", limit, true));
        }
    }

    /// Also used for edits from buttons, e.g. a quote or a question starter.
    /// Always a step of its own.
    pub fn edit(&mut self, field: &mut TextBuffer, edit: impl FnOnce(&mut TextBuffer)) {
        self.step(field, None, Instant::now(), edit);
    }

    /// One edit, joined to the step before it where `run` goes on.
    fn step(
        &mut self,
        field: &mut TextBuffer,
        run: Option<Run>,
        now: Instant,
        edit: impl FnOnce(&mut TextBuffer),
    ) {
        let before = field.clone();
        edit(field);
        if *field == before {
            return;
        }
        self.paste = None;
        let open = self.open.take();
        if field.text() == before.text() {
            return;
        }
        let joined = run
            .zip(open)
            .is_some_and(|(run, open)| open.continues(run, &before, field, now));
        if !joined && !self.secret {
            if self.undo.len() == HISTORY {
                self.undo.pop_front();
            }
            self.undo.push_back(before);
        }
        self.redo.clear();
        self.open = run.map(|run| Open {
            run,
            at: now,
            left: (field.revision(), field.cursor()),
        });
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
                let lines = self.lines;
                self.edit(field, |text| put(text, &value, limit, lines));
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
                self.open = None;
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
                    && !self.secret
                    && clipboard.is_some_and(|cb| cb.set_text(selected.to_owned()).is_ok())
                    && c.eq_ignore_ascii_case("x")
                {
                    self.edit(field, |f| f.replace_selection(""));
                }
                return;
            }
        }
        if let Some(action) = gesture(event, chords) {
            // Word and line deletions remove enough to be undone alone.
            let run = match action {
                Gesture::Insert(_) => Some(Run::Typed),
                Gesture::Back | Gesture::Forward if chords.reach == Step::Char => Some(Run::Erased),
                _ => None,
            };
            self.step(field, run, Instant::now(), |field| {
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
    fn only_a_field_of_lines_breaks_them_and_a_secret_is_not_kept() {
        let mut text = TextBuffer::new("ab");
        text.place(1, None);
        let mut one = Editing::default();
        one.line_break(&mut text, 9);
        one.paste = Some(ClipboardRead::Ready(Ok("1\r\n2".into())));
        one.poll(&mut text, 9);
        assert_eq!(text.text(), "a1  2b");
        let mut text = TextBuffer::new("ab");
        text.place(1, None);
        let mut many = Editing::of_lines();
        many.line_break(&mut text, 9);
        many.paste = Some(ClipboardRead::Ready(Ok("1\r\n2\t3\u{7}".into())));
        many.poll(&mut text, 9);
        assert_eq!(text.text(), "a\n1\n2 3b");
        many.line_break(&mut text, 8);
        assert_eq!(text.text().chars().count(), 8, "it is full");
        press(&mut many, &mut text, "z");
        assert_eq!(text.text(), "a\nb");

        let mut text = TextBuffer::new("");
        let mut secret = Editing::of_a_secret();
        secret.edit(&mut text, |t| insert(t, "synthetic", 20));
        press(&mut secret, &mut text, "z");
        assert_eq!(text.text(), "synthetic");
        assert!(secret.undo.is_empty() && secret.redo.is_empty());
    }

    /// Types `text` a key at a time, `apart` from one key to the next.
    fn type_at(
        edit: &mut Editing,
        field: &mut TextBuffer,
        text: &str,
        now: &mut Instant,
        apart: Duration,
    ) {
        for c in text.chars() {
            *now += apart;
            edit.step(field, Some(Run::Typed), *now, |f| {
                insert(f, c.encode_utf8(&mut [0; 4]), 200);
            });
        }
    }

    fn press(edit: &mut Editing, field: &mut TextBuffer, key: &str) {
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::ControlLeft);
        let event = KeyboardInput {
            key_code: KeyCode::KeyZ,
            logical_key: Key::Character(key.into()),
            state: bevy::input::ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        };
        edit.key(field, &event, &keys, None, 200);
    }

    #[test]
    fn undo_takes_back_a_word_or_what_was_typed_before_a_pause() {
        let (mut edit, mut text) = (Editing::default(), TextBuffer::new(""));
        let (mut now, quick) = (Instant::now(), Duration::from_millis(120));
        type_at(&mut edit, &mut text, "why did it tap", &mut now, quick);
        for left in ["why did it ", "why did ", "why ", ""] {
            press(&mut edit, &mut text, "z");
            assert_eq!(text.text(), left);
        }
        for right in ["why ", "why did "] {
            press(&mut edit, &mut text, "y");
            assert_eq!(text.text(), right);
        }
        // A pause inside a word ends the step too.
        type_at(&mut edit, &mut text, "th", &mut now, quick);
        now += PAUSE;
        type_at(&mut edit, &mut text, "is", &mut now, quick);
        press(&mut edit, &mut text, "z");
        assert_eq!(text.text(), "why did th");
        press(&mut edit, &mut text, "z");
        assert_eq!(text.text(), "why did ");
        // A whole question stays within reach of the history.
        let question = "one two three four five six seven eight nine ten ".repeat(3);
        let (mut edit, mut text) = (Editing::default(), TextBuffer::new(""));
        type_at(&mut edit, &mut text, &question, &mut now, quick);
        for _ in 0..30 {
            press(&mut edit, &mut text, "z");
        }
        assert_eq!(text.text(), "");
    }

    #[test]
    fn a_moved_caret_a_selection_and_a_deletion_are_steps_of_their_own() {
        let (mut edit, mut text) = (Editing::default(), TextBuffer::new(""));
        let (mut now, quick) = (Instant::now(), Duration::from_millis(120));
        type_at(&mut edit, &mut text, "Grn", &mut now, quick);
        text.place(2, None);
        type_at(&mut edit, &mut text, "ü", &mut now, quick);
        press(&mut edit, &mut text, "z");
        assert_eq!(text.text(), "Grn");
        press(&mut edit, &mut text, "y");
        assert_eq!(text.text(), "Grün");
        // Two keys of one deletion, after the typing.
        for _ in 0..2 {
            now += quick;
            edit.step(&mut text, Some(Run::Erased), now, TextBuffer::delete_back);
        }
        assert_eq!(text.text(), "Gn");
        press(&mut edit, &mut text, "z");
        assert_eq!(text.text(), "Grün");
        // Typing over a selection is one word, and brings the old one back
        // selected.
        text.select_all();
        type_at(&mut edit, &mut text, "Öl", &mut now, quick);
        assert_eq!(text.text(), "Öl");
        press(&mut edit, &mut text, "z");
        assert_eq!(text.segments().selected, "Grün");
    }

    #[test]
    fn altgr_types_its_character_and_ctrl_alone_still_edits() {
        let (mut edit, mut text) = (Editing::default(), TextBuffer::new("a"));
        text.place(1, None);
        let mut press = |held: &[KeyCode], typed: &str| {
            let mut keys = ButtonInput::default();
            for key in held {
                keys.press(*key);
            }
            let event = KeyboardInput {
                key_code: KeyCode::KeyZ,
                logical_key: Key::Character(typed.into()),
                state: bevy::input::ButtonState::Pressed,
                text: Some(typed.into()),
                repeat: false,
                window: Entity::PLACEHOLDER,
            };
            edit.key(&mut text, &event, &keys, None, 20);
            text.text().to_owned()
        };
        let alt_gr = [KeyCode::ControlLeft, KeyCode::AltRight];
        assert_eq!(press(&alt_gr, "@"), "a@");
        assert_eq!(press(&alt_gr, "€"), "a@€");
        assert_eq!(press(&alt_gr, "ż"), "a@€ż");
        assert_eq!(press(&[KeyCode::ControlLeft], "q"), "a@€ż");
        assert_eq!(press(&[KeyCode::ControlLeft], "z"), "a");
    }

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
