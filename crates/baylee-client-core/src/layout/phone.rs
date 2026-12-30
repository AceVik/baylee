//! A phone's table: the same seats round the same middle, laid out so that a
//! finger can hit what lies on it.
//!
//! A phone held sideways leaves the table about half the height a laptop
//! does, so a board is not given room it does not use. A row with nothing in
//! it folds to a strip, a board is only as wide as its fullest row asks, and
//! across a duel the opponent's is drawn smaller than one's own.

use super::{
    BATTLEFIELD_CARD_SCALE, CARD_GAP, CARD_SPAN, DUEL_POD_DEPTH, LaneKind, MULTIPLAYER_CARD_SCALE,
    PlayerId, Seat, SeatSlot, TableLayout, Vec2,
};

/// What is left of a row that holds nothing.
pub const FOLDED: f32 = 0.2;

/// How large an opponent's board is drawn against one's own in a duel.
const ACROSS: f32 = 0.85;

/// The table kept clear between the two boards of a duel, from the front of
/// the one's creatures to the front of the other's, less the step an attacker
/// takes out of each. Neither the dial nor a seat's own strip stands there on
/// a phone, whose bar and plates say what is written on them.
const GAP: f32 = 0.6;

/// How far my own board of a larger table stands from the middle: past the
/// smallest dial and the board's printed border. The ring keeps its place for
/// the others; the shot is of mine, and every unit between it and the dial
/// would be drawn off its cards.
const NEAR: f32 =
    crate::dial::DIAL_OUTER * crate::dial::MIN_SCALE + 0.1 + crate::tabletop::MAT_MARGIN;

/// How deep the strip is that a board has before its creatures, with nothing
/// on it on a phone.
pub const LEDGE: f32 = if super::LEDGE_IS_OUTER {
    0.0
} else {
    crate::tabletop::MAT_LEDGE
};

/// The least and the most cells a board is laid for, in a duel and at a
/// larger table. The least fills the window's width beside cards as large as
/// its height lets them be; past the most a row fans or scrolls, so that its
/// cards stay large enough to be hit.
const DUEL_CELLS: (usize, usize) = (6, 12);
const CELLS: (usize, usize) = (6, 10);

/// How many cells a board is laid for whose fullest row has `busiest`: two at
/// a time, so that the cards change their size with every other card at most.
fn cells(busiest: usize, (least, most): (usize, usize)) -> f32 {
    busiest.clamp(least, most).next_multiple_of(2) as f32
}

/// Which of a board's rows hold something, in the order of [`LaneKind::ALL`].
pub type Rows = [bool; 3];

