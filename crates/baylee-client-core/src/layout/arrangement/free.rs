//! The free table (the owner, 16.12.2026: *"a table mode, 'Free' so to
//! speak: the entire battlefield of each individual player can be freely
//! resized, moved and rotated"*).
//!
//! Every board starts where the ring lays it, so the first switch changes
//! nothing; the player then carries each board — its mat, its rows, its
//! piles and its ledge, as one rigid piece — somewhere else, turned by any
//! angle and drawn larger or smaller. What the player did is a [`Placed`]
//! per board, kept on this device by the number of seats and each seat's
//! place counted from mine in turn order ([`FreeBoards`]), and laid over the
//! ring by [`lay`]. Nothing here reads a view: the placements are the
//! player's own settings, the base is the roster's ring, so hidden
//! information is as unrepresentable as in every other arm.
//!
//! A [`Placed`] is a **similarity about the board's footprint centre**
//! (ground and piles together, `SeatSlot::footprint_center`): moved by a
//! share of the table, turned, scaled. A slot carries all three through
//! the fields every reader already draws from — `center`, `facing`,
//! `scale` and `half_extent` — so the rows, the piles, the ledge and its
//! plate, a fan and every card on the board follow without knowing the
//! free table exists (`a_placed_board_is_carried_rigidly`).

use super::super::{SeatSlot, TableLayout};
use glam::Vec2;

/// The most seats a table has, and so the most boards one count keeps.
pub const MAX_SEATS: usize = 8;

/// The smallest a board is drawn, against the ring's: half, which is still
/// larger than a Turntable side mat at eight seats (0.33), the smallest
/// board this client has drawn and measured legible.
pub const MIN_SCALE: f32 = 0.5;

/// The largest: twice the ring's, which at three seats and more is a
/// duel's board drawn larger than a duel draws it; past that a board is a
/// close-up, and the table's own close-up (`inspect_table`) is that.
pub const MAX_SCALE: f32 = 2.0;

/// The step a turn snaps to while the modifier is held: 15°, so the four
/// square turns and the six turns of a hexagonal table are all on it.
pub const SNAP: f32 = core::f32::consts::PI / 12.0;

/// How far one board lies over another it overlaps: above the highest
/// thing that stands on the ground of a board drawn at [`MAX_SCALE`] (a
/// chosen card, `CARD_LIFT + SELECTED_LIFT`, twice), so the upper board's
/// mat and cards are drawn over the lower one's and never through them.
/// A flier keeps its own height above its own board.
pub const RAISE: f32 = 0.25;

/// A share of the table's width or depth, as a [`Placed`] keeps it: a
/// hundred-thousandth, a hundredth of a pixel on the widest table drawn.
const SHIFT_UNIT: f32 = 1e-5;
/// A turn, in hundredths of a degree.
const TURN_UNIT: f32 = core::f32::consts::PI / 18_000.0;
/// A turn's half range in its units: half a turn.
const HALF_TURN: i32 = 18_000;
/// A scale, in thousandths.
const SCALE_UNIT: f32 = 1e-3;

/// What the player did to one board: moved, turned and sized, about its
/// footprint centre, against where the ring lays it.
///
/// Kept in whole numbers so the device's settings stay `Eq` and read back
/// exactly what was written: the shift in hundred-thousandths of the
/// table's width and depth (the ring as the window lays it, so a board
/// keeps its place on the table when the window changes shape), the turn in
/// hundredths of a degree counter-clockwise seen from above, the scale in
/// thousandths. A file that holds anything else for a field reads that
/// field as untouched ([`FreeBoards`]'s reader).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Placed {
    /// Across the table, in hundred-thousandths of its width.
    pub x: i32,
    /// Up the table (away from me), in hundred-thousandths of its depth.
    pub y: i32,
    /// Counter-clockwise, in hundredths of a degree.
    pub turn: i32,
    /// In thousandths of the ring's size.
    pub scale: i32,
    /// Which board lies over which where two overlap: the last one the
    /// player took hold of is the highest. Untouched boards are 0.
    pub rank: u8,
}

impl Default for Placed {
    fn default() -> Self {
        Self::UNTOUCHED
    }
}

impl Placed {
    /// A board where the ring lays it.
    pub const UNTOUCHED: Self = Self {
        x: 0,
        y: 0,
        turn: 0,
        scale: 1000,
        rank: 0,
    };

