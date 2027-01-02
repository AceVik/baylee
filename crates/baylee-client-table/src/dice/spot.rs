//! Where on the screen a throw has room.
//!
//! A die on the table is a picture and takes no click, but a card under it is
//! one a player may want to read or press. So a throw looks for bare felt
//! near the seat it comes from: between the boards first, then where no card
//! lies on its player's board, then on another's, smaller if it has to be. Only on a table that is
//! covered from edge to edge does it lie where it covers least.

use baylee_core::ids::PlayerId;
use baylee_dice::group;
use bevy::prelude::*;

/// What a throw takes up round the point it is thrown at.
#[derive(Clone, Copy, Debug)]
pub(super) struct Need {
    /// To either side, above and below, for dice of one pixel's radius.
    half: f32,
    above: f32,
    below: f32,
    /// To either side, for the ground the dice stand on alone.
    foot: f32,
    /// What is written under it, in pixels, however large the dice are.
    words: Vec2,
}

/// Between the dice and what is written under them.
pub(super) const AIR: f32 = 6.0;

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
            foot: wide + 0.8,
            above: FLAT.mul_add(deep, 1.45),
            below: FLAT.mul_add(deep, 0.62),
            words,
        }
    }

    /// Where the words begin: the middle of their upper edge.
    pub(super) fn foot(&self, at: Vec2, radius: f32) -> Vec2 {
        at + Vec2::Y * self.below.mul_add(radius, AIR)
    }

    /// Where dice are thrown at for their own middle to be seen at `middle`:
    /// they stand on the point they are thrown at.
    pub(super) fn around(&self, middle: Vec2, radius: f32) -> Vec2 {
        middle + Vec2::Y * (self.above - self.below) * 0.5 * radius
    }

    /// The dice, and what is written under them.
    pub(super) fn parts(&self, at: Vec2, radius: f32) -> [Rect; 2] {
        let foot = self.foot(at, radius);
        let dice = Vec2::new(self.half * radius, self.above * radius);
        let words = Vec2::new(self.words.x * 0.5, self.words.y);
        [
            Rect::from_corners(at - dice, Vec2::new(at.x + dice.x, foot.y)),
            Rect::from_corners(foot - Vec2::X * words.x, foot + words),
        ]
    }

    pub(super) fn covers(&self, at: Vec2, radius: f32) -> Rect {
        let [dice, words] = self.parts(at, radius);
        dice.union(words)
    }
}

impl Floor {
    /// Whether all the dice stand on the table. What is written under them
    /// may reach past its edge, and a die's upper half may be seen over it.
    fn carries(&self, need: &Need, at: Vec2, radius: f32) -> bool {
        let half = Vec2::new(need.foot, need.below) * radius;
        self.on_table(Rect::from_center_half_size(at, half))
    }

    /// Whether all of `it` is seen on the table, or nobody knows where it is.
    pub(super) fn on_table(&self, it: Rect) -> bool {
        let Some(table) = self.table else {
            return true;
        };
        let turns = |point: Vec2| {
            let mut sides = (0..4).map(|n| {
                let (from, to) = (table[n], table[(n + 1) % 4]);
                (to - from).perp_dot(point - from)
            });
            let first = sides.next().unwrap_or(0.0);
            sides.all(|side| side * first > 0.0)
        };
        [
            it.min,
            Vec2::new(it.max.x, it.min.y),
            it.max,
            Vec2::new(it.min.x, it.max.y),
        ]
        .into_iter()
        .all(turns)
    }
}

/// The screen a throw looks for its place on.
#[derive(Clone, Debug, Default)]
pub(super) struct Floor {
    /// The part of the window the table is seen in.
    pub free: Rect,
    /// The corners of the felt, one after the other. Dice lie on the table
    /// and not on the sky beside it.
    pub table: Option<[Vec2; 4]>,
    /// What is never to be covered: cards, piles, plates, another throw of
    /// the same moment.
    pub closed: Vec<Rect>,
    /// The turn dial in the middle.
    pub dial: Option<Rect>,
    /// The seats' phase tracks.
    pub tracks: Vec<Rect>,
    /// The seats' boards, which are better left alone.
    pub boards: Vec<(PlayerId, Rect)>,
    /// The actual printed rectangles in perspective. A pile strip or
    /// the corner outside a rotated board can still be open glass.
    pub mats: Vec<[Vec2; 4]>,
}

