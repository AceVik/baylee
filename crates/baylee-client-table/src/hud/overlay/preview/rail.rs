//! The preview's keyword and combat strip sits outside the print. The
//! material and its quad are shared with the table, but only the occupied
//! rows and their shadow need to count towards the room above the preview.

use super::{PREVIEW_PAD, preview_with_footer_size};
use crate::marksmat::MarksUiMaterial;
use baylee_client_core::{cardplate, cardrail};
use bevy::prelude::*;

/// Gap under the strip, aligned with the lower edge of the count.
const GAP: f32 = cardplate::BADGE_AIR + cardplate::BADGE_DROP[1] + cardplate::BADGE_BLUR;

/// Measurements in card widths, before fitting the card to the window.
pub struct EdgeRail {
    size: Vec2,
    rise: f32,
    material: Handle<MarksUiMaterial>,
}

impl EdgeRail {
    /// Scale only a very full row sharing its edge with a badge. One or
    /// two symbols stay the same size as they are on a single permanent.
    pub fn new(strip: cardrail::Strip, material: Handle<MarksUiMaterial>, badge: bool) -> Self {
        let [left, top, right, bottom] = cardrail::quad_rect();
        let [_, y0, x1, y1] = strip.rect();
        let scale = if badge {
            let stop = cardplate::badge_quad_rect(crate::badgemat::PREVIEW)[0];
            let wide = x1 - left + cardrail::SHADOW_MARGIN;
            if wide + cardrail::MARK_GAP > stop {
                (stop - cardrail::MARK_GAP) / (right - left)
            } else {
                1.0
            }
        } else {
            1.0
        };
        Self {
            size: Vec2::new(right - left, bottom - top) * scale,
            rise: GAP + (y1 - y0 + cardrail::SHADOW_MARGIN) * scale,
            material,
        }
    }

    /// How far past the panel's padding the visible strip reaches.
    pub fn reach(&self, width: f32) -> f32 {
        (self.rise * width - PREVIEW_PAD).max(0.0)
    }

    fn node(&self, width: f32) -> Node {
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(-(self.size.y + GAP) * width),
            width: px(self.size.x * width),
            height: px(self.size.y * width),
            ..default()
        }
    }

    /// The frame turns all front objects together. A physical sleeve or a
    /// printed reverse never inherits the current face's combat badges.
    pub fn spawn(self, commands: &mut Commands, frame: Entity, width: f32) {
        let node = self.node(width);
        commands.entity(frame).with_child((
            node,
            MaterialNode(self.material),
            crate::flip::Side::Front,
            Visibility::Inherited,
            Pickable::IGNORE,
        ));
    }
}

/// A held print may use the hand's height because it stands beside the
/// finger. A choice drawer still owns its full width. Leave room on the
/// larger flank for the combat plate and the gap beside the drawer.
pub fn reading_space(window: Vec2, drawer: Option<Rect>, plate: bool) -> Vec2 {
    let width = drawer.map_or(window.x, |rect| {
        let flank = rect.min.x.max(window.x - rect.max.x);
        let ratio = if plate {
            crate::platemat::preview_quad(cardplate::KIND_FIGHT)[2].max(1.)
        } else {
            1.
        };
        ((flank - 18.) / ratio).max(190.)
    });
    Vec2::new(width, window.y + crate::hud::HAND_ZONE_H)
}

/// Fit the card together with the occupied rows, badge and any protection
/// border. Keep the requested print size whenever all of them fit.
pub fn fit(
    want: Vec2,
    window: Vec2,
    under: f32,
    rail: Option<&EdgeRail>,
    badge: bool,
    protected: bool,
) -> Vec2 {
    let border = if protected {
        crate::shellui::PREVIEW_TOP
    } else {
        0.0
    };
    let count = if badge { cardplate::BADGE_RISE } else { 0.0 };
    let top = rail.map_or(0.0, |rail| rail.rise).max(count).max(border);
    let full = want + Vec2::Y * (want.x * (top + border));
    let allowed = preview_with_footer_size(full, window, under);
    if top > 0.0 && full.y > 0.0 {
        want * (allowed.y / full.y)
    } else {
        allowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn even_a_full_rail_clears_the_print_and_its_largest_badge() {
        let rail = EdgeRail::new(cardrail::Strip::largest(), Handle::default(), true);
        let stop = cardplate::badge_quad_rect(crate::badgemat::PREVIEW)[0];
        assert!(rail.size.x + cardrail::MARK_GAP <= stop + 1e-5);
        let Val::Px(top) = rail.node(300.0).top else {
            panic!("absolute rail")
        };
        assert!(top + rail.size.y * 300.0 < 0.0);
        assert!((top + rail.reach(300.0) + PREVIEW_PAD).abs() < 1e-4);
    }

    #[test]
    fn short_rows_do_not_spend_the_room_of_an_empty_quad() {
        let strip = cardrail::Strip::new(1, None, [None, None]);
        let single = EdgeRail::new(strip, Handle::default(), false);
        let merged = EdgeRail::new(strip, Handle::default(), true);
        assert_eq!(single.size, merged.size);
        assert!(single.rise < single.size.y * 0.6);
        let want = Vec2::new(384.0, 384.0 * cardrail::CARD_TALL);
        let window = Vec2::new(1920.0, 1080.0);
        assert_eq!(fit(want, window, 30.0, Some(&single), true, false), want);
    }

    #[test]
    fn a_full_rail_and_footer_fit_short_landscape_windows() {
        let rail = EdgeRail::new(cardrail::Strip::largest(), Handle::default(), true);
        let want = Vec2::new(646.0, 646.0 * cardrail::CARD_TALL);
        for window in [Vec2::new(1280.0, 720.0), Vec2::new(960.0, 540.0)] {
            let art = fit(want, window, 32.0, Some(&rail), true, true);
            assert!((art.y / art.x - cardrail::CARD_TALL).abs() < 1e-5);
            let tall = art.y + (rail.rise + crate::shellui::PREVIEW_TOP) * art.x;
            assert!(tall + 32.0 + super::super::HAND_ZONE_H + 2.0 * PREVIEW_PAD < window.y);
        }
    }

    #[test]
    fn a_phone_reader_uses_the_hand_height_but_respects_the_choice_drawer() {
        let window = Vec2::new(1558., 720.);
        let want = Vec2::new(384., 384. * cardrail::CARD_TALL);
        let size = |area| fit(want, area, 88., None, false, false);
        let desktop = size(window);
        let hand = size(reading_space(window, None, false));
        assert!(hand.x > desktop.x * 1.35);
        assert!(hand.y + 88. + 2. * PREVIEW_PAD + crate::hud::TOP_CLEAR < window.y);
        let drawer = Rect::from_center_size(window * 0.5, Vec2::new(875., 330.));
        for plate in [true, false] {
            let print = size(reading_space(window, Some(drawer), plate));
            let extra = if plate {
                super::super::plate_reach(print.x)
            } else {
                0.
            };
            assert!(print.x + extra + 2. * PREVIEW_PAD + 18. < drawer.min.x);
        }
    }
}