    /// A placement from its three measures, each held to its range: the
    /// turn to one turn round, the scale to [`MIN_SCALE`]–[`MAX_SCALE`].
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // rounded and bounded first
    pub fn new(shift: Vec2, turn: f32, scale: f32, rank: u8) -> Self {
        let whole = |v: f32| {
            if v.is_finite() {
                v.round().clamp(-1e9, 1e9) as i32
            } else {
                0
            }
        };
        Self {
            x: whole(shift.x / SHIFT_UNIT),
            y: whole(shift.y / SHIFT_UNIT),
            turn: wrap(whole(turn / TURN_UNIT)),
            scale: whole(scale.clamp(MIN_SCALE, MAX_SCALE) / SCALE_UNIT),
            rank,
        }
    }

    /// How far the board is moved, as a share of the table's width (`x`)
    /// and depth (`y`).
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // hundred-thousandths, far inside f32
    pub fn shift(self) -> Vec2 {
        Vec2::new(self.x as f32, self.y as f32) * SHIFT_UNIT
    }

    /// How far it is turned, counter-clockwise seen from above, in radians.
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // hundredths of a degree
    pub fn turn(self) -> f32 {
        wrap(self.turn) as f32 * TURN_UNIT
    }

    /// How large it is drawn against the ring's board.
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // thousandths
    pub fn scale(self) -> f32 {
        (self.scale as f32 * SCALE_UNIT).clamp(MIN_SCALE, MAX_SCALE)
    }

    /// Whether the board stands where the ring lays it, whatever its rank.
    #[must_use]
    pub fn untouched(self) -> bool {
        self.x == 0 && self.y == 0 && wrap(self.turn) == 0 && self.scale == 1000
    }

    /// The ring's slot `base` carried by this placement on a table whose
    /// ground is `felt` (the ring's extent): its footprint centre moved by
    /// the shift and kept inside `felt`, the board turned and sized about
    /// it. Untouched, the slot itself, bit for bit.
    #[must_use]
    pub fn carry(self, base: &SeatSlot, felt: (Vec2, Vec2)) -> SeatSlot {
        if self.untouched() {
            return *base;
        }
        let (lo, hi) = felt;
        let size = (hi - lo).max(Vec2::splat(1e-3));
        let middle = (base.footprint_center() + self.shift() * size).clamp(lo, hi);
        let turn = self.turn();
        let facing = if turn == 0.0 {
            base.facing
        } else {
            (base.facing - turn).rem_euclid(core::f32::consts::TAU)
        };
        let scale = base.scale * self.scale();
        let side = Vec2::new(facing.cos(), -facing.sin());
        SeatSlot {
            center: middle - side * (base.reclaimed * 0.5 * scale),
            facing,
            half_extent: base.half_extent * self.scale(),
            scale,
            ..*base
        }
    }
}

/// A turn in hundredths of a degree, brought into `(-180°, 180°]`.
const fn wrap(turn: i32) -> i32 {
    let t = turn.rem_euclid(2 * HALF_TURN);
    if t > HALF_TURN { t - 2 * HALF_TURN } else { t }
}

/// One seat count's placements, by each seat's place counted from mine
/// (`SeatSlot::ring_index`: 0 is mine, then turn order).
pub type Boards = [Option<Placed>; MAX_SEATS];

/// The ring `base` with every board carried as `boards` places it: what a
/// free table is laid as. `base` is the ring as the client lays it (the
/// live ring at play, its command strips given back), and its extent is the
/// felt every board's footprint centre stays on — so a board is never
/// lost off the table, and the camera, which frames that same ring, frames
/// every board's middle.
#[must_use]
pub fn lay(base: &TableLayout, boards: &Boards) -> TableLayout {
    let mut out = base.clone();
    let Some(felt) = base.extent() else {
        return out;
    };
    for slot in &mut out.slots {
        if let Some(placed) = boards.get(slot.ring_index).copied().flatten() {
            *slot = placed.carry(slot, felt);
        }
    }
    out
}

/// A board's whole footprint — ground and piles — as four table points
/// round it: its own near-left, near-right, far-right, far-left, "far"
/// being toward the middle of the table (its forward, where its creatures
/// are).
#[must_use]
pub fn outline(slot: &SeatSlot) -> [Vec2; 4] {
    let half = slot.footprint();
    let middle = slot.footprint_center();
    let side = Vec2::new(slot.facing.cos(), -slot.facing.sin());
    let away = slot.forward();
    let at = |a: f32, b: f32| middle + side * a + away * b;
    [
        at(-half.x, -half.y),
        at(half.x, -half.y),
        at(half.x, half.y),
        at(-half.x, half.y),
    ]
}