impl Floor {
    /// All a throw keeps clear of.
    fn shut(&self) -> impl Iterator<Item = &Rect> {
        self.closed.iter().chain(&self.dial).chain(&self.tracks)
    }
}

/// Who throws, and where on the screen their dice should lie.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wish {
    pub by: PlayerId,
    pub at: Vec2,
}

/// Whose boards a throw may lie on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Boards {
    Nobodys,
    Own,
    Anybodys,
}

pub(super) fn shared(a: Rect, b: Rect) -> f32 {
    let both = a.intersect(b);
    both.width().max(0.0) * both.height().max(0.0)
}

/// How far apart the points are that are tried, in parts of the free width.
const STEPS: f32 = 30.0;

impl Floor {
    pub(super) fn on_mat(&self, area: Rect) -> bool {
        let rect = [
            area.min,
            Vec2::new(area.max.x, area.min.y),
            area.max,
            Vec2::new(area.min.x, area.max.y),
        ];
        self.mats
            .iter()
            .any(|mat| crate::hud::seatbar::attached::overlaps(mat, &rect))
    }
}

/// One die belongs in the open middle, whichever seat rolled it.
/// On a narrow strip of glass the caption fits beside the die.
pub(super) fn planar(floor: &Floor, need: &Need, radius: f32) -> Option<(Vec2, f32, Vec2)> {
    trace!(
        ?floor,
        ?need,
        radius,
        "Looking for space for the planar die"
    );
    // Measure closeness as a fraction of the visible table. A phone can
    // have only a thin band of glass beside the phase track. A point on
    // that band beats a point a few pixels nearer on the far rail.
    let span = floor.free.size().max(Vec2::ONE);
    let middle = floor.free.center();
    let centre = floor.dial.map_or(middle, |dial| {
        dial.center()
            .clamp(middle - span * 0.20, middle + span * 0.20)
    });
    // Sample the strip between the two mats finely enough to fit a die
    // with less than a quarter of its radius to spare.
    let step = (radius * 0.15).max(3.).max(floor.free.width() / 320.);
    let mut points = vec![centre];
    let mut y = floor.free.min.y;
    while y < floor.free.max.y {
        let mut x = floor.free.min.x;
        while x < floor.free.max.x {
            points.push(Vec2::new(x, y));
            x += step;
        }
        y += step;
    }
    let distance = |p: &Vec2| ((*p - centre) / span).length_squared();
    points.sort_unstable_by(|a, b| distance(a).total_cmp(&distance(b)));
    let clear = |area: Rect, rim: bool| {
        area.intersect(floor.free) == area
            && !floor.on_mat(area)
            && (rim || floor.dial.is_none_or(|dial| shared(dial, area) <= 0.))
            && floor
                .closed
                .iter()
                .chain(&floor.tracks)
                .all(|other| shared(*other, area) <= 0.)
    };
    // At phone height the free strip between the boards can be thinner
    // than one line of type. Look for an independent space for that line
    // before pushing the die away from the centre.
    let room = std::cell::OnceCell::new();
    // Try a smaller die near the dial before accepting a large one at
    // the rail. Only use the dial's margin if neither strip has space.
    let (near, far) = points.split_at(points.partition_point(|p| distance(p) <= 0.20 * 0.20));
    let clear_of_dial = [near, far].into_iter().flat_map(|area| {
        [1., 0.85, 0.7, 0.58]
            .into_iter()
            .map(move |scale| (area, scale, false))
    });
    let on_rim = [0.7, 0.52, 0.4].map(|scale| (points.as_slice(), scale, true));
    for (area, scale, rim) in clear_of_dial.chain(on_rim) {
        let size = radius * scale;
        let mut split = None;
        for &at in area {
            let [die, words] = need.parts(at, size);
            if !clear(die, rim) || !floor.carries(need, at, size) {
                continue;
            }
            let beside = f32::midpoint(die.width(), words.width()) + AIR;
            let level = die.center().y - words.center().y;
            for offset in [
                Vec2::ZERO,
                Vec2::new(beside, level),
                Vec2::new(-beside, level),
            ] {
                let area = Rect::from_center_size(words.center() + offset, words.size());
                if clear(area, rim) {
                    return Some((at, size, offset));
                }
            }
            let options: &Vec<Rect> = room.get_or_init(|| {
                points
                    .iter()
                    .map(|p| Rect::from_center_size(*p, words.size()))
                    .filter(|area| clear(*area, false))
                    .collect()
            });
            let distance = |r: &Rect| r.center().distance_squared(die.center());
            if let Some(best) = options
                .iter()
                .filter(|r| shared(die.inflate(AIR), **r) <= 0.)
                .min_by(|a, b| distance(a).total_cmp(&distance(b)))
            {
                let pair = (at, size, best.center() - words.center());
                // On a phone the track can divide the glass into two
                // pockets. Try the other one before reading across it.
                if best.center().distance(die.center()) <= beside {
                    return Some(pair);
                }
                split.get_or_insert(pair);
            }
        }
        if split.is_some() {
            return split;
        }
    }
    None
}

