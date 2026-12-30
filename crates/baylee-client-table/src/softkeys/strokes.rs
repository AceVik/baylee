//! What the system's own field heard, as the keys a desktop would have sent.
//!
//! The fields outside the lobby read [`KeyboardInput`], each with its limits,
//! its suggestions and its own idea of Enter. They get the same from a phone's
//! keyboard and from an input method: every change of the element's text
//! becomes the strokes that make it, so there is one way into a field and not
//! two.

use std::collections::VecDeque;

use baylee_client_core::textbuf::{Dir, Step, TextBuffer};
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput, NativeKeyCode};
use bevy::prelude::Entity;

/// The modifiers a key was pressed with.
#[allow(clippy::struct_excessive_bools)] // four keys, each up or down
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Mods {
    pub control: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
}

/// One key for the game, or a text that comes as a paste.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Unit {
    pub mods: Mods,
    pub code: KeyCode,
    pub key: Key,
    /// The text a field is to fetch when it hears this paste.
    pub paste: Option<String>,
    pub repeat: bool,
}

impl Unit {
    pub fn plain(code: KeyCode, key: Key) -> Self {
        Self {
            mods: Mods::default(),
            code,
            key,
            paste: None,
            repeat: false,
        }
    }

    /// Words an input method or a correction wrote. A field reads a line break
    /// in typed text as nothing and Enter as "send it", so words with one come
    /// as a paste.
    pub fn text(text: &str, lines: bool) -> Self {
        if text.contains(['\n', '\r']) {
            return Self::pasted(text, lines);
        }
        Self::plain(
            KeyCode::Unidentified(NativeKeyCode::Unidentified),
            Key::Character(text.into()),
        )
    }

    pub fn enter() -> Self {
        Self::plain(KeyCode::Enter, Key::Enter)
    }

    /// What came from the clipboard. The fields with `lines` have a way of their
    /// own for it; one of a single line takes it as typed, its breaks as blanks.
    pub fn pasted(text: &str, lines: bool) -> Self {
        if !lines {
            let words: Vec<&str> = text.lines().filter(|line| !line.is_empty()).collect();
            return Self::plain(
                KeyCode::Unidentified(NativeKeyCode::Unidentified),
                Key::Character(words.join(" ").into()),
            );
        }
        Self {
            mods: Mods {
                control: true,
                ..Mods::default()
            },
            paste: Some(text.to_owned()),
            ..Self::plain(KeyCode::KeyV, Key::Character("v".into()))
        }
    }
}

/// The strokes that lead from what a field held to what the element holds now.
///
/// They are tried on a copy as they are chosen: what one stroke of a caret or
/// a backspace takes in is the buffer's business (a flag is one, and four
/// characters).
///
/// `words` makes keys of what was put in, such as [`Unit::text`].
pub(super) fn strokes(
    was: &TextBuffer,
    holds: &TextBuffer,
    words: impl Fn(&str) -> Vec<Unit>,
) -> Vec<Unit> {
    let (now, cursor) = (holds.text(), holds.cursor());
    let mut field = was.clone();
    let mut out = Vec::new();
    if was.text() != now {
        // The words after the caret are the ones that stood there before,
        // which says where in "aaa" the new "a" is.
        let after = &now[cursor..];
        let kept = if was.text().ends_with(after) {
            after.len()
        } else {
            common(was.text().chars().rev(), now.chars().rev())
        };
        let (old, new) = (was.text().len() - kept, now.len() - kept);
        let start = common(was.text()[..old].chars(), now[..new].chars());
        if field.selection() != Some(start..old) {
            walk(&mut field, old, false, &mut out);
        }
        if field.selection().is_none() {
            while field.cursor() > start {
                let before = field.cursor();
                field.delete_back();
                out.push(Unit::plain(KeyCode::Backspace, Key::Backspace));
                if field.cursor() == before {
                    break;
                }
            }
        }
        let from = field
            .selection()
            .map_or(field.cursor(), |range| range.start);
        let to = now.len() - (field.text().len() - field.selection().map_or(from, |r| r.end));
        if let Some(put) = now.get(from..to).filter(|put| !put.is_empty()) {
            field.replace_selection(put);
            out.extend(words(put));
        } else if field.selection().is_some() {
            field.delete_back();
            out.push(Unit::plain(KeyCode::Backspace, Key::Backspace));
        }
    }
    if (field.cursor(), field.selection()) != (cursor, holds.selection()) {
        if let Some(range) = holds.selection() {
            let other = if range.start == cursor {
                range.end
            } else {
                range.start
            };
            walk(&mut field, other, false, &mut out);
            walk(&mut field, cursor, true, &mut out);
        } else {
            walk(&mut field, cursor, false, &mut out);
        }
    }
    out
}