/// Whether `point` lies on the board's footprint, whichever way it is
/// turned and however large it is drawn.
#[must_use]
pub fn holds(slot: &SeatSlot, point: Vec2) -> bool {
    let half = slot.footprint();
    let off = point - slot.footprint_center();
    let side = Vec2::new(slot.facing.cos(), -slot.facing.sin());
    off.dot(side).abs() <= half.x && off.dot(slot.forward()).abs() <= half.y
}

/// Whether two boards' footprints meet: the separating-axis test of two
/// turned rectangles.
#[must_use]
pub fn overlap(a: &SeatSlot, b: &SeatSlot) -> bool {
    let (pa, pb) = (outline(a), outline(b));
    let axes = [pa[1] - pa[0], pa[3] - pa[0], pb[1] - pb[0], pb[3] - pb[0]];
    let span = |points: &[Vec2; 4], axis: Vec2| {
        points
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p.dot(axis)), hi.max(p.dot(axis)))
            })
    };
    !axes.iter().any(|&axis| {
        let (a0, a1) = span(&pa, axis);
        let (b0, b1) = span(&pb, axis);
        a1 <= b0 || b1 <= a0
    })
}

/// The order the boards lie in, lowest first: by rank, a seat's place
/// breaking a tie. Indices into `layout.slots`.
#[must_use]
pub fn stacking(layout: &TableLayout, boards: &Boards) -> Vec<usize> {
    let rank = |i: usize| {
        layout
            .slots
            .get(i)
            .and_then(|slot| boards.get(slot.ring_index).copied().flatten())
            .map_or(0, |p| p.rank)
    };
    let mut order: Vec<usize> = (0..layout.slots.len()).collect();
    order.sort_by_key(|&i| (rank(i), layout.slots[i].ring_index));
    order
}

/// How high each board lies over the table, by `layout.slots`' order: a
/// board that overlaps one below it lies a [`RAISE`] over the highest of
/// those, and a board that overlaps nothing lies on the felt. So boards
/// the player keeps apart are drawn exactly as the ring draws them, and
/// where two meet, the one the player took last is drawn on top and is the
/// one the pointer finds.
#[must_use]
pub fn raises(layout: &TableLayout, boards: &Boards) -> Vec<f32> {
    let mut out = vec![0.0_f32; layout.slots.len()];
    let order = stacking(layout, boards);
    for (k, &i) in order.iter().enumerate() {
        if layout.slots[i].parked {
            continue;
        }
        let under = order[..k]
            .iter()
            .filter(|&&j| !layout.slots[j].parked && overlap(&layout.slots[i], &layout.slots[j]))
            .map(|&j| out[j] + RAISE)
            .fold(0.0_f32, f32::max);
        out[i] = under;
    }
    out
}

/// `boards` with the board at `ring_index` taken to the top of the stack,
/// the others' ranks closed up below it (1, 2, …) in their order. A board
/// with no placement yet gets an untouched one, so its rank is kept.
pub fn to_top(boards: &mut Boards, ring_index: usize) {
    if ring_index >= MAX_SEATS {
        return;
    }
    let mut ranked: Vec<usize> = (0..MAX_SEATS)
        .filter(|&i| i != ring_index && boards[i].is_some_and(|p| p.rank > 0))
        .collect();
    ranked.sort_by_key(|&i| boards[i].map_or(0, |p| p.rank));
    let mut next = 1_u8;
    for i in ranked {
        if let Some(p) = boards[i].as_mut() {
            p.rank = next;
            next = next.saturating_add(1);
        }
    }
    boards[ring_index].get_or_insert(Placed::UNTOUCHED).rank = next;
}

/// What the pointer took a board by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grip {
    /// Its body: the board moves with the pointer.
    Move,
    /// A corner: the board grows and shrinks about its middle.
    Scale,
    /// The knob: the board turns about its middle.
    Turn,
}

/// A board held by the pointer: what it was when taken, and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold {
    /// The board's place counted from mine (`SeatSlot::ring_index`).
    pub board: usize,
    /// What it was taken by.
    pub grip: Grip,
    /// Its placement when it was taken.
    pub from: Placed,
    /// Where on the table the pointer took it.
    pub at: Vec2,
    /// Its footprint centre when it was taken: what it turns and grows
    /// about.
    pub pivot: Vec2,
}

