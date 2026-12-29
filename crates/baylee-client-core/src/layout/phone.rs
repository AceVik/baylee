//! A phone's table: the same seats round the same middle, laid out so that a
//! finger can hit what lies on it.
//!
//! A phone held sideways leaves the table about half the height a laptop
//! does, so a board is not given room it does not use. A row with nothing in
//! it folds to a strip, a board is only as wide as its fullest row asks, and
//! across a duel the opponent's is drawn smaller than one's own.

use super::{
    BATTLEFIELD_CARD_SCALE, CARD_GAP, CARD_SPAN, DUEL_POD_DEPTH, LaneKind, MULTIPLAYER_CARD_SCALE,
    Seat, SeatSlot, TableLayout, Vec2,
};

/// What is left of a row that holds nothing.
pub const FOLDED: f32 = 0.2;

/// How large an opponent's board is drawn against one's own in a duel.
const ACROSS: f32 = 0.85;

/// The table kept clear between the two boards of a duel: their printed
/// borders and a hair. No dial stands between them on a phone.
const GAP: f32 = 2.0 * crate::tabletop::MAT_MARGIN + 0.1;

/// How far my own board of a larger table stands from the middle: past the
/// smallest dial and the board's printed border. The ring keeps its place for
/// the others; the shot is of mine, and every unit between it and the dial
/// would be drawn off its cards.
const NEAR: f32 =
    crate::dial::DIAL_OUTER * crate::dial::MIN_SCALE + 0.1 + crate::tabletop::MAT_MARGIN;

/// The least and the most cells a board is laid for, in a duel and at a
/// larger table. The least fills the window's width beside cards as large as
/// its height lets them be; past the most a row fans or scrolls, so that its
/// cards stay large enough to be hit.
const DUEL_CELLS: (usize, usize) = (7, 12);
const CELLS: (usize, usize) = (8, 10);

/// Which of a board's rows hold something, in the order of [`LaneKind::ALL`].
pub type Rows = [bool; 3];

/// The share of a full row each row stands in. One empty row at most is
/// folded, the one between the creatures and the lands before the others: so
/// a board changes its depth when a third kind of card arrives and not with
/// every card.
#[must_use]
pub fn shares(rows: Rows) -> [f32; 3] {
    let mut shares = [1.0; 3];
    let middle = LaneKind::ALL
        .iter()
        .position(|lane| !matches!(lane, LaneKind::Creatures | LaneKind::Lands));
    let empty = middle
        .filter(|&at| !rows[at])
        .or_else(|| rows.iter().position(|held| !held));
    if let Some(at) = empty {
        shares[at] = FOLDED;
    }
    shares
}

impl SeatSlot {
    /// Folds this board's empty rows. Its edge towards the middle stays where
    /// it is, so what is saved is saved behind it.
    fn fold(&mut self, shares: [f32; 3]) {
        let saved = (3.0 - shares.iter().sum::<f32>()) * self.lane_height();
        self.rows = shares;
        self.half_extent.y -= saved * 0.5;
        self.center += self.forward() * (saved * 0.5);
    }
}

