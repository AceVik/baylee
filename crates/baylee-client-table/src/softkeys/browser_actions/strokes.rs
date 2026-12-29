//! What the page's own field heard, as the keys a desktop would have sent.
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
use bevy::prelude::{Entity, Rect};

/// The modifiers a key was pressed with.
#[allow(clippy::struct_excessive_bools)] // four keys, each up or down
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::softkeys) struct Mods {
    pub control: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
}

/// One key for the game, or a text that comes as a paste.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::softkeys) struct Unit {
    pub mods: Mods,
    pub code: KeyCode,
    pub key: Key,
    /// The text a field is to fetch when it hears this paste.
    pub paste: Option<String>,
    pub repeat: bool,
}

impl Unit {
    fn plain(code: KeyCode, key: Key) -> Self {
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
pub(in crate::softkeys) fn strokes(was: &TextBuffer, holds: &TextBuffer, lines: bool) -> Vec<Unit> {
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
        if let Some(words) = now.get(from..to).filter(|words| !words.is_empty()) {
            field.replace_selection(words);
            out.push(Unit::text(words, lines));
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

/// Whether a pressed key is the game's and not the element's: `None` leaves it
/// to the element, which types, deletes, copies and takes pastes better than
/// this client could.
///
/// `composing` and code 229 mean an input method has the key, whichever it is.
pub(in crate::softkeys) fn for_the_game(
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

/// What waits for the game, frame by frame.
#[derive(Debug, Default)]
pub(in crate::softkeys) struct Queue {
    waiting: VecDeque<Unit>,
    /// Pressed for the last frame, to let go of in this one.
    down: Vec<(KeyCode, Key)>,
}

impl Queue {
    pub fn push(&mut self, units: impl IntoIterator<Item = Unit>) {
        self.waiting.extend(units);
    }

    /// Drops what was meant for a field that is gone.
    #[cfg_attr(test, allow(dead_code))] // the page's half calls it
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

/// Where the field that was at `was` is now: it may have moved, or grown with its
/// text. `None` if it is not to be seen.
pub(in crate::softkeys) fn same_field(was: Rect, fields: &[Rect]) -> Option<Rect> {
    // Nearly: a finger after a mouse has the form laid out at another scale.
    let as_wide = |it: &&Rect| {
        let shared = it.max.x.min(was.max.x) - it.min.x.max(was.min.x);
        shared > 0.9 * it.width().max(was.width())
    };
    let away = |it: &Rect| (it.center().y - was.center().y).abs();
    (fields.iter().filter(as_wide))
        .min_by(|a, b| away(a).total_cmp(&away(b)))
        .or_else(|| fields.iter().find(|it| it.contains(was.center())))
        .copied()
}

/// How far up the page has to move, in its own pixels, for the field between
/// `top` and `bottom` to stand in what the keyboard leaves: `height` pixels
/// from `offset` down.
pub(in crate::softkeys) fn lift(top: f64, bottom: f64, offset: f64, height: f64) -> f64 {
    /// What stays free around the field.
    const AIR: f64 = 6.0;
    let needed = bottom + AIR - (offset + height);
    // A field taller than the room shows its beginning.
    let most = top - AIR - offset;
    needed.min(most).max(0.0).round()
}

#[cfg(test)]
mod tests;
