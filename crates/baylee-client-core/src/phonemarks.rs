//! What lies on a card of a phone's table, grown until it is read there.
//!
//! A phone draws a card some fifty points wide, and the plate and the strip
//! are measured in shares of the card: a plate's figures came out four points
//! high. There both grow on the glass, on their own card: the plate from its
//! foot over the printed box, the strip from the art's foot over the art. The
//! name and the cost stay clear. A desk's table never asks here.

use crate::cardplate::{PLATE_CAP, PLATE_SHADE, PLATE_W, plate_quad};
use crate::cardrail::{CARD_TALL, MARK, PRINTED_BORDER, SHADOW_MARGIN, quad_rect, strip_bottom};

/// How tall a plate's figures stand on a phone at the least, in the
/// interface's pixels: nine points, as fifteen-point type has them.
pub const FIGURE_PX: f32 = 11.0;

/// How tall a strip's marks and its chip stand there.
pub const MARK_PX: f32 = 14.0;

/// How far down its card the name reaches, which nothing here covers.
pub const NAME: f32 = 0.14;

/// The quad of a plate whose body is `body` (`cardplate::plate_rect`), grown
/// for a card one width of which is drawn `card_px` long, and by how much.
#[must_use]
pub fn plate(body: [f32; 4], tapped: bool, card_px: f32) -> ([f32; 4], f32) {
    let [x0, y0, x1, y1] = body;
    let (width, height) = (x1 - x0, y1 - y0);
    // Upright under a tapped card it has that card's whole length; on a card
    // it ends with it, or where the next one begins.
    let right = if tapped { x1 } else { x1.min(1.0) };
    let most = if tapped {
        CARD_TALL
    } else {
        right - PRINTED_BORDER
    } / width;
    let grow = (FIGURE_PX / (PLATE_CAP * card_px.max(1.0))).clamp(1.0, most.max(1.0));
    if grow <= 1.0 {
        return (plate_quad(body), 1.0);
    }
    // No lower than the untapped cards beside it stand.
    let foot = if tapped {
        height.mul_add(grow, y0).min(CARD_TALL)
    } else {
        CARD_TALL - PRINTED_BORDER * 0.5
    };
    let [before, above, after, below] = PLATE_SHADE.map(|shade| shade * grow);
    let quad = [
        PLATE_W.mul_add(-grow, right) - before,
        height.mul_add(-grow, foot) - above,
        right + after,
        foot + below,
    ];
    (quad, grow)
}

/// The quad of a strip whose body is `rect` (`cardrail::Strip::rect`), grown
/// likewise: as wide as its card at the most, and never up to the name.
/// `turned` about the strip's own middle, where its marks stay, the quad lies
/// to the other side of them.
#[must_use]
pub fn strip(rect: [f32; 4], card_px: f32, turned: bool) -> ([f32; 4], f32) {
    let [x0, y0, x1, y1] = quad_rect();
    let wide = (1.0 - x0) / (rect[2] + SHADOW_MARGIN - x0);
    let tall = (strip_bottom() - NAME) / (rect[3] - rect[1] + SHADOW_MARGIN);
    let grow = (MARK_PX / (MARK * card_px.max(1.0))).clamp(1.0, wide.min(tall).max(1.0));
    let quad = [
        x0,
        (y1 - y0).mul_add(-grow, y1),
        (x1 - x0).mul_add(grow, x0),
        y1,
    ];
    if !turned {
        return (quad, grow);
    }
    // Twice the middle of the marks as they lie grown, on each axis.
    let across = (rect[0] + rect[2] - 2.0 * x0).mul_add(grow, 2.0 * x0);
    let down = (rect[1] + rect[3] - 2.0 * y1).mul_add(grow, 2.0 * y1);
    let quad = [
        across - quad[2],
        down - quad[3],
        across - quad[0],
        down - quad[1],
    ];
    (quad, grow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cardplate::{KIND_FIGHT, PlateRoom, plate_rect};
    use crate::cardrail::Strip;

    #[test]
    fn the_numbers_are_read_on_a_card_of_fifty_points() {
        for (tapped, right) in [(false, f32::INFINITY), (false, 1.02), (true, f32::INFINITY)] {
            let room = PlateRoom {
                right,
                ..PlateRoom::OPEN
            };
            let (body, _) = plate_rect(KIND_FIGHT, tapped, room, None).unwrap();
            for card_px in [55.0, 62.0, 80.0] {
                let ([x0, y0, x1, y1], grow) = plate(body, tapped, card_px);
                assert!(PLATE_CAP * grow * card_px >= FIGURE_PX - 0.01, "{card_px}");
                // On its own card, and clear of its name.
                assert!(y0 > NAME && y1 <= CARD_TALL + PLATE_SHADE[3] * grow + 1e-4);
                if !tapped {
                    assert!(x0 >= 0.0 && x1 <= 1.0 + PLATE_SHADE[2] * grow + 1e-4);
                }
            }
        }
    }

    #[test]
    fn a_large_card_keeps_its_plate_where_it_is() {
        let (body, _) = plate_rect(KIND_FIGHT, false, PlateRoom::OPEN, None).unwrap();
        assert_eq!(plate(body, false, 400.0), (plate_quad(body), 1.0));
        let rect = Strip::largest().rect();
        assert_eq!(strip(rect, 400.0, false), (quad_rect(), 1.0));
    }

    #[test]
    fn a_strip_grows_on_its_own_card_and_never_over_the_name() {
        let small = [0.025, 0.65, 0.20, strip_bottom()];
        for rect in [small, Strip::largest().rect()] {
            let ([x0, _, _, y1], grow) = strip(rect, 55.0, false);
            let end = (rect[2] + SHADOW_MARGIN - x0).mul_add(grow, x0);
            let top = (rect[3] - rect[1] + SHADOW_MARGIN).mul_add(-grow, y1);
            assert!(end <= 1.0 + 1e-4 || grow <= 1.0, "{end}");
            assert!(top >= NAME - 1e-4 || grow <= 1.0, "{top}");
        }
        assert!(MARK * strip(small, 55.0, false).1 * 55.0 >= MARK_PX - 0.01);
    }

    /// Across the table a strip is turned to be read, and its marks stay on
    /// the same place of the card.
    #[test]
    fn a_turned_strip_keeps_its_marks_where_they_lie() {
        let rect = [0.025, 0.65, 0.20, strip_bottom()];
        let (lies, grow) = strip(rect, 55.0, false);
        let (turned, same) = strip(rect, 55.0, true);
        assert!((grow - same).abs() < 1e-6);
        // Where the marks lie in the quad, and in the quad turned round.
        let marks = |at: usize, from: usize| (rect[at] - quad_rect()[from]) * grow;
        for (low, from, back) in [(0, 0, 2), (1, 3, 1)] {
            let first = lies[from] + marks(low, from);
            let last = turned[back] - marks(low + 2, from);
            assert!((first - last).abs() < 1e-4, "{first} {last}");
        }
    }
}
