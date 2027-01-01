//! The ring the roll for the first turn stands in.
//!
//! Everybody's die lies on the line from the turn dial to its thrower's
//! board, and all of them equally far from the dial's middle, measured on the
//! table: the ring is seen as the dial's own rim is. It is as close round the
//! dial as the name plates and what is written under the dice allow.

use baylee_client_core::{dial::DIAL_OUTER, layout::TableLayout};
use baylee_core::ids::PlayerId;
use bevy::prelude::*;

use super::spot::{Floor, Need, shared};
use crate::{Duel, table::Lens};

/// How much farther out each ring is that is tried, in table units.
const STEP: f32 = 0.08;
/// How far from the dial's rim it still stands round the dial. Only where
/// there is no room within that does it lie farther out.
const NEAR: f32 = 5.0;
/// What the next of [`TRIED`] costs, in table units farther out.
const TRIAL: f32 = 0.3;
/// Between the dial's rim and the dice.
const OFF: f32 = 0.1;
/// Between one player's dice and the next.
const AIR: f32 = 4.0;

/// What the dice may lie over. Never a name plate, a card or an answer.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Over {
    Felt,
    /// The phase tracks, which last a whole game and the roll three seconds.
    Tracks,
    /// And what is written under them over the dial's rim.
    Rim,
}

/// How much smaller the dice may be drawn and what they may lie over, in the
/// order tried.
const TRIED: [(f32, Over); 16] = [
    (1.0, Over::Felt),
    (0.92, Over::Felt),
    (0.85, Over::Felt),
    (1.0, Over::Tracks),
    (0.92, Over::Tracks),
    (0.85, Over::Tracks),
    (0.78, Over::Tracks),
    (0.7, Over::Tracks),
    (0.85, Over::Rim),
    (0.78, Over::Rim),
    (0.7, Over::Rim),
    (0.65, Over::Rim),
    (0.6, Over::Rim),
    (0.56, Over::Rim),
    (0.53, Over::Rim),
    (0.5, Over::Rim),
];

/// The way from the dial to the middle of `players`' boards.
pub(super) fn towards(layout: &TableLayout, players: &[PlayerId]) -> Option<Vec2> {
    let mut seats = players
        .iter()
        .filter_map(|player| layout.slot(*player))
        .map(|slot| slot.footprint_center().normalize_or_zero());
    let first = seats.next()?;
    // Partners across from each other have no side of their own.
    let middle = seats.fold(first, |sum, seat| sum + seat);
    let way = middle.try_normalize().unwrap_or(first);
    (way != Vec2::ZERO).then_some(way)
}

/// One player's die on the ring.
pub(super) struct Seat {
    /// The way to it from the middle of the table.
    pub way: Vec2,
    /// What it takes up with what is written under it while it rolls and when
    /// it has lost, and with the most that may be written there. Told of
    /// everybody, or the ring would give away who begins.
    pub needs: [Need; 2],
}

/// Where one of them lies on the screen, and how far beside its middle the
/// words of each of its [`Seat::needs`] stand.
pub(super) struct Place {
    pub at: Vec2,
    pub aside: [Vec2; 2],
}

pub(super) struct Ring<'a> {
    pub lens: &'a Lens,
    /// How far from the middle of the table the dial reaches, nothing where
    /// there is none.
    pub rim: f32,
    pub seats: &'a [Seat],
}

/// How far the turn dial reaches on `duel`'s table.
pub(super) fn rim(duel: &Duel) -> f32 {
    if crate::dial::stands(duel) {
        DIAL_OUTER * crate::dial::settled_scale(duel) + OFF
    } else {
        0.0
    }
}

