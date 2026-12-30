//! Where on the screen a throw has room.
//!
//! A die on the table is a picture and takes no click, but a card under it is
//! one a player may want to read or press. So a throw looks for bare felt
//! near the seat it comes from: between the boards first, then on a board
//! where no card lies, smaller if it has to be. Only on a table that is
//! covered from edge to edge does it lie where it covers least.

use baylee_dice::group;
use bevy::prelude::*;

/// What a throw takes up round the point it is thrown at.
#[derive(Clone, Copy, Debug)]
pub(super) struct Need {
    /// To either side, above and below, for dice of one pixel's radius.
    half: f32,
    above: f32,
    below: f32,
    /// What is written under it, in pixels, however large the dice are.
    words: Vec2,
}

/// Between the dice and what is written under them.
const AIR: f32 = 6.0;

impl Need {
    /// `count` dice whose rows are turned by `turn` against the screen, seen
    /// as the table's camera leans: a level radius is this much of one high,
    /// and what stands up reaches higher.
    pub(super) fn of(count: usize, turn: f32, words: Vec2) -> Self {
        const FLAT: f32 = 0.85;
        let reach = group::extent(count);
        let (sin, cos) = (turn.sin().abs(), turn.cos().abs());
        let wide = cos.mul_add(reach.x - 1.0, sin * (reach.y - 1.0));
        let deep = sin.mul_add(reach.x - 1.0, cos * (reach.y - 1.0));
        Self {
            half: wide + 1.1,
            above: FLAT.mul_add(deep, 1.45),
            below: FLAT.mul_add(deep, 0.62),
            words,
        }
    }

    /// Where the words begin: the middle of their upper edge.
    pub(super) fn foot(&self, at: Vec2, radius: f32) -> Vec2 {
        at + Vec2::Y * self.below.mul_add(radius, AIR)
    }

    pub(super) fn covers(&self, at: Vec2, radius: f32) -> Rect {
        let half = (self.half * radius).max(self.words.x * 0.5);
        let foot = self.foot(at, radius);
        Rect::new(
            at.x - half,
            self.above.mul_add(-radius, at.y),
            at.x + half,
            foot.y + self.words.y,
        )
    }
}

/// The screen a throw looks for its place on.
#[derive(Clone, Debug, Default)]
pub(super) struct Floor {
    /// The part of the window the table is seen in.
    pub free: Rect,
    /// What is never to be covered: cards, piles, plates, the dial, another
    /// throw of the same moment.
    pub closed: Vec<Rect>,
    /// The seats' boards, which are better left alone.
    pub boards: Vec<Rect>,
}

fn shared(a: Rect, b: Rect) -> f32 {
    let both = a.intersect(b);
    both.width().max(0.0) * both.height().max(0.0)
}

/// How far apart the points are that are tried, in parts of the free width.
const STEPS: f32 = 30.0;

