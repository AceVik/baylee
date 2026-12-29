//! One finger owns a card until release. Once a drag, hold or second
//! finger has claimed it, returning to the starting point is never a tap.

use super::{HOLD, SLOP};
use crate::input::HoverSource;
use baylee_core::ids::ObjectId;
use bevy::picking::pointer::PointerId;
use bevy::prelude::*;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Hit {
    pub row: Entity,
    pub object: ObjectId,
    pub source: HoverSource,
    pub zone: Option<crate::input::HoverZone>,
    /// Stack target chips also use `HandCardVisual` but must never scroll the hand.
    pub area: Area,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Area {
    Hand,
    Stack,
    Other,
}

#[derive(Clone, Copy)]
enum Mode {
    Waiting,
    Scroll {
        horizontal: bool,
    },
    /// Slid sideways the card shows its back, slid upwards its words.
    Read {
        back: bool,
        text: bool,
    },
}

#[derive(Clone, Copy)]
struct Press {
    id: u64,
    hit: Hit,
    since: Duration,
    start: Vec2,
    last: Vec2,
    mode: Mode,
}

#[derive(Default)]
pub(crate) struct Reading {
    press: Option<Press>,
    ignored: Vec<u64>,
    /// The finger that last read a card: its way over the glass turned the
    /// card and was no swipe.
    reader: Option<u64>,
    pile: Option<(u64, ObjectId)>,
    /// The frame before this one.
    seen: Duration,
}

#[derive(Default)]
pub(crate) struct Frame {
    pub held: Option<(Hit, Vec2)>,
    pub hand_scroll: f32,
    pub stack_scroll: Option<(Entity, f32)>,
}

impl Reading {
    pub(crate) fn blocked(&self, id: PointerId) -> bool {
        matches!(id, PointerId::Touch(id) if self.ignored.contains(&id))
    }

    /// Whether this finger reads a card, or did until this frame.
    pub(crate) fn read_by(&self, id: u64) -> bool {
        self.reader == Some(id)
    }

    /// A hold can cross the threshold on the frame before the release.
    /// Picking's own wall clock can then be a few milliseconds behind.
    pub(crate) fn inspect_pile(&self, id: PointerId, object: ObjectId) -> bool {
        matches!(id, PointerId::Touch(id) if self.pile == Some((id, object)))
    }

    fn ignore(&mut self, id: u64) {
        if !self.ignored.contains(&id) {
            self.ignored.push(id);
        }
    }

    pub(crate) fn back(&self, object: ObjectId) -> bool {
        self.press.is_some_and(|p| {
            p.hit.object == object && matches!(p.mode, Mode::Read { back: true, .. })
        })
    }

    /// Whether the finger that reads a card has slid up to its words.
    pub(crate) fn text(&self) -> bool {
        self.press
            .is_some_and(|p| matches!(p.mode, Mode::Read { text: true, .. }))
    }

    pub(crate) fn held(&self, object: ObjectId) -> bool {
        self.press
            .is_some_and(|p| p.hit.object == object && matches!(p.mode, Mode::Read { .. }))
    }

    pub(crate) fn idle(&self) -> bool {
        self.press.is_none() && self.ignored.is_empty() && self.pile.is_none()
    }

    /// Keep ownership through the release frame. Bevy can send a click
    /// even when the finger travelled, as long as it ends on the same node.
    #[allow(clippy::too_many_lines)] // one press from its start to its end
    pub(crate) fn update(
        &mut self,
        touches: &Touches,
        now: Duration,
        under: impl Fn(PointerId) -> Option<Hit>,
        resolve: impl Fn(Hit) -> Option<Hit>,
    ) -> Frame {
        self.pile = None;
        let seen = std::mem::replace(&mut self.seen, now);
        self.ignored.retain(|&id| {
            (touches.get_pressed(id).is_some() && !touches.just_pressed(id))
                || touches.just_released(id)
                || touches.just_canceled(id)
        });
        let mut fingers = touches
            .iter()
            .chain(touches.iter_just_released())
            .chain(touches.iter_just_canceled());
        let Some(finger) = fingers.next() else {
            self.press = None;
            return Frame::default();
        };
        let id = finger.id();
        if touches.just_pressed(id) {
            self.reader = None;
        }
        if let Some(other) = fingers.next() {
            self.press = None;
            self.ignore(id);
            self.ignore(other.id());
            for other in fingers {
                self.ignore(other.id());
            }
            return Frame::default();
        }
        let up = if touches.just_released(id) {
            crate::ui_button::let_go(seen, now)
        } else {
            now
        };
        let pointer = PointerId::Touch(id);
        let active = self
            .press
            .take()
            .filter(|p| p.id == id && !touches.just_pressed(id));
        if touches.just_canceled(id) {
            self.ignore(id);
            return Frame::default();
        }
        let mut press = if let Some(press) = active {
            press
        } else if !self.blocked(pointer)
            && let Some(hit) = under(pointer)
        {
            Press {
                id,
                hit,
                since: now,
                start: finger.start_position(),
                last: finger.start_position(),
                mode: Mode::Waiting,
            }
        } else {
            return Frame::default();
        };
        let offset = finger.position() - press.start;
        if matches!(press.mode, Mode::Waiting) {
            if offset.length_squared() > SLOP * SLOP {
                press.mode = Mode::Scroll {
                    horizontal: offset.x.abs() > offset.y.abs(),
                };
            } else if up.saturating_sub(press.since) >= HOLD {
                press.mode = Mode::Read {
                    back: false,
                    text: false,
                };
                self.reader = Some(id);
            }
        }
        let mut result = Frame::default();
        match &mut press.mode {
            Mode::Scroll { horizontal } => {
                self.ignore(id);
                let delta = press.last - finger.position();
                match (press.hit.area, *horizontal) {
                    (Area::Hand, true) => result.hand_scroll = delta.x,
                    (Area::Stack, false) if delta.y.abs() > f32::EPSILON => {
                        result.stack_scroll = Some((press.hit.row, delta.y));
                    }
                    _ => {}
                }
            }
            Mode::Waiting | Mode::Read { .. } => {
                let Some(hit) = resolve(press.hit) else {
                    self.ignore(id);
                    return result;
                };
                press.hit = hit;
                if let Mode::Read { back, text } = &mut press.mode {
                    // Hysteresis keeps the art still near the threshold.
                    *back = offset.x.abs() >= if *back { 18. } else { 36. };
                    *text = -offset.y >= if *text { 18. } else { 36. };
                    if press.hit.source != HoverSource::HeldTable
                        || offset.length_squared() > SLOP * SLOP
                    {
                        self.ignore(id);
                    } else if touches.just_released(id) {
                        self.pile = Some((id, press.hit.object));
                    }
                    result.held = Some((press.hit, press.start));
                }
            }
        }
        if touches.just_released(id) {
            result.held = None;
        } else {
            press.last = finger.position();
            self.press = Some(press);
        }
        result
    }
}