impl Ring<'_> {
    /// Where the dice lie on the screen, and how large they are there: dice
    /// `radius` in size, smaller where they find no room. `None` where a
    /// sheet or cards lie in the way at any size.
    pub(super) fn places(&self, floor: &Floor, radius: f32) -> Option<(Vec<Place>, f32)> {
        let dial: Vec<Vec2> = (0..64)
            .filter_map(|n| {
                let turn = std::f32::consts::TAU * n as f32 / 64.0;
                self.lens.project(Vec2::from_angle(turn) * self.rim)
            })
            .collect();
        let near = (NEAR / STEP) as i32;
        // A smaller ring of smaller dice is read at one glance, a wide one of
        // large dice lies half off the table: each farther step costs as much
        // as a little of the size. Out of the window long before the last.
        let found = TRIED.into_iter().enumerate().filter_map(|(tried, it)| {
            let (smaller, over) = it;
            let radius = radius * smaller;
            (0..near).find_map(|step| {
                let out = STEP.mul_add(step as f32, self.rim);
                let places = self.at(floor, &dial, (out, radius), over)?;
                Some((
                    STEP.mul_add(step as f32, TRIAL * tried as f32),
                    places,
                    radius,
                ))
            })
        });
        found
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, places, radius)| (places, radius))
            .or_else(|| {
                TRIED.into_iter().find_map(|(smaller, over)| {
                    let radius = radius * smaller;
                    (near..near * 5).find_map(|step| {
                        let out = STEP.mul_add(step as f32, self.rim);
                        Some((self.at(floor, &dial, (out, radius), over)?, radius))
                    })
                })
            })
    }

    /// The places `out` from the middle, if all of them are free.
    fn at(
        &self,
        floor: &Floor,
        dial: &[Vec2],
        (out, radius): (f32, f32),
        over: Over,
    ) -> Option<Vec<Place>> {
        let tracks: &[Rect] = if over == Over::Felt {
            &floor.tracks
        } else {
            &[]
        };
        let bare = |it: Rect| {
            it.intersect(floor.free) == it
                && floor.closed.iter().all(|shut| shared(*shut, it) <= 0.0)
                && tracks.iter().all(|track| shared(*track, it) <= 0.0)
        };
        let apart = |it: Rect, taken: &[Rect]| {
            let near = it.inflate(AIR);
            taken.iter().all(|other| shared(*other, near) <= 0.0)
        };
        let dice = self
            .seats
            .iter()
            .map(|seat| {
                let middle = self.lens.project(seat.way * out)?;
                let at = seat.needs[0].around(middle, radius);
                let [dice, _] = seat.needs[0].parts(at, radius);
                // One die is round, whichever side the dial is on.
                let reach = dice.width() * 0.5;
                let beside = dial.iter().all(|point| point.distance(middle) > reach);
                (beside && bare(dice)).then_some((at, dice))
            })
            .collect::<Option<Vec<(Vec2, Rect)>>>()?;
        let mut taken: Vec<Rect> = Vec::with_capacity(dice.len() * 2);
        for (_, it) in &dice {
            if !apart(*it, &taken) {
                return None;
            }
            taken.push(*it);
        }
        // Words stand under the middle of their die, or beside it as far as
        // the die still stands over them.
        let aside = |need: &Need, (at, die): (Vec2, Rect), taken: &[Rect]| {
            let [_, words] = need.parts(at, radius);
            let far = ((words.width() - die.width()) * 0.5).max(0.0);
            [0.0, 0.5, -0.5, 1.0, -1.0]
                .into_iter()
                .map(|part| part * far)
                .find(|by| {
                    let words =
                        Rect::from_center_size(words.center() + Vec2::X * *by, words.size());
                    let on_rim = dial.iter().any(|point| words.contains(*point));
                    // A name over the sky is nobody's.
                    let on_table = floor.on_table(words);
                    bare(words) && on_table && apart(words, taken) && (over == Over::Rim || !on_rim)
                })
        };
        let mut usual = Vec::with_capacity(dice.len());
        for (k, (seat, place)) in self.seats.iter().zip(&dice).enumerate() {
            let others = [&taken[..k], &taken[k + 1..]].concat();
            let by = aside(&seat.needs[0], *place, &others)?;
            let [_, words] = seat.needs[0].parts(place.0, radius);
            taken.push(Rect::from_center_size(
                words.center() + Vec2::X * by,
                words.size(),
            ));
            usual.push(by);
        }
        // The most is said under one of them alone.
        let count = dice.len();
        self.seats
            .iter()
            .zip(&dice)
            .enumerate()
            .map(|(k, (seat, place))| {
                let own = |n: &usize| *n != k && *n != count + k;
                let others: Vec<Rect> = (0..taken.len()).filter(own).map(|n| taken[n]).collect();
                Some(Place {
                    at: place.0,
                    aside: [usual[k], aside(&seat.needs[1], *place, &others)?].map(|x| Vec2::X * x),
                })
            })
            .collect()
    }
}