impl TableLayout {
    /// The ring as a phone draws it: `boards` says which rows of each seat
    /// hold something, in the seats' order, and `busiest` how many cells the
    /// fullest row of the table has.
    #[must_use]
    pub fn phone(seats: &[Seat], aspect: f32, boards: &[Rows], busiest: usize) -> Self {
        let duel = seats.len() <= 2;
        // Without the room a desktop's wide duel leaves over its cards.
        let mut table = Self::on_ring_with_duel_depth(seats, aspect, None, DUEL_POD_DEPTH);
        let ((least, most), card) = if duel {
            (DUEL_CELLS, BATTLEFIELD_CARD_SCALE)
        } else {
            (CELLS, MULTIPLAYER_CARD_SCALE)
        };
        let cells = busiest.clamp(least, most) as f32;
        let wide = cells * (CARD_SPAN + CARD_GAP) * card;
        for (index, slot) in table.slots.iter_mut().enumerate() {
            slot.fold(shares(boards.get(index).copied().unwrap_or([true; 3])));
            slot.half_extent.x = slot.half_extent.x.min(wide * 0.5);
            // The two boards of a duel come closer, and the far one is drawn
            // smaller; of a larger table only my own comes to the middle.
            let from = if duel {
                if !slot.is_local {
                    slot.scale = ACROSS;
                    slot.half_extent *= ACROSS;
                }
                GAP * 0.5
            } else if slot.is_local {
                NEAR
            } else {
                continue;
            };
            let out = slot.forward() * -(from + slot.half_extent.y);
            slot.center = Vec2::new(slot.center.x, out.y);
        }
        table
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::PlayerId;

    fn table(count: u8, rows: Rows, busiest: usize) -> TableLayout {
        let seats: Vec<Seat> = (0..count).map(|p| Seat::alone(PlayerId::new(p))).collect();
        let boards = vec![rows; seats.len()];
        TableLayout::phone(&seats, 2.0, &boards, busiest)
    }

    #[test]
    fn an_empty_row_folds_and_the_others_keep_their_height() {
        let full = table(2, [true; 3], 4);
        let two = table(2, [true, false, true], 4);
        let (full, two) = (full.local().unwrap(), two.local().unwrap());
        assert!(two.mat_depth() < full.mat_depth());
        assert!((two.lane_height() - full.lane_height()).abs() < 1e-3);
        assert!((two.battlefield_card_scale() - full.battlefield_card_scale()).abs() < 1e-3);
        // A land and a creature stand inside the board, in their order.
        let lands = two.lane_center(LaneKind::Lands).y;
        let creatures = two.lane_center(LaneKind::Creatures).y;
        assert!(creatures > lands);
        let half = two.lane_height() * 0.5;
        assert!(lands - half >= two.center.y - two.half_extent.y - 1e-3);
        assert!(creatures + half <= two.center.y + two.half_extent.y + 1e-3);
    }

    #[test]
    fn one_row_at_most_is_folded() {
        for bits in 0..8_u8 {
            let rows = [bits & 1 != 0, bits & 2 != 0, bits & 4 != 0];
            let folded = shares(rows).iter().filter(|s| **s < 1.0).count();
            assert_eq!(folded, usize::from(bits != 7), "{rows:?}");
            for (held, share) in rows.iter().zip(shares(rows)) {
                assert!(!held || share >= 1.0, "a row with cards is never folded");
            }
        }
    }

    #[test]
    fn my_board_is_the_larger_and_the_two_never_meet() {
        for rows in [[true; 3], [true, false, true], [false; 3]] {
            let table = table(2, rows, 4);
            let (mine, theirs) = (&table.slots[0], &table.slots[1]);
            assert!(mine.half_extent.y > theirs.half_extent.y);
            assert!(mine.center.y + mine.half_extent.y < theirs.center.y - theirs.half_extent.y);
        }
    }

    #[test]
    fn my_board_at_the_middle_meets_no_other() {
        for count in 3..=8 {
            let table = table(count, [true; 3], 10);
            let near = |slot: &SeatSlot| {
                let (sin, cos) = slot.facing.sin_cos();
                let (sin, cos, half) = (sin.abs(), cos.abs(), slot.half_extent);
                Vec2::new(cos * half.x + sin * half.y, sin * half.x + cos * half.y)
            };
            let mine = table.local().unwrap();
            for other in table.slots.iter().filter(|slot| !slot.is_local) {
                let apart = (mine.center - other.center).abs() - near(mine) - near(other);
                let tilted = (other.facing.sin() * other.facing.cos()).abs() > 0.01;
                assert!(tilted || apart.max_element() > 0.0, "{count}: {apart}");
            }
            assert!(crate::dial::free_radius(&table) >= crate::dial::DIAL_OUTER);
        }
    }

    #[test]
    fn a_board_of_few_cards_is_narrower_and_none_outgrows_ten() {
        let width = |busiest| table(4, [true; 3], busiest).local().unwrap().lane_width();
        assert!(width(4) < width(10));
        assert!((width(10) - width(30)).abs() < 1e-3);
    }
}
