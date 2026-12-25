//! What lies under a point of the table: the things by their own outlines,
//! not by rectangles that meet and leave gaps between them.

use super::plane::Tilt;
use super::{Area, Fit, MASTER, Place};

/// The strip of the picture the table's things lie in: its first row and its
/// height, in the master's pixels.
pub const STRIP: (f32, f32) = (1036.0, 500.0);

/// The outlines, one byte for each cell of the strip, row by row, with a bit
/// for each thing in it, in the order of [`Place::BACK_TO_FRONT`]. `cargo tools art
/// lobby-table` makes them from the layers in `art/baylee/lobby/table/`.
static CELLS: &[u8] = include_bytes!("things.cells");
/// A cell's side in the master's pixels, and how many there are.
const CELL: f32 = 4.0;
const ACROSS: i32 = 680;
const DOWN: i32 = 125;

/// How far beside a thing the pointer still means it, in cells: twelve of the
/// master's pixels.
const NEAR: i32 = 3;

/// The paper label at the hourglass, which is no part of its layer.
const LABEL: (Area, Tilt) = (
    Area::of(79.7, 90.8, 86.9, 95.9),
    Tilt {
        turn: -13.0,
        along_x: 0.0,
        along_y: 0.0,
    },
);

/// The things in this cell, a bit each.
fn cell(x: i32, y: i32) -> u8 {
    if (0..ACROSS).contains(&x) && (0..DOWN).contains(&y) {
        usize::try_from(y * ACROSS + x).map_or(0, |i| CELLS.get(i).copied().unwrap_or(0))
    } else {
        0
    }
}

/// The foremost of these things.
fn foremost(bits: u8) -> Option<Place> {
    let front = 7_u32.checked_sub(bits.leading_zeros())?;
    Place::BACK_TO_FRONT.get(front as usize).copied()
}

/// Whether a point lies in a tilted box; both in per cent of the master.
fn in_the_box((x, y): (f32, f32), (area, tilt): &(Area, Tilt)) -> bool {
    let (mx, my) = area.centre();
    let share = |v: f32, all: f32| v / 100.0 * all;
    let (dx, dy) = (share(x - mx, MASTER.0), share(y - my, MASTER.1));
    // Turns and shears keep the area, so this is the matrix's inverse.
    let [[xx, xy], [yx, yy]] = tilt.matrix();
    let (u, v) = (yy * dx - xy * dy, xx * dy - yx * dx);
    u.abs() <= share(area.width(), MASTER.0) * 0.5
        && v.abs() <= share(area.height(), MASTER.1) * 0.5
}

/// The thing at this point of the master, in per cent: the foremost whose
/// outline holds it, else the nearest a finger's breadth away, else the one
/// whose lantern, card or label is there.
#[must_use]
pub fn place_at(point: (f32, f32)) -> Option<Place> {
    let to_cell = |v: f32| {
        // Far outside is outside: the cast saturates.
        #[allow(clippy::cast_possible_truncation)]
        let cell = (v / CELL).floor() as i32;
        cell
    };
    let x = to_cell(point.0 / 100.0 * MASTER.0);
    let y = to_cell(point.1 / 100.0 * MASTER.1 - STRIP.0);
    if let Some(place) = foremost(cell(x, y)) {
        return Some(place);
    }
    let around = (-NEAR..=NEAR)
        .flat_map(|dy| (-NEAR..=NEAR).map(move |dx| (dx, dy)))
        .filter(|(dx, dy)| dx * dx + dy * dy <= NEAR * NEAR);
    let near = around
        .filter_map(|(dx, dy)| Some((dx * dx + dy * dy, foremost(cell(x + dx, y + dy))?)))
        .min_by_key(|(far, place)| {
            (
                *far,
                Place::BACK_TO_FRONT.iter().rev().position(|p| p == place),
            )
        });
    if let Some((_, place)) = near {
        return Some(place);
    }
    if in_the_box(point, &LABEL) {
        Some(Place::Tasks)
    } else {
        // The lantern and the folded card beside the deck box.
        Place::Play.boxes()[1..]
            .iter()
            .any(|area| area.holds(point))
            .then_some(Place::Play)
    }
}

impl Fit {
    /// The point of the master at this place of the window, per cent: the
    /// other way round of [`Fit::point`].
    #[must_use]
    pub fn on_the_picture(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (
            (x - self.master.x0) / self.master.width() * 100.0,
            (y - self.master.y0) / self.master.height() * 100.0,
        )
    }
}

#[cfg(test)]
mod tests;
