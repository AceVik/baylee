//! Lines of words: the filters, the ways on and the lines somebody writes
//! on. A line of words breaks where its page ends, so the same words lie on
//! a wide page and on a phone's.

use super::facts::Written;
use super::pen::{FADED, Group, Hand, INK, Pen, RED};
use super::{Lead, Point};
use crate::lobby::field::{FieldLook, FieldStops, FieldTail, text_field_hinted};
use crate::lobby::{Field, Frame, Metrics, Press, SharedPress};
use crate::shellkit::focus::{Current, Stop};
use crate::shellkit::look::Hour;
use baylee_client_core::i18n::Phrase;
use bevy::prelude::*;

/// How a word is set.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Set {
    /// A way on, in the league's ink with its small sign.
    Way,
    /// A way that takes something away.
    Away,
    /// One of several, or something to be switched: whether it is on.
    Choice(bool),
    /// The sign of a colour, and whether the shelf is cut to it.
    Colour(char, bool),
    /// It only says something.
    Said,
}

/// A word in its line.
#[derive(Clone, Debug)]
pub(super) struct Word {
    text: String,
    set: Set,
    lead: Lead,
}

impl Word {
    pub fn new(text: impl Into<String>, set: Set, lead: Lead) -> Self {
        // The menus these words were written for announce a dialog that way.
        let text = text.into().trim_end_matches('\u{2026}').to_owned();
        Self { text, set, lead }
    }

    pub fn way(text: impl Into<String>, press: Press) -> Self {
        Self::new(text, Set::Way, Lead::Press(press))
    }

    pub fn choice(text: impl Into<String>, on: bool, press: Press) -> Self {
        Self::new(text, Set::Choice(on), Lead::Press(press))
    }

    pub fn said(text: impl Into<String>) -> Self {
        Self::new(text, Set::Said, Lead::Note)
    }

    fn written(&self) -> String {
        match self.set {
            Set::Way | Set::Away => format!("{} \u{203a}", self.text),
            _ => self.text.clone(),
        }
    }

    fn hand(&self) -> (Hand, Option<Color>) {
        match self.set {
            Set::Way => (Hand::Bold, None),
            Set::Away => (Hand::Bold, Some(RED)),
            Set::Choice(true) => (Hand::Bold, Some(INK)),
            Set::Choice(false) => (Hand::Sans, Some(FADED)),
            Set::Colour(..) | Set::Said => (Hand::Slant, Some(FADED)),
        }
    }

    /// About how wide it lies, its room included.
    fn wide(&self, pen: &Pen) -> f32 {
        let (gap, sign) = (gap(pen), pip(pen));
        match self.set {
            Set::Colour(..) => sign + gap * 2.0,
            // The measure is a round one, and a line must not run off the page.
            _ => pen.breadth_of(&self.written(), SIZE) * 1.06 + gap * 2.0,
        }
    }
}

const SIZE: f32 = 16.0;

/// The room at each side of a word.
fn gap(pen: &Pen) -> f32 {
    pen.least(8.0, if pen.touch { 8.0 } else { 5.0 })
}

/// How large the sign of a colour is.
fn pip(pen: &Pen) -> f32 {
    pen.least(20.0, if pen.touch { 26.0 } else { 14.0 })
}

/// How high a line of words is, in the page's units: a finger gets its room.
pub(super) fn high(pen: &Pen) -> f32 {
    pen.least(29.0, if pen.touch { 44.0 } else { 21.0 }) / pen.s
}