/// The point nearest to `wish` where `need` has room for dice `radius` in
/// size, and the size they have there.
pub(super) fn spot(floor: &Floor, need: &Need, wish: Vec2, radius: f32) -> (Vec2, f32) {
    let size = floor.free.size();
    let step = (size.x.max(size.y) / STEPS).max(8.0);
    let mut points = vec![wish];
    let (columns, rows) = ((size.x / step) as i32, (size.y / step) as i32);
    for row in 0..=rows {
        for column in 0..=columns {
            let on = Vec2::new(column as f32, row as f32) * step;
            points.push(floor.free.min + on);
        }
    }
    points.sort_by(|a, b| {
        a.distance_squared(wish)
            .total_cmp(&b.distance_squared(wish))
    });
    let bare = |smaller: f32, boards: bool| {
        let radius = radius * smaller;
        points.iter().copied().find(|&at| {
            let covers = need.covers(at, radius);
            covers.intersect(floor.free) == covers
                && floor.closed.iter().all(|it| shared(*it, covers) <= 0.0)
                && !(boards && floor.boards.iter().any(|it| shared(*it, covers) > 0.0))
        })
    };
    for (smaller, boards) in [
        (1.0, true),
        (0.85, true),
        (1.0, false),
        (0.85, false),
        (0.7, false),
        (0.58, false),
    ] {
        if let Some(at) = bare(smaller, boards) {
            return (at, radius * smaller);
        }
    }
    let radius = radius * 0.58;
    let least = points
        .iter()
        .copied()
        .map(|at| {
            let covers = need.covers(at, radius);
            let out = covers.width() * covers.height() - shared(covers, floor.free);
            let over: f32 = floor.closed.iter().map(|it| shared(*it, covers)).sum();
            (at, out.mul_add(4.0, over))
        })
        // The first of the equal ones: the nearest.
        .reduce(|a, b| if b.1 < a.1 { b } else { a });
    (least.map_or(wish, |(at, _)| at), radius)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORDS: Vec2 = Vec2::new(150.0, 30.0);

    fn floor(closed: Vec<Rect>, boards: Vec<Rect>) -> Floor {
        Floor {
            free: Rect::new(12.0, 12.0, 1908.0, 860.0),
            closed,
            boards,
        }
    }

    #[test]
    fn it_lies_where_it_wants_to_on_a_bare_table() {
        let need = Need::of(1, 0.0, WORDS);
        let wish = Vec2::new(700.0, 420.0);
        assert_eq!(
            spot(&floor(vec![], vec![]), &need, wish, 50.0),
            (wish, 50.0)
        );
    }

    #[test]
    fn it_steps_aside_for_a_card_and_stays_off_the_boards_while_it_can() {
        let card = Rect::new(660.0, 360.0, 760.0, 500.0);
        let boards = vec![
            Rect::new(12.0, 40.0, 1908.0, 290.0),
            Rect::new(12.0, 520.0, 1908.0, 860.0),
        ];
        let floor = floor(vec![card], boards);
        for count in 1..=10 {
            let need = Need::of(count, 0.0, WORDS);
            let (at, radius) = spot(&floor, &need, Vec2::new(700.0, 420.0), 30.0);
            let covers = need.covers(at, radius);
            assert!(shared(covers, card) <= 0.0, "{count} dice on a card");
            assert_eq!(covers.intersect(floor.free), covers);
            assert!(floor.boards.iter().all(|b| shared(*b, covers) <= 0.0));
        }
    }

    #[test]
    fn it_grows_smaller_before_it_covers_a_card() {
        // Cards from edge to edge but for one gap.
        let gap = Rect::new(900.0, 300.0, 1060.0, 400.0);
        let mut closed = Vec::new();
        for x in 0..24 {
            for y in 0..11 {
                let card = Rect::from_corners(
                    Vec2::new(x as f32 * 80.0, y as f32 * 80.0),
                    Vec2::new(x as f32 * 80.0 + 79.0, y as f32 * 80.0 + 79.0),
                );
                if shared(card, gap) <= 0.0 {
                    closed.push(card);
                }
            }
        }
        let floor = floor(closed, vec![]);
        let need = Need::of(1, 0.0, Vec2::new(100.0, 24.0));
        let (at, radius) = spot(&floor, &need, Vec2::new(200.0, 700.0), 80.0);
        let covers = need.covers(at, radius);
        assert!(radius < 80.0);
        assert!(floor.closed.iter().all(|it| shared(*it, covers) <= 0.0));
        // Ten dice find no room at all and still lie on the screen.
        let need = Need::of(10, 0.0, WORDS);
        let (at, radius) = spot(&floor, &need, Vec2::new(200.0, 700.0), 50.0);
        let covers = need.covers(at, radius);
        assert_eq!(covers.intersect(floor.free), covers);
    }

    #[test]
    fn rows_that_run_away_from_the_reader_take_depth_and_not_width() {
        let across = Need::of(3, 0.0, Vec2::ZERO);
        let along = Need::of(3, std::f32::consts::FRAC_PI_2, Vec2::ZERO);
        assert!(across.half > along.half + 2.0);
        assert!(along.above > across.above + 2.0);
        // Thrown from the other side they lie as they would from this one.
        let far = Need::of(3, std::f32::consts::PI, Vec2::ZERO);
        assert!((far.half - across.half).abs() < 1e-4);
    }
}