/// The share of a full row each row stands in: an empty one is folded, so
/// that the cards have its room. A board changes its depth when a kind of
/// card arrives that it had none of, and not with every card. A board of
/// nothing is laid as one with lands is.
#[must_use]
pub fn shares(rows: Rows) -> [f32; 3] {
    let bare = rows == [false; 3];
    let mut shares = [FOLDED; 3];
    for (at, lane) in LaneKind::ALL.iter().enumerate() {
        if rows[at] || (bare && *lane == LaneKind::Lands) {
            shares[at] = 1.0;
        }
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
        let (range, card) = if duel {
            (DUEL_CELLS, BATTLEFIELD_CARD_SCALE)
        } else {
            (CELLS, MULTIPLAYER_CARD_SCALE)
        };
        let wide = cells(busiest, range) * (CARD_SPAN + CARD_GAP) * card;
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
                GAP * 0.5 - LEDGE * slot.scale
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

    /// A larger table while my board and one other matter, as in a fight:
    /// the duel of the two, everybody else off the felt. `None` where that
    /// seat is not another one of this table.
    #[must_use]
    pub fn phone_pair(
        seats: &[Seat],
        across: PlayerId,
        aspect: f32,
        boards: &[Rows],
        busiest: usize,
    ) -> Option<Self> {
        let at = seats.iter().position(|seat| seat.player == across)?;
        if at == 0 {
            return None;
        }
        let rows = |seat: usize| boards.get(seat).copied().unwrap_or([true; 3]);
        // Everybody for themselves: the two fight, whatever the sides are.
        let two = [seats[0], seats[at]].map(|seat| Seat::alone(seat.player));
        let duel = Self::phone(&two, aspect, &[rows(0), rows(at)], busiest);
        let park = super::arrangement::park_the_rest;
        Some(park(seats, aspect, &[0, at], &duel))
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
    fn empty_rows_fold_and_none_with_cards_does() {
        for bits in 0..8_u8 {
            let rows = [bits & 1 != 0, bits & 2 != 0, bits & 4 != 0];
            let full = shares(rows).iter().filter(|s| **s >= 1.0).count();
            assert_eq!(full, bits.count_ones().max(1) as usize, "{rows:?}");
            for (held, share) in rows.iter().zip(shares(rows)) {
                assert!(!held || share >= 1.0, "a row with cards is never folded");
            }
        }
    }

    /// The cards change their size with every other card at most, and never
    /// stand smaller for a row that ends short of the next step.
    #[test]
    fn a_board_grows_two_cells_at_a_time() {
        let steps: Vec<f32> = (0..14).map(|busiest| cells(busiest, DUEL_CELLS)).collect();
        assert!(steps.windows(2).all(|two| two[0] <= two[1]));
        for (busiest, cells) in steps.iter().enumerate() {
            assert!(*cells >= (busiest as f32).min(12.0));
        }
        let changes = steps.windows(2).filter(|two| two[0] < two[1]).count();
        assert_eq!(changes, 3);
    }

    #[test]
    fn my_board_is_the_larger_and_the_two_never_meet() {
        for rows in [[true; 3], [true, false, true], [false; 3]] {
            let table = table(2, rows, 4);
            let (mine, theirs) = (&table.slots[0], &table.slots[1]);
            assert!(mine.half_extent.y > theirs.half_extent.y);
            // An attacker of each steps out of its row, and still no card of
            // the two meets. A folded row has none.
            let high = |slot: &SeatSlot| {
                let at = LaneKind::ALL.iter().position(|l| *l == LaneKind::Creatures);
                slot.lane_height() * slot.rows[at.unwrap()]
            };
            let reach = f32::midpoint(high(mine), high(theirs));
            let apart =
                theirs.lane_center(LaneKind::Creatures).y - mine.lane_center(LaneKind::Creatures).y;
            assert!(apart - reach > GAP - 1e-3, "{rows:?}: {apart} for {reach}");
        }
    }

    /// A fight at a larger table is laid as the duel of the two, card for
    /// card, and the seats keep their places in the list.
    #[test]
    fn a_fight_at_a_larger_table_is_the_duel_of_the_two() {
        let seats: Vec<Seat> = (0..4).map(|p| Seat::alone(PlayerId::new(p))).collect();
        let rows = [
            [true; 3],
            [true, false, true],
            [true; 3],
            [true, false, true],
        ];
        let across = PlayerId::new(2);
        let pair = TableLayout::phone_pair(&seats, across, 2.0, &rows, 9).unwrap();
        let duel = TableLayout::phone(&[seats[0], seats[2]], 2.0, &[rows[0], rows[2]], 9);
        assert_eq!(pair.slots.len(), 4);
        for (laid, alone) in [(0, 0), (2, 1)] {
            let (laid, alone) = (&pair.slots[laid], &duel.slots[alone]);
            assert_eq!(laid.player, alone.player);
            assert_eq!(laid.center, alone.center);
            assert_eq!(laid.half_extent, alone.half_extent);
            assert_eq!((laid.scale, laid.rows), (alone.scale, alone.rows));
            assert!(!laid.parked);
        }
        assert!(pair.slots[1].parked && pair.slots[3].parked);
        assert!(
            pair.local()
                .is_some_and(|slot| slot.player == PlayerId::new(0))
        );
        let me = PlayerId::new(0);
        assert_eq!(TableLayout::phone_pair(&seats, me, 2.0, &rows, 9), None);
        let gone = PlayerId::new(7);
        assert_eq!(TableLayout::phone_pair(&seats, gone, 2.0, &rows, 9), None);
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
