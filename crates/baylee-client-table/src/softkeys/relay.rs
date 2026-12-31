//! An app's own editor in the service of the fields that read keys.
//!
//! The editor belongs to the system's thread and is asked how it stands. What it
//! took becomes the keys that make it ([`strokes`]), and what the game made of
//! those is written back. A phone raises its keyboard here whenever it is asked
//! to, so unlike a page nothing has to happen within the finger's own event; but
//! it comes for the same things, a tap on a field and Enter leading on from one, and
//! besides for a box that a tap opened to be written in.

use super::fields::{ANSWER, Fields};
use super::strokes::{Queue, Unit, same, strokes};
use super::{FieldKind, Place, Served};
use baylee_client_core::textbuf::TextBuffer;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::{Entity, Rect};

/// Frames a field may forget to say that it has the caret.
const GRACE: u8 = 3;
/// Frames of silence after which what the game holds is written back.
const QUIET: u8 = 2;

/// What the editor is to do.
#[derive(Clone, Debug)]
pub(super) enum Order {
    /// Hold this and bring the keyboard, in place of whatever it stood for.
    Open(FieldKind, TextBuffer),
    /// Hold `wants`, unless more was typed since it held what was `seen`.
    Write { seen: TextBuffer, wants: TextBuffer },
    /// Put in what is on the clipboard.
    Paste,
    /// Go, and take the keyboard along.
    Close,
}

/// The editor is open for a field that reads keys.
struct Stage {
    place: Place,
    /// Whether it has lines, and a paste may bring some.
    lines: bool,
    /// What the editor held when it was last seen.
    held: TextBuffer,
    /// Frames since the field last said that it has the caret.
    silent: u8,
    /// Frames since the editor or a key said something.
    quiet: u8,
}

pub(super) struct Relay {
    pub fields: Fields,
    queue: Queue,
    stage: Option<Stage>,
    /// Frames left for the game to answer a tap with a box that it opens.
    finger: u8,
    /// A finger rested on a field and wants the clipboard's text in it.
    paste: bool,
    /// The window's pixels to each point of the screen, in which a finger is told.
    pub scale: f32,
    /// How high the window is, in those points.
    pub height: f32,
    /// How far up the view should be, in them.
    pub lift: f64,
    /// An owner had to give the editor up.
    left: bool,
}

impl Default for Relay {
    fn default() -> Self {
        Self {
            fields: Fields::default(),
            queue: Queue::default(),
            stage: None,
            finger: 0,
            paste: false,
            scale: 1.0,
            height: 0.0,
            lift: 0.0,
            left: false,
        }
    }
}

impl Relay {
    /// Whether the editor is open for a field that reads keys.
    pub fn serves(&self) -> bool {
        self.stage.is_some()
    }

    /// The keyboard is put away. The caret stays in the field, for a tap or for a
    /// real keyboard, and what was typed last still reaches it.
    pub fn rests(&mut self) {
        self.stage = None;
    }

    /// The editor is an owner's now, or nobody's.
    pub fn gives_up(&mut self) {
        self.stage = None;
        self.left = false;
        self.queue.forget();
    }

    /// An owner loses the editor to a field over it.
    pub fn yields(&mut self) {
        self.left = true;
    }

    /// A finger lifted; `up`: the keyboard is there.
    pub fn tapped(&mut self, x: f64, y: f64, now: f64, up: bool) {
        if self.fields.is_tap(x, y) {
            self.finger = ANSWER;
        }
        self.paste = self.fields.tapped(x, y, now, up) == Some(true);
    }

    /// Where the fields are now, and with that how far up the view should be. The
    /// keyboard takes `covered` of the screen's points from its foot.
    ///
    /// The view follows the field that was tapped, except for the chat's question:
    /// a menu or a button opens that one, and `caret` is where it stands.
    pub fn stand(&mut self, fields: Vec<Rect>, caret: Option<Rect>, covered: f32) {
        self.fields.are(fields, caret);
        let asks = (self.stage.as_ref()).is_some_and(|stage| stage.place == Place::ChatEntry);
        // The lobby closes the input itself when a sheet covers its field.
        self.fields.follow(asks, covered > 0.0);
        let left = self.height - covered;
        self.lift = if covered > 0.0 && left > 0.0 {
            self.fields.up(0.0, f64::from(left))
        } else {
            0.0
        };
    }