pub(super) fn same(a: &TextBuffer, b: &TextBuffer) -> bool {
    (a.text(), a.cursor(), a.selection()) == (b.text(), b.cursor(), b.selection())
}

/// A buffer's selection as the systems count it, in UTF-16 units: where it began
/// and where the caret is.
pub(super) fn span(held: &TextBuffer) -> (usize, usize) {
    let units = |at: usize| held.text()[..at].encode_utf16().count();
    let cursor = held.cursor();
    let from = held.selection().map_or(
        cursor,
        |it| {
            if it.start == cursor { it.end } else { it.start }
        },
    );
    (units(from), units(cursor))
}

/// How many bytes the two agree in, from where they are read.
fn common(a: impl Iterator<Item = char>, b: impl Iterator<Item = char>) -> usize {
    a.zip(b)
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum()
}

/// Arrow keys until the caret is at `to`, or just past it inside a cluster;
/// with `select` they take in what they pass.
fn walk(field: &mut TextBuffer, to: usize, select: bool, out: &mut Vec<Unit>) {
    loop {
        // An arrow leaves a selection at its own end, however far that is.
        let leaves = field.selection().filter(|_| !select);
        if field.cursor() == to && leaves.is_none() {
            return;
        }
        let left = (leaves.as_ref()).map_or(field.cursor() > to, |range| to < range.end);
        let (dir, code, key) = if left {
            (Dir::Left, KeyCode::ArrowLeft, Key::ArrowLeft)
        } else {
            (Dir::Right, KeyCode::ArrowRight, Key::ArrowRight)
        };
        let before = field.cursor();
        field.move_caret(Step::Char, dir, select);
        let mut unit = Unit::plain(code, key);
        unit.mods.shift = select;
        out.push(unit);
        let at = field.cursor();
        let passed = if left { at < to } else { at > to };
        if leaves.is_none() && (passed || at == before) {
            return;
        }
    }
}

/// What waits for the game, frame by frame.
#[derive(Debug, Default)]
pub(super) struct Queue {
    waiting: VecDeque<Unit>,
    /// Pressed for the last frame, to let go of in this one.
    down: Vec<(KeyCode, Key)>,
}

impl Queue {
    pub fn push(&mut self, units: impl IntoIterator<Item = Unit>) {
        self.waiting.extend(units);
    }

    /// Drops what was meant for a field that is gone.
    pub fn forget(&mut self) {
        self.waiting.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty() && self.down.is_empty()
    }

    /// The keys of one frame, and the text a paste among them fetches.
    ///
    /// The game asks which modifiers are held once a frame, so all that comes
    /// in one was pressed with the same.
    pub fn frame(&mut self, window: Entity) -> (Vec<KeyboardInput>, Option<String>) {
        let said = |code, key: &Key, state, repeat| KeyboardInput {
            key_code: code,
            logical_key: key.clone(),
            state,
            text: match (state, key) {
                (ButtonState::Pressed, Key::Character(text)) => Some(text.clone()),
                _ => None,
            },
            repeat,
            window,
        };
        let mut out: Vec<KeyboardInput> = (self.down.drain(..))
            .map(|(code, key)| said(code, &key, ButtonState::Released, false))
            .collect();
        let Some(mods) = self.waiting.front().map(|unit| unit.mods) else {
            return (out, None);
        };
        for (held, code, key) in [
            (mods.control, KeyCode::ControlLeft, Key::Control),
            (mods.shift, KeyCode::ShiftLeft, Key::Shift),
            (mods.alt, KeyCode::AltLeft, Key::Alt),
            (mods.meta, KeyCode::SuperLeft, Key::Super),
        ] {
            if held {
                out.push(said(code, &key, ButtonState::Pressed, false));
                self.down.push((code, key));
            }
        }
        while let Some(unit) = self.waiting.pop_front_if(|unit| unit.mods == mods) {
            out.push(said(
                unit.code,
                &unit.key,
                ButtonState::Pressed,
                unit.repeat,
            ));
            self.down.push((unit.code, unit.key));
            // One paste at a time: the page keeps one text for it.
            if unit.paste.is_some() {
                return (out, unit.paste);
            }
        }
        (out, None)
    }
}

#[cfg(test)]
mod tests;