/// The point nearest to where `wish` is where `need` has room for dice `radius` in
/// size, and the size they have there.
pub(super) fn spot(floor: &Floor, need: &Need, wish: Wish, radius: f32) -> (Vec2, f32) {
    let Wish { by, at: wish } = wish;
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
    let left_alone = |(player, _): &&(PlayerId, Rect), boards| match boards {
        Boards::Nobodys => true,
        Boards::Own => *player != by,
        Boards::Anybodys => false,
    };
    let bare = |smaller: f32, boards: Boards| {
        let radius = radius * smaller;
        points.iter().copied().find(|&at| {
            let covers = need.covers(at, radius);
            covers.intersect(floor.free) == covers
                && floor.carries(need, at, radius)
                && floor.shut().all(|it| shared(*it, covers) <= 0.0)
                && floor
                    .boards
                    .iter()
                    .filter(|board| left_alone(board, boards))
                    .all(|(_, board)| shared(*board, covers) <= 0.0)
        })
    };
    for (smaller, boards) in [
        (1.0, Boards::Nobodys),
        (0.85, Boards::Nobodys),
        (1.0, Boards::Own),
        (0.85, Boards::Own),
        (1.0, Boards::Anybodys),
        (0.85, Boards::Anybodys),
        (0.7, Boards::Anybodys),
        (0.58, Boards::Anybodys),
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
            let over: f32 = floor.shut().map(|it| shared(*it, covers)).sum();
            let beside = !floor.carries(need, at, radius);
            let out = if beside {
                out + covers.width() * covers.height()
            } else {
                out
            };
            (at, out.mul_add(4.0, over))
        })
        // The first of the equal ones: the nearest.
        .reduce(|a, b| if b.1 < a.1 { b } else { a });
    (least.map_or(wish, |(at, _)| at), radius)
}

/// A place for each of `wishes`, all of one size and thrown together.
pub(super) fn spots(floor: &Floor, need: &Need, wishes: &[Wish], radius: f32) -> (Vec<Vec2>, f32) {
    let mut found = together(floor.clone(), need, wishes, radius);
    // Laid out large the first of them leave the last hardly any room, and
    // all are drawn as small as that one.
    for smaller in [0.85, 0.7, 0.6, 0.5] {
        if found.1 >= radius * smaller {
            break;
        }
        let next = together(floor.clone(), need, wishes, radius * smaller);
        if next.1 > found.1 {
            found = next;
        }
    }
    found
}