impl Hold {
    /// The placement the pointer at `now` (a table point) asks for: the
    /// body moved by the pointer's travel and kept on `felt`; a corner's
    /// distance from the middle against the distance it was taken at; the
    /// knob's bearing from the middle against its bearing when taken, and
    /// with `snap` the board's own facing on a [`SNAP`] step. `base` is the
    /// ring's slot for this board.
    #[must_use]
    pub fn to(&self, base: &SeatSlot, felt: (Vec2, Vec2), now: Vec2, snap: bool) -> Placed {
        let from = self.from;
        match self.grip {
            Grip::Move => {
                let (lo, hi) = felt;
                let size = (hi - lo).max(Vec2::splat(1e-3));
                let middle = (self.pivot + (now - self.at)).clamp(lo, hi);
                Placed::new(
                    (middle - base.footprint_center()) / size,
                    from.turn(),
                    from.scale(),
                    from.rank,
                )
            }
            Grip::Scale => {
                let was = (self.at - self.pivot).length();
                let is = (now - self.pivot).length();
                let scale = if was > 1e-3 {
                    from.scale() * is / was
                } else {
                    from.scale()
                };
                Placed::new(from.shift(), from.turn(), scale, from.rank)
            }
            Grip::Turn => {
                let bearing = |p: Vec2| {
                    let d = p - self.pivot;
                    d.y.atan2(d.x)
                };
                let mut turn = from.turn() + bearing(now) - bearing(self.at);
                if snap {
                    let facing = base.facing - turn;
                    turn = base.facing - (facing / SNAP).round() * SNAP;
                }
                Placed::new(from.shift(), turn, from.scale(), from.rank)
            }
        }
    }
}

/// Every seat count's placements on this device, two seats to
/// [`MAX_SEATS`] (`ClientSettings::table.free`): a fixed array, so the
/// table settings stay `Copy`, written as a sparse map of maps
/// (`{"4":{"1":{"x":-1200,"y":300,"turn":4500,"scale":1250,"rank":1}}}`).
///
/// Read leniently, as every table setting is: a count outside two to eight,
/// a seat past the count, or an entry that is not a placement is dropped,
/// never the file, and a file from before the free table reads with every
/// board untouched (`a_file_from_before_the_free_table_still_loads`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FreeBoards([Boards; MAX_SEATS - 1]);

impl FreeBoards {
    /// The fewest seats a table has.
    pub const FIRST: usize = 2;

    /// The placements for a table of `seats`; every board untouched for a
    /// count outside two to eight.
    #[must_use]
    pub fn at(&self, seats: usize) -> Boards {
        seats
            .checked_sub(Self::FIRST)
            .and_then(|i| self.0.get(i).copied())
            .unwrap_or_default()
    }

    /// Keeps `boards` for a table of `seats`, a placement past the count
    /// dropped and an untouched one with no rank forgotten. A count
    /// outside two to eight keeps nothing.
    pub fn set(&mut self, seats: usize, boards: &Boards) {
        let Some(cell) = seats
            .checked_sub(Self::FIRST)
            .and_then(|i| self.0.get_mut(i))
        else {
            return;
        };
        for (i, (kept, given)) in cell.iter_mut().zip(boards).enumerate() {
            *kept = given.filter(|p| i < seats && (!p.untouched() || p.rank > 0));
        }
    }

    /// Every count with a board placed, fewest seats first.
    pub fn iter(&self) -> impl Iterator<Item = (usize, &Boards)> + '_ {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, b)| b.iter().any(Option::is_some))
            .map(|(i, b)| (i + Self::FIRST, b))
    }
}

impl serde::Serialize for FreeBoards {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(self.iter().count()))?;
        for (seats, boards) in self.iter() {
            let placed: std::collections::BTreeMap<String, Placed> = boards
                .iter()
                .enumerate()
                .filter_map(|(i, p)| p.map(|p| (i.to_string(), p)))
                .collect();
            map.serialize_entry(&seats.to_string(), &placed)?;
        }
        map.end()
    }
}

impl<'de> serde::Deserialize<'de> for FreeBoards {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Read whole first, so a malformed value is dropped without leaving
        // the reader halfway through it.
        let raw = serde_json::Value::deserialize(deserializer)?;
        let mut out = Self::default();
        let serde_json::Value::Object(raw) = raw else {
            return Ok(out);
        };
        for (count, boards) in raw {
            let (Ok(seats), serde_json::Value::Object(boards)) = (count.parse::<usize>(), boards)
            else {
                continue;
            };
            let mut kept = out.at(seats);
            for (index, placed) in boards {
                let (Ok(index), Ok(placed)) = (
                    index.parse::<usize>(),
                    serde_json::from_value::<Placed>(placed),
                ) else {
                    continue;
                };
                if let Some(cell) = kept.get_mut(index) {
                    *cell = Some(placed);
                }
            }
            out.set(seats, &kept);
        }
        Ok(out)
    }
}

#[cfg(test)]
#[path = "free_tests.rs"]
mod tests;
