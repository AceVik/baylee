//! Where a card of the zone dialog is shown large.
//!
//! Beside the dialog, or over it where the dialog runs along the lower edge.
//! Where there is no room round it, inside its list: never over the head,
//! which names the pile and asks the question, and never over the answers.

use crate::hud::hand::{PREVIEW_GAP, PREVIEW_INSET, PreviewAt};
use baylee_client_core::browser::frame::Frame;
use bevy::prelude::*;

/// A card narrower than this is no larger than it is in the list.
const LEAST: f32 = 210.0;

/// The part of the screen a card of the dialog is shown large in.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Room(Rect);

/// How wide a card can be in `room`.
fn card_in(room: Rect) -> f32 {
    room.width().min(room.height() * 63.0 / 88.0)
}

impl Room {
    /// The room of `window` that `dialog` leaves, for a card that would be
    /// `want` wide. The near side of what is pointed at where both have it.
    #[must_use]
    pub fn beside(dialog: Rect, at: PreviewAt, want: f32, window: Vec2) -> Self {
        let low = Vec2::new(PREVIEW_INSET, crate::hud::TOP_CLEAR);
        let high = window - Vec2::splat(PREVIEW_INSET);
        let right = Rect::from_corners(
            Vec2::new((dialog.max.x + PREVIEW_GAP).min(high.x), low.y),
            high,
        );
        let left = Rect::from_corners(
            low,
            Vec2::new((dialog.min.x - PREVIEW_GAP).max(low.x), high.y),
        );
        let above = Rect::from_corners(
            low,
            Vec2::new(high.x, (dialog.min.y - PREVIEW_GAP).max(low.y)),
        );
        let near_the_left = at
            .rect()
            .is_some_and(|card| card.center().x < dialog.center().x);
        let sides = if near_the_left {
            [left, right, above]
        } else {
            [right, left, above]
        };
        let size = |room: &Rect| card_in(*room).min(want);
        let best = sides.iter().map(size).fold(0.0, f32::max);
        if let Some(room) = sides
            .iter()
            .find(|room| best >= LEAST && size(room) >= best - 0.5)
        {
            return Self(*room);
        }
        // Between the head with its row of controls and the answers.
        let list = Rect::from_corners(
            dialog.min + Vec2::Y * (Frame::HEAD + Frame::CONTROLS),
            dialog.max - Vec2::Y * Frame::FOOT,
        );
        let list = list.intersect(Rect::from_corners(low, high));
        // At the far side from what is pointed at, so that this is still seen.
        Self(match at.rect() {
            Some(card) if card.center().x < list.center().x => {
                Rect::from_corners(Vec2::new(list.center().x, list.min.y), list.max)
            }
            Some(_) => Rect::from_corners(list.min, Vec2::new(list.center().x, list.max.y)),
            None => list,
        })
    }

    /// The window a card fits into that is to be no larger than this room:
    /// what the fitting takes off a window is added first.
    #[must_use]
    pub fn as_window(self) -> Vec2 {
        self.0.size()
            + Vec2::new(
                2.0 * PREVIEW_INSET,
                PREVIEW_INSET + crate::hud::TOP_CLEAR + crate::hud::HAND_ZONE_H,
            )
    }

    /// Where a panel of this size stands in it: level with what is pointed
    /// at, and close to the dialog.
    #[must_use]
    pub fn place(self, panel: Vec2, at: PreviewAt, dialog: Rect) -> Vec2 {
        let room = self.0;
        let card = at.rect();
        let x = if room.min.x >= dialog.max.x {
            room.min.x
        } else if room.max.x <= dialog.min.x {
            room.max.x - panel.x
        } else {
            card.map_or(room.center().x, |card| card.center().x) - panel.x / 2.0
        };
        let y = card.map_or(room.center().y, |card| card.center().y) - panel.y / 2.0;
        let high = (room.max - panel).max(room.min);
        Vec2::new(x, y).clamp(room.min, high)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Vec2 = Vec2::new(1920.0, 1080.0);

    fn dialog(left: f32, top: f32, wide: f32, high: f32) -> Rect {
        Rect::new(left, top, left + wide, top + high)
    }

    fn shown(dialog: Rect, card: Rect, want: f32) -> Rect {
        let at = PreviewAt::Card(card);
        let room = Room::beside(dialog, at, want, WINDOW);
        let wide = card_in(room.0).min(want);
        let panel = Vec2::new(wide, wide * 88.0 / 63.0);
        let place = room.place(panel, at, dialog);
        Rect::from_corners(place, place + panel)
    }

    /// Whatever the dialog's place and size, its question can be read while a
    /// card is shown large, and its answers pressed.
    #[test]
    fn a_shown_card_never_covers_the_head_or_the_answers() {
        for stands in [
            dialog(450.0, 170.0, 1020.0, 738.0),
            dialog(0.0, 130.0, 420.0, 720.0),
            dialog(1500.0, 130.0, 420.0, 720.0),
            dialog(0.0, 560.0, 1920.0, 300.0),
            dialog(0.0, 130.0, 1920.0, 730.0),
        ] {
            let head = Rect::from_corners(
                stands.min,
                Vec2::new(stands.max.x, stands.min.y + Frame::HEAD),
            );
            let foot = Rect::from_corners(
                Vec2::new(stands.min.x, stands.max.y - Frame::FOOT),
                stands.max,
            );
            for (x, y) in [(0.1, 0.3), (0.9, 0.3), (0.5, 0.9), (0.2, 0.8)] {
                let at = stands.min + stands.size() * Vec2::new(x, y);
                let card = Rect::from_center_size(at, Vec2::new(100.0, 70.0));
                for want in [384.0, 620.0] {
                    let over = shown(stands, card, want);
                    for what in [head, foot] {
                        assert!(
                            over.intersect(what).is_empty(),
                            "{stands:?} {card:?}: {over:?}"
                        );
                    }
                    assert!(over.width() >= LEAST, "{stands:?}: {over:?}");
                    assert!(over.min.x >= 0.0 && over.max.x <= WINDOW.x, "{over:?}");
                    assert!(over.min.y >= 0.0 && over.max.y <= WINDOW.y, "{over:?}");
                }
            }
        }
    }

    #[test]
    fn a_dialog_in_the_middle_has_its_card_at_the_near_side() {
        let stands = dialog(450.0, 170.0, 1020.0, 738.0);
        let tile = |x: f32| Rect::from_center_size(Vec2::new(x, 500.0), Vec2::splat(100.0));
        assert!(shown(stands, tile(700.0), 384.0).max.x <= stands.min.x);
        assert!(shown(stands, tile(1300.0), 384.0).min.x >= stands.max.x);
    }
}