/// Writes the words into as many lines as they take.
pub(super) fn lines<'a>(mut group: Group<'a>, pen: &Pen, words: Vec<Word>) -> Group<'a> {
    let room = pen.wide + gap(pen) * 2.0;
    let mut line: Vec<Word> = Vec::new();
    let mut full = 0.0;
    let mut all = Vec::new();
    for word in words {
        let wide = word.wide(pen);
        if !line.is_empty() && full + wide > room {
            all.push(std::mem::take(&mut line));
            full = 0.0;
        }
        full += wide;
        line.push(word);
    }
    if !line.is_empty() {
        all.push(line);
    }
    for line in all {
        group = group.row(high(pen), move |c, pen, row, w| {
            let hold = c
                .spawn((
                    ChildOf(row),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(-gap(pen)),
                        width: px(w + gap(pen) * 2.0),
                        height: percent(100),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            for word in &line {
                one(c, pen, hold, word);
            }
        });
    }
    group
}

fn one(c: &mut Commands, pen: &Pen, line: Entity, word: &Word) {
    let at = c
        .spawn((
            ChildOf(line),
            Node {
                height: percent(100),
                padding: UiRect::horizontal(px(gap(pen))),
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            },
        ))
        .id();
    if let Set::Colour(letter, _) = word.set {
        let sign = crate::manaui::spawn_identity(c, pen.fonts, &letter.to_string(), pip(pen), px(0));
        c.entity(at).add_child(sign);
    } else {
        let (hand, ink) = word.hand();
        pen.run(c, at, (hand, SIZE, ink.unwrap_or(pen.ink)), &word.written());
    }
    let on = match word.set {
        Set::Choice(on) | Set::Colour(_, on) => Some(on),
        _ => None,
    };
    if on == Some(true) {
        // Not by its ink alone: a line under what is on.
        c.spawn((
            ChildOf(at),
            Node {
                position_type: PositionType::Absolute,
                left: px(gap(pen)),
                right: px(gap(pen)),
                bottom: px(pen.least(2.0, if pen.touch { 7.0 } else { 1.0 })),
                height: px(pen.least(2.0, 1.4)),
                ..default()
            },
            BackgroundColor(INK),
            Pickable::IGNORE,
        ));
    }
    if word.set == Set::Said {
        c.entity(at).insert(Pickable::IGNORE);
        return;
    }
    pen.stop(c, at, word.lead.clone(), Point::plain(&word.text));
    if let Some(on) = on {
        c.entity(at).insert(Current(on));
    }
}

/// How high a line to write on is.
pub(super) fn field_high(pen: &Pen) -> f32 {
    pen.least(40.0, if pen.touch { 50.0 } else { 30.0 }) / pen.s
}

/// A line to write on: its field and stop, what it is for, and how it is
/// emptied.
pub(super) fn field<'a>(
    group: Group<'a>,
    pen: &Pen,
    (field, stop): (Field, &'static str),
    written: &'a Written,
    hint: &'static str,
    clear: Option<Press>,
) -> Group<'a> {
    group.row(field_high(pen), move |c, pen, row, w| {
        let metrics = Metrics {
            frame: Frame::Wide,
            text: pen.size(16.0),
            head: pen.size(20.0),
            small: pen.size(15.0),
            tap: pen.least(32.0, if pen.touch { 44.0 } else { 26.0 }),
            pad: pen.px(12.0),
            gap: pen.px(9.0),
            hour: Hour::Paper,
        };
        let look = FieldLook {
            buffer: &written.text,
            focused: written.here,
            mask: None,
            press: Press::Shared(SharedPress::Focus(field)),
            lead: clear.is_some().then_some(crate::hud::glyph::MAGNIFIER),
            hint: Some(hint),
            tail: clear
                .filter(|_| !written.text.text().is_empty())
                .map(|press| FieldTail {
                    glyph: crate::hud::glyph::CLOSE,
                    press,
                    lit: false,
                }),
        };
        let stops = FieldStops {
            field: Stop::new(pen.order, stop),
            typed: Some(field),
            eye: None,
        };
        let clear = Phrase::FilterClear.text(pen.lang);
        let box_ = text_field_hinted(c, pen.fonts, metrics, "", &look, Some(stops), Some(clear));
        let hold = c
            .spawn((
                ChildOf(row),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(w),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        c.entity(hold).add_child(box_);
    })
}

/// How high a line of this size stands, in the page's units: on a small page
/// the letters keep their size and take more of it.
pub(super) fn tall(pen: &Pen, size: f32) -> f32 {
    pen.size(size) * 1.3 / pen.s
}

/// A paragraph, as high as it comes to.
pub(super) fn prose<'a>(
    group: Group<'a>,
    pen: &Pen,
    look: (Hand, f32, Color),
    text: impl Into<String>,
) -> Group<'a> {
    let text = text.into();
    let lines = (pen.breadth_of(&text, look.1) * 1.08 / pen.wide.max(1.0)).ceil();
    let high = tall(pen, look.1) * lines.max(1.0) + 6.0;
    group.row(high, move |c, pen, row, w| {
        pen.long(c, row, look, &text, (0.0, 2.0, w));
    })
}

/// One line of its own, cut where the page ends, with a sign before it.
pub(super) fn line<'a>(
    group: Group<'a>,
    pen: &Pen,
    sign: Option<char>,
    look: (Hand, f32, Color),
    text: impl Into<String>,
) -> Group<'a> {
    let text = text.into();
    group.row(tall(pen, look.1) + 3.0, move |c, pen, row, w| {
        let mut x = 0.0;
        if let Some(sign) = sign {
            let size = pen.size(look.1) * 0.86;
            pen.sign(c, row, sign, (0.0, pen.px(1.0) + size * 0.14, size), look.2);
            x = size * 1.55;
        }
        pen.name(c, row, look, &text, (x, 0.0, w - x));
    })
}