/// Places `radius` in size or smaller: found
/// one after the other, then changed between them while that brings them
/// nearer to where they want to be, so that whoever is asked first does not
/// take what lies before somebody else.
fn together(mut floor: Floor, need: &Need, wishes: &[Wish], radius: f32) -> (Vec<Vec2>, f32) {
    let mut radius = radius;
    let mut places = Vec::with_capacity(wishes.len());
    for wish in wishes {
        let (at, smaller) = spot(&floor, need, *wish, radius);
        floor.closed.push(need.covers(at, smaller));
        radius = smaller;
        places.push(at);
    }
    let far = |who: usize, at: Vec2| wishes[who].at.distance(at);
    let mut changed = true;
    while changed {
        changed = false;
        for a in 0..places.len() {
            for b in a + 1..places.len() {
                let now = far(a, places[a]) + far(b, places[b]);
                // A pixel less each time: it comes to an end.
                if far(a, places[b]) + far(b, places[a]) + 1.0 < now {
                    places.swap(a, b);
                    changed = true;
                }
            }
        }
    }
    (places, radius)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(x: f32, y: f32) -> Wish {
        let by = PlayerId::new(0);
        Wish {
            by,
            at: Vec2::new(x, y),
        }
    }

    const WORDS: Vec2 = Vec2::new(150.0, 30.0);

    fn floor(closed: Vec<Rect>, boards: Vec<Rect>) -> Floor {
        let boards = (0..).map(PlayerId::new).zip(boards).collect();
        Floor {
            free: Rect::new(12.0, 12.0, 1908.0, 860.0),
            table: None,
            closed,
            boards,
            ..Floor::default()
        }
    }

    #[test]
    fn a_smaller_planar_die_beside_the_dial_beats_a_large_one_on_the_rail() {
        let need = Need::of(1, 0., WORDS);
        // The 1080p replay leaves 79.7 pixels between the mats. The
        // smaller die takes 77.3 of them including its clearance.
        let mut floor = floor(
            vec![
                Rect::new(178., 12., 1800., 380.4),
                Rect::new(162., 460.1, 1757., 860.),
            ],
            vec![],
        );
        let dial = Rect::new(888.9, 362.2, 1031.1, 479.);
        floor.dial = Some(dial);
        let (at, size, offset) = planar(&floor, &need, 59.4).unwrap();
        let [die, words] = need.parts(at, size);
        assert!(size < 60. && die.center().distance(dial.center()) < 200.);
        for rect in [
            die,
            Rect::from_center_size(words.center() + offset, words.size()),
        ] {
            assert!(shared(dial, rect) <= 0.);
            assert!(floor.closed.iter().all(|other| shared(*other, rect) <= 0.));
        }
    }

    #[test]
    fn the_planar_caption_stays_with_the_die_when_only_one_side_fits_both() {
        let need = Need::of(1, 0., WORDS);
        let mut floor = floor(
            vec![
                Rect::new(0., 0., 675., 62.),
                Rect::new(136., 62., 704., 240.),
            ],
            vec![],
        );
        floor.free = Rect::new(6., 6., 838., 240.);
        let (at, size, offset) = planar(&floor, &need, 22.).unwrap();
        let [die, words] = need.parts(at, size);
        assert!(die.center().x > 704.);
        assert!(die.center().distance(words.center() + offset) < 110.);
    }

    #[test]
    fn it_lies_where_it_wants_to_on_a_bare_table() {
        let need = Need::of(1, 0.0, WORDS);
        let wish = first(700.0, 420.0);
        assert_eq!(
            spot(&floor(vec![], vec![]), &need, wish, 50.0),
            (wish.at, 50.0)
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
            let (at, radius) = spot(&floor, &need, first(700.0, 420.0), 30.0);
            let covers = need.covers(at, radius);
            assert!(shared(covers, card) <= 0.0, "{count} dice on a card");
            assert_eq!(covers.intersect(floor.free), covers);
            assert!(floor.boards.iter().all(|(_, b)| shared(*b, covers) <= 0.0));
        }
    }

    #[test]
    fn it_stays_on_the_table_when_a_sheet_lies_over_the_middle() {
        // A duel's table as its camera sees it, and the search over a library.
        let mut floor = floor(
            vec![Rect::new(450.0, 95.0, 1470.0, 830.0)],
            vec![Rect::new(100.0, 490.0, 1820.0, 810.0)],
        );
        let felt = [
            Vec2::new(170.0, 30.0),
            Vec2::new(1750.0, 30.0),
            Vec2::new(1900.0, 830.0),
            Vec2::new(20.0, 830.0),
        ];
        floor.table = Some(felt);
        for count in [1, 5] {
            let need = Need::of(count, 0.0, WORDS);
            let (at, radius) = spot(&floor, &need, first(760.0, 480.0), 40.0);
            assert!(floor.carries(&need, at, radius), "{count} at {at}");
            assert!(shared(need.covers(at, radius), floor.closed[0]) <= 0.0);
        }
        // Whichever way round the corners are told.
        floor.table = Some([felt[3], felt[2], felt[1], felt[0]]);
        assert!(floor.carries(&Need::of(1, 0.0, WORDS), Vec2::new(960.0, 400.0), 40.0));
        assert!(!floor.carries(&Need::of(1, 0.0, WORDS), Vec2::new(60.0, 300.0), 40.0));
    }

    #[test]
    fn thrown_together_everybody_s_dice_lie_on_their_own_side() {
        // The dial in the middle, and what the first player wants is taken.
        let dial = Rect::new(860.0, 290.0, 1060.0, 450.0);
        let plate = Rect::new(600.0, 470.0, 1330.0, 540.0);
        let floor = floor(vec![dial, plate], vec![]);
        let need = Need::of(1, 0.0, WORDS);
        let wishes = [
            first(960.0, 500.0),
            first(700.0, 370.0),
            first(960.0, 230.0),
            first(1220.0, 370.0),
        ];
        let (places, radius) = spots(&floor, &need, &wishes, 59.0);
        for (k, at) in places.iter().enumerate() {
            let covers = need.covers(*at, radius);
            assert!(shared(covers, dial) + shared(covers, plate) <= 0.0);
            for other in &places[k + 1..] {
                assert!(shared(covers, need.covers(*other, radius)) <= 0.0);
            }
        }
        assert!(places[1].x < places[0].x && places[1].x < places[3].x);
        assert!(places[3].x > places[2].x && places[3].x > places[0].x);
    }

    #[test]
    fn it_lies_on_its_own_player_s_board_before_another_s() {
        // The middle is full, and the other board is nearer and as bare.
        let middle = Rect::new(12.0, 300.0, 1908.0, 500.0);
        let boards = vec![
            Rect::new(100.0, 500.0, 1820.0, 860.0),
            Rect::new(100.0, 12.0, 1820.0, 300.0),
        ];
        let floor = floor(vec![middle], boards);
        let need = Need::of(5, 0.0, WORDS);
        let (at, radius) = spot(&floor, &need, first(960.0, 390.0), 45.0);
        assert!(shared(need.covers(at, radius), floor.boards[0].1) > 0.0);
        let far = Wish {
            by: PlayerId::new(1),
            ..first(960.0, 410.0)
        };
        let (at, radius) = spot(&floor, &need, far, 45.0);
        assert!(shared(need.covers(at, radius), floor.boards[1].1) > 0.0);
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
        let (at, radius) = spot(&floor, &need, first(200.0, 700.0), 80.0);
        let covers = need.covers(at, radius);
        assert!(radius < 80.0);
        assert!(floor.closed.iter().all(|it| shared(*it, covers) <= 0.0));
        // Ten dice find no room at all and still lie on the screen.
        let need = Need::of(10, 0.0, WORDS);
        let (at, radius) = spot(&floor, &need, first(200.0, 700.0), 50.0);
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