    /// What the frame asks of the editor, once every field has said whether it
    /// has the caret. `owned`: one of the owners has the editor.
    pub fn settle(&mut self, served: Option<&Served>, owned: bool) -> Vec<Order> {
        let asked = self.fields.asked > 0;
        self.fields.asked = self.fields.asked.saturating_sub(1);
        let finger = self.finger > 0;
        self.finger = self.finger.saturating_sub(1);
        self.paste &= asked;
        let mut left = std::mem::take(&mut self.left);
        let mut orders = Vec::new();
        match (served, &mut self.stage) {
            (None, Some(stage)) => {
                stage.silent += 1;
                // What makes room for a keyboard falls back into it when it
                // goes, and must not do so under a finger.
                if stage.silent > GRACE && !self.fields.is_pressed() {
                    self.gives_up();
                    self.fields.leave();
                    left = true;
                }
            }
            (Some(served), Some(stage)) if stage.place == served.place => {
                stage.silent = 0;
                stage.quiet = stage.quiet.saturating_add(1);
                let wants = holds(served);
                if stage.quiet > QUIET && self.queue.is_empty() && !same(&wants, &stage.held) {
                    stage.quiet = 0;
                    orders.push(Order::Write {
                        seen: stage.held.clone(),
                        wants,
                    });
                }
            }
            (Some(served), stage) => {
                left |= stage.take().is_some();
                self.queue.forget();
                // A caret that came by itself raises no keyboard.
                if asked || finger && served.place.opens_to_write() {
                    if !asked {
                        // It was not this one that was tapped.
                        self.fields.leave();
                    }
                    (self.fields.asked, self.finger) = (0, 0);
                    left = false;
                    let held = holds(served);
                    orders.push(Order::Open(served.kind, held.clone()));
                    self.stage = Some(Stage {
                        place: served.place,
                        lines: matches!(served.kind, FieldKind::Prose | FieldKind::Message),
                        held,
                        silent: 0,
                        quiet: 0,
                    });
                }
            }
            (None, None) => {}
        }
        if left && !owned {
            orders.push(Order::Close);
        }
        // An owner's field may still have it when the finger was on another.
        if self.paste && (self.stage.is_some() || owned && self.fields.asked < ANSWER - 2) {
            self.paste = false;
            orders.push(Order::Paste);
        }
        orders
    }

    /// The editor holds this now; `wrote`: because it was written there.
    pub fn sees(&mut self, now: TextBuffer, wrote: bool) {
        let Some(stage) = &mut self.stage else {
            return;
        };
        if !wrote && !same(&now, &stage.held) {
            stage.quiet = 0;
            let units = strokes(&stage.held, &now, |put| typed(put, stage.lines));
            if units.contains(&Unit::enter()) {
                self.fields.leads_on();
            }
            self.queue.push(units);
        }
        stage.held = now;
    }

    /// The keys of this frame, and the text that a paste among them fetches.
    pub fn keys(&mut self, window: Entity) -> (Vec<KeyboardInput>, Option<String>) {
        if let Some(stage) = &mut self.stage
            && !self.queue.is_empty()
        {
            stage.quiet = 0;
        }
        self.queue.frame(window)
    }
}

/// What was put into an editor that tells of no key: Enter comes as the line break
/// it makes. Among as few letters as fingers type between two looks a break is that
/// key; in more it came with a paste.
fn typed(text: &str, lines: bool) -> Vec<Unit> {
    if text.chars().count() > 3 {
        return vec![Unit::text(text, lines)];
    }
    (text.split_inclusive('\n'))
        .flat_map(|line| {
            let words = line.trim_end_matches('\n');
            let enter = (words.len() < line.len()).then(Unit::enter);
            let words = (!words.is_empty()).then(|| Unit::text(words, lines));
            words.into_iter().chain(enter)
        })
        .collect()
}

fn holds(served: &Served) -> TextBuffer {
    let mut held = TextBuffer::new("");
    held.set(&served.text, served.cursor, served.anchor);
    held
}

#[cfg(test)]
mod tests;
