//! Where the fields are and what a finger did to them: the same for the page
//! and for the apps.

use bevy::prelude::{Rect, Vec2};

/// How far a finger may slip and still have tapped, in the screen's points.
const SLIP: f64 = 12.0;
/// How long a finger rests on a field to paste, in milliseconds.
const HOLD: f64 = 500.0;
/// Frames the game has to answer a tap with a field that has the caret.
pub(super) const ANSWER: u8 = 30;
/// Frames the field with an owner's caret may be out of sight, as while its form
/// is drawn anew. After them a sheet covers it, and the keyboard goes. A field
/// that reads keys says for itself that it is there.
const COVERED: u8 = 15;

/// The fields, in points of the view as it lies unmoved.
#[derive(Debug, Default)]
pub(super) struct Fields {
    /// Frames left for the game to say which field a tap, or the Enter that
    /// leads on to the next one, was for. Otherwise a caret that comes to a
    /// field (a new screen gives one) raises no keyboard and keeps none.
    pub asked: u8,
    /// How far the view is moved up.
    pub lifted: f64,
    all: Vec<Rect>,
    /// The one of them that has the caret, where the game knows.
    caret: Option<Rect>,
    /// The field that was tapped.
    at: Option<Rect>,
    /// It is the one with the caret, as the game said.
    known: bool,
    /// Frames that this one has been out of sight.
    covered: u8,
    /// Where a finger tapped beside every field.
    beside: Option<Vec2>,
    /// Where and when the finger came down.
    down: Option<(f64, f64, f64)>,
}

impl Fields {
    pub fn are(&mut self, all: Vec<Rect>, caret: Option<Rect>) {
        self.all = all;
        self.caret = caret;
    }

    /// A pointer came down at `x`, `y`, seen on the view as it lies now.
    pub fn pressed(&mut self, x: f64, y: f64, now: f64) {
        self.down = Some((x, y, now));
    }

    /// It is gone, and tapped nothing.
    pub fn let_go(&mut self) {
        self.down = None;
    }

    pub fn is_pressed(&self) -> bool {
        self.down.is_some()
    }

    /// Whether a finger that lifts at `x`, `y` has tapped.
    pub fn is_tap(&self, x: f64, y: f64) -> bool {
        (self.down).is_some_and(|(from_x, from_y, _)| (x - from_x).hypot(y - from_y) <= SLIP)
    }

    /// Enter and Tab may lead on to another field, which keeps the keyboard.
    pub fn leads_on(&mut self) {
        self.asked = ANSWER;
    }

    /// A finger lifted at `x`, `y`: on a field, and then whether it had rested
    /// there, or beside all of them, which counts while the keyboard is `up`.
    pub fn tapped(&mut self, x: f64, y: f64, now: f64, up: bool) -> Option<bool> {
        let tap = self.is_tap(x, y);
        let (.., since) = self.down.take()?;
        if !tap {
            return None;
        }
        #[allow(clippy::cast_possible_truncation)] // a place on a screen
        let point = Vec2::new(x as f32, (y + self.lifted) as f32);
        let Some(field) = self.all.iter().find(|field| field.contains(point)) else {
            if up {
                self.beside = Some(point);
            }
            return None;
        };
        self.at = Some(*field);
        self.known = false;
        self.asked = ANSWER;
        Some(now - since >= HOLD)
    }

    pub fn beside(&mut self) -> Option<Vec2> {
        self.beside.take()
    }

    /// Nobody types there any more.
    pub fn leave(&mut self) {
        self.at = None;
    }

    /// Finds the tapped field again, or with `owned` the one the caret is said to
    /// be in, tapped or not. `true`: it is that one, and has been out of sight for
    /// so long that a sheet covers it.
    pub fn follow(&mut self, owned: bool, up: bool) -> bool {
        let caret = self.caret.filter(|_| owned);
        self.known = owned && (caret.is_some() || self.known);
        let now = caret.or_else(|| {
            let at = self.at.filter(|_| !self.known)?;
            same_field(at, &self.all)
        });
        let mut gone = false;
        if now.is_none() && self.known && up {
            self.covered += 1;
            if self.covered > COVERED {
                (self.at, self.known, self.covered) = (None, false, 0);
                gone = true;
            }
        } else {
            self.covered = 0;
        }
        self.at = now.or(self.at);
        gone
    }

    /// How far up the view has to be for the tapped field to stand in the
    /// `height` points from `offset` down which the keyboard leaves.
    pub fn up(&self, offset: f64, height: f64) -> f64 {
        self.at.map_or(0.0, |at| {
            lift(f64::from(at.min.y), f64::from(at.max.y), offset, height)
        })
    }
}

/// Where the field that was at `was` is now: it may have moved, or grown with its
/// text. `None` if it is not to be seen.
fn same_field(was: Rect, fields: &[Rect]) -> Option<Rect> {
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
fn lift(top: f64, bottom: f64, offset: f64, height: f64) -> f64 {
    /// What stays free around the field.
    const AIR: f64 = 6.0;
    let needed = bottom + AIR - (offset + height);
    // A field taller than the room shows its beginning.
    let most = top - AIR - offset;
    needed.min(most).max(0.0).round()
}

#[cfg(test)]
mod tests;
